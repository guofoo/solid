//! Enclose a non-analytic patch, including its tessellator's chord error.
use super::{Patch, P3};
use crate::footprint::{clip_by, has_area};

pub(super) struct Band {
    pub patch: Patch,
    pub outward: bool,
    pub inward: bool,
}

impl Band {
    pub fn new(tri: [P3; 3], face: usize, profile: [[f64; 2]; 2], senses: [bool; 2], tol: f64) -> Option<Self> {
        let error = crate::exact::DISPLAY_CHORD;
        let bounds = [f64::min, f64::max].map(|f| [0, 1, 2].map(|i| tri.iter().map(|p| p[i]).reduce(f).unwrap()));
        let lo = [0, 1].map(|i| (bounds[0][i] - error).max(profile[0][i]));
        let hi = [0, 1].map(|i| (bounds[1][i] + error).min(profile[1][i]));
        let range = [(bounds[0][2] - error).max(0.), bounds[1][2] + error];
        if range[1] <= 0. || (0..2).any(|i| hi[i] <= lo[i]) {
            return None;
        }
        let z = tri[0][2];
        let mut polygon = vec![[lo[0], lo[1], z], [hi[0], lo[1], z], [hi[0], hi[1], z], [lo[0], hi[1], z]];
        // Supporting half-planes of the triangle, offset outwards. Also works
        // edge-on: both sides of the segment can be reached by the true face.
        let winding = crate::footprint::signed_area(&tri);
        for (a, b) in tri.iter().zip(tri.iter().cycle().skip(1)) {
            let (x, y) = (b[0] - a[0], b[1] - a[1]);
            let radius = error * x.hypot(y);
            let side = |p: P3| x * (p[1] - a[1]) - y * (p[0] - a[0]);
            if winding >= 0. {
                polygon = clip_by(polygon, |p| side(p) + radius);
            }
            if winding <= 0. {
                polygon = clip_by(polygon, |p| radius - side(p));
            }
        }
        if !has_area(&polygon, tol) {
            return None;
        }
        // A tilted facet can span many millimetres along the sweep. Bound its
        // height on the clipped profile. The residual z - g·(x,y) changes by
        // at most chord * |(-gx,-gy,1)| within the tessellation tolerance.
        let [a, b, c] = tri;
        let n = crate::display::cross(crate::display::sub(b, a), crate::display::sub(c, a));
        let slope = if n[2].abs() > 1e-12 * n[0].hypot(n[1]) {
            [-n[0] / n[2], -n[1] / n[2]]
        } else {
            // An edge-on face or a rim chord. Measure along the longest projected edge.
            let [dx, dy, dz] = [crate::display::sub(b, a), crate::display::sub(c, a), crate::display::sub(c, b)]
                .into_iter()
                .max_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1])))
                .unwrap();
            let length2 = dx * dx + dy * dy;
            if length2 > 0. {
                [dx * dz / length2, dy * dz / length2]
            } else {
                [0.; 2]
            }
        };
        let height = |p: P3| a[2] + slope[0] * (p[0] - a[0]) + slope[1] * (p[1] - a[1]);
        let residual = [f64::min, f64::max].map(|f| tri.into_iter().map(|p| p[2] - height(p)).reduce(f).unwrap());
        let padding = error * slope[0].hypot(slope[1]).hypot(1.);
        for p in &mut polygon {
            p[2] = height(*p);
        }
        Some(Self {
            patch: Patch {
                polygon,
                face,
                bounds: [[lo[0], lo[1], range[0]], [hi[0], hi[1], range[1]]],
                slope,
                surface: super::Surface::ChordBand { error: [residual[0] - padding, residual[1] + padding] },
                range,
            },
            outward: senses[0],
            inward: senses[1],
        })
    }
}

// The supporting plane or cylinder can be exact while an oblique or partly
// circular trim is still drawn with chords. Interior tessellation edges occur
// twice on a face; only unpaired edges need a band.
#[derive(Default)]
pub(super) struct TrimEdges {
    edges: std::collections::BTreeMap<(usize, [[u64; 3]; 2]), [bool; 2]>,
}

