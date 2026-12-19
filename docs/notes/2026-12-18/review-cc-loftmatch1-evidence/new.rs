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

/// Today's rule alone, for every pair (the unit tests below read it).
#[cfg(test)]
fn matched_rings(loops: &[Vec<P2>], stop: &dyn Fn() -> bool) -> Result<Vec<Vec<P2>>, BuildError> {
    Ok(joined_rings(loops, &vec![false; loops.len()], &vec![0.; loops.len()], stop)?.rings)
}

/// The joined rings, and for each pair of neighbouring sections the fewest bands its side needs.
struct Joined {
    rings: Vec<Vec<P2>>,
    least_bands: Vec<usize>,
}

/// The most a cell of a twisted side may stand off its two triangles (mm): the chord the sketch's
/// arcs are cut to.
fn standoff() -> f64 {
    crate::sketch::tolerance().chord
}

/// Every section's outline in the common frame, counter-clockwise, as rings of the same length
/// whose points of the same index are joined (N-467, one Loft, one solid).
///
/// Two neighbouring sections whose outlines are both chains of straight lines (`straight`) with
/// the same number of corners are joined corner to corner, by the shift of least turn
/// ([`least_turn`]), and each pair of joined sides side to side (by fraction of the side). Every
/// other pair keeps the old rule: each ring started where the ray from its area centroid along +u
/// leaves it (the point "straight right" of its middle), and joined at the same fractions of the
/// perimeter, so a square's corners meet a circle half way between its quarter points. Three or
/// more sections go pair by pair. Every point of every outline is one of the samples, so no
/// section loses a corner.
///
/// Each section has its own position, the fraction of its perimeter from its own start; a pair
/// joins the two by a map from the first's position to the second's (the identity under the old
/// rule), and every section is read at a common parameter through the maps before it.
///
/// A side joined corner to corner between turned sections twists (a hyperbolic paraboloid). A
/// cell of it between two neighbouring samples and two neighbouring bands stands off its two
/// triangles by a quarter of its twist, so such a pair is cut along its sides and across its
/// height until no cell stands off by more than [`standoff`]; a pair joined by the old rule is cut
/// as before.
fn joined_rings(loops: &[Vec<P2>], straight: &[bool], heights: &[f64], stop: &dyn Fn() -> bool) -> Result<Joined, BuildError> {
    let mut started = Vec::with_capacity(loops.len());
    let mut fractions = Vec::with_capacity(loops.len());
    for points in loops {
        check_cancelled(stop)?;
        let ring = start_right_of_centroid(points);
        fractions.push(perimeter_fractions(&ring));
        started.push(ring);
    }
    // The map of each pair, from the first section's position to the second's.
    let mut joins: Vec<Option<Turn>> = Vec::with_capacity(loops.len().saturating_sub(1));
    for k in 0..loops.len().saturating_sub(1) {
        check_cancelled(stop)?;
        let both = straight.get(k).copied().unwrap_or(false) && straight.get(k + 1).copied().unwrap_or(false);
        joins.push(if both { corner_join(&started[k], &fractions[k], &started[k + 1], &fractions[k + 1]) } else { None });
    }
    // The common parameter is the first section's position; section s is read through the maps
    // of the pairs before it.
    let forward = |s: usize, u: f64| joins[..s].iter().fold(u, |p, j| j.as_ref().map_or(p, |j| j.at(p)));
    let back = |s: usize, v: f64| joins[..s].iter().rev().fold(v, |p, j| j.as_ref().map_or(p, |j| j.back(p)));
    let mut all: Vec<f64> = Vec::new();
    for (s, own) in fractions.iter().enumerate() {
        for &f in own.iter().filter(|f| (0. ..1.).contains(*f)) {
            let u = back(s, f);
            // A point of a later section that lands on the start, a rounding below one turn.
            let u = u - u.floor();
            all.push(if u > 1. - 1e-12 { 0. } else { u });
        }
    }
    all.sort_by(f64::total_cmp);
    let mut union: Vec<f64> = Vec::with_capacity(all.len());
    for (i, f) in all.into_iter().enumerate() {
        if i % 256 == 0 { check_cancelled(stop)?; }
        if union.last().is_none_or(|&last| f - last > 1e-7) {
            union.push(f);
        }
    }
    let read = |union: &[f64]| -> Result<Vec<Vec<P2>>, BuildError> {
        let mut matched = Vec::with_capacity(loops.len());
        for (s, (points, own)) in started.iter().zip(&fractions).enumerate() {
            let mut ring = Vec::with_capacity(union.len());
            for (i, &u) in union.iter().enumerate() {
                if i % 256 == 0 { check_cancelled(stop)?; }
                let f = forward(s, u);
                ring.push(at_fraction(points, own, f - f.floor()));
            }
            matched.push(ring);
        }
        Ok(matched)
    };
    let matched = read(&union)?;
    let mut least_bands = vec![1; joins.len()];
    if joins.iter().all(Option::is_none) {
        return Ok(Joined { rings: matched, least_bands });
    }
    // How far each piece of side twists out of its own plane between the two sections of each
    // pair joined corner to corner: the twist (b[i+1] - b[i]) - (a[i+1] - a[i]) taken across the
    // plane through a[i], a[i+1] and b[i] (none where the two pieces are parallel: a flat
    // trapezoid). Bands across the height first, then cuts along each piece, so that a cell's
    // quarter twist stays within the standoff.
    let n = union.len();
    let limit = 4. * standoff();
    let mut cuts = vec![1usize; n];
    for (k, join) in joins.iter().enumerate() {
        if join.is_none() { continue; }
        check_cancelled(stop)?;
        let (a, b) = (&matched[k], &matched[k + 1]);
        let h = (heights[k + 1] - heights[k]).abs();
        let twist: Vec<f64> = (0..n).map(|i| {
            let j = (i + 1) % n;
            let (da, db, dc) = ([a[j][0] - a[i][0], a[j][1] - a[i][1]], [b[j][0] - b[i][0], b[j][1] - b[i][1]], [b[i][0] - a[i][0], b[i][1] - a[i][1]]);
            let normal = (h * h * (da[0] * da[0] + da[1] * da[1]) + (da[0] * dc[1] - da[1] * dc[0]).powi(2)).sqrt();
            let across = (h * (da[0] * db[1] - da[1] * db[0])).abs();
            if normal > 0. { across / normal } else { 0. }
        }).collect();
        let most = twist.iter().copied().fold(0., f64::max);
        let bands = ((most / limit).sqrt().ceil() as usize).clamp(1, 64).max(bands_between(a, b));
        least_bands[k] = bands;
        for i in 0..n {
            cuts[i] = cuts[i].max(((twist[i] / (limit * bands as f64)).ceil() as usize).clamp(1, 64));
        }
    }
    if cuts.iter().all(|&c| c == 1) {
        return Ok(Joined { rings: matched, least_bands });
    }
    let mut finer = Vec::with_capacity(cuts.iter().sum());
    for i in 0..n {
        let (u0, u1) = (union[i], if i + 1 < n { union[i + 1] } else { union[0] + 1. });
        for c in 0..cuts[i] {
            finer.push(u0 + (u1 - u0) * c as f64 / cuts[i] as f64);
        }
    }
    Ok(Joined { rings: read(&finer)?, least_bands })
}

