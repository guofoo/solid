//! How far a body's measures can be off, so that the window writes only the digits that are
//! true (N-088).
//!
//! An exact body's volume, area and centre come from the kernel's integral over its faces at a
//! relative accuracy of 1e-9 (the one the acceptance checks use, so it costs nothing more). The
//! integrator holds each face to that accuracy of the face's own scale (its area times a length),
//! so its error grows with the area and size of the faces it cannot integrate in closed form,
//! not with the volume: a thin shell is held no tighter than the solid it was made from. A flat
//! face trimmed by straight edges only is a polynomial the integrator takes exactly; it carries
//! rounding alone. Measured against the same integral at 1e-11 on every part of the table of
//! volumes and on tori, cones, spheres and spline faces, alone and cut (`tests/digits.rs`), the
//! integration allowances hold with ten times to spare. The body also counts rounding at its
//! coordinates and through its moves, the edges the kernel fitted where two curved faces cross
//! ([`fitted_trims`]), and how far the sketches a body is built from miss their own dimensions
//! ([`Mesh::sketch_spread`]). A body built from triangles is held to what its facets bear out
//! ([`Facets`]).
use crate::{Mesh, P3};

/// An exact volume's error, as a share of the area (mm2) of its faces that are curved or have
/// a curved edge, times the body's size (mm).
pub const EXACT_VOLUME_ERROR: f64 = 1e-11;
/// How far an edge the kernel fitted (one that is not a line or a circle) is taken to lie from
/// a face that is neither flat nor a cylinder, where its distance cannot be measured (mm). On
/// a chamfer's cone cut by a slit (`tests/slit_chamfers.rs`) the volume misses its closed
/// form by as much as a fitted miss of 5.1e-5 mm along those edges would make (a bore of 24,
/// a chamfer of 1, a slit of 2): this is four times that. (On a cylinder, where it is
/// measured, the most is 2.6e-6 mm.)
pub const ASSUMED_FIT: f64 = 2e-4;
/// The least a fitted edge is taken to miss a cylinder it bounds (mm), whatever its samples
/// show: the kernel trims each face by a curve of its own parameters, which the samples of the
/// edge in space do not see. Two equal bores crossing square meet in exact ellipses (their
/// samples lie on both cylinders to 1e-14 mm), and yet the volume misses its closed form by up
/// to what a miss of 9e-7 mm along them would make (review I, third pass, finding 5;
/// `tests/crossing_bores.rs`): this is three times that.
pub const FITTED_ON_A_CYLINDER: f64 = 3e-6;
/// An exact area's error, as a share of the area.
pub const EXACT_AREA_ERROR: f64 = 1e-9;
/// A body built from triangles whose facets are cut evenly from their surface: each side of its
/// round faces falls short by 0.62 to 0.71 of the most its facets can stand off by their corner
/// normals (two thirds exactly for a cylinder), and the estimate is held to this share of
/// itself. In the table of `tests/facet_table.rs` (32 bodies at three sizes) the estimate
/// where it is used is at most 2.7 % from the truth (a frustum; a ball 0.2 %), and this is a
/// little over twice that. Review K2: two balls built from triangles read "about 8400" where
/// the estimate, 8,377.53, is within 0.05 of 8,377.58.
pub const FACET_SPREAD_EVEN: f64 = 0.06;
/// Where the area a flat face beside a round one adds is worked out from the chords it ends on,
/// what is left is held to this share of it.
pub const FACET_SPREAD: f64 = 0.4;
/// A body built from triangles: what is left besides its round faces, as a share of its area
/// times its size (welds and the sums' own rounding).
pub const FACET_ROUNDING: f64 = 1e-12;

/// One side of a body's round faces built from triangles: where they bulge out of the body, or
/// into it (a bore). Of the facets whose corner normals are trusted, the volume (mm3) and first
/// moment (mm4) they fall short by as those normals estimate it and the most they can by the
/// same normals (`standoff`, mm3, without its sign) and by the facets round them (`held`); and
/// the most the facets whose normals are not trusted can fall short by (`doubt`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FacetSide {
    pub(crate) volume: f64,
    pub(crate) moment: P3,
    pub(crate) standoff: f64,
    pub(crate) held: f64,
    /// Facets whose corner normals claim more than the facets beside them show.
    pub(crate) doubt: f64,
}

