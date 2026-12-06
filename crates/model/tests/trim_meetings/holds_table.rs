//! Ruling 1 of trim2's fourth round: a Tangent at a point says everything it means by itself.
//! It holds its point on both curves and one direction there; nothing it claims rests on
//! another row of the sketch. A table generated from the lists: the pairing, by what else
//! touches the point on each curve (nothing; it is an end; a Point on of its own; a Coincident
//! with a point on the curve; a distance of 0 to such a point; a Midpoint), by the edit (that
//! other relation deleted; the point deleted; a size changed; a drag), each followed by Undo and
//! by Redo. Each step asserts on the SAVED document: at every Tangent of either kind the curves
//! touch and the named point is on both within 1e-9 mm, or the edit was refused and the bytes
//! are the old ones. The reviewer's files with a reference edge, a typed zero and a joint are
//! cells of their own below.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum K {
    Line,
    Circle,
    Arc,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hold {
    Nothing,
    End,
    PointOn,
    Coincident,
    ZeroDistance,
    Midpoint,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Edit {
    OtherDeleted,
    PointDeleted,
    SizeChanged,
    Dragged,
}

const PAIRS: [(K, K); 5] = [(K::Line, K::Circle), (K::Line, K::Arc), (K::Arc, K::Arc), (K::Circle, K::Arc), (K::Circle, K::Circle)];
const T: P2 = [0., 10.];

fn possible(kind: K, hold: Hold) -> bool {
    match hold {
        Hold::End => kind != K::Circle,
        Hold::Midpoint => kind == K::Line,
        Hold::Nothing | Hold::PointOn | Hold::Coincident | Hold::ZeroDistance => true,
    }
}

struct Built {
    d: Document,
    s: ItemId,
    curves: [u32; 2],
    point: u32,
    /// The relation holding the point on each curve, where it is a relation.
    hold_relations: [Option<u32>; 2],
    tangent: u32,
    size: u32,
    round: u32,
}

/// The first curve is the round about the origin of radius 10 when there is one, the second
/// the other; they touch at (0, 10).
fn build(pair: (K, K), holds: [Hold; 2]) -> Result<Built, String> {
    let (mut d, s) = part();
    // Which is the round about the origin: the second when the first is a line.
    let kinds = [pair.0, pair.1];
    let mut curves = [0; 2];
    let mut ends_at_t: [Option<u32>; 2] = [None; 2];
    let mut point: Option<u32> = None;
    for i in 0..2 {
        let kind = kinds[i];
        let hold = holds[i];
        // The round about the origin is the round of index `r`; the other round is about (0, 16).
        let origin_round = kind != K::Line && (i == 0 || kinds[0] == K::Line);
        let shared: Vec<solid_model::DrawRelation> = match (hold, point) {
            (Hold::End, Some(p)) => vec![solid_model::DrawRelation::Shared(0, p)],
            _ => vec![],
        };
        let through_t = !matches!(hold, Hold::End | Hold::Coincident | Hold::ZeroDistance);
        let id = match kind {
            K::Line => {
                if through_t {
                    line(&mut d, s, [-20., 10.], [20., 10.])
                } else {
                    d.sketch_add_path(s, T, &[Segment::Line { to: [20., 10.] }], &shared)?[0]
                }
            }
            K::Circle => {
                let (c, r) = if origin_round { ([0., 0.], 10.) } else { ([0., 16.], 6.) };
                circle(&mut d, s, c, r)
            }
            K::Arc => {
                let (c, r, t) = if origin_round { ([0., 0.], 10., 90f64) } else { ([0., 16.], 6., -90f64) };
                let at = |deg: f64| [c[0] + r * deg.to_radians().cos(), c[1] + r * deg.to_radians().sin()];
                if through_t {
                    d.sketch_add_path(s, at(t - 45.), &[Segment::Arc { through: at(t), to: at(t + 45.) }], &[])?[0]
                } else if origin_round {
                    // The touch is this arc's last corner.
                    let last: Vec<_> = match (hold, point) {
                        (Hold::End, Some(p)) => vec![solid_model::DrawRelation::Shared(1, p)],
                        _ => vec![],
                    };
                    d.sketch_add_path(s, at(0.), &[Segment::Arc { through: at(45.), to: T }], &last)?[0]
                } else {
                    d.sketch_add_path(s, T, &[Segment::Arc { through: at(-45.), to: at(0.) }], &shared)?[0]
                }
            }
        };
        curves[i] = id;
        if let Some((a, b)) = curve(&d, s, id).and_then(|c| c.ends()) {
            for p in [a, b] {
                let q = xy(&d, s, p);
                if (q[0] - T[0]).hypot(q[1] - T[1]) < 1e-9 {
                    ends_at_t[i] = Some(p);
                }
            }
        }
        if hold == Hold::End && point.is_none() {
            point = ends_at_t[i];
        }
    }
    let p = match point {
        Some(p) => p,
        None => d.sketch_add_point(s, T, &[])?,
    };
    let mut relations = Vec::new();
    let mut which = [None; 2];
    for i in 0..2 {
        match holds[i] {
            Hold::End | Hold::Nothing => {}
            Hold::PointOn => {
                which[i] = Some(relations.len());
                relations.push(PointOn(p, curves[i]));
            }
            Hold::Midpoint => {
                which[i] = Some(relations.len());
                relations.push(Midpoint(p, curves[i]));
            }
            Hold::Coincident | Hold::ZeroDistance => {
                let q = match ends_at_t[i] {
                    Some(q) if q != p => q,
                    _ => {
                        let q = d.sketch_add_point(s, T, &[])?;
                        relations.push(PointOn(q, curves[i]));
                        q
                    }
                };
                which[i] = Some(relations.len());
                relations.push(if holds[i] == Hold::Coincident { Coincident(p, q) } else { Distance(p, q, 0.) });
            }
        }
    }
    let round = if kinds[0] == K::Line { curves[1] } else { curves[0] };
    relations.push(TangentAt(curves[0], curves[1], p));
    relations.push(Diameter(round, 20.));
    let ids = d.sketch_constrain_many(s, &relations)?;
    let tangent = ids[ids.len() - 2];
    let size = ids[ids.len() - 1];
    let hold_relations = [which[0].map(|i| ids[i]), which[1].map(|i| ids[i])];
    if !geometry(&d, s).constraints.iter().any(|&(k, c)| k == tangent && matches!(c, TangentAt(..))) {
        return Err("the Tangent at the point was not kept as made".into());
    }
    Ok(Built { d, s, curves, point: p, hold_relations, tangent, size, round })
}

/// How far two curves held tangent are from touching.
pub(crate) fn gap(d: &Document, s: ItemId, a: u32, b: u32) -> f64 {
    let g = geometry(d, s);
    let at = |p: u32| g.points.iter().find(|q| q.0 == p).unwrap().1;
    let round = |c: Curve| match c {
        Curve::Circle { center, radius } => Some((at(center), radius)),
        Curve::Arc { center, start, .. } => {
            let (o, q) = (at(center), at(start));
            Some((o, (q[0] - o[0]).hypot(q[1] - o[1])))
        }
        Curve::Line { .. } => None,
    };
    let (ca, cb) = (curve(d, s, a).unwrap(), curve(d, s, b).unwrap());
    match (round(ca), round(cb)) {
        (Some((o, r)), Some((q, t))) => {
            let dist = (o[0] - q[0]).hypot(o[1] - q[1]);
            (dist - (r + t)).abs().min((dist - (r - t).abs()).abs())
        }
        (Some((o, r)), None) | (None, Some((o, r))) => {
            let Curve::Line { a, b } = (if matches!(ca, Curve::Line { .. }) { ca } else { cb }) else { unreachable!() };
            let (u, v) = (at(a), at(b));
            let dist = ((v[0] - u[0]) * (o[1] - u[1]) - (v[1] - u[1]) * (o[0] - u[0])).abs() / (v[0] - u[0]).hypot(v[1] - u[1]);
            (dist - r).abs()
        }
        (None, None) => f64::NAN,
    }
}

/// The distance from a point to a curve: to a line extended, or to a round's circle.
pub(crate) fn off_curve(g: &solid_engine::SketchGeometry, p: u32, k: u32) -> f64 {
    let at = |p: u32| g.points.iter().find(|q| q.0 == p).unwrap().1;
    let q = at(p);
    match g.curves.iter().find(|r| r.0 == k).unwrap().1 {
        Curve::Line { a, b } => {
            let (u, v) = (at(a), at(b));
            ((v[0] - u[0]) * (q[1] - u[1]) - (v[1] - u[1]) * (q[0] - u[0])).abs() / (v[0] - u[0]).hypot(v[1] - u[1])
        }
        Curve::Circle { center, radius } => {
            let c = at(center);
            ((q[0] - c[0]).hypot(q[1] - c[1]) - radius).abs()
        }
        Curve::Arc { center, start, .. } => {
            let (c, s) = (at(center), at(start));
            ((q[0] - c[0]).hypot(q[1] - c[1]) - (s[0] - c[0]).hypot(s[1] - c[1])).abs()
        }
    }
}

/// Every Tangent of either kind in the sketch touches, and every Tangent at a point has its
/// point on both curves.
pub(crate) fn tangents_true(d: &Document, s: ItemId) -> Result<(), String> {
    let g = geometry(d, s);
    for &(k, c) in &g.constraints {
        if let Tangent(a, b) | TangentAt(a, b, _) = c {
            let gap = gap(d, s, a, b);
            if !(gap < 1e-9) {
                return Err(format!("relation {k} {c:?} claims a touch across a gap of {gap} mm"));
            }
        }
        if let TangentAt(a, b, p) = c {
            for k in [a, b] {
                let off = off_curve(&g, p, k);
                if !(off < 1e-9) {
                    return Err(format!("relation {k} {c:?} names a point {off} mm off Curve {k}"));
                }
            }
        }
    }
    Ok(())
}

/// The saved document: it reopens as the same bytes, and every Tangent in it is true.
pub(crate) fn saved_true(d: &Document, s: ItemId) -> Result<(), String> {
    let text = d.to_json();
    let reopened = Document::from_json(&text).map_err(|e| format!("reopen: {e}"))?;
    if reopened.to_json() != text {
        return Err("reopened differently".into());
    }
    tangents_true(&reopened, s)
}

/// One edit: refused with the old bytes kept, or saved true; then Undo and Redo, each saved
/// true. A Tangent at a point stays while its point and both its curves stay.
pub(crate) fn edit_held(d: &mut Document, s: ItemId, tangent: u32, edit: impl FnOnce(&mut Document) -> Result<(), String>) -> Result<&'static str, String> {
    let before = d.to_json();
    let kept = |d: &Document| -> Result<(), String> {
        let g = geometry(d, s);
        let at = g.constraints.iter().find(|r| r.0 == tangent).map(|r| r.1);
        match at {
            Some(TangentAt(..)) => Ok(()),
            Some(other) => Err(format!("the Tangent at a point became {other:?}")),
            None => Err("the Tangent at a point went".into()),
        }
    };
    let stays = |d: &Document| {
        let g = geometry(d, s);
        let Some(&(_, TangentAt(a, b, p))) = geometry(&Document::from_json(&before).unwrap(), s).constraints.iter().find(|r| r.0 == tangent) else { return false };
        g.points.iter().any(|q| q.0 == p) && [a, b].iter().all(|k| g.curves.iter().any(|r| r.0 == *k))
    };
    match edit(d) {
        Err(why) => {
            if d.to_json() != before {
                return Err(format!("refused ({why}) but the bytes changed"));
            }
            eprintln!("refused: {why}");
            return Ok("refused");
        }
        Ok(()) => {}
    }
    saved_true(d, s).map_err(|e| format!("after the edit: {e}"))?;
    if stays(d) {
        kept(d)?;
    }
    let after = d.to_json();
    if !d.undo() {
        return Err("no undo step".into());
    }
    if d.to_json() != before {
        return Err("undo did not give the old bytes back".into());
    }
    saved_true(d, s).map_err(|e| format!("after undo: {e}"))?;
    if !d.redo() || d.to_json() != after {
        return Err("redo is not the edit".into());
    }
    saved_true(d, s).map_err(|e| format!("after redo: {e}"))?;
    Ok("saved")
}

