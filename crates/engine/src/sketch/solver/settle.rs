//! One pose (N-117, N-119). After the adapter's stop, what the relations make one is stored as
//! one number, and the pose is solved on to the floor.
//!
//! - Coincident points (and a distance of 0) are one place. A class that holds a point no solve
//!   can move takes that point's numbers: the sketch's origin first, then its own Fix, then a
//!   held reference from the part, the lowest point id. Nothing is shared
//!   out by least squares. Two fixed points farther apart than the tolerance are not merged.
//! - Equal circles are one radius; a circle's typed radius or diameter is the typed number.
//! - Then the merged system is solved on at 1e-15 relative. The tighter pose is kept only if
//!   every row that can move reaches the floor and no stored number moved by more than the
//!   absolute tolerance; otherwise the merged pose of the adapter's stop stands.
//!
//! Diagnostics (freedom, redundant and failing relations) come from the adapter's own system at
//! its stop, as before; this stage only replaces the numbers.
use super::*;
use std::collections::HashMap;

/// Iterations of one round toward the floor. Every settle of the tracked files and the trim
/// tables that reaches the floor does so within 9 iterations (05:12, 2026-12-06), so a round of
/// 10 changes none of them.
const ROUND: usize = 10;
/// The cap on the iterations of one solve on, as before the rounds.
const CAP: usize = 100;

/// Relative tolerance of the floor: the pose's rows within this times the sketch's extent.
const FLOOR: f64 = 1e-15;
/// Temporary Fix rows for held part geometry take ids from the top of the range down.
const HELD_IDS: u32 = u32::MAX / 2;

#[derive(Default)]
pub(super) struct Merge {
    /// Each point of a class to its class's first point (sketch order).
    pub points: HashMap<PointId, PointId>,
    /// Each circle of an Equal class to its class's first circle (sketch order).
    pub radii: HashMap<CurveId, CurveId>,
}

/// Why a pose was kept as the adapter's stop left it (merged), not solved on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettleOutcome {
    /// Solved on to the floor in this many iterations (0: it already was).
    Floor(usize),
    /// Two fixed points tied together lie farther apart than the tolerance.
    FixedApart,
    /// The merged pose did not meet the sketch's tolerance.
    MergedMisses,
    /// The floor was not reached.
    NotConverged,
    /// Reaching the floor would move a stored number by more than the tolerance.
    MovedTooFar,
    /// The merged system could not be built (a relation the adapter refuses).
    Unbuilt,
}

struct Classes {
    points: Vec<Vec<PointId>>,
    circles: Vec<Vec<CurveId>>,
}

fn root(parent: &mut HashMap<u32, u32>, x: u32) -> u32 {
    let mut r = x;
    while let Some(&p) = parent.get(&r) {
        if p == r { break; }
        r = p;
    }
    parent.insert(x, r);
    r
}

fn group(order: impl Iterator<Item = u32>, pairs: impl Iterator<Item = (u32, u32)>) -> Vec<Vec<u32>> {
    let mut parent = HashMap::new();
    for (a, b) in pairs {
        parent.entry(a).or_insert(a);
        parent.entry(b).or_insert(b);
        let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
        if ra != rb { parent.insert(rb, ra); }
    }
    let mut classes: Vec<Vec<u32>> = Vec::new();
    let mut index = HashMap::new();
    for id in order {
        if !parent.contains_key(&id) { continue; }
        let r = root(&mut parent, id);
        let i = *index.entry(r).or_insert_with(|| { classes.push(Vec::new()); classes.len() - 1 });
        classes[i].push(id);
    }
    classes.retain(|c| c.len() > 1);
    classes
}

fn classes(g: &SketchGeometry) -> Classes {
    let circle = |id| g.curves.iter().any(|&(k, c)| k == id && matches!(c, Curve::Circle { .. }));
    let points = group(g.points.iter().map(|r| r.0), g.constraints.iter().filter_map(|&(_, c)| match c {
        Constraint::Coincident(a, b) | Constraint::Distance(a, b, 0.) => Some((a, b)),
        _ => None,
    }));
    let circles = group(g.curves.iter().map(|r| r.0), g.constraints.iter().filter_map(|&(_, c)| match c {
        Constraint::Equal(a, b) if circle(a) && circle(b) => Some((a, b)),
        _ => None,
    }));
    Classes { points, circles }
}