impl FacetSide {
    /// What to add to the facets' volume and moment, and how far that can be off, for a side
    /// whose facets bulge out (`sign` 1) or into the body (-1). Facets fall short by between
    /// nothing and the most they can stand off: the middle of that is added, held to half of it.
    /// Only where the trusted facets are cut evenly (their estimate is 0.62 to 0.71 of the most
    /// their normals show) is their estimate added instead, held to [`FACET_SPREAD_EVEN`] of
    /// itself.
    fn shortfall(&self, centre: P3, sign: f64) -> (f64, P3, f64) {
        let estimate = self.volume.abs();
        let even = self.standoff > 0. && (0.62..=0.71).contains(&(estimate / self.standoff));
        let (volume, moment, error) = if even {
            (self.volume, self.moment, FACET_SPREAD_EVEN * estimate)
        } else {
            let half = self.standoff.max(self.held).max(estimate) / 2.;
            (sign * half, centre.map(|c| c * sign * half), half)
        };
        let doubt = self.doubt / 2.;
        (volume + sign * doubt, std::array::from_fn(|k| moment[k] + centre[k] * sign * doubt), error + doubt)
    }
}

/// A Shell's cavity, measured against the facets it was moved in from (`display::cavity_walls`):
/// its area times how much farther than the wall its corners lie from them (mm3, material it has
/// too much of), and how far that can be off over its triangles.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Walls {
    pub(crate) offset: f64,
    pub(crate) spread: f64,
}

/// How far the facets of a body built from triangles fall short of the round faces they stand
/// for: each side of them, the area (mm2) to add and how far that can be off. Worked out where
/// the mesh is made (`display::facet_shortfall`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Facets {
    // Corner normals already see part of the turn. The tangent legs
    // set a floor on that estimate, without changing the correction.
    pub(crate) tangent: crate::sweep::TangentError,
    pub(crate) finish: crate::finish_spread::FinishSpread,
    pub(crate) sag: P3,
    pub(crate) sides: [FacetSide; 2],
    pub(crate) walls: Walls,
    pub(crate) area: f64,
    pub(crate) area_size: f64,
    /// The perimeters of the triangles together (mm): what moving each corner by a length can
    /// change the area by, per unit of that length.
    pub(crate) edges: f64,
}

impl Facets {
    /// The volume and moment to add to the facets', and how far the result can be off.
    fn shortfall(&self, centre: P3) -> (f64, P3, f64) {
        let [a, b] = [self.sides[0].shortfall(centre, 1.), self.sides[1].shortfall(centre, -1.)];
        let w = -self.walls.offset;
        // The tangent legs set a floor on the stock's facet estimate.
        // A finish can move material independently, even on a flat facet.
        let error = (a.2 + b.2 + self.walls.spread).max(self.tangent.volume) + self.finish.volume;
        (a.0 + b.0 + w, std::array::from_fn(|k| a.1[k] + b.1[k] + centre[k] * w), error)
    }
}

/// A measure as the window writes it (N-088): its value and how far that can be from the body
/// it stands for. Written with [`rounded_within`]; a body built from triangles also says "about".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounded {
    pub value: f64,
    pub error: f64,
}

impl Bounded {
    /// The value rounded to the digits that are true.
    pub fn shown(&self) -> f64 {
        rounded_within(self.value, self.error)
    }
}

/// What the edges the kernel fitted can move: the area of the strips by which they can move
/// the faces they bound (mm2), and that area times how far each strip lies from the middle of
/// the body (mm3).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Fitted {
    pub(crate) area: f64,
    pub(crate) volume: f64,
    /// How far a corner can stand from where it was asked to be, for the doubles at the
    /// places the recipe moved the body through (mm; none when nothing moved it): the kernel
    /// rounds each corner where it puts it, and a body taken far out and brought back keeps
    /// what it lost out there (round 4 of `shellwalls1`, N-650).
    pub(crate) standing: f64,
    /// The perimeters of the triangles of its tessellation together (mm), what such a
    /// rounding can change the area by per unit of it.
    pub(crate) edges: f64,
}

