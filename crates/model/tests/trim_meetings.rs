//! Trim cuts wherever two curves meet, and keeps what is still true (trim2).
//!
//! The designer's lever, a slot and a belt, each trimmed from full circles and lines, as real
//! documents with their areas against the closed forms before and after a change of size; and
//! a table generated from the lists of curves clicked, meetings on each side and cutting
//! curves, asserting on what was built.
use solid_engine::{sketch_mesh, Constraint, Constraint::*, Curve, Outline, Plane, Segment, P2};
use solid_model::{Document, ItemId};
use std::f64::consts::PI;

#[path = "trim_meetings/trim_table.rs"]
mod trim_table;
#[path = "trim_meetings/review_t.rs"]
mod review_t;
#[path = "trim_meetings/holds_table.rs"]
mod holds_table;
#[path = "trim_meetings/fates_table.rs"]
mod fates_table;
#[path = "trim_meetings/neighbours.rs"]
mod neighbours;

/// How many Trims the invariant below has checked, over every Trim of every table.
pub(crate) static MOVED_CHECKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Trim, and hold the invariant of rulings 2 and 3 of the fourth round on the SAVED document:
/// after the cut, every relation either was in the sketch before (the same id, the same
/// relation), or names a piece of the curve that was cut, or ties a new end of it to a curve it
/// was cut against; and every curve the trim did not cut is the same curve on the same points.
/// Every Trim of these tables passes here.
pub(crate) fn checked_trim(d: &mut Document, s: ItemId, k: u32, at: P2) -> Result<String, String> {
    let old = geometry(d, s);
    let answer = d.sketch_trim(s, k, at);
    if answer.is_err() {
        return answer;
    }
    let saved = Document::from_json(&d.to_json()).map_err(|e| format!("reopen: {e}"))?;
    let now = geometry(&saved, s);
    let existed = |c: u32| old.curves.iter().any(|r| r.0 == c);
    // The pieces of the curve that was cut: its id, if a piece kept it, and every new curve.
    let pieces: Vec<u32> = now.curves.iter().map(|r| r.0).filter(|&c| c == k || !existed(c)).collect();
    let piece_ends: Vec<u32> = now.curves.iter().filter(|r| pieces.contains(&r.0)).filter_map(|r| r.1.ends()).flat_map(|(a, b)| [a, b]).collect();
    for &(id, c) in &now.constraints {
        if old.constraints.contains(&(id, c)) {
            continue;
        }
        let (points, curves) = c.operands();
        let names_piece = curves.iter().any(|c| pieces.contains(c));
        let ties_new_end = matches!(c, PointOn(..) | ArcContact(..))
            && points.iter().all(|p| piece_ends.contains(p))
            && curves.iter().all(|&c| existed(c) && c != k);
        if !names_piece && !ties_new_end {
            return Err(format!("invariant: relation {id} {c:?} after the cut was not there before, names no piece of the curve cut and ties no new end to its cutter"));
        }
    }
    // The same curve on the same points: a line or arc may be stored the other way round, and
    // a circle's radius is solved, not named.
    let points = |c: Curve| -> (u8, Vec<u32>) {
        match c {
            Curve::Line { a, b } => (0, { let mut v = vec![a, b]; v.sort(); v }),
            Curve::Circle { center, .. } => (1, vec![center]),
            Curve::Arc { center, start, end, .. } => (2, { let mut v = vec![start, end]; v.sort(); v.insert(0, center); v }),
        }
    };
    for &(id, c) in &old.curves {
        if id == k {
            continue;
        }
        match now.curves.iter().find(|r| r.0 == id) {
            Some(r) if points(r.1) == points(c) => {}
            other => return Err(format!("invariant: Curve {id}, which was not cut, was {c:?} and is {:?}", other.map(|r| r.1))),
        }
    }
    MOVED_CHECKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    answer
}