impl TrimEdges {
    pub fn record(&mut self, tri: [P3; 3], face: usize, [lo, hi]: [[f64; 2]; 2], senses: [bool; 2],
        could_curve: impl Fn(usize, usize) -> bool,
    ) {
        let error = crate::exact::DISPLAY_CHORD;
        for i in 0..3 {
            let j = (i + 1) % 3;
            let (a, b) = (&tri[i], &tri[j]);
            if a[2].max(b[2]) + error <= 0.
                || (0..2).any(|i| a[i].max(b[i]) + error < lo[i] || a[i].min(b[i]) - error > hi[i])
                || !could_curve(i, j)
            {
                continue;
            }
            let mut points = [a, b].map(|p| p.map(|v| (v + 0.).to_bits()));
            points.sort_unstable();
            let key = (face, points);
            if self.edges.remove(&key).is_none() {
                self.edges.insert(key, senses);
            }
        }
    }

    pub fn append_bands(
        self,
        bands: &mut Vec<Band>,
        tool: &super::Footprint,
        bounds: [[f64; 2]; 2],
        tol: f64,
        stop: &dyn Fn() -> bool,
    ) -> Result<(), super::BuildError> {
        for ((face, points), senses) in self.edges {
            crate::mesh_engine::check_cancelled(stop)?;
            let [a, b] = points.map(|p| p.map(f64::from_bits));
            if let Some(band) = Band::new([a, b, b], face, bounds, senses, tol) {
                if tool.range(&band.patch.polygon, [0.; 2], |_| 0.).is_some() {
                    bands.push(band);
                }
            }
        }
        Ok(())
    }
}

/// Whether both ends of `chord` lie on the straight edge `line`, between its ends.
pub(super) fn along([a, b]: [P3; 2], chord: [P3; 2], tol: f64) -> bool {
    use crate::display::{dot, sub};
    let axis = sub(b, a);
    let length2 = dot(axis, axis);
    if length2 <= tol * tol {
        return false;
    }
    chord.iter().all(|&p| {
        let d = sub(p, a);
        let t = dot(d, axis) / length2;
        let off: P3 = std::array::from_fn(|i| d[i] - t * axis[i]);
        let slack = tol / length2.sqrt();
        (-slack..=1. + slack).contains(&t) && dot(off, off) <= tol * tol
    })
}

/// Only a trim on the same branch can shorten an analytic cylindrical exit.
fn trim_may_cover(exit: &Patch, trim: &Patch, tol: f64) -> bool {
    if (0..2).any(|i| exit.bounds[1][i] < trim.bounds[0][i] || trim.bounds[1][i] < exit.bounds[0][i]) {
        return false;
    }
    let super::Surface::Cylinder(c) = exit.surface else { return true };
    // The plane through the two silhouette generators divides the branches.
    // The largest signed distance over the entire chord band is at a corner.
    let [x, y, z] = c.axis;
    let n = [-x * z, -y * z, x * x + y * y].map(|v| v * c.branch);
    let farthest = [0, 1, 2].map(|i| trim.bounds[usize::from(n[i] > 0.)][i] - c.center[i]);
    crate::display::dot(n, farthest) >= -tol
}