/// What the edges the kernel fitted can move ([`Fitted`]): for each edge that is not a line or
/// a circle (where two cylinders cross, say), its length times how far its points lie from
/// each of its two faces, measured on its samples where the face is known by formula (a plane,
/// a cylinder; at least [`FITTED_ON_A_CYLINDER`] on a cylinder), else [`ASSUMED_FIT`]; for the
/// volume, times the farthest of its points above or below the middle of the body's box.
///
/// The kernel keeps such an edge as a curve fitted to the true intersection and trims each face
/// by it, and the volume it integrates misses the true one by what such strips enclose. Drilled
/// through a cylinder of radius 10 by one of radius 2, the samples miss the first by 9.5e-7 mm
/// and the second by 2.5e-6, and the volume misses its closed form by 2.9e-4 mm3 when the drill
/// runs along Z, 1.45e-4 at 45 degrees and 4e-8 along X: as the square of the drill's share
/// along Z (`tests/fitted_edges.rs`). The miss does not change when the body is moved a metre;
/// that the integral is taken about a point near the body's middle is an assumption, which the
/// reviewer's family of hubs bears out with ten times to spare (`crates/model/tests/fitted_edges.rs`).
pub(crate) fn fitted_trims(
    edges: &[makepad_csg_graph::BrepEntity],
    faces: &[makepad_csg_graph::BrepEntity],
    cylinders: &std::collections::HashMap<u32, (P3, P3, f64)>,
    non_plane_flat_faces: &std::collections::HashSet<u32>,
    non_plane_flat_trim_gaps: &std::collections::HashMap<(u32, u32), Option<f64>>,
    [lo, hi]: [P3; 2],
) -> Fitted {
    use crate::display::{dot, sub};
    let middle = [0, 1, 2].map(|k| (lo[k] + hi[k]) / 2.);
    let planes: std::collections::HashMap<u32, (P3, P3)> = faces
        .iter()
        .filter(|f| !non_plane_flat_faces.contains(&f.id))
        .filter_map(|f| Some((f.id, (f.at, f.normal?))))
        .collect();
    let trim_gap = |edge_id: u32, face_id: u32| -> f64 {
        non_plane_flat_trim_gaps
            .get(&(edge_id, face_id))
            .copied()
            .flatten()
            .unwrap_or(ASSUMED_FIT)
    };
    let miss = |edge_id: u32, face: u32, points: &[P3]| -> f64 {
        if non_plane_flat_faces.contains(&face) {
            trim_gap(edge_id, face)
        } else if let Some(&(centre, axis, radius)) = cylinders.get(&face) {
            points.iter().map(|p| {
                let d = sub(*p, centre);
                let along = dot(d, axis);
                let radial = sub(d, axis.map(|v| v * along));
                (dot(radial, radial).sqrt() - radius).abs()
            }).fold(FITTED_ON_A_CYLINDER, f64::max)
        } else if let Some(&(at, normal)) = planes.get(&face) {
            points.iter().map(|p| dot(sub(*p, at), normal).abs()).fold(0., f64::max)
        } else {
            ASSUMED_FIT
        }
    };
    let mut fitted = Fitted::default();
    // An edge the facade calls a circle whose radius is fifty times its length or more is
    // a nearly straight piece of some other curve (where a slit's plane cuts a chamfer's cone,
    // a hyperbola, read as a circle of radius 5,000 over 1.4 mm): a fitted edge too.
    let fitted_edge = |e: &makepad_csg_graph::BrepEntity| match e.kind {
        "line" => false,
        "circle" => e.radius.is_none_or(|r| !(r.abs() < 50. * e.size.abs())),
        _ => true,
    };
    for e in edges {
        let curved = fitted_edge(e);
        let touches_non_plane_flat = e.faces.iter().any(|f| non_plane_flat_faces.contains(f));
        if !curved && !touches_non_plane_flat {
            continue;
        }
        let strip = e.size.abs()
            * e.faces
                .iter()
                .map(|&f| {
                    if curved {
                        miss(e.id, f, &e.points)
                    } else if non_plane_flat_faces.contains(&f) {
                        trim_gap(e.id, f)
                    } else {
                        0.
                    }
                })
                .sum::<f64>();
        // The kernel integrates z n_z about the box's middle (vendor/csg_brep, face/p2.rs): a
        // strip along this edge counts by how far it stands above or below that middle.
        let reach = e.points.iter().map(|p| (p[2] - middle[2]).abs()).fold(0., f64::max);
        if strip.is_finite() && reach.is_finite() {
            fitted.area += strip;
            fitted.volume += strip * reach;
        }
    }
    fitted
}

impl Mesh {
    /// The box a body's figures are worked about: the kernel's own for an exact body, else its
    /// facets', in doubles. Never the display's f32 box (`Mesh::min`, `Mesh::max`): past a few
    /// hundred million mm its corners fall onto each other, and the size read from them was
    /// none, so that a centre 5.5e12 mm out was written to 0.001 with no doubt at all, 199
    /// steps from where it is (review CW, finding 1; round 4 of `shellwalls1`, N-650).
    fn bounds(&self) -> [P3; 2] {
        self.exact_bounds.unwrap_or(self.facet_bounds)
    }