pub(crate) fn part() -> (Document, ItemId) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    (d, s)
}
pub(crate) fn geometry(d: &Document, s: ItemId) -> solid_engine::SketchGeometry {
    d.sketch_geometry(s).unwrap()
}
pub(crate) fn curve(d: &Document, s: ItemId, c: u32) -> Option<Curve> {
    geometry(d, s).curves.into_iter().find(|(id, _)| *id == c).map(|(_, c)| c)
}
pub(crate) fn xy(d: &Document, s: ItemId, p: u32) -> P2 {
    geometry(d, s).points.into_iter().find(|(id, _)| *id == p).unwrap().1
}
pub(crate) fn circle(d: &mut Document, s: ItemId, center: P2, radius: f64) -> u32 {
    let id = d.try_sketch_add(s, Outline::Circle { center, radius }).unwrap();
    let solid_model::Kind::Sketch(sk) = &d.item(s).unwrap().kind else { panic!() };
    sk.outlines.iter().find(|(k, _)| *k == id).unwrap().1[0]
}
pub(crate) fn line(d: &mut Document, s: ItemId, a: P2, b: P2) -> u32 {
    d.sketch_add_path(s, a, &[Segment::Line { to: b }], &[]).unwrap()[0]
}
pub(crate) fn centre(d: &Document, s: ItemId, c: u32) -> u32 {
    match curve(d, s, c).unwrap() {
        Curve::Circle { center, .. } | Curve::Arc { center, .. } => center,
        _ => panic!("not round"),
    }
}
pub(crate) fn ends(d: &Document, s: ItemId, c: u32) -> (u32, u32) {
    curve(d, s, c).unwrap().ends().unwrap()
}
pub(crate) fn relations(d: &Document, s: ItemId) -> Vec<Constraint> {
    geometry(d, s).constraints.into_iter().map(|(_, c)| c).collect()
}
pub(crate) fn freedom(d: &Document, s: ItemId) -> usize {
    let state = d.sketch_state(s).unwrap();
    assert!(state.redundant.is_empty(), "redundant relations {:?}", state.redundant);
    state.freedom
}
/// The closed outlines and their area, as the window shows them.
pub(crate) fn outlines(d: &Document, s: ItemId) -> (usize, f64) {
    let profile = d.profile_of(s).unwrap();
    let n = profile.outlines.len();
    (n, sketch_mesh(&profile, Plane::Xy).unwrap().area)
}
fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} vs {b}");
}
fn roundtrip(d: &Document) {
    let opened = Document::from_json(&d.to_json()).unwrap();
    assert_eq!(opened.to_json(), d.to_json());
}

/// The outline round two circles and their two outer tangents: two trapezoids between the
/// tangent points and the centres, and the two sectors outside them.
fn belt_area(r1: f64, r2: f64, d: f64) -> f64 {
    let a = ((r1 - r2) / d).asin();
    (r1 + r2) * (d * d - (r1 - r2).powi(2)).sqrt() + r1 * r1 * (PI + 2. * a) / 2. + r2 * r2 * (PI - 2. * a) / 2.
}

#[test]
fn the_closed_forms_agree_with_the_designer_and_with_a_slot() {
    // The designer's lever: Ø30 and Ø20, 80 apart, 2514.4163 mm2 by hand.
    near(belt_area(15., 10., 80.), 2514.4163, 5e-5);
    // Equal circles: a rectangle and a whole circle.
    near(belt_area(6., 6., 40.), 2. * 6. * 40. + PI * 36., 1e-9);
    // Second way: the polygon of the tangent points and the centres by the shoelace formula,
    // plus the two sectors.
    let (r1, r2, d) = (15_f64, 10_f64, 80_f64);
    let a = ((r1 - r2) / d).asin();
    let n = [a.sin(), a.cos()]; // unit normal from each centre to its upper tangent point
    let poly = [[0., 0.], [d, 0.], [d + r2 * n[0], r2 * n[1]], [r1 * n[0], r1 * n[1]]];
    let shoelace: f64 = (0..4).map(|i| { let (p, q) = (poly[i], poly[(i + 1) % 4]); p[0] * q[1] - q[0] * p[1] }).sum::<f64>() / 2.;
    let sectors = r1 * r1 * (PI / 2. + a) + r2 * r2 * (PI / 2. - a);
    near(2. * shoelace.abs() + sectors, belt_area(r1, r2, d), 1e-9);
}

struct Lever {
    d: Document,
    s: ItemId,
    big: u32,
    small: u32,
    big_size: u32,
    distance: u32,
    receipts: Vec<String>,
}