/// A map from one ring's position (fraction of its perimeter from its start) to another's that
/// goes once round both, counter-clockwise: straight between its knots, and one turn more for one
/// turn more (`at(x + 1) = at(x) + 1`).
#[derive(Clone, Debug)]
struct Turn {
    x: Vec<f64>,
    y: Vec<f64>,
}

impl Turn {
    /// From knots on one branch of the map, in any order and any whole turn.
    fn new(knots: impl IntoIterator<Item = (f64, f64)>) -> Turn {
        let mut k: Vec<(f64, f64)> = knots.into_iter().map(|(x, y)| (x - x.floor(), y - x.floor())).collect();
        k.sort_by(|a, b| a.0.total_cmp(&b.0));
        for i in 1..k.len() {
            let (before, y) = (k[i - 1].1, k[i].1);
            k[i].1 = y + (before - y).div_euclid(1.) + 1.;
        }
        Turn { x: k.iter().map(|k| k.0).collect(), y: k.iter().map(|k| k.1).collect() }
    }
    fn at(&self, p: f64) -> f64 {
        let whole = p.floor();
        let p = p - whole;
        let n = self.x.len();
        let j = self.x.partition_point(|&x| x <= p);
        let (x0, y0) = if j == 0 { (self.x[n - 1] - 1., self.y[n - 1] - 1.) } else { (self.x[j - 1], self.y[j - 1]) };
        let (x1, y1) = if j == n { (self.x[0] + 1., self.y[0] + 1.) } else { (self.x[j], self.y[j]) };
        let t = if x1 > x0 { (p - x0) / (x1 - x0) } else { 0. };
        whole + y0 + (y1 - y0) * t
    }
    fn back(&self, v: f64) -> f64 {
        Turn::new(self.y.iter().copied().zip(self.x.iter().copied())).at(v)
    }
}

/// The real corners of a ring: the indices of its points where the outline turns (a point on a
/// straight run is not one), in ring order.
fn corners(l: &[P2]) -> Vec<usize> {
    let n = l.len();
    (0..n).filter(|&i| {
        let (a, b, c) = (l[(i + n - 1) % n], l[i], l[(i + 1) % n]);
        let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
        let (lu, lv) = (u[0].hypot(u[1]), v[0].hypot(v[1]));
        if !(lu > 0. && lv > 0.) { return false; }
        let sine = (u[0] * v[1] - u[1] * v[0]) / (lu * lv);
        let cosine = (u[0] * v[0] + u[1] * v[1]) / (lu * lv);
        sine.abs() > 1e-9 || cosine < 0.
    }).collect()
}

/// Two sums of squared distances closer than this share of the corners' own sum are a tie.
const TIE: f64 = 1e-9;