fn cell(pair: (K, K), holds: [Hold; 2], edit: Edit) -> Result<&'static str, String> {
    let mut b = build(pair, holds)?;
    let s = b.s;
    saved_true(&b.d, s).map_err(|e| format!("as built: {e}"))?;
    let (tangent, point, size) = (b.tangent, b.point, b.size);
    let other = b.hold_relations[1].or(b.hold_relations[0]);
    let far = {
        let k = b.curves[1];
        match curve(&b.d, s, k).unwrap() {
            Curve::Line { a, b: e } | Curve::Arc { start: a, end: e, .. } => {
                let (pa, pe) = (xy(&b.d, s, a), xy(&b.d, s, e));
                if (pa[0] - T[0]).hypot(pa[1] - T[1]) > (pe[0] - T[0]).hypot(pe[1] - T[1]) { a } else { e }
            }
            Curve::Circle { center, .. } => center,
        }
    };
    let _ = b.round;
    edit_held(&mut b.d, s, tangent, |d| match edit {
        Edit::OtherDeleted => {
            let k = other.ok_or("no other relation")?;
            if d.sketch_unconstrain(s, k) { Ok(()) } else { Err("not deleted".into()) }
        }
        Edit::PointDeleted => d.sketch_remove_points(s, &[point]),
        Edit::SizeChanged => d.sketch_set_dimension(s, size, 12.),
        Edit::Dragged => {
            let at = xy(d, s, far);
            d.sketch_move_point(s, far, [at[0] + 1.5, at[1] + 2.])
        }
    })
}