fn typed_radius(g: &SketchGeometry, id: CurveId) -> Option<f64> {
    g.constraints.iter().find_map(|&(_, c)| match c {
        Constraint::Radius(c, v) if c == id => Some(v),
        Constraint::Diameter(c, v) if c == id => Some(v * 0.5),
        _ => None,
    })
}

fn set_point(g: &mut SketchGeometry, id: PointId, at: P2) {
    if let Some(r) = g.points.iter_mut().find(|r| r.0 == id) { r.1 = at; }
}

fn circle_radii(g: &SketchGeometry) -> impl Iterator<Item = (CurveId, f64)> + '_ {
    g.curves.iter().filter_map(|&(id, c)| match c { Curve::Circle { radius, .. } => Some((id, radius)), _ => None })
}

/// The points a platform row reads.
fn row_points(system: &cad::System, c: cad::Constraint) -> Vec<cad::PointId> {
    use cad::Constraint::*;
    let line = |l: cad::LineId| { let l = system.lines[l.0]; [l.a, l.b] };
    let centre = |c: cad::CircleId| system.circles[c.0].center;
    match c {
        Fix(p, _) => vec![p],
        Coincident(p, q) | DistanceX(p, q, _) | DistanceY(p, q, _) | Distance(p, q, _) => vec![p, q],
        Midpoint(p, l) | PointOnLine(p, l) | PointLineDistance(p, l, _) => [vec![p], line(l).to_vec()].concat(),
        Symmetric(p, q, l) => [vec![p, q], line(l).to_vec()].concat(),
        Horizontal(l) | Vertical(l) | Length(l, _) => line(l).to_vec(),
        EqualLength(l, m) | Parallel(l, m) | Perpendicular(l, m) | Angle(l, m, _) => [line(l), line(m)].concat(),
        EqualRadius(a, b) | TangentCircles(a, b) => vec![centre(a), centre(b)],
        Radius(c, _) => vec![centre(c)],
        PointOnCircle(p, c) => vec![p, centre(c)],
        Tangent(l, c) => [line(l).to_vec(), vec![centre(c)]].concat(),
        TangentAt(l, c, p) => [line(l).to_vec(), vec![centre(c), p]].concat(),
        _ => vec![],
    }
}

