//! Placed sketch frames and loft sections. The graph loft works in one XY frame.
use crate::mesh_engine::check_cancelled;
use crate::display::{cross, dot, sub};
use crate::{placed_plane_axes, placement_matrix, BuildError, PlacementMatrix, Plane, Profile, Segment, P2, P3};
use makepad_csg_graph as csg;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchFrame {
    pub plane: Plane,
    pub position: P3,
    pub rotation: P3,
}

impl SketchFrame {
    /// Horizontal, vertical and normal axes in the placed coordinates.
    pub fn axes(self) -> (P3, P3, P3) {
        placed_plane_axes(placement_matrix([0.; 3], self.rotation), self.plane)
    }
    pub(crate) fn valid(self) -> bool {
        self.rotation.iter().chain(&self.position).all(|x| x.is_finite())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProfileSection {
    pub frame: SketchFrame,
    pub profile: Profile,
}

/// Order a new pair along the positive dominant axis of its plane normal.
/// The sign of either grid is arbitrary. Keep the existing direction for a
/// sequence of three or more. Stored Lofts never pass through this sort.
pub fn order_loft_sections(sections: &mut [(u64, ProfileSection)], first: PlacementMatrix, plane: Plane) {
    let (u, v, _) = placed_plane_axes(first, plane);
    let mut normal = cross(u, v);
    if sections.len() == 2 {
        // Break ties in X,Y,Z order even after a right-angle turn of the grid.
        let largest = normal.iter().map(|x| x.abs()).fold(0., f64::max);
        if let Some(axis) = normal.iter().find(|x| x.abs() >= largest - 1e-12) {
            if *axis < 0. { normal = normal.map(|x| -x); }
        }
    }
    let origin = first.map(|row| row[3]);
    let height = |section: &ProfileSection| dot(sub(section.frame.position, origin), normal);
    sections.sort_by(|a, b| height(&a.1).total_cmp(&height(&b.1)));
}

/// Lines and three-point arcs in sketch coordinates. For a closed chain the final segment returns to start.
#[derive(Clone, Debug, PartialEq)]
pub struct SweepPath {
    pub frame: SketchFrame,
    pub start: P2,
    pub segments: Vec<Segment>,
    pub closed: bool,
}

pub(crate) fn along(at: P3, u: P3, v: P3, p: P2) -> P3 {
    std::array::from_fn(|i| at[i] + u[i] * p[0] + v[i] * p[1])
}

/// Check section count, outlines, and the signed distances along the first normal.
/// Used by the command before insertion and by the worker after an input moves.
pub fn validate_loft_sections(sections: &[ProfileSection]) -> Result<(), BuildError> {
    check_sections(sections, &|| false)?;
    for section in sections {
        section.profile.outlines[0].validate()?;
    }
    Ok(())
}

fn check_sections(sections: &[ProfileSection], stop: &dyn Fn() -> bool) -> Result<(), BuildError> {
    let [first, _, ..] = sections else {
        return Err(BuildError::new("Loft needs at least two sections."));
    };
    let normal = first.frame.axes().2;
    let mut previous = 0.;
    let mut direction = 0.;
    for (i, section) in sections.iter().enumerate() {
        check_cancelled(stop)?;
        if section.profile.simple_outlines(stop)?.outlines.len() != 1 {
            return Err(BuildError::new("Each loft section needs exactly one closed outline."));
        }
        if !section.frame.valid() {
            return Err(BuildError::new("Each loft section needs a finite placement."));
        }
        let tilt = cross(section.frame.axes().2, normal);
        if dot(tilt, tilt) > 1e-18 {
            return Err(BuildError::new("The loft section planes must be parallel."));
        }
        let height = dot(sub(section.frame.position, first.frame.position), normal);
        if i > 0 {
            let step = height - previous;
            if step.abs() < 1e-8 {
                return Err(BuildError::new("Two loft sections lie on the same plane."));
            }
            if i == 1 {
                direction = step.signum();
            }
            if !step.is_finite() || step * direction <= 0. {
                return Err(BuildError::new(
                    "Choose the loft sections in order, without folding back.",
                ));
            }
        }
        previous = height;
    }
    Ok(())
}

/// Every section's outline in the common frame, counter-clockwise, started where the ray from its
/// area centroid along +u leaves it (the point "straight right" of its middle), and sampled at the
/// same fractions of its perimeter: every corner of every section is one of the fractions, so no
/// section loses a corner and a square's corners meet a circle half way between its quarter points.
fn matched_rings(loops: &[Vec<P2>], stop: &dyn Fn() -> bool) -> Result<Vec<Vec<P2>>, BuildError> {
    let mut started = Vec::with_capacity(loops.len());
    let mut fractions = Vec::with_capacity(loops.len());
    for points in loops {
        check_cancelled(stop)?;
        let ring = start_right_of_centroid(points);
        fractions.push(perimeter_fractions(&ring));
        started.push(ring);
    }
    let mut all: Vec<f64> = fractions.iter().flatten().copied().filter(|f| (0. ..1.).contains(f)).collect();
    all.sort_by(f64::total_cmp);
    let mut union: Vec<f64> = Vec::with_capacity(all.len());
    for (i, f) in all.into_iter().enumerate() {
        if i % 256 == 0 { check_cancelled(stop)?; }
        if union.last().is_none_or(|&last| f - last > 1e-7) {
            union.push(f);
        }
    }
    let mut matched = Vec::with_capacity(loops.len());
    for (points, own) in started.iter().zip(&fractions) {
        let mut ring = Vec::with_capacity(union.len());
        for (i, &f) in union.iter().enumerate() {
            if i % 256 == 0 { check_cancelled(stop)?; }
            ring.push(at_fraction(points, own, f));
        }
        matched.push(ring);
    }
    Ok(matched)
}

fn signed_area_and_centroid(l: &[P2]) -> (f64, P2) {
    let (mut a, mut cx, mut cy) = (0., 0., 0.);
    let o = l[0];
    for i in 0..l.len() {
        let (p, q) = (l[i], l[(i + 1) % l.len()]);
        let (p, q) = ([p[0] - o[0], p[1] - o[1]], [q[0] - o[0], q[1] - o[1]]);
        let w = p[0] * q[1] - q[0] * p[1];
        a += w;
        cx += (p[0] + q[0]) * w;
        cy += (p[1] + q[1]) * w;
    }
    if a.abs() < 1e-300 {
        return (0., o);
    }
    (a / 2., [o[0] + cx / (3. * a), o[1] + cy / (3. * a)])
}

fn start_right_of_centroid(l: &[P2]) -> Vec<P2> {
    let n = l.len();
    let (_, c) = signed_area_and_centroid(l);
    // The farthest crossing of the ray y = c.y, x > c.x (each crossing counted once: half-open edges).
    let mut best: Option<(f64, usize)> = None;
    for i in 0..n {
        let (a, b) = (l[i], l[(i + 1) % n]);
        if (a[1] <= c[1]) != (b[1] <= c[1]) {
            let x = a[0] + (c[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if x > c[0] && best.is_none_or(|(bx, _)| x > bx) {
                best = Some((x, i));
            }
        }
    }
    let Some((x, i)) = best else {
        // No crossing (an outline that does not surround its centroid): the rightmost corner.
        let first = (0..n).max_by(|&a, &b| l[a][0].total_cmp(&l[b][0]).then_with(|| l[b][1].total_cmp(&l[a][1]))).unwrap_or(0);
        return (0..n).map(|k| l[(first + k) % n]).collect();
    };
    let seam = [x, c[1]];
    let (a, b) = (l[i], l[(i + 1) % n]);
    let near = |p: P2| (p[0] - seam[0]).hypot(p[1] - seam[1]) <= 1e-9 * (1. + seam[0].abs() + seam[1].abs());
    if near(a) {
        return (0..n).map(|k| l[(i + k) % n]).collect();
    }
    let mut out = Vec::with_capacity(n + 1);
    if !near(b) {
        out.push(seam);
    }
    out.extend((0..n).map(|k| l[(i + 1 + k) % n]));
    out
}

fn perimeter_fractions(l: &[P2]) -> Vec<f64> {
    let mut cum = Vec::with_capacity(l.len() + 1);
    cum.push(0.);
    for i in 0..l.len() {
        let (a, b) = (l[i], l[(i + 1) % l.len()]);
        cum.push(cum[i] + (b[0] - a[0]).hypot(b[1] - a[1]));
    }
    let total = cum[l.len()];
    cum.iter().map(|c| if total > 0. { c / total } else { 0. }).collect()
}

fn at_fraction(l: &[P2], own: &[f64], f: f64) -> P2 {
    let k = own.partition_point(|&x| x <= f).clamp(1, l.len()) - 1;
    let (a, b) = (l[k], l[(k + 1) % l.len()]);
    let span = own[k + 1] - own[k];
    let t = if span > 0. { ((f - own[k]) / span).clamp(0., 1.) } else { 0. };
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// How many straight bands join two matched rings: enough that corresponding edges turn by at
/// most 10 degrees from one ring to the next, so the two triangles of a band lie nearly in one
/// plane and the side shades smoothly instead of in a sawtooth.
pub(crate) fn bands_between(a: &[P2], b: &[P2]) -> usize {
    let n = a.len();
    let mut widest: f64 = 0.;
    for i in 0..n {
        let j = (i + 1) % n;
        let da = [a[j][0] - a[i][0], a[j][1] - a[i][1]];
        let db = [b[j][0] - b[i][0], b[j][1] - b[i][1]];
        if da[0].hypot(da[1]) < 1e-9 || db[0].hypot(db[1]) < 1e-9 {
            continue;
        }
        let turn = (da[0] * db[1] - da[1] * db[0]).atan2(da[0] * db[0] + da[1] * db[1]).abs();
        widest = widest.max(turn);
    }
    ((widest.to_degrees() / 10.).ceil() as usize).clamp(1, 16)
}

pub(crate) fn loft(graph: &mut csg::Graph, sections: &[ProfileSection], stop: &dyn Fn() -> bool) -> Result<csg::NodeId, BuildError> {
    check_sections(sections, stop)?;
    let base = sections[0].frame;
    let (u, mut v, mut n) = base.axes();
    if dot(sub(sections[1].frame.position, base.position), n) < 0. {
        v = v.map(|x| -x);
        n = n.map(|x| -x);
    }
    let mut loops = Vec::with_capacity(sections.len());
    let mut heights = Vec::with_capacity(sections.len());
    for section in sections {
        check_cancelled(stop)?;
        let (a, b, _) = section.frame.axes();
        let delta = sub(section.frame.position, base.position);
        let contours = section
            .profile
            .sketch_cancellable(stop)?
            .loops(&crate::sketch::tolerance())
            .map_err(BuildError::new)?;
        let mut points: Vec<_> = contours[0]
            .iter()
            .map(|&p| {
                let q = along(delta, a, b, p);
                [dot(q, u), dot(q, v)]
            })
            .collect();
        // Counter-clockwise in the common frame, whichever way the section's own sketch faces.
        if makepad_csg_cad::region::signed_area2(&points) < 0. {
            points.reverse();
        }
        if points.len() < 3 || makepad_csg_cad::region::area(&points) < 1e-12 {
            return Err(BuildError::new("A loft section has no area."));
        }
        loops.push(points);
        heights.push(dot(delta, n));
    }
    let matched = matched_rings(&loops, stop)?;
    // The rings with the in-between ones: straight blends of matched points, so the side is the
    // ruled surface between the sections.
    let mut rings: Vec<(f64, Vec<P2>)> = vec![(heights[0], matched[0].clone())];
    for k in 0..matched.len() - 1 {
        let bands = bands_between(&matched[k], &matched[k + 1]);
        for step in 1..=bands {
            check_cancelled(stop)?;
            let t = step as f64 / bands as f64;
            let ring = matched[k].iter().zip(&matched[k + 1]).map(|(p, q)| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]).collect();
            rings.push((heights[k] + (heights[k + 1] - heights[k]) * t, ring));
        }
    }
    let count = matched[0].len();
    if count.checked_mul(rings.len()).is_none_or(|v| v > u32::MAX as usize / 2) {
        return Err(BuildError::new("The loft has too many vertices to build."));
    }
    let mut mesh = csg::TriMesh::new();
    let (x, y, z) = csg::eval::plane_frame(csg::Plane::Xy);
    for (height, ring) in &rings {
        for (i, p) in ring.iter().enumerate() {
            if i % 256 == 0 { check_cancelled(stop)?; }
            let w: P3 = std::array::from_fn(|i| base.position[i] + u[i] * p[0] + v[i] * p[1] + n[i] * height);
            mesh.add_vertex(x * w[0] + y * w[1] + z * w[2]);
        }
    }
    let vertex = |r: usize, i: usize| (r * count + i) as u32;
    for r in 0..rings.len() - 1 {
        for i in 0..count {
            if i % 256 == 0 { check_cancelled(stop)?; }
            let j = (i + 1) % count;
            mesh.add_triangle(vertex(r, i), vertex(r, j), vertex(r + 1, j));
            mesh.add_triangle(vertex(r, i), vertex(r + 1, j), vertex(r + 1, i));
        }
    }
    let last = rings.len() - 1;
    for (r, outer) in [(0, &matched[0]), (last, &matched[matched.len() - 1])] {
        let region = makepad_csg_cad::Region { outer: outer.clone(), holes: Vec::new() };
        check_cancelled(stop)?;
        let (points, cap) = region.triangulate();
        if cap.is_empty() || points.len() != count {
            return Err(BuildError::new("A loft section could not be filled."));
        }
        for (i, [a, b, c]) in cap.into_iter().enumerate() {
            if i % 256 == 0 { check_cancelled(stop)?; }
            let (a, b, c) = (vertex(r, a as usize), vertex(r, b as usize), vertex(r, c as usize));
            if r == 0 {
                mesh.add_triangle(a, c, b);
            } else {
                mesh.add_triangle(a, b, c);
            }
        }
    }
    crate::mesh_engine::push(graph, csg::Op::Mesh { mesh: std::sync::Arc::new(mesh) })
}

#[cfg(test)]
mod tests {
    use super::bands_between;
    fn matched_rings(loops: &[Vec<P2>]) -> Vec<Vec<P2>> {
        super::matched_rings(loops, &|| false).unwrap()
    }
    use crate::P2;

    fn square(half: f64) -> Vec<P2> {
        vec![[-half, -half], [half, -half], [half, half], [-half, half]]
    }
    fn polygon(r: f64, n: usize) -> Vec<P2> {
        (0..n).map(|k| {
            let a = std::f64::consts::TAU * k as f64 / n as f64;
            [r * a.cos(), r * a.sin()]
        }).collect()
    }
    fn near(p: P2, q: P2) -> bool {
        (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-9
    }

    #[test]
    fn a_square_meets_a_circle_straight_right_of_both_middles_and_its_corners_half_way_between_quarters() {
        let rings = matched_rings(&[square(10.), polygon(4., 72)]);
        let [sq, ci] = [&rings[0], &rings[1]];
        assert_eq!(sq.len(), ci.len());
        // The square's corners lie at eighths of its perimeter, which are corners of the 72-sided
        // circle too (9 / 72); with 70 sides they are four more points.
        assert_eq!(sq.len(), 72);
        assert_eq!(matched_rings(&[square(10.), polygon(4., 70)])[0].len(), 70 + 4);
        assert!(near(sq[0], [10., 0.]) && near(ci[0], [4., 0.]), "seams {:?} {:?}", sq[0], ci[0]);
        for (corner, angle) in [([10., 10.], 45_f64), ([-10., 10.], 135.), ([-10., -10.], 225.), ([10., -10.], 315.)] {
            let i = sq.iter().position(|&p| near(p, corner)).unwrap_or_else(|| panic!("the corner {corner:?} was lost"));
            let a = angle.to_radians();
            assert!(near(ci[i], [4. * a.cos(), 4. * a.sin()]), "{corner:?} meets {:?}", ci[i]);
        }
        // Every circle corner is kept too.
        for p in polygon(4., 72) {
            assert!(ci.iter().any(|&q| near(p, q)), "{p:?} was lost");
        }
    }

    #[test]
    fn the_same_outline_drawn_from_another_corner_or_moved_matches_point_for_point() {
        let a = square(10.);
        let b: Vec<P2> = [2, 3, 0, 1].iter().map(|&i| [a[i][0] + 5., a[i][1] - 3.]).collect();
        let rings = matched_rings(&[a, b]);
        for (p, q) in rings[0].iter().zip(&rings[1]) {
            assert!(near([p[0] + 5., p[1] - 3.], *q), "{p:?} meets {q:?}");
        }
        assert_eq!(bands_between(&rings[0], &rings[1]), 1, "a prism needs one band");
    }

    #[test]
    fn corresponding_edges_turn_at_most_ten_degrees_per_band() {
        let rings = matched_rings(&[square(10.), polygon(4., 72)]);
        // A square side's ends meet the circle 45 degrees either side of the side's middle.
        assert_eq!(bands_between(&rings[0], &rings[1]), 5);
        let rings = matched_rings(&[square(10.), square(5.)]);
        assert_eq!(bands_between(&rings[0], &rings[1]), 1);
    }
}