/// The cells, generated from the lists; the rule that skips one: a hold a kind cannot have
/// (a circle has no end, a midpoint is a line's), and an edit that has nothing to act on (no
/// other relation to delete).
fn cells() -> Vec<((K, K), [Hold; 2], Edit)> {
    let holds = [Hold::Nothing, Hold::End, Hold::PointOn, Hold::Coincident, Hold::ZeroDistance, Hold::Midpoint];
    let mut out = Vec::new();
    for pair in PAIRS {
        for h0 in holds {
            for h1 in holds {
                if !possible(pair.0, h0) || !possible(pair.1, h1) {
                    continue;
                }
                for edit in [Edit::OtherDeleted, Edit::PointDeleted, Edit::SizeChanged, Edit::Dragged] {
                    let relation = |h: Hold| !matches!(h, Hold::Nothing | Hold::End);
                    if edit == Edit::OtherDeleted && !relation(h0) && !relation(h1) {
                        continue;
                    }
                    out.push((pair, [h0, h1], edit));
                }
            }
        }
    }
    out
}

#[test]
fn a_tangent_at_a_point_holds_its_own_point_through_every_edit() {
    let all = cells();
    let mut failed = Vec::new();
    let (mut refused, mut saved) = (0, 0);
    for &(pair, holds, edit) in &all {
        match cell(pair, holds, edit) {
            Ok("refused") => refused += 1,
            Ok(_) => saved += 1,
            Err(why) => failed.push(format!("{:?}+{:?} held {:?}/{:?}, {edit:?}: {why}", pair.0, pair.1, holds[0], holds[1])),
        }
    }
    eprintln!("tangent-at table: {} cells, {saved} saved true, {refused} refused with the old bytes", all.len());
    assert!(failed.is_empty(), "{} of {} cells failed:\n{}", failed.len(), all.len(), failed.join("\n"));
}

