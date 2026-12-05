//! Ruling F of trim2's third round: a Tangent at a point is true only while its point is held
//! on both curves. A table generated from the lists: pair of kinds, by what holds the point on
//! each curve, by the edit that takes one hold away, then one change of size. Each cell
//! asserts on the saved document.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum K {
    Line,
    Circle,
    Arc,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hold {
    End,
    PointOn,
    Coincident,
    Midpoint,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Edit {
    RelationDeleted,
    PointDeleted,
    TrimmedOffItsEnd,
    UndoneAndRedone,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Change {
    Diameter,
    FarEndDragged,
}

const PAIRS: [(K, K); 5] = [(K::Line, K::Circle), (K::Line, K::Arc), (K::Arc, K::Arc), (K::Circle, K::Arc), (K::Circle, K::Circle)];
const T: P2 = [0., 10.];

fn possible(kind: K, hold: Hold) -> bool {
    match hold {
        Hold::End => kind != K::Circle,
        Hold::Midpoint => kind == K::Line,
        Hold::PointOn | Hold::Coincident => true,
    }
}

struct Built {
    d: Document,
    s: ItemId,
    curves: [u32; 2],
    holds: [Hold; 2],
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
        let through_t = matches!(hold, Hold::PointOn | Hold::Midpoint);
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
            Hold::End => {}
            Hold::PointOn => {
                which[i] = Some(relations.len());
                relations.push(PointOn(p, curves[i]));
            }
            Hold::Midpoint => {
                which[i] = Some(relations.len());
                relations.push(Midpoint(p, curves[i]));
            }
            Hold::Coincident => {
                let q = match ends_at_t[i] {
                    Some(q) if q != p => q,
                    _ => {
                        let q = d.sketch_add_point(s, T, &[])?;
                        relations.push(PointOn(q, curves[i]));
                        q
                    }
                };
                which[i] = Some(relations.len());
                relations.push(Coincident(p, q));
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
    Ok(Built { d, s, curves, holds, point: p, hold_relations, tangent, size, round })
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

/// Every Tangent of either kind in the sketch touches, and every Tangent at a point is held.
pub(crate) fn tangents_true(d: &Document, s: ItemId) -> Result<(), String> {
    let g = geometry(d, s);
    for &(k, c) in &g.constraints {
        if let Tangent(a, b) | TangentAt(a, b, _) = c {
            let gap = gap(d, s, a, b);
            if !(gap < 1e-9) {
                return Err(format!("relation {k} {c:?} claims a touch across a gap of {gap} mm"));
            }
        }
    }
    Ok(())
}

fn cell(pair: (K, K), holds: [Hold; 2], edit: Edit, change: Change) -> Result<(), String> {
    let mut b = build(pair, holds)?;
    let s = b.s;
    let before = b.d.to_json();
    let _ = b.d.take_name_notes();
    // The edit that takes one hold away.
    match edit {
        Edit::RelationDeleted | Edit::UndoneAndRedone => {
            let k = b.hold_relations[1].or(b.hold_relations[0]).unwrap();
            if !b.d.sketch_unconstrain(s, k) {
                return Err("the hold could not be deleted".into());
            }
        }
        Edit::PointDeleted => b.d.sketch_remove_points(s, &[b.point])?,
        Edit::TrimmedOffItsEnd => {
            let i = if b.holds[0] == Hold::End { 0 } else { 1 };
            let k = b.curves[i];
            match curve(&b.d, s, k).unwrap() {
                Curve::Line { .. } => {
                    line(&mut b.d, s, [5., 9.], [5., 11.]);
                    checked_trim(&mut b.d, s, k, [2.5, 10.])?;
                }
                Curve::Arc { center, .. } => {
                    let o = xy(&b.d, s, center);
                    let r = if o[1] > 1. { 6. } else { 10. };
                    let sign = if o[1] > 1. { -1. } else { 1. };
                    // A short cutter across the arc near the touch, square to it.
                    let at = |deg: f64, rr: f64| [o[0] + rr * deg.to_radians().cos(), o[1] + rr * deg.to_radians().sin()];
                    let deg = if o[1] > 1. { -90. + 20. } else { 90. - 20. };
                    line(&mut b.d, s, at(deg, r - 1.), at(deg, r + 1.));
                    let _ = sign;
                    checked_trim(&mut b.d, s, k, at(if o[1] > 1. { -80. } else { 80. }, r))?;
                }
                Curve::Circle { .. } => unreachable!(),
            }
        }
    }
    let notes = b.d.take_name_notes();
    let g = geometry(&b.d, s);
    let now = g.constraints.iter().find(|r| r.0 == b.tangent).map(|r| r.1);
    let (a, c) = (b.curves[0], b.curves[1]);
    match now {
        Some(Tangent(..)) => {
            if !notes.iter().any(|n| n.contains(&format!("no longer names Point {}", b.point)) && n.ends_with("The curves stay tangent")) {
                return Err(format!("the person is not told: {notes:?}"));
            }
        }
        Some(TangentAt(..)) => return Err("a Tangent at a point stays with its point no longer held on both curves".into()),
        other => return Err(format!("the tangency became {other:?}")),
    }
    // One undo step gives the Tangent at the point back, held; redo the plain one.
    let after = b.d.to_json();
    if !b.d.undo() {
        return Err("no undo step".into());
    }
    let back = geometry(&b.d, s);
    if !back.constraints.iter().any(|&(k, c)| k == b.tangent && matches!(c, TangentAt(..))) {
        return Err("undo did not give the Tangent at the point back".into());
    }
    tangents_true(&b.d, s)?;
    let _ = before;
    b.d.redo();
    if b.d.to_json() != after {
        return Err("redo is not the edit".into());
    }
    if edit == Edit::UndoneAndRedone {
        b.d.undo();
        b.d.redo();
    }
    // One change of size.
    match change {
        Change::Diameter => b.d.sketch_set_dimension(s, b.size, 12.)?,
        Change::FarEndDragged => {
            let k = b.curves[1];
            let c = curve(&b.d, s, k).unwrap();
            let far = match c {
                Curve::Line { a, b: e } | Curve::Arc { start: a, end: e, .. } => {
                    let (pa, pe) = (xy(&b.d, s, a), xy(&b.d, s, e));
                    if (pa[0] - T[0]).hypot(pa[1] - T[1]) > (pe[0] - T[0]).hypot(pe[1] - T[1]) { a } else { e }
                }
                Curve::Circle { center, .. } => center,
            };
            let at = xy(&b.d, s, far);
            b.d.sketch_move_point(s, far, [at[0] + 1.5, at[1] + 2.])?;
        }
    }
    tangents_true(&b.d, s)?;
    // The freedoms a designer gets adding the plain Tangent by hand.
    let mut by_hand = Document::from_json(&b.d.to_json()).unwrap();
    by_hand.sketch_unconstrain(s, b.tangent);
    let added = by_hand.sketch_constrain(s, Tangent(a, c));
    let mine = b.d.sketch_state(s).unwrap();
    let theirs = by_hand.sketch_state(s).unwrap();
    if added.is_ok() && mine.freedom != theirs.freedom {
        return Err(format!("{} freedoms, {} with the plain Tangent added by hand", mine.freedom, theirs.freedom));
    }
    // Saved and reopened, the same bytes.
    let text = b.d.to_json();
    let reopened = Document::from_json(&text).map_err(|e| format!("reopen: {e}"))?;
    if reopened.to_json() != text || !reopened.open_notes().is_empty() {
        return Err(format!("reopened differently: {:?}", reopened.open_notes()));
    }
    let _ = b.round;
    Ok(())
}

#[test]
fn no_edit_leaves_a_tangent_at_a_point_whose_point_is_not_held_on_both_curves() {
    let holds = [Hold::End, Hold::PointOn, Hold::Coincident, Hold::Midpoint];
    let mut count = 0;
    let mut failed = Vec::new();
    for pair in PAIRS {
        for h0 in holds {
            for h1 in holds {
                if !possible(pair.0, h0) || !possible(pair.1, h1) {
                    continue;
                }
                for edit in [Edit::RelationDeleted, Edit::PointDeleted, Edit::TrimmedOffItsEnd, Edit::UndoneAndRedone] {
                    let applies = match edit {
                        Edit::RelationDeleted | Edit::UndoneAndRedone => h0 != Hold::End || h1 != Hold::End,
                        Edit::PointDeleted => h0 != Hold::End && h1 != Hold::End,
                        Edit::TrimmedOffItsEnd => h0 == Hold::End || h1 == Hold::End,
                    };
                    if !applies {
                        continue;
                    }
                    for change in [Change::Diameter, Change::FarEndDragged] {
                        count += 1;
                        if let Err(why) = cell(pair, [h0, h1], edit, change) {
                            failed.push(format!("{:?}+{:?} held {h0:?}/{h1:?}, {edit:?}, {change:?}: {why}", pair.0, pair.1));
                        }
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "{} of {count} cells failed:\n{}", failed.len(), failed.join("\n"));
}

/// A file read with a Tangent at a point that is not held (no released build writes one) is
/// read as the plain Tangent of the two curves, and the opening says so.
#[test]
fn a_file_with_an_unheld_tangent_at_a_point_opens_as_the_plain_tangent_with_a_note() {
    let mut b = build((K::Line, K::Circle), [Hold::End, Hold::PointOn]).unwrap();
    let held = b.d.to_json();
    // Write the Point on as a Fix of the point, as no build would: the point is then held on
    // the line only.
    let circle = b.curves[1];
    let saved = format!("\"type\": \"point_on\", \"point\": {}, \"curve\": {circle}", b.point);
    assert!(held.contains(&saved), "{held}");
    let cut = held.replace(&saved, &format!("\"type\": \"fix\", \"point\": {}", b.point));
    let opened = Document::from_json(&cut);
    let Ok(opened) = opened else { panic!("{:?}\n{cut}", opened.err()) };
    let notes = opened.open_notes().join("\n");
    assert!(notes.contains(&format!("no longer names Point {}: nothing holds Point {} on Circle 1 now. The curves stay tangent", b.point, b.point)), "{notes}");
    assert!(geometry(&opened, b.s).constraints.iter().any(|&(k, c)| k == b.tangent && matches!(c, Tangent(..))));
    tangents_true(&opened, b.s).unwrap();
    let _ = &mut b;
}