/// The lever as the designer drew it: two circles, lines clicked onto them (a point on a
/// circle), Tangent four times, the distance between the centres; then Trim of the two inner
/// pieces of the circles.
fn lever() -> Lever {
    let (mut d, s) = part();
    let big = circle(&mut d, s, [0., 0.], 15.);
    let small = circle(&mut d, s, [80., 0.], 10.);
    let (c1, c2) = (centre(&d, s, big), centre(&d, s, small));
    let top = line(&mut d, s, [1., 14.9], [80.6, 9.9]);
    let bottom = line(&mut d, s, [1., -14.9], [80.6, -9.9]);
    let (t1, t2) = ends(&d, s, top);
    let (b1, b2) = ends(&d, s, bottom);
    d.sketch_constrain_many(s, &[Fix(c1), HorizontalPoints(c1, c2)]).unwrap();
    let big_size = d.sketch_constrain(s, Diameter(big, 30.)).unwrap();
    d.sketch_constrain(s, Diameter(small, 20.)).unwrap();
    let distance = d.sketch_constrain(s, Distance(c1, c2, 80.)).unwrap();
    for (p, c) in [(t1, big), (t2, small), (b1, big), (b2, small)] {
        d.sketch_constrain(s, PointOn(p, c)).unwrap();
    }
    for (l, c) in [(top, big), (top, small), (bottom, big), (bottom, small)] {
        d.sketch_constrain(s, Tangent(l, c)).unwrap();
    }
    assert_eq!(freedom(&d, s), 0);
    assert_eq!(outlines(&d, s).0, 2, "two circles before the trim");
    let mut receipts = Vec::new();
    receipts.push(checked_trim(&mut d, s, big, [15., 0.]).unwrap());
    receipts.push(checked_trim(&mut d, s, small, [70., 0.]).unwrap());
    Lever { d, s, big, small, big_size, distance, receipts }
}

fn tangents(d: &Document, s: ItemId) -> usize {
    relations(d, s).iter().filter(|c| matches!(c, Tangent(..) | TangentAt(..))).count()
}

#[test]
fn the_designers_lever_trims_at_the_tangent_points_into_one_outline_that_stays_tangent() {
    let Lever { mut d, s, big, small, big_size, distance, receipts } = lever();
    assert_eq!(
        receipts[0],
        "Trimmed Circle 1 between Line 2 and Line 1. Removed Point on: Point 3, Circle 1 (Point 3 is now an end of the piece it lay on, which holds it there); Point on: Point 5, Circle 1 (Point 5 is now an end of the piece it lay on, which holds it there)."
    );
    assert!(receipts[1].starts_with("Trimmed Circle 2 between Line 1 and Line 2."), "{}", receipts[1]);
    assert!(matches!(curve(&d, s, big), Some(Curve::Arc { .. })) && matches!(curve(&d, s, small), Some(Curve::Arc { .. })));
    assert_eq!(tangents(&d, s), 4, "every Tangent stays");
    let diameters: Vec<_> = relations(&d, s).into_iter().filter_map(|c| match c { Diameter(k, v) => Some((k, v)), _ => None }).collect();
    assert_eq!(diameters, [(big, 30.), (small, 20.)], "a diameter stays a diameter");
    assert!(!relations(&d, s).iter().any(|c| matches!(c, Radius(..))));
    assert_eq!(freedom(&d, s), 0);
    let (n, area) = outlines(&d, s);
    assert_eq!(n, 1, "one closed outline");
    near(area, belt_area(15., 10., 80.), 1e-6);
    near(area, 2514.4163, 5e-5);
    roundtrip(&d);
    // The change of distance, then of size: the centres 100 apart (3013.634 mm2), then the big
    // boss Ø36 (3474.982 mm2).
    d.sketch_set_dimension(s, distance, 100.).unwrap();
    assert_eq!(tangents(&d, s), 4);
    let (n, area) = outlines(&d, s);
    assert_eq!(n, 1, "one closed outline at 100 apart");
    near(area, belt_area(15., 10., 100.), 1e-6);
    near(area, 3013.6345, 5e-5);
    d.sketch_set_dimension(s, big_size, 36.).unwrap();
    assert_eq!(tangents(&d, s), 4);
    assert_eq!(freedom(&d, s), 0);
    let (n, area) = outlines(&d, s);
    assert_eq!(n, 1, "still one closed outline");
    near(area, belt_area(18., 10., 100.), 1e-6);
    near(area, 3474.9824, 5e-5);
    // Every tangent point is a shared end of an arc and a line, on the arc's circle.
    let g = geometry(&d, s);
    for (_, c) in &g.curves {
        if let Curve::Line { a, b } = *c {
            for p in [a, b] {
                assert!(g.curves.iter().any(|(_, k)| matches!(k, Curve::Arc { start, end, .. } if *start == p || *end == p)), "end {p} is tied");
            }
        }
    }
    roundtrip(&d);
    let f = d.extrude(s, 10.).unwrap();
    near(d.volume_of(f).unwrap(), 10. * belt_area(18., 10., 100.), 1e-4);
    near(d.volume_of(f).unwrap(), 34_749.824, 5e-4);
}