fn review_file(name: &str) -> Document {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/trim_meetings/parts").join(format!("{name}.solid"));
    Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Finding 1 of the second replay: Replace Reference of the Point on that held the point on a
/// box edge, to the box's other edge. The Tangent at the point holds its point on that edge
/// itself: the repick moves the circle with it, or is refused with the old bytes.
#[test]
fn replace_reference_of_the_other_hold_leaves_no_tangent_across_a_gap() {
    use solid_engine::{Engine, MeshEngine, ProjectedCurve};
    for (name, x) in [("replace-2-before", -1.), ("replace-8-before", -1.)] {
        let mut d = review_file(name);
        let query = MeshEngine::new().build(&d.sketch_plane_query(2).unwrap()).unwrap();
        let edges = query.sketch_edges.clone();
        let other = edges
            .iter()
            .find(|e| e.boundary && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if (a[0] - x).abs() < 1e-9 && (b[0] - x).abs() < 1e-9))
            .or_else(|| edges.iter().find(|e| e.boundary && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if (a[0] - b[0]).abs() < 1e-9 && a[0] < 0.)))
            .unwrap_or_else(|| panic!("{name}: no other long edge"))
            .clone();
        let outcome = edit_held(&mut d, 2, 3, |d| d.replace_part_edge(2, 1, &[1], &other, None, &edges).map(|_| ()));
        let outcome = outcome.unwrap_or_else(|e| panic!("{name}: {e}"));
        eprintln!("{name}: {outcome}");
    }
}