pub(super) fn constrain_gap(
    mesh: &super::Mesh,
    footprint: &super::Footprint,
    trims: &super::HashMap<usize, super::Footprint>,
    entries: &[Patch],
    exits: &[Patch],
    bands: &[Band],
    tol: f64,
    stop: &dyn Fn() -> bool,
    leave: &mut f64,
    leaving_face: &mut usize,
    reentry: &mut Option<(f64, usize)>,
) -> Result<(), super::BuildError> {
    use super::{normal, visible_cells, Shadows};
    use crate::footprint::partition;
    // For an upper bound on the first exit, only exact patches may hide a
    // possible crossing. A chord's missing strip can never hide a later wall.
    let analytic = |p: &Patch| match p.surface {
        super::Surface::Facet => normal(mesh, p.face).is_some(),
        super::Surface::ChordBand { .. } => false,
        _ => true,
    };
    // A band casts doubt only on the trim it encloses. In particular the
    // other branch of a cylindrical bore can have exactly the same projection
    // while lying across the void, several millimetres away along the drill.
    let mut by_face = std::collections::HashMap::<_, Vec<_>>::new();
    for band in bands {
        by_face.entry(band.patch.face).or_default().push(&band.patch);
    }
    let certain = Shadows::new(exits.iter().filter(|p| {
        analytic(p) && !by_face.get(&p.face).is_some_and(|edges|
            edges.iter().any(|edge| trim_may_cover(p, edge, tol)))
    }).collect());
    for exit in exits.iter().filter(|p| analytic(p)).chain(bands.iter().filter(|b| b.outward).map(|b| &b.patch)) {
        if exit.range[1] <= *leave {
            continue;
        }
        let cells = visible_cells(exit, &certain, trims, footprint, super::Earlier::Proven, tol, stop, |front| {
            front.face != exit.face && (analytic(exit) || front.range[1] < exit.range[0])
        })?;
        for cell in cells {
            if let Some([_, z]) = exit.extent(&footprint.area(&cell.masks), &cell.polygon) {
                let upper = z;
                if upper > *leave {
                    (*leave, *leaving_face) = (upper, exit.face);
                }
            }
        }
    }
    // A possible earlier exit suffices to protect a later entry. Where a
    // chord is involved use its entire depth interval, including its error.
    let possible = Shadows::new(
        exits.iter().filter(|p| analytic(p)).chain(bands.iter().filter(|b| b.outward).map(|b| &b.patch)).collect(),
    );
    for entry in entries.iter().filter(|p| analytic(p)).chain(bands.iter().filter(|b| b.inward).map(|b| &b.patch)) {
        crate::mesh_engine::check_cancelled(stop)?;
        if reentry.is_some_and(|(z, _)| entry.range[0] >= z) {
            continue;
        }
        for exit in possible.before(entry, 0.) {
            if analytic(entry) && analytic(exit) {
                continue;
            }
            let poly = partition(entry.polygon.clone(), &exit.polygon, |_| {});
            if !has_area(&poly, tol) {
                continue;
            }
            let masks: Vec<_> =
                [entry.face, exit.face].into_iter().filter_map(|i| trims.get(&i).map(|m| (m, true))).collect();
            let area = footprint.area(&masks);
            let Some([lo, hi]) = entry.extent(&area, &poly) else { continue };
            let Some([earliest, _]) = exit.extent(&area, &poly) else { continue };
            if earliest < hi && reentry.is_none_or(|(z, _)| lo < z) {
                *reentry = Some((lo, entry.face));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sketch::footprint::Footprint, Outline, Profile};

    #[test]
    fn a_trim_band_can_obscure_only_its_own_branch_unless_it_reaches_the_silhouette() {
        let bounds = [[-1.; 2], [1.; 2]];
        let band = |z| Band::new(
            [[0., 0., z], [0.1, 0., z], [0., 0.1, z]], 0, bounds, [true, true], 1e-8,
        ).unwrap().patch;
        for axis in [[1., 0., 0.], [0.8, 0., 0.6]] {
            for branch in [-1., 1.] {
                let mut exit = band(5.);
                exit.surface = super::super::Surface::Cylinder(super::super::Cylinder {
                    center: [0., 0., 5.], radius: 3., taper: 0., axis, branch,
                });
                assert!(trim_may_cover(&exit, &band(5. + branch), 1e-8));
                assert!(!trim_may_cover(&exit, &band(5. - branch), 1e-8));
                assert!(trim_may_cover(&exit, &band(5.01), 1e-8));
            }
        }
    }

    #[test]
    fn a_chord_is_along_a_straight_trim_only_between_its_ends_and_on_its_line() {
        let line = [[10., 0., 0.], [10., 40., 0.]];
        assert!(along(line, [[10., 22., 0.], [10., 27., 0.]], 1e-8));
        assert!(along(line, [[10., 0., 0.], [10., 40., 0.]], 1e-8));
        // Beside the line by a chord's error, or past its end, it may be a bowed trim.
        assert!(!along(line, [[10., 22., 0.], [10., 27., 0.05]], 1e-8));
        assert!(!along(line, [[10., 22., 0.], [10., 40.1, 0.]], 1e-8));
        assert!(!along([[1.; 3], [1.; 3]], [[1.; 3], [1.; 3]], 1e-8));
    }

    #[test]
    fn a_curved_face_can_be_reached_to_the_side_of_a_chord_and_before_its_depth() {
        for (distance, reaches) in [(0.001, true), (0.01, true), (0.06, false)] {
            let tool = Footprint::new(&Profile {
                outlines: vec![Outline::Circle { center: [1., -1. - distance], radius: 1. }],
            });
            let band = Band::new(
                [[0., 0., 36.04], [5., 0., 36.04], [0., 2., 36.04]],
                0,
                [[-3., -3.], [6., 3.]],
                [true, true],
                1e-8,
            )
            .unwrap();
            assert!(band.inward && band.outward);
            assert_eq!(tool.range(&band.patch.polygon, [0.; 2], |_| 0.).is_some(), reaches);
            assert!((band.patch.range[0] - 35.99).abs() < 1e-10 && (band.patch.range[1] - 36.09).abs() < 1e-10);
        }
    }
}