/// The shift of least turn (N-467): corner i of `a` joins corner i + k of `b`, both
/// counter-clockwise, for the k that makes the sum of the squared distances between joined corners
/// smallest with the two centroids brought together. Two sums within [`TIE`] of the corners' own
/// size are a tie, and a tie goes to the shift that turns counter-clockwise (the joined corners of
/// `b` ahead of those of `a` round the centroid): a square turned by 45 degrees twists by +45.
/// None where the two have different numbers of corners, or fewer than three.
fn least_turn(a: &[P2], b: &[P2]) -> Option<usize> {
    let n = a.len();
    if n < 3 || b.len() != n {
        return None;
    }
    let (ca, cb) = (signed_area_and_centroid(a).1, signed_area_and_centroid(b).1);
    let a: Vec<P2> = a.iter().map(|p| [p[0] - ca[0], p[1] - ca[1]]).collect();
    let b: Vec<P2> = b.iter().map(|p| [p[0] - cb[0], p[1] - cb[1]]).collect();
    let size: f64 = a.iter().chain(&b).map(|p| p[0] * p[0] + p[1] * p[1]).sum();
    let sum = |k: usize| (0..n).map(|i| { let (p, q) = (a[i], b[(i + k) % n]); (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) }).sum::<f64>();
    // How far round the centroid shift k turns the corners: the sum of the cross products.
    let turn = |k: usize| (0..n).map(|i| { let (p, q) = (a[i], b[(i + k) % n]); p[0] * q[1] - p[1] * q[0] }).sum::<f64>();
    let mut best = 0;
    for k in 1..n {
        let (s, t) = (sum(k), sum(best));
        if s < t - TIE * size || (s <= t + TIE * size && turn(k) > turn(best)) {
            best = k;
        }
    }
    Some(best)
}

/// The map that joins two straight rings corner to corner (see [`least_turn`]), side to side.
fn corner_join(a: &[P2], fa: &[f64], b: &[P2], fb: &[f64]) -> Option<Turn> {
    let (ia, ib) = (corners(a), corners(b));
    let pa: Vec<P2> = ia.iter().map(|&i| a[i]).collect();
    let pb: Vec<P2> = ib.iter().map(|&i| b[i]).collect();
    let k = least_turn(&pa, &pb)?;
    let n = ia.len();
    Some(Turn::new((0..n).map(|i| (fa[ia[i]], fb[ib[(i + k) % n]]))))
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
    let mut straight = Vec::with_capacity(sections.len());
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
        // Lines only: a rectangle, or a path without an arc (N-467 joins these corner to corner).
        straight.push(section.profile.simple_outlines(stop)?.outlines.first().is_some_and(|o| match o {
            crate::Outline::Rect { .. } => true,
            crate::Outline::Path { segments, .. } => segments.iter().all(|s| matches!(s, crate::Segment::Line { .. })),
            crate::Outline::Circle { .. } => false,
        }));
        heights.push(dot(delta, n));
    }
    let Joined { rings: matched, least_bands } = joined_rings(&loops, &straight, &heights, stop)?;
    // The rings with the in-between ones: straight blends of matched points, so the side is the
    // ruled surface between the sections.
    let mut rings: Vec<(f64, Vec<P2>)> = vec![(heights[0], matched[0].clone())];
    for k in 0..matched.len() - 1 {
        let bands = bands_between(&matched[k], &matched[k + 1]).max(least_bands[k]);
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

    /// N-467 (b): the shift of least turn, and a tie (a square turned by exactly 45 degrees) to
    /// the counter-clockwise shift. Shift k joins corner i to corner i + k, so a square turned
    /// by t is joined with a turn of t + 90 k: 45 exactly is +45 (k = 0), 46 is -44 (k = 3). The
    /// band treated as a tie is |t - 45| <= TIE / (2 sin 45) rad = 7.1e-10 rad (4.05e-8 degrees)
    /// for a square; rounding of the corners (1e-16 of their size) is far inside it.
    #[test]
    fn a_tie_between_two_shifts_goes_counter_clockwise() {
        let turned = |deg: f64| -> Vec<P2> {
            let (s, c) = deg.to_radians().sin_cos();
            square(10.).iter().map(|p| [p[0] * c - p[1] * s, p[0] * s + p[1] * c]).collect()
        };
        for (deg, shift) in [(0., 0), (44., 0), (45., 0), (45. + 1e-9, 0), (45. - 1e-9, 0), (45. + 1e-6, 3), (45. - 1e-6, 0), (46., 3), (90., 3), (-45., 1), (-46., 1), (136., 2)] {
            assert_eq!(super::least_turn(&square(10.), &turned(deg)), Some(shift), "turned {deg}");
        }
        // Off centre changes nothing; different numbers of corners have no shift.
        let moved: Vec<P2> = turned(46.).iter().map(|p| [p[0] + 7., p[1] - 3.]).collect();
        assert_eq!(super::least_turn(&square(10.), &moved), Some(3));
        assert_eq!(super::least_turn(&square(10.), &polygon(4., 5)), None);
    }
}