/// Finding 6: Distance 1 typed to 0, then the Point on of Point 3 deleted. Point 5 is on the
/// circle and 0 mm from Point 3; the Tangent at Point 3 stays named and true, with the
/// freedoms of the same file written with a Coincident.
#[test]
fn a_typed_zero_and_a_deleted_point_on_leave_the_named_tangent_true() {
    let mut d = review_file("zero-input");
    d.sketch_set_dimension(1, 7, 0.).unwrap();
    let outcome = edit_held(&mut d, 1, 5, |d| if d.sketch_unconstrain(1, 4) { Ok(()) } else { Err("not deleted".into()) }).unwrap();
    assert_eq!(outcome, "saved");
    let mut control = review_file("zero-input");
    control.sketch_unconstrain(1, 7);
    control.sketch_constrain(1, Coincident(3, 5)).unwrap();
    control.sketch_unconstrain(1, 4);
    assert_eq!(d.sketch_state(1).unwrap().freedom, control.sketch_state(1).unwrap().freedom);
}

/// Finding 5: a second line with its own end at the joint is trimmed away whole. The joint
/// stays Point 4, the Tangent at it stays named and true, nothing is welded, and the sketch has
/// the freedoms of the same sketch with that line deleted.
#[test]
fn trimming_a_line_that_merely_starts_at_the_joint_keeps_the_named_tangent() {
    let mut d = review_file("joint-input");
    let mut control = review_file("joint-input");
    control.sketch_remove_curve(1, 4).unwrap();
    let receipt = checked_trim(&mut d, 1, 4, [1.5, 12.]).unwrap();
    let g = geometry(&d, 1);
    assert!(g.constraints.contains(&(1, PointOn(4, 2))), "{receipt}\n{:?}", g.constraints);
    assert!(g.constraints.contains(&(2, TangentAt(3, 2, 4))), "{receipt}\n{:?}", g.constraints);
    assert_eq!(d.sketch_state(1).unwrap().freedom, control.sketch_state(1).unwrap().freedom);
    assert!(d.sketch_state(1).unwrap().redundant.is_empty());
    saved_true(&d, 1).unwrap();
}

/// Review Y, finding 3: a one-step drag of a Tangent's own point, for every pairing and hold,
/// with the round's size kept and with the other hold deleted. The pose exists (move the whole
/// figure by the drag); the drag solver's first move from the press could stop short of it at a
/// contact of two rounds, depending on the order of the point's two point-on rows, so a drag in
/// a sketch that holds such a Tangent retries from the press in 2, 4 and then 8 equal steps.
/// Where a retried drag ends can depend on those steps (review Y's replay, finding 3).
#[test]
fn a_one_step_drag_of_the_tangents_point_goes_wherever_a_pose_exists() {
    let holds = [Hold::Nothing, Hold::End, Hold::PointOn, Hold::Coincident, Hold::ZeroDistance, Hold::Midpoint];
    let (mut went, mut refused) = (0, Vec::new());
    for pair in PAIRS {
        for h0 in holds {
            for h1 in holds {
                if !possible(pair.0, h0) || !possible(pair.1, h1) {
                    continue;
                }
                let Ok(b) = build(pair, [h0, h1]) else { continue };
                let s = b.s;
                for other_deleted in [false, true] {
                    let mut d = Document::from_json(&b.d.to_json()).unwrap();
                    if other_deleted {
                        let Some(k) = b.hold_relations[0].or(b.hold_relations[1]) else { continue };
                        d.sketch_unconstrain(s, k);
                    }
                    for step in [[3., 4.], [4., 3.], [-4., 3.], [1., 0.], [0., 5.]] {
                        let mut d = Document::from_json(&d.to_json()).unwrap();
                        let at = xy(&d, s, b.point);
                        let to = [at[0] + step[0], at[1] + step[1]];
                        let tag = format!("{pair:?} {h0:?}/{h1:?} other deleted {other_deleted} by {step:?}");
                        match d.sketch_move_point(s, b.point, to) {
                            Ok(()) => {
                                went += 1;
                                let now = xy(&d, s, b.point);
                                if (now[0] - to[0]).hypot(now[1] - to[1]) > 1e-6 {
                                    refused.push(format!("{tag}: the point stopped at {now:?}"));
                                }
                                tangents_true(&Document::from_json(&d.to_json()).unwrap(), s).map_err(|e| format!("{tag}: {e}")).unwrap();
                            }
                            Err(e) => refused.push(format!("{tag}: {e}")),
                        }
                    }
                }
            }
        }
    }
    eprintln!("drags of the point: {went} went, {} refused", refused.len());
    assert!(went >= 400, "{went}");
    assert!(refused.is_empty(), "{} refused:\n{}", refused.len(), refused.join("\n"));
}
