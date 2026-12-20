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
    Ok(joined_rings(loops, &vec![false; loops.len()], stop)?.rings)
}

/// The joined rings, and for each pair of neighbouring sections the fewest bands its side needs.
struct Joined {
    rings: Vec<Vec<P2>>,
    least_bands: Vec<usize>,
    /// For each pair, whether it was joined corner to corner.
    corner: Vec<bool>,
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
fn joined_rings(loops: &[Vec<P2>], straight: &[bool], stop: &dyn Fn() -> bool) -> Result<Joined, BuildError> {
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
        joins.push(if both {
            let ring = |s: usize| (started[s].as_slice(), fractions[s].as_slice(), loops[s].as_slice());
            corner_join(ring(k), ring(k + 1))
        } else {
            None
        });
    }
    // Law J (g) (N-603): where every pair joined corner to corner is joined by the old rule's own
    // map (each corner to the point at its own fraction of the other's perimeter) and every side
    // of it is flat, the corner join gives the Loft the triangles the old rule gave it. It is
    // then built by the old rule itself, so that the mesh is the old one bit for bit: the maps
    // read the same points a rounding off (1e-14 mm on a Loft of rectangles), and a Shell of
    // the Loft closed or not on that rounding (`main`'s `mass_properties::about::wall_sweep`).
    if joins.iter().any(Option::is_some) && joins.iter().all(|j| j.as_ref().is_none_or(Turn::is_identity)) {
        let rings = old_rule_rings(&started, &fractions, stop)?;
        let n = rings[0].len();
        let flat = joins.iter().enumerate().filter(|(_, j)| j.is_some()).all(|(k, _)| {
            (0..n).all(|i| parallel(rings[k][i], rings[k][(i + 1) % n], rings[k + 1][i], rings[k + 1][(i + 1) % n]))
        });
        if flat {
            joins.iter_mut().for_each(|j| *j = None);
        }
    }
    if joins.iter().all(Option::is_none) {
        let rings = old_rule_rings(&started, &fractions, stop)?;
        return Ok(Joined { rings, least_bands: vec![1; joins.len()], corner: vec![false; joins.len()] });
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
    // The same nearness across the start: a point of a later section a hair before one turn is
    // the start's own (a seam mapped back from a section turned 1e-5 degrees landed 1.7e-6 mm
    // short of it, and left a cell that thin, which split a flat face).
    while union.len() > 1 && union.last().is_some_and(|&last| 1. - last <= 1e-7) {
        union.pop();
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
    let corner: Vec<bool> = joins.iter().map(Option::is_some).collect();
    let mut least_bands = vec![1; joins.len()];
    // How far each piece of side twists out of its own plane between the two sections of each
    // pair joined corner to corner, as a bound over the whole piece. The piece is the bilinear
    // patch between a[i] -> a[i+1] (da) and b[i] -> b[i+1] (db); a cell of it a fraction ds along
    // and dt across stands off its two triangles by a quarter of its twist across its own plane,
    // ds dt h |da x db| / (4 |N|), where |N| >= h |(1 - t) da + t db| for the t of the cell
    // (the twist db - da lies in the sections' planes, so only its part across the side counts).
    // So no cell of the piece stands off by more than ds dt |da x db| / (4 min_t |(1 - t) da + t db|),
    // whatever the height and wherever along the side (review CC, item 5: the twist was taken
    // across the plane at one end of the piece, and a steep twist stood off 0.049 mm). None where
    // the two pieces are parallel: a flat trapezoid. Bands across the height first, then cuts
    // along each piece, so that a cell's quarter twist stays within the standoff.
    let n = union.len();
    let limit = 4. * standoff();
    let mut cuts = vec![1usize; n];
    for (k, join) in joins.iter().enumerate() {
        if join.is_none() { continue; }
        check_cancelled(stop)?;
        let (a, b) = (&matched[k], &matched[k + 1]);
        let twist: Vec<f64> = (0..n).map(|i| side_twist(a[i], a[(i + 1) % n], b[i], b[(i + 1) % n])).collect();
        let most = twist.iter().copied().fold(0., f64::max);
        let bands = ((most / limit).sqrt().ceil() as usize).clamp(1, 64).max(bands_between(a, b));
        least_bands[k] = bands;
        for i in 0..n {
            cuts[i] = cuts[i].max(((twist[i] / (limit * bands as f64)).ceil() as usize).clamp(1, 64));
        }
    }
    if cuts.iter().all(|&c| c == 1) {
        return Ok(Joined { rings: matched, least_bands, corner });
    }
    let mut finer = Vec::with_capacity(cuts.iter().sum());
    for i in 0..n {
        let (u0, u1) = (union[i], if i + 1 < n { union[i + 1] } else { union[0] + 1. });
        for c in 0..cuts[i] {
            finer.push(u0 + (u1 - u0) * c as f64 / cuts[i] as f64);
        }
    }
    Ok(Joined { rings: read(&finer)?, least_bands, corner })
}

/// The old rule (`main`'s `matched_rings` as it was before N-467, verbatim after its starts): every
/// ring sampled at the union of all the rings' own fractions of their perimeters, each from the
/// point straight right of its middle.
fn old_rule_rings(started: &[Vec<P2>], fractions: &[Vec<f64>], stop: &dyn Fn() -> bool) -> Result<Vec<Vec<P2>>, BuildError> {
    let mut all: Vec<f64> = fractions.iter().flatten().copied().filter(|f| (0. ..1.).contains(f)).collect();
    all.sort_by(f64::total_cmp);
    let mut union: Vec<f64> = Vec::with_capacity(all.len());
    for (i, f) in all.into_iter().enumerate() {
        if i % 256 == 0 { check_cancelled(stop)?; }
        if union.last().is_none_or(|&last| f - last > 1e-7) {
            union.push(f);
        }
    }
    let mut matched = Vec::with_capacity(started.len());
    for (points, own) in started.iter().zip(fractions) {
        let mut ring = Vec::with_capacity(union.len());
        for (i, &f) in union.iter().enumerate() {
            if i % 256 == 0 { check_cancelled(stop)?; }
            ring.push(at_fraction(points, own, f));
        }
        matched.push(ring);
    }
    Ok(matched)
}

/// How far apart the two triangles of a cell of side may stand and the Loft still split it by
/// one diagonal (turn about with its neighbours): the display's own flatness,
/// `display::faces::PLANE_DISTANCE_MM`.
const SLIGHT_MM: f64 = 1e-5;

/// The most a piece of side between a0 -> a1 and b0 -> b1 (on parallel sections) twists across
/// itself per unit of both its fractions: |da x db| / min over t of |(1 - t) da + t db| (see
/// [`joined_rings`]); zero for parallel pieces.
fn side_twist(a0: P2, a1: P2, b0: P2, b1: P2) -> f64 {
    let (da, db) = ([a1[0] - a0[0], a1[1] - a0[1]], [b1[0] - b0[0], b1[1] - b0[1]]);
    let across = (da[0] * db[1] - da[1] * db[0]).abs();
    if across == 0. { return 0.; }
    let t = [db[0] - da[0], db[1] - da[1]];
    let tt = t[0] * t[0] + t[1] * t[1];
    let at = if tt > 0. { (-(da[0] * t[0] + da[1] * t[1]) / tt).clamp(0., 1.) } else { 0. };
    let least = (da[0] + at * t[0]).hypot(da[1] + at * t[1]);
    if least > 0. { across / least } else { f64::INFINITY }
}

/// Whether the piece of side between a0 -> a1 and b0 -> b1 (on parallel sections) is flat: the two
/// lie along parallel lines, to a millionth of a millionth of a turn (or one of them is a point).
fn parallel(a0: P2, a1: P2, b0: P2, b1: P2) -> bool {
    let (da, db) = ([a1[0] - a0[0], a1[1] - a0[1]], [b1[0] - b0[0], b1[1] - b0[1]]);
    (da[0] * db[1] - da[1] * db[0]).abs() <= 1e-12 * da[0].hypot(da[1]) * db[0].hypot(db[1])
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
    /// Whether the map is the old rule's: every knot to the same fraction, to a rounding (the two
    /// rings' fractions are summed from different lengths), in the same turn.
    fn is_identity(&self) -> bool {
        let whole = self.y.first().zip(self.x.first()).map_or(0., |(y, x)| (y - x).round());
        self.x.iter().zip(&self.y).all(|(x, y)| (y - x - whole).abs() <= 1e-12)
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

/// The corners of a started ring: the points of it that are corners of the outline as drawn
/// (`outline`), in ring order. The seam [`start_right_of_centroid`] puts in is no corner, however
/// near a corner it lands (review CC, item 4: within a millionth of a degree of 45 it lay a
/// rounding off one, and its side read as a turn).
fn ring_corners(ring: &[P2], outline: &[P2]) -> Vec<usize> {
    let real: Vec<P2> = corners(outline).into_iter().map(|i| outline[i]).collect();
    (0..ring.len()).filter(|&i| real.contains(&ring[i])).collect()
}

/// The map that joins two straight rings corner to corner (see [`least_turn`]), side to side:
/// each ring with its own positions and the outline it was started from.
fn corner_join((a, fa, oa): (&[P2], &[f64], &[P2]), (b, fb, ob): (&[P2], &[f64], &[P2])) -> Option<Turn> {
    let (ia, ib) = (ring_corners(a, oa), ring_corners(b, ob));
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

/// A Loft's sections in its common frame: the first section's horizontal axis `u`, the vertical
/// `v` and the normal `n` towards the second section, each outline counter-clockwise in (u, v),
/// whether it is drawn of lines alone, and its height along `n`.
pub(crate) struct Outlines {
    pub(crate) origin: P3,
    pub(crate) axes: [P3; 3],
    pub(crate) loops: Vec<Vec<P2>>,
    pub(crate) straight: Vec<bool>,
    pub(crate) heights: Vec<f64>,
}

impl Outlines {
    /// A point of the common frame at a height, in the Loft's own coordinates.
    pub(crate) fn place(&self, p: P2, height: f64) -> P3 {
        let [u, v, n] = self.axes;
        std::array::from_fn(|i| self.origin[i] + u[i] * p[0] + v[i] * p[1] + n[i] * height)
    }
}

pub(crate) fn outlines(sections: &[ProfileSection], stop: &dyn Fn() -> bool) -> Result<Outlines, BuildError> {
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
    Ok(Outlines { origin: base.position, axes: [u, v, n], loops, straight, heights })
}

/// The rings the Loft is built through ([`joined_rings`]), before its in-between bands: for each
/// section, its points of the same index joined to the next section's.
pub(crate) fn joined(outlines: &Outlines, stop: &dyn Fn() -> bool) -> Result<Vec<Vec<P2>>, BuildError> {
    Ok(joined_rings(&outlines.loops, &outlines.straight, stop)?.rings)
}

pub(crate) fn loft(graph: &mut csg::Graph, sections: &[ProfileSection], stop: &dyn Fn() -> bool) -> Result<csg::NodeId, BuildError> {
    let mesh = loft_mesh(&outlines(sections, stop)?, stop)?;
    crate::mesh_engine::push(graph, csg::Op::Mesh { mesh: std::sync::Arc::new(mesh) })
}

/// The Loft's triangles through its sections' outlines.
fn loft_mesh(outlines: &Outlines, stop: &dyn Fn() -> bool) -> Result<csg::TriMesh, BuildError> {
    let Outlines { loops, straight, heights, .. } = outlines;
    let Joined { rings: matched, least_bands, corner } = joined_rings(loops, straight, stop)?;
    // What the Loft knows of its own faces, told to the display through the tag it already reads
    // (`topology::PLANAR`, review CC items 2 and 3): where every section is drawn of lines alone,
    // its two ends are flat, and so is each piece of side between two parallel lines. The display
    // then takes them for the planes they are, and does not round a small end into a steep side
    // beside it (a 2 x 2 end beside a side 22 degrees off it read 0.26 mm3 over). A Loft with an
    // arc keeps today's reading, and so does a Loft built by the old rule (law J (g), N-603): its
    // mesh is the old one, tags and all, and what is built on it is what was (a Shell of a Loft
    // of Ls took the tagged flat walls and closed at other walls than before).
    let flat_ends = straight.iter().all(|s| *s) && corner.iter().any(|&c| c);
    let flat_pieces: Vec<Vec<bool>> = (0..matched.len() - 1).map(|k| (0..matched[0].len()).map(|i| {
        let j = (i + 1) % matched[0].len();
        flat_ends && parallel(matched[k][i], matched[k][j], matched[k + 1][i], matched[k + 1][j])
    }).collect()).collect();
    // The rings with the in-between ones: straight blends of matched points, so the side is the
    // ruled surface between the sections.
    let mut rings: Vec<(f64, Vec<P2>)> = vec![(heights[0], matched[0].clone())];
    let mut pair_of = Vec::new();
    let mut step_of = Vec::new();
    let mut slight = Vec::new();
    for k in 0..matched.len() - 1 {
        let mut bands = bands_between(&matched[k], &matched[k + 1]).max(least_bands[k]);
        // A cell of a twisted piece of side, split by one diagonal, misses the ruled surface's
        // volume by a twelfth of its twist across itself times its area (review CC, item 3: a
        // side turned 1e-5 degrees in one band read 0.0008 mm3 under, and was flat to the
        // display, so no doubt covered it). Where the piece twists so little that its two
        // triangles stand off each other by less than the display's own flatness (1e-5 mm,
        // `display::faces::PLANE_DISTANCE_MM`), the piece is cut into an even number of bands whose
        // cells take their diagonals turn about: the cells of one piece all twist alike, and the
        // two diagonals miss by the same amount, one under and one over. Elsewhere each cell is
        // four triangles round its middle (below), which holds the volume on its own.
        let n = matched[0].len();
        let twists: Vec<bool> = (0..n).map(|i| {
            let j = (i + 1) % n;
            let twist = side_twist(matched[k][i], matched[k][j], matched[k + 1][i], matched[k + 1][j]);
            corner[k] && !flat_pieces[k][i] && twist / (4. * bands as f64) < SLIGHT_MM
        }).collect();
        if twists.iter().any(|&t| t) {
            bands = (bands + bands % 2).max(2);
        }
        slight.push(twists);
        for step in 1..=bands {
            check_cancelled(stop)?;
            pair_of.push(k);
            step_of.push(step);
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
    let place = |p: P2, height: f64| {
        let w = outlines.place(p, height);
        x * w[0] + y * w[1] + z * w[2]
    };
    for (height, ring) in &rings {
        for (i, p) in ring.iter().enumerate() {
            if i % 256 == 0 { check_cancelled(stop)?; }
            mesh.add_vertex(place(*p, *height));
        }
    }
    let vertex = |r: usize, i: usize| (r * count + i) as u32;
    let planar = crate::topology::PLANAR;
    for r in 0..rings.len() - 1 {
        for i in 0..count {
            if i % 256 == 0 { check_cancelled(stop)?; }
            let j = (i + 1) % count;
            let flat = flat_pieces[pair_of[r]][i];
            if slight[pair_of[r]][i] && step_of[r] % 2 == 0 {
                mesh.add_triangle(vertex(r, i), vertex(r, j), vertex(r + 1, i));
                mesh.add_triangle(vertex(r, j), vertex(r + 1, j), vertex(r + 1, i));
                continue;
            }
            if corner[pair_of[r]] && !flat && !slight[pair_of[r]][i] {
                // Four triangles round the cell's middle (the middle of the ruled surface over
                // it, the mean of its corners): no first-order miss of its volume, and a quarter
                // of the standoff of two.
                let ((h0, r0), (h1, r1)) = (&rings[r], &rings[r + 1]);
                let mid = [0, 1].map(|c| (r0[i][c] + r0[j][c] + r1[i][c] + r1[j][c]) / 4.);
                let m = mesh.add_vertex(place(mid, (h0 + h1) / 2.));
                mesh.add_triangle(vertex(r, i), vertex(r, j), m);
                mesh.add_triangle(vertex(r, j), vertex(r + 1, j), m);
                mesh.add_triangle(vertex(r + 1, j), vertex(r + 1, i), m);
                mesh.add_triangle(vertex(r + 1, i), vertex(r, i), m);
                continue;
            }
            let tag = if flat { planar } else { 0 };
            mesh.add_tagged_triangle(vertex(r, i), vertex(r, j), vertex(r + 1, j), tag);
            mesh.add_tagged_triangle(vertex(r, i), vertex(r + 1, j), vertex(r + 1, i), tag);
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
            let tag = if flat_ends { planar } else { 0 };
            if r == 0 {
                mesh.add_tagged_triangle(a, c, b, tag);
            } else {
                mesh.add_tagged_triangle(a, b, c, tag);
            }
        }
    }
    Ok(mesh)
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

    /// Law J (g) (N-603): where the corner join gives a Loft the triangles the old rule gave it,
    /// the Loft is the old rule's mesh, the same points bit for bit in the same order and the same
    /// triangles in the same order. The class from lists: similar rectangles (drawn as rectangles
    /// and as paths), rectangles of other proportions, a square turned 20 degrees a section, a
    /// prism, an L to smaller Ls, an L prism, an outline with one more point on a side, a circle
    /// to a square and back, circles, a hexagon to one turned; two, three and four sections,
    /// straight and leaning 10 mm; and `main`'s about Loft of `mass_properties::about` (2r x r on
    /// XZ at 0, 20 and 40, and its two ends alone, at scale 1 and 2). Each is built twice here,
    /// as it is built and by the old rule alone (no outline taken for straight), and where the two
    /// have the same triangles to a nanometre in the same order, the points, the indices and the
    /// tags must be equal. A Shell of the about Loft closed or not on the last bits of its points,
    /// and a Shell of a Loft of four Ls on its tags.
    #[test]
    fn a_loft_whose_triangles_are_the_old_rules_is_the_old_rules_mesh() {
        use crate::{Outline, Plane, Profile, Segment, P3};
        use super::{loft_mesh, outlines, ProfileSection, SketchFrame};
        #[derive(Clone)]
        enum Shape { Pts(Vec<P2>), Rect(f64, f64), Circle(f64) }
        let rect = |w: f64, h: f64| vec![[-w / 2., -h / 2.], [w / 2., -h / 2.], [w / 2., h / 2.], [-w / 2., h / 2.]];
        let turn = |pts: Vec<P2>, deg: f64| -> Vec<P2> { let (s, c) = deg.to_radians().sin_cos(); pts.iter().map(|p| [p[0] * c - p[1] * s, p[0] * s + p[1] * c]).collect() };
        let ell = |k: f64| -> Vec<P2> { [[-10., -10.], [10., -10.], [10., 0.], [0., 0.], [0., 10.], [-10., 10.]].iter().map(|p| [p[0] * k, p[1] * k]).collect() };
        let hexagon = |r: f64, at: f64| -> Vec<P2> { (0..6).map(|k| { let a = k as f64 * std::f64::consts::PI / 3. + at; [r * a.cos(), r * a.sin()] }).collect() };
        let families: Vec<(&str, Vec<Shape>)> = vec![
            ("similar rectangles", vec![Shape::Rect(16., 8.), Shape::Rect(23., 11.5), Shape::Rect(30., 15.), Shape::Rect(37., 18.5)]),
            ("similar rectangles as paths", vec![Shape::Pts(rect(16., 8.)), Shape::Pts(rect(23., 11.5)), Shape::Pts(rect(30., 15.)), Shape::Pts(rect(37., 18.5))]),
            ("other proportions", vec![Shape::Rect(40., 20.), Shape::Rect(30., 20.), Shape::Rect(20., 20.), Shape::Rect(20., 30.)]),
            ("turned square", vec![Shape::Pts(rect(30., 30.)), Shape::Pts(turn(rect(30., 30.), 20.)), Shape::Pts(turn(rect(30., 30.), 40.)), Shape::Pts(turn(rect(30., 30.), 60.))]),
            ("prism", vec![Shape::Rect(20., 10.); 4]),
            ("L", vec![Shape::Pts(ell(1.)), Shape::Pts(ell(0.8)), Shape::Pts(ell(0.6)), Shape::Pts(ell(0.5))]),
            ("L prism", vec![Shape::Pts(ell(1.)); 4]),
            ("one more point on a side", vec![Shape::Pts(vec![[-20., -10.], [0., -10.], [20., -10.], [20., 10.], [-20., 10.]]), Shape::Rect(20., 20.), Shape::Rect(16., 16.), Shape::Rect(12., 12.)]),
            ("circle to square", vec![Shape::Circle(10.), Shape::Rect(20., 20.), Shape::Circle(8.), Shape::Rect(12., 12.)]),
            ("square to circle", vec![Shape::Rect(20., 20.), Shape::Circle(10.), Shape::Rect(16., 16.), Shape::Circle(6.)]),
            ("circles", vec![Shape::Circle(10.), Shape::Circle(8.), Shape::Circle(6.), Shape::Circle(5.)]),
            ("hexagon to a turned one", vec![Shape::Pts(hexagon(10., 0.)), Shape::Pts(hexagon(8., 0.3)), Shape::Pts(hexagon(6., 0.)), Shape::Pts(hexagon(5., 0.))]),
        ];
        let section = |shape: &Shape, plane: Plane, position: P3| {
            let outline = match shape {
                Shape::Pts(p) => Outline::Path { start: p[0], segments: p[1..].iter().map(|&to| Segment::Line { to }).collect() },
                Shape::Rect(w, h) => Outline::Rect { center: [0., 0.], size: [*w, *h] },
                Shape::Circle(r) => Outline::Circle { center: [0., 0.], radius: *r },
            };
            ProfileSection { frame: SketchFrame { plane, position, rotation: [0.; 3] }, profile: Profile { outlines: vec![outline] } }
        };
        let mut lofts: Vec<(String, Vec<ProfileSection>)> = Vec::new();
        for (family, shapes) in &families {
            for count in 2..=4usize {
                for lean in [0., 10.] {
                    let at = |i: usize| i as f64 / (count - 1) as f64;
                    lofts.push((format!("{family}, {count} sections, lean {lean}"), (0..count).map(|i| section(&shapes[i], Plane::Xy, [lean * at(i), 0., 25. * at(i)])).collect()));
                }
            }
        }
        for k in [1., 2.] {
            for ys in [vec![(0., 8.), (20., 11.5), (40., 15.)], vec![(0., 8.), (40., 15.)]] {
                lofts.push((format!("about Loft x{k}, {} sections", ys.len()), ys.iter().map(|&(y, r)| section(&Shape::Rect(2. * r * k, r * k), Plane::Xz, [0., y * k, 0.])).collect()));
            }
        }
        let stop = || false;
        let near = |m: &makepad_csg_graph::TriMesh, t: &[u32; 3]| t.map(|v| { let p = m.vertices[v as usize]; [p.x, p.y, p.z].map(|x| (x * 1e9).round() as i64) });
        let (mut same, mut other) = (0, 0);
        for (name, sections) in &lofts {
            let built = outlines(sections, &stop).unwrap();
            let old = super::Outlines { origin: built.origin, axes: built.axes, loops: built.loops.clone(), straight: vec![false; built.straight.len()], heights: built.heights.clone() };
            let (m, o) = (loft_mesh(&built, &stop).unwrap(), loft_mesh(&old, &stop).unwrap());
            let same_triangles = m.triangles.len() == o.triangles.len() && m.triangles.iter().zip(&o.triangles).all(|(a, b)| near(&m, a) == near(&o, b));
            if !same_triangles {
                other += 1;
                continue;
            }
            same += 1;
            assert_eq!(m.vertices.len(), o.vertices.len(), "{name}: points");
            for (i, (p, q)) in m.vertices.iter().zip(&o.vertices).enumerate() {
                assert!([p.x, p.y, p.z].map(f64::to_bits) == [q.x, q.y, q.z].map(f64::to_bits), "{name}: point {i} is {:?}, the old rule's {:?}", [p.x, p.y, p.z], [q.x, q.y, q.z]);
            }
            assert_eq!(m.triangles, o.triangles, "{name}: triangles");
            // And what the Loft tells of its faces: the old rule tells nothing.
            let tag = |m: &makepad_csg_graph::TriMesh, i: usize| m.tags.get(i).copied().unwrap_or(0);
            assert!((0..m.triangles.len()).all(|i| tag(&m, i) == tag(&o, i)), "{name}: tags");
        }
        // 34 Lofts of rectangles, prisms and Ls (the about Loft's four among them) and 18 with an arc
        // have the old rule's triangles; the 24 the corner join was made for do not.
        assert_eq!((same, other), (52, 24));
    }
}