/// The pose the adapter's stop left (`points`, `radii`: circles and arcs, as `Solved` holds
/// them) made one where the relations make it one, then solved on to the floor. `held` are the
/// points this solve keeps where they are (anchors, a dragged point), besides the Fix rows.
pub(super) fn settle(
    sketch: &SketchGeometry, legacy_angles: bool, held: &[PointId],
    points: &[(PointId, P2)], radii: &[(CurveId, f64)],
) -> (Vec<(PointId, P2)>, Vec<(CurveId, f64)>, SettleOutcome) {
    let first = (points.to_vec(), radii.to_vec());
    let mut g = sketch.clone();
    g.points = points.to_vec();
    for (id, c) in &mut g.curves {
        if let Curve::Circle { radius, .. } = c {
            if let Some(&(_, r)) = radii.iter().find(|r| r.0 == *id) { *radius = r; }
        }
    }
    // Fixed points, in the order their numbers win: the sketch's origin, then its own Fix (the
    // lowest relation id), then a point this solve holds still, then a held reference from the
    // part (the lowest point id).
    let mut fixed: HashMap<PointId, (u8, u32)> = HashMap::new();
    let mut rank = |p: PointId, key: (u8, u32)| {
        let entry = fixed.entry(p).or_insert(key);
        *entry = (*entry).min(key);
    };
    for &(id, c) in &sketch.constraints {
        if let Constraint::Fix(p) = c {
            rank(p, if id > HELD_IDS { (3, p) } else if sketch.origin == Some(p) { (0, 0) } else { (1, id) });
        }
    }
    for &p in held { rank(p, (2, p)); }
    let at = |g: &SketchGeometry, id: PointId| g.points.iter().find(|r| r.0 == id).map(|r| r.1);
    let classes = classes(&g);
    let mut merge = Merge::default();
    let mut class_fixed: HashMap<PointId, P2> = HashMap::new();
    for class in &classes.points {
        let winner = class.iter().filter(|p| fixed.contains_key(p)).min_by_key(|p| fixed[p]).copied();
        let Some(there) = at(&g, winner.unwrap_or(class[0])) else { continue };
        for &p in class {
            let Some(here) = at(&g, p) else { continue };
            let apart = (here[0] - there[0]).hypot(here[1] - there[1]);
            if apart > crate::SMALLEST_LENGTH {
                return (first.0, first.1, SettleOutcome::FixedApart);
            }
        }
        for &p in class {
            set_point(&mut g, p, there);
            merge.points.insert(p, class[0]);
            if winner.is_some() { class_fixed.insert(p, there); }
        }
    }
    let mut typed: HashMap<CurveId, f64> = HashMap::new();
    for (id, _) in circle_radii(&g).collect::<Vec<_>>() {
        if let Some(v) = typed_radius(sketch, id) { typed.insert(id, v); }
    }
    for class in &classes.circles {
        let value = class.iter().find_map(|c| typed.get(c).copied())
            .or_else(|| circle_radii(&g).find(|r| r.0 == class[0]).map(|r| r.1));
        if let Some(v) = value {
            for &c in class { typed.insert(c, v); merge.radii.insert(c, class[0]); }
        }
    }
    for (id, c) in &mut g.curves {
        if let (Curve::Circle { radius, .. }, Some(&v)) = (c, typed.get(id)) { *radius = v; }
    }
    let pose = |g: &SketchGeometry| -> (Vec<(PointId, P2)>, Vec<(CurveId, f64)>) {
        let radii = radii.iter().map(|&(id, r)| match g.curves.iter().find(|c| c.0 == id).map(|c| c.1) {
            Some(Curve::Circle { radius, .. }) => (id, radius),
            Some(Curve::Arc { center, start, .. }) => {
                let (c, s) = (at(g, center).unwrap_or_default(), at(g, start).unwrap_or_default());
                (id, (s[0] - c[0]).hypot(s[1] - c[1]))
            }
            _ => (id, r),
        }).collect();
        (g.points.clone(), radii)
    };
    let moved_within = |(p, r): &(Vec<(PointId, P2)>, Vec<(CurveId, f64)>)| {
        p.iter().zip(&first.0).all(|(a, b)| (a.1[0] - b.1[0]).abs().max((a.1[1] - b.1[1]).abs()) <= crate::SMALLEST_LENGTH)
            && r.iter().zip(&first.1).all(|(a, b)| (a.1 - b.1).abs() <= crate::SMALLEST_LENGTH)
    };
    let merged = pose(&g);
    let Ok((unmerged, rows)) = build_system(&g, legacy_angles) else {
        return (first.0, first.1, SettleOutcome::Unbuilt);
    };
    if !moved_within(&merged) || unmerged.verify_pose(&g, &rows).is_err() {
        return (first.0, first.1, SettleOutcome::MergedMisses);
    }
    let Ok((mut m, _)) = build_merged(&g, legacy_angles, Some(&merge)) else {
        return (merged.0, merged.1, SettleOutcome::Unbuilt);
    };
    let still: HashSet<cad::PointId> = g.points.iter()
        .filter(|(id, _)| fixed.contains_key(id) || class_fixed.contains_key(id))
        .filter_map(|(id, _)| m.points.get(id).copied()).collect();
    // The stored numbers of `g` into the merged system: fixed places exactly, arc radii from
    // their stored ends, typed circle radii as typed.
    let place = |m: &mut Adapter, g: &SketchGeometry| {
        for &(id, p) in &g.points {
            let x = m.system.points[m.points[&id].0];
            m.system.x[x..x + 2].copy_from_slice(&p);
        }
        for (id, radius) in pose(g).1 {
            if let Some(&Handle::Round(r, _)) = m.curves.get(&id) {
                m.system.x[m.system.circles[r.0].r] = radius;
            }
        }
    };
    for &p in held {
        if let (Some(&q), Some(there)) = (m.points.get(&p), at(&g, p)) {
            m.system.constrain(cad::Constraint::Fix(q, there));
        }
    }
    // Rows that read only places no solve can move are the part's (a held reference's own
    // figures, which a stale reading can leave inconsistent): no step can change them.
    let system = m.system.clone();
    m.system.constraints.retain(|&c| {
        matches!(c, cad::Constraint::Fix(..) | cad::Constraint::Radius(..) | cad::Constraint::EqualRadius(..))
            || !row_points(&system, c).iter().all(|p| still.contains(p))
    });
    // The floor's report as the pose stands: whether it is there, and its largest residual.
    let floor = |m: &mut Adapter| {
        let report = m.system.counted(&cad::Options { tolerance: FLOOR, max_iterations: 0 });
        (report.converged, report.residual)
    };
    place(&mut m, &g);
    // A pose every row meets exactly is at the floor without asking the platform (whose report
    // ranks the whole system).
    let reach = accuracy::scale(&m.system);
    if m.system.constraints.iter().all(|&c| accuracy::row_miss(&m.system, c, reach) == 0.) {
        return (merged.0, merged.1, SettleOutcome::Floor(0));
    }
    let (mut reached, mut residual) = floor(&mut m);
    if reached {
        return (merged.0, merged.1, SettleOutcome::Floor(0));
    }
    let mut tight = g.clone();
    let mut iterations = 0;
    // Solve on, then write the fixed places and typed radii back as they are, until that pose
    // is at the floor as it stands (a few rounds at most).
    for _ in 0..3 {
        let (converged, taken) = solve_on(&mut m.system, residual);
        iterations += taken;
        if !converged {
            return (merged.0, merged.1, SettleOutcome::NotConverged);
        }
        for (id, p) in &mut tight.points {
            if !(fixed.contains_key(id) || class_fixed.contains_key(id)) { *p = m.system.at(m.points[id]); }
        }
        for (id, c) in &mut tight.curves {
            if let (Curve::Circle { radius, .. }, Some(Handle::Round(r, _))) = (c, m.curves.get(id)) {
                *radius = typed.get(id).copied().unwrap_or(m.system.x[m.system.circles[r.0].r]);
            }
        }
        place(&mut m, &tight);
        (reached, residual) = floor(&mut m);
        if reached { break; }
    }
    if !reached {
        return (merged.0, merged.1, SettleOutcome::NotConverged);
    }
    let result = pose(&tight);
    if !moved_within(&result) {
        return (merged.0, merged.1, SettleOutcome::MovedTooFar);
    }
    match build_system(&tight, legacy_angles) {
        Ok((a, rows)) if a.verify_pose(&tight, &rows).is_ok() => (result.0, result.1, SettleOutcome::Floor(iterations)),
        _ => (merged.0, merged.1, SettleOutcome::MergedMisses),
    }
}

/// Solve on toward the floor from a pose whose largest residual is `residual`, in rounds of
/// [`ROUND`] iterations up to [`CAP`]. A settle that cannot reach the floor stops when it stops
/// gaining (G2), not only at the cap: a round that does not halve the largest residual it began
/// from is a stall, and so is a round the platform ends early (no step lowers the residual).
/// Whether the floor was reached, and the iterations taken.
fn solve_on(system: &mut cad::System, mut residual: f64) -> (bool, usize) {
    let mut iterations = 0;
    while iterations < CAP {
        let round = ROUND.min(CAP - iterations);
        let report = system.counted(&cad::Options { tolerance: FLOOR, max_iterations: round });
        iterations += report.iterations;
        if report.converged {
            return (true, iterations);
        }
        if report.iterations < round || !(report.residual < 0.5 * residual) {
            return (false, iterations);
        }
        residual = report.residual;
    }
    (false, iterations)
}