/// Two circles and two long lines over them, tangent to both, trimmed to a closed outline:
/// the circles' inner pieces first (at the touch points in the middle of the lines), then
/// the four overhangs of the lines.
fn tangent_outline(r1: f64, r2: f64, dist: f64) -> (Document, ItemId, u32, u32, Vec<String>) {
    let (mut d, s) = part();
    let big = circle(&mut d, s, [0., 0.], r1);
    let small = circle(&mut d, s, [dist, 0.], r2);
    let (c1, c2) = (centre(&d, s, big), centre(&d, s, small));
    let a = ((r1 - r2) / dist).asin();
    let mut lines = Vec::new();
    for side in [1., -1.] {
        let n = [a.sin(), side * a.cos()];
        let (p, q) = ([r1 * n[0], r1 * n[1]], [dist + r2 * n[0], r2 * n[1]]);
        let u = [(q[0] - p[0]) / dist, (q[1] - p[1]) / dist];
        let over = |o: P2, k: f64| [o[0] + u[0] * k, o[1] + u[1] * k];
        lines.push(line(&mut d, s, over(p, -0.4 * dist), over(q, 0.4 * dist)));
    }
    d.sketch_constrain_many(s, &[Fix(c1), HorizontalPoints(c1, c2)]).unwrap();
    let size = d.sketch_constrain(s, Diameter(big, 2. * r1)).unwrap();
    d.sketch_constrain(s, Diameter(small, 2. * r2)).unwrap();
    let distance = d.sketch_constrain(s, Distance(c1, c2, dist)).unwrap();
    for &l in &lines {
        d.sketch_constrain_many(s, &[Tangent(l, big), Tangent(l, small)]).unwrap();
    }
    let mut receipts = Vec::new();
    receipts.push(checked_trim(&mut d, s, big, [r1, 0.]).unwrap());
    receipts.push(checked_trim(&mut d, s, small, [dist - r2, 0.]).unwrap());
    // The overhangs: past the big circle on the left, past the small one on the right.
    for side in [1., -1.] {
        for x in [-0.3 * dist, 1.3 * dist] {
            let g = geometry(&d, s);
            let (id, at) = g
                .curves
                .iter()
                .filter_map(|&(id, c)| match c {
                    Curve::Line { a, b } => {
                        let (a, b) = (xy(&d, s, a), xy(&d, s, b));
                        let t = (x - a[0]) / (b[0] - a[0]);
                        (0. ..=1.).contains(&t).then(|| (id, [x, a[1] + t * (b[1] - a[1])]))
                    }
                    _ => None,
                })
                .find(|(_, at)| at[1] * side > 0.)
                .unwrap();
            receipts.push(checked_trim(&mut d, s, id, at).unwrap());
        }
    }
    (d, s, size, distance, receipts)
}

fn check_tangent_outline(r1: f64, r2: f64, dist: f64, grown: f64, apart: f64) {
    let (mut d, s, size, distance, receipts) = tangent_outline(r1, r2, dist);
    assert_eq!(receipts.len(), 6, "{receipts:?}");
    for r in &receipts {
        assert!(!r.contains("Tangent"), "no Tangent removed: {r}");
    }
    assert_eq!(tangents(&d, s), 4, "{receipts:?}");
    let curves = geometry(&d, s).curves;
    assert_eq!(curves.len(), 4, "two arcs and two lines: {curves:?}");
    assert_eq!(freedom(&d, s), 0);
    let (n, area) = outlines(&d, s);
    assert_eq!(n, 1);
    near(area, belt_area(r1, r2, dist), 1e-6);
    roundtrip(&d);
    d.sketch_set_dimension(s, size, 2. * grown).unwrap();
    d.sketch_set_dimension(s, distance, apart).unwrap();
    assert_eq!(tangents(&d, s), 4);
    assert_eq!(freedom(&d, s), 0);
    let (n, area) = outlines(&d, s);
    assert_eq!(n, 1);
    near(area, belt_area(grown, r2, apart), 1e-6);
    roundtrip(&d);
    let f = d.extrude(s, 5.).unwrap();
    near(d.volume_of(f).unwrap(), 5. * belt_area(grown, r2, apart), 1e-4);
}

#[test]
fn a_slot_trimmed_from_two_circles_and_two_lines_keeps_its_tangents_through_a_change() {
    // Two arcs R6 40 apart; then R8 and 50 apart (the other arc is no longer equal).
    check_tangent_outline(6., 6., 40., 8., 50.);
}

#[test]
fn a_belt_round_two_unequal_circles_keeps_its_tangents_through_a_change() {
    check_tangent_outline(20., 8., 60., 24., 75.);
}