    /// The body's size: the diagonal of its box (mm).
    fn size(&self) -> f64 {
        let [lo, hi] = self.bounds();
        (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt()
    }

    /// How far a corner of a body built from triangles can stand from where the construction
    /// that made it there asked it to be, for the doubles at the place the body stands (mm,
    /// [`crate::finish_spread::rounding_at`]); for an exact body, at the places its recipe moved
    /// it through ([`Fitted::standing`]). A construction that put a body built from triangles
    /// somewhere on the way counts its own (`FinishSpread::moved`); this is the last, whatever
    /// it was (N-650).
    fn standing(&self) -> f64 {
        if self.exact {
            return self.fitted.standing;
        }
        let [lo, hi] = self.facet_bounds;
        crate::finish_spread::standing(lo, hi)
    }

    /// The area of the faces the integral cannot take exactly: every face that the kernel does
    /// not hold as a `Plane` with straight edges only (N-446). All of it when the faces are not
    /// known.
    fn integrated_area(&self) -> f64 {
        if self.face_info.is_empty() || self.face_boundaries.len() != self.face_info.len() {
            return self.area.abs();
        }
        self.face_info
            .iter()
            .zip(&self.face_boundaries)
            .filter(|(face, boundary)| {
                face.normal.is_none()
                    || !boundary.kernel_plane
                    || !boundary.curved_trims.is_empty()
            })
            .map(|(face, _)| face.area.abs())
            .sum()
    }

    /// How far [`Mesh::volume`] can be from the volume of the body it stands for (mm3), when
    /// the body is exact. `None` for a body built from triangles.
    pub fn volume_error(&self) -> Option<f64> {
        self.exact.then(|| {
            let [lo, hi] = self.bounds();
            let (reach, size) = crate::finish_spread::reach_and_size(lo, hi);
            // The final coordinates round even when no Place or Mirror made them.
            let distance = crate::finish_spread::rounding(reach, 0.) + self.fitted.standing;
            EXACT_VOLUME_ERROR * self.integrated_area() * size + self.fitted.volume + distance * self.area.abs()
        })
    }

    /// How far [`Mesh::area`] can be off (mm2), when the body is exact.
    pub fn area_error(&self) -> Option<f64> {
        self.exact.then(|| EXACT_AREA_ERROR * self.area.abs() + self.fitted.area + self.fitted.standing * self.fitted.edges)
    }

    /// How far each coordinate of [`Mesh::centre`] can be off (mm), when the body is exact: the
    /// first moments carry the volume's error times the size, and the division by the volume
    /// carries it once more.
    pub fn centre_error(&self) -> Option<f64> {
        let volume = self.volume.abs();
        let error = self.volume_error()?;
        (volume > 0.).then(|| 2. * error * self.size() / volume)
    }

    /// The volume (mm3) as the window writes it, with how far it can be off, for a body built
    /// from sketches that miss their own dimensions and relations by up to `sketch_miss` mm
    /// (`Document::sketch_miss`): for an exact body the kernel's integral and
    /// [`Mesh::volume_error`]; for one built from triangles the facets' volume with their
    /// shortfall added back ([`FacetSide::shortfall`]). Either way plus what the sketches' miss can move
    /// ([`Mesh::sketch_spread`]).
    pub fn shown_volume(&self, sketch_miss: f64) -> Bounded {
        let (from_sketch, _) = self.sketch_spread(sketch_miss);
        if let Some(error) = self.volume_error() {
            return Bounded { value: self.volume, error: error + from_sketch };
        }
        let (volume, _, error) = self.facets.unwrap_or_default().shortfall(self.centre);
        let rounding = FACET_ROUNDING * self.area.abs() * self.size() + self.standing() * self.area.abs();
        Bounded { value: self.volume + volume, error: error + rounding + from_sketch }
    }

    /// Separation of the two supporting planes of the evaluated
    /// triangles. Translation cancels, even far from the origin.
    pub fn shown_span(&self, axis: P3) -> f64 {
        let [lo, hi] = self.facet_bounds;
        for i in 0..3 {
            if axis[i].abs() == 1. && axis[(i+1)%3] == 0. && axis[(i+2)%3] == 0. {
                return hi[i]-lo[i];
            }
        }
        let mut lower = f64::INFINITY;
        let mut upper = f64::NEG_INFINITY;
        for p in &self.source_positions {
            let d = (p[0]-lo[0])*axis[0] + (p[1]-lo[1])*axis[1] + (p[2]-lo[2])*axis[2];
            lower = lower.min(d);
            upper = upper.max(d);
        }
        upper - lower
    }

    /// Widths in the body's own frame. Two ends can each miss by a
    /// facet's sag and the sketch miss. Use the original double bounds.
    pub fn shown_size(&self, sketch_miss: f64) -> [Bounded; 3] {
        let [lo, hi] = self.exact_bounds.unwrap_or(self.facet_bounds);
        let facets = self.facets.unwrap_or_default();
        std::array::from_fn(|i| Bounded {
            value: hi[i] - lo[i],
            error: if self.exact { 2. * self.standing() } else {
                2. * (facets.sag[i] + sketch_miss.max(self.projected_miss) + self.standing()) + facets.finish.span[i]
            },
        })
    }

    /// The area (mm2) as the window writes it, with how far it can be off ([`Mesh::shown_volume`]).
    pub fn shown_area(&self, sketch_miss: f64) -> Bounded {
        let (_, from_sketch) = self.sketch_spread(sketch_miss);
        if let Some(error) = self.area_error() {
            return Bounded { value: self.area, error: error + from_sketch };
        }
        let facets = self.facets.unwrap_or_default();
        let error = facets.area_size.max(facets.tangent.area) + facets.finish.area + self.standing() * facets.edges;
        Bounded { value: self.area + facets.area, error: error + FACET_ROUNDING * self.area.abs() * self.size() + from_sketch }
    }

    /// The centre of mass (mm) as the window writes it, with how far each coordinate can be off:
    /// the first moments carry the volume's error times the size, and the division by the
    /// volume carries it once more.
    pub fn shown_centre(&self, sketch_miss: f64) -> (P3, f64) {
        let volume = self.shown_volume(sketch_miss);
        let (added, moment, _) = if self.exact { (0., [0.; 3], 0.) } else { self.facets.unwrap_or_default().shortfall(self.centre) };
        let centre = if added != 0. && volume.value != 0. {
            std::array::from_fn(|k| (self.centre[k] * self.volume + moment[k]) / volume.value)
        } else {
            self.centre
        };
        let error = if volume.value.abs() > 0. { 2. * volume.error * self.size() / volume.value.abs() } else { 0. };
        let rise = if self.exact { 0. } else { self.facets.unwrap_or_default().tangent.centre };
        // Never finer than the doubles at the centre are apart, nor than its corners stand.
        let apart = f64::EPSILON * centre.iter().fold(0., |r: f64, c| r.max(c.abs()));
        (centre, error.max(rise).max(self.standing()).max(apart))
    }

    /// One face's area (mm2) as the window writes it, with how far it can be off: what the whole
    /// body's area can be off by ([`Mesh::shown_area`]) bounds what one of its faces can, and a
    /// face of triangles is written as its facets hold it (their shortfall is the body's, not
    /// known face by face). `None` for a face the body does not have.
    pub fn shown_face_area(&self, face: u32, sketch_miss: f64) -> Option<Bounded> {
        let area = self.face_info.get(face as usize)?.area;
        let body = self.shown_area(sketch_miss);
        let error = if self.exact { body.error } else { body.error + (body.value - self.area).abs() };
        Some(Bounded { value: area, error })
    }

    /// How far a sketch that misses its dimensions by `miss` mm can move this body's volume
    /// (mm3) and area (mm2). Every face made from a sketch (swept by an Extrude, turned by a
    /// Revolve, cut, drilled at its points) is a rigid image of it, so it stands at most `miss`
    /// from where the dimensions put it: the volume moves by at most `miss` times the area of
    /// the body's faces. The area moves as each face's edges do, by at most `miss` along each
    /// sharp edge on both its faces, and as a round face's radius does, by `miss / r` of its
    /// area on a cylinder (twice that, for faces whose curvature is not known by formula, is
    /// taken as `2 miss / r` with r the smallest cylinder's, or the body's size where none).
    pub fn sketch_spread(&self, miss: f64) -> (f64, f64) {
        // The document supplies the sketches used as stored. The worker
        // supplies those it solved against a support (N-323).
        let miss = miss.max(self.projected_miss);
        if !(miss > 0.) {
            return (0., 0.);
        }
        let edges: f64 = self.edge_info.iter().map(|e| e.length.abs()).sum();
        let smallest = self.round_faces.iter().flatten().map(|r| r.diameter / 2.).filter(|r| *r > 0.).fold(self.size().max(1e-9), f64::min);
        let curved: f64 = self.face_info.iter().enumerate().filter(|(_, f)| f.normal.is_none()).map(|(i, f)| {
            let r = self.round_faces.get(i).copied().flatten().map_or(smallest, |r| r.diameter / 2.);
            2. * f.area.abs() / r.max(1e-9)
        }).sum();
        (miss * self.area.abs(), miss * (2. * edges + curved))
    }
}

// The uncertainty alone, before the display's decimal limit.
fn doubt_step(error: f64) -> f64 {
    if error > 0. && error.is_finite() {
        10f64.powf((2. * error).log10().ceil())
    } else {
        0.
    }
}

/// The step a number that can be off by `error` is written to: the smallest power of ten, and
/// no finer than 0.001, that is at least twice the error. A number rounded to it is within
/// one step of the truth.
pub fn shown_step(error: f64) -> f64 {
    doubt_step(error).max(1e-3)
}

/// The writer normally supplies the three decimals of [`shown_step`].
/// Below half a thousandth it writes six (N-387), so round to the
/// uncertainty there too, down to a millionth (N-665).
pub fn rounded_within(value: f64, error: f64) -> f64 {
    let step = doubt_step(error);
    let rounded = if step > 1e-3 {
        (value / step).round() * step
    } else if value.abs() < 0.0005 && step > 0. {
        // Use an integer scale so that e.g. 49 / 100000 does not
        // acquire another rounding from the representation of 1e-5.
        let scale = (1. / step.max(1e-6)).round();
        (value * scale).round() / scale
    } else {
        value
    };
    if rounded == 0. { 0. } else { rounded }
}

impl Bounded {
    /// N-425. A positive measure has to survive rounding, including the
    /// writer's final three decimal places. For a centre coordinate zero
    /// is meaningful, but a step spanning the entire axis is not.
    /// Pass the unrounded span on that axis for a coordinate only.
    pub fn readable(self, axis_span: Option<f64>) -> Option<f64> {
        let value = self.shown();
        if !self.error.is_finite() || !value.is_finite() { return None; }
        let kept = match axis_span {
            Some(span) => doubt_step(self.error) < span,
            // Rounding a tiny coordinate up to 0.0005 must not promote
            // a positive measure that was below the three-decimal limit.
            None => self.value >= 0.0005 && value >= 0.0005,
        };
        kept.then_some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny_coordinates_keep_only_the_decimals_their_error_allows() {
        for sign in [-1., 1.] {
            let tiny = sign * 0.00049;
            for (error, want) in [(1e-9, tiny), (3e-6, tiny), (2e-4, 0.)] {
                let got = rounded_within(tiny, error);
                assert_eq!(got.to_bits(), want.to_bits(), "{tiny} ± {error}");
                assert_eq!(rounded_within(sign * 0.0005, error), sign * 0.0005);
            }
            assert_eq!(rounded_within(sign * 0.0004934, 3e-6), tiny);
            assert_eq!(rounded_within(sign * 0.0000024, 1e-9), sign * 0.000002);
            assert_eq!(rounded_within(sign * 0.0002, 0.), sign * 0.0002);
            for error in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
                assert_eq!(Bounded { value: tiny, error }.readable(Some(1.)), None);
            }
        }
    }

    #[test]
    fn tiny_coordinates_do_not_change_the_limits_on_readable_measures() {
        let tiny = Bounded { value: 0.00049, error: 0.00003 };
        assert_eq!(tiny.readable(Some(1.)), Some(0.0005));
        assert_eq!(tiny.readable(Some(0.0001)), None);
        assert_eq!(tiny.readable(None), None);
    }

    #[test]
    fn a_step_is_the_smallest_power_of_ten_at_least_twice_the_error_and_no_finer_than_a_thousandth() {
        assert_eq!(shown_step(0.), 1e-3);
        assert_eq!(shown_step(f64::NAN), 1e-3);
        assert_eq!(shown_step(5.4e-6), 1e-3);
        assert_eq!(shown_step(4e-4), 1e-3);
        assert_eq!(shown_step(6e-4), 1e-2);
        assert_eq!(shown_step(6.65), 100.);
        assert_eq!(shown_step(4.9), 10.);
        assert_eq!(rounded_within(38288.160465625, 5.4e-6), 38288.160465625);
        assert_eq!(rounded_within(63_999_999_937.168, 4.9), 63_999_999_940.);
        assert!((rounded_within(1234.5678, 0.004) - 1234.57).abs() < 1e-9);
    }
}
