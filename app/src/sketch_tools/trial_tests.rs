//! N-144's second rule as N-145 says it: a chain's direction is kept without a trial only where
//! the segment brings nothing but its join, its length and its direction; every other is tried.
//! The cells beside the case that broke the first wording (a tangent joint), each run both ways
//! (`square_tests::both_ways`), and the cost in counts: the inspections of a copy of the
//! document a chain's close asks (decision N-078: counts, never time).
use super::*;
use super::relations::{INSPECTIONS, TRY_EVERY_DIRECTION};
use super::square_tests::{both_ways, Built};
use solid_engine::{Constraint, Plane};
use solid_model::{Document, ItemId, LooseCurve, SketchDatum, SketchPoint, SketchTie};

/// One act of a chain drawn through the tool.
#[derive(Clone)]
enum Step {
    /// A click at a point, tied to these (as the window's `place_on` hands them).
    Click(P2, Vec<SketchTie>),
    /// A length typed with the pointer at a point.
    Typed(P2, &'static str),
    /// A three-point arc fixture for testing inferred tangencies.
    Arc,
}

#[derive(Clone, Copy)]
enum Close {
    Open,
    Return,
}

/// A sketch with two fixed lines: L1 from (10, -20) to (10, 20) and L2 from (8, 10) to (30, 10).
fn two_fixed_lines() -> (Document, ItemId, [u32; 2]) {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let l1 = doc.sketch_add_curve(id, LooseCurve::Line { a: SketchPoint::At([10., -20.]), b: SketchPoint::At([10., 20.]) }).unwrap();
    let l2 = doc.sketch_add_curve(id, LooseCurve::Line { a: SketchPoint::At([8., 10.]), b: SketchPoint::At([30., 10.]) }).unwrap();
    let g = doc.sketch_geometry(id).unwrap();
    let sk = crate::features::sketch(&doc, id).unwrap();
    let points: Vec<u32> = g.points.iter().filter(|(p, _)| !sk.is_datum_point(*p)).map(|(p, _)| *p).collect();
    for p in points { doc.sketch_constrain(id, Constraint::Fix(p)).unwrap(); }
    (doc, id, [l1, l2])
}

fn empty() -> (Document, ItemId, [u32; 2]) {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    (doc, id, [0, 0])
}

/// Draw `steps` from the origin and end the chain; what was built, and the inspections asked.
fn draw(setup: fn() -> (Document, ItemId, [u32; 2]), steps: &[Step], close: Close) -> (Built, usize) {
    let (mut doc, id, _) = setup();
    let before = doc.sketch_state(id).unwrap().freedom;
    let curves = doc.sketch_geometry(id).unwrap().curves.len();
    let mut d = Drawing::default();
    d.set_reach(8. / 3.29, false);
    let at = Placement { point: None, free: false };
    assert_eq!(d.place([0., 0.], 0.1, at), Effect::Preview);
    let mut effect = Effect::Preview;
    for step in steps {
        effect = match step.clone() {
            Step::Click(p, ties) => d.place_tied(p, 0.1, at, ties),
            Step::Typed(p, text) => {
                d.hover(p);
                d.typed(text)
            }
            Step::Arc => {
                d.three_point_arc();
                Effect::Preview
            }
        };
    }
    if effect == Effect::Preview {
        effect = match close {
            Close::Open => d.escape(),
            Close::Return => d.close(),
        };
    }
    let every = TRY_EVERY_DIRECTION.get();
    let (receipt, inspections) = closework::routed(&mut d, &mut doc, id, effect, move |d, doc, effect| {
        TRY_EVERY_DIRECTION.set(every);
        INSPECTIONS.set(0);
        (d.commit(doc, id, effect), INSPECTIONS.get())
    });
    let g = doc.sketch_geometry(id).unwrap();
    let relations = g.constraints.iter().map(|(_, c)| *c).filter(|c| matches!(c, Constraint::Horizontal(_) | Constraint::Vertical(_))).collect();
    let built = Built {
        receipt,
        relations,
        freedom: doc.sketch_state(id).unwrap().freedom,
        before,
        first_curve: g.curves.get(curves).map_or(0, |c| c.0),
        all: g.constraints.iter().map(|(_, c)| *c).collect(),
    };
    (built, inspections)
}

/// The line that leaves a held arc tangent, its far end free (the engineer's case, N-145): from
/// the origin a line to (10, 0) on the axis and L1; an arc to (10, 10), the crossing of L1 and
/// L2, through (15, 5), tangent to the line; then a line to the free point (0, 10), tangent to the
/// arc, level. The arc is held by its two ends and its tangency at the start, so the second
/// line's direction is held by its tangency: its Horizontal would hold nothing.
fn held_arc_then_tangent_line(l: [u32; 2]) -> Vec<Step> {
    vec![
        Step::Click([10., 0.], vec![SketchTie::Axis(SketchDatum::HorizontalAxis), SketchTie::Curve(l[0])]),
        Step::Arc,
        Step::Click([10., 10.], vec![SketchTie::Curve(l[0]), SketchTie::Curve(l[1])]),
        Step::Click([15., 5.], vec![]),
        Step::Click([0., 10.], vec![]),
    ]
}

fn ids() -> [u32; 2] {
    two_fixed_lines().2
}

#[test]
fn a_line_leaving_a_held_arc_tangent_gets_no_horizontal_and_keeps_its_tangent() {
    let (built, _) = draw(two_fixed_lines, &held_arc_then_tangent_line(ids()), Close::Open);
    // As on e6ddb809: Horizontal on the first line (curve 3) only; Tangent(3, 4) and Tangent(4,
    // 5) kept; one freedom left, the free end's place along its level line.
    assert_eq!(built.relations, [Constraint::Horizontal(3)], "{:?}", built.all);
    assert!(built.all.contains(&Constraint::Tangent(4, 5)), "{:?}", built.all);
    assert_eq!(built.freedom, 1);
    both_ways("the line that leaves a held arc tangent", || draw(two_fixed_lines, &held_arc_then_tangent_line(ids()), Close::Open).0).unwrap();
}

/// The cells beside it, both ways, each with what holds it by hand.
#[test]
fn the_cells_beside_a_tangent_joint_give_the_same_both_ways() {
    let s = (2f64).sqrt() / 2.;
    let cells: Vec<(&str, fn() -> (Document, ItemId, [u32; 2]), Vec<Step>, Close)> = vec![
        // The arc's shape not held (its end free): the tangency takes the arc's freedom, and the
        // line's Horizontal holds its own.
        ("a tangent line after a free arc", empty, vec![
            Step::Click([10., 0.], vec![]), Step::Arc, Step::Click([10., 20.], vec![]), Step::Click([20., 10.], vec![]),
            Step::Click([0., 20.], vec![]),
        ], Close::Open),
        ("a line that an arc follows tangent", empty, vec![
            Step::Click([10., 0.], vec![]), Step::Arc, Step::Click([20., 10.], vec![]), Step::Click([10. + 10. * s, 10. - 10. * s], vec![]),
        ], Close::Open),
        ("an arc between two typed lines", empty, vec![
            Step::Typed([6., 0.], "10"), Step::Arc, Step::Click([10., 20.], vec![]), Step::Click([20., 10.], vec![]),
            Step::Typed([4., 20.], "10"),
        ], Close::Open),
        ("a tangent line whose far end is tied", empty, vec![
            Step::Click([10., 0.], vec![]), Step::Arc, Step::Click([10., 20.], vec![]), Step::Click([20., 10.], vec![]),
            Step::Click([0., 20.], vec![SketchTie::Axis(SketchDatum::VerticalAxis)]),
        ], Close::Open),
        ("the same closed by Return", empty, vec![
            Step::Click([10., 0.], vec![]), Step::Arc, Step::Click([10., 20.], vec![]), Step::Click([20., 10.], vec![]),
            Step::Click([0., 20.], vec![]),
        ], Close::Return),
    ];
    let mut failures = Vec::new();
    for (name, setup, steps, close) in &cells {
        let (built, _) = draw(*setup, steps, *close);
        // By hand: every line here is level, and nothing else holds its direction: each gets its
        // Horizontal; the closing side of the closed cell (from (0, 20) to the origin) is
        // vertical and held by nothing but its own relation.
        let lines = steps.iter().filter(|s| !matches!(s, Step::Arc)).count() - 2 * steps.iter().filter(|s| matches!(s, Step::Arc)).count();
        let want_h = lines;
        let h = built.relations.iter().filter(|c| matches!(c, Constraint::Horizontal(_))).count();
        if h != want_h { failures.push(format!("{name}: {h} horizontal, by hand {want_h}: {:?}", built.all)); }
        failures.extend(both_ways(name, || draw(*setup, steps, *close).0).err());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A typed chain of `n` segments from the origin: up, then right and down in turn, and down once
/// more for an even count, so that it ends level with the origin and the side that closes it runs
/// along the axis under no segment. Returns the steps and the corner it ends at.
fn typed_chain(n: usize) -> (Vec<Step>, P2) {
    let m = (n - 1) / 2;
    let extra = n - 1 - 2 * m;
    let mut steps = vec![Step::Typed([0., 6.], leak(4 * (m + extra)))];
    let mut at = [0., 4. * (m + extra) as f64];
    for k in 0..n - 1 {
        let (to, pointer) = if k % 2 == 0 && k < 2 * m { ([at[0] + 4., at[1]], [at[0] + 6., at[1]]) } else { ([at[0], at[1] - 4.], [at[0], at[1] - 6.]) };
        steps.push(Step::Typed(pointer, "4"));
        at = to;
    }
    (steps, at)
}

fn leak(n: usize) -> &'static str {
    Box::leak(n.to_string().into_boxed_str())
}

/// The inspections a chain's close asks, with the rule and with every direction tried.
fn inspections(steps: &[Step], close: Close) -> (usize, usize, Built) {
    let (rule, n) = draw(empty, steps, close);
    TRY_EVERY_DIRECTION.with(|c| c.set(true));
    let (_, every) = draw(empty, steps, close);
    TRY_EVERY_DIRECTION.with(|c| c.set(false));
    (n, every, rule)
}

#[test]
fn a_typed_chain_asks_a_fixed_few_inspections_whatever_its_length() {
    let mut rows = Vec::new();
    for n in [5, 20, 40] {
        let (steps, end) = typed_chain(n);
        assert_eq!(end[1], 0., "{n}: {end:?}");
        // Closed by Return (the level side back to the origin), by a click on the first point, and
        // left open.
        let mut click = steps.clone();
        click.push(Step::Click([0., 0.], vec![]));
        for (how, steps, close) in [("Return", &steps, Close::Return), ("a click on the first point", &click, Close::Return), ("open", &steps, Close::Open)] {
            let (rule, every, built) = inspections(steps, close);
            let made = if how == "open" { built.receipt.starts_with("Kept as an open path") } else { built.receipt.starts_with("Outline added") };
            assert!(made, "{n}, {how}: {}", built.receipt);
            // Closed, the level side back to the origin is held horizontal and the last typed
            // length, the last step down, follows from it (N-157, ruling 1).
            let lengths = if how == "open" { n } else { n - 1 };
            assert_eq!(built.all.iter().filter(|c| matches!(c, Constraint::Length(..))).count(), lengths, "{n}, {how}: {:?}", built.all);
            assert_eq!(built.freedom, 0, "{n}, {how}: {}", built.receipt);
            rows.push((n, how, rule, every));
        }
    }
    // With the rule: the closing side alone is tried (the trial with none of it, and with it),
    // and its trade with the last length (N-157): 3 for a closed chain, none for an open one,
    // whatever the length. Every direction tried: one more than the directions, which grows
    // with the length, and the trade.
    for &(n, how, rule, every) in &rows {
        let want = if how == "open" { 0 } else { 3 };
        assert_eq!(rule, want, "{n} segments, {how}: {rows:?}");
        assert_eq!(every, n + if how == "open" { 1 } else { 3 }, "{n} segments, {how}: {rows:?}");
    }
}

/// A clicked chain with two arcs, each tangent to the lines on both sides: each of the three
/// tangent lines is tried, and the lines with no tangency are not. One more inspection for each
/// tangent line.
#[test]
fn a_clicked_chain_asks_one_more_inspection_for_each_tangent_line() {
    let s = (2f64).sqrt() / 2.;
    let steps = vec![
        Step::Click([10., 0.], vec![]),
        Step::Arc, Step::Click([20., 10.], vec![]), Step::Click([10. + 10. * s, 10. - 10. * s], vec![]),
        Step::Click([20., 20.], vec![]),
        Step::Arc, Step::Click([30., 30.], vec![]), Step::Click([30. - 10. * s, 20. + 10. * s], vec![]),
        Step::Click([40., 30.], vec![]),
        // Two lines with no tangency: across and up.
        Step::Click([40., 50.], vec![]),
        Step::Click([60., 50.], vec![]),
    ];
    let (rule, every, built) = inspections(&steps, Close::Open);
    assert_eq!(built.all.iter().filter(|c| matches!(c, Constraint::Tangent(..))).count(), 4, "{:?}", built.all);
    // Three tangent lines tried: the trial with none of them and once for each.
    assert_eq!(rule, 1 + 3);
    // Every direction tried: the five lines' directions.
    assert_eq!(every, 1 + 5);
    both_ways("a clicked chain with two arcs", || draw(empty, &steps, Close::Open).0).unwrap();
}

/// What one close commits, in counts: the whole edits solved (each trial's on a copy, and the
/// edit's own when it does not take a trial's copy), the closes that took a trial's copy, the
/// inspections, and the solver's settles; with the edit made again as before N-156, and as it is.
#[derive(Debug, PartialEq)]
struct CloseCost {
    edits: usize,
    taken: usize,
    inspections: usize,
    settles: usize,
    /// The most trial copies held at once.
    held: usize,
}

/// Make the drawing with `make` and commit it both ways (the edit made again, and the trial's
/// copy taken): the counts of each and the file each leaves, which must be the same bytes.
fn commit_both_ways(make: impl Fn() -> (Document, ItemId, Drawing, Effect)) -> ([CloseCost; 2], String, String) {
    use super::relations::{COUNTING, EDITS, HELD, SOLVE_AGAIN, TAKEN};
    let run = |again: bool| {
        let (mut doc, id, mut d, effect) = make();
        let (cost, receipt) = closework::routed(&mut d, &mut doc, id, effect, move |d, doc, effect| {
            SOLVE_AGAIN.with(|c| c.set(again));
            COUNTING.with(|c| c.set(true));
            for c in [&EDITS, &TAKEN, &INSPECTIONS, &HELD] { c.with(|c| c.set(0)); }
            solid_engine::solver_work::take();
            let receipt = d.commit(doc, id, effect);
            let settles = solid_engine::solver_work::take().settles;
            SOLVE_AGAIN.with(|c| c.set(false));
            COUNTING.with(|c| c.set(false));
            let cost = CloseCost {
                edits: EDITS.with(|c| c.get()), taken: TAKEN.with(|c| c.get()), inspections: INSPECTIONS.with(|c| c.get()), settles,
                held: HELD.with(|c| c.get()),
            };
            (cost, receipt)
        });
        (cost, receipt, doc.save_snapshot().into_document().to_json())
    };
    let (before, receipt_before, bytes_before) = run(true);
    let (now, receipt, bytes) = run(false);
    assert_eq!(receipt, receipt_before);
    assert!(bytes == bytes_before, "the close's file differs when the edit takes the trial's copy");
    ([before, now], receipt, bytes)
}

/// Review AF's chain (review-af-sketch9-6.md, item 8): 20 segments clicked square in the channel's
/// second sketch, a staircase, and Return. Its corners are the ones the reviewer's close stored.
fn the_reviewers_staircase() -> (Document, ItemId, Drawing, Effect) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let open = |path: &str| Document::from_json(&std::fs::read_to_string(root.join(path)).unwrap()).unwrap();
    let doc = open("docs/notes/2026-12-02/by-hand-5/channel.solid");
    let closed = open("docs/notes/2026-12-06/review-af-6-parts/channel-staircase-head.solid");
    let id = 3;
    let (was, now) = (doc.sketch_geometry(id).unwrap(), closed.sketch_geometry(id).unwrap());
    let at = |p: u32| now.points.iter().find(|r| r.0 == p).unwrap().1;
    let sides: Vec<(u32, u32)> = now.curves.iter().filter(|(c, _)| !was.curves.iter().any(|(k, _)| k == c))
        .map(|(_, c)| c.ends().unwrap()).collect();
    assert_eq!(sides.len(), 21);
    let mut d = Drawing::default();
    d.set_reach(8. / 3.29, false);
    let place = Placement { point: None, free: false };
    assert_eq!(d.place(at(sides[0].0), 0.1, place), Effect::Preview);
    for &(_, to) in &sides[..20] {
        assert_eq!(d.place_tied(at(to), 0.1, place, vec![]), Effect::Preview);
    }
    let effect = d.close();
    (doc, id, d, effect)
}

/// N-156: the reviewer's close was three whole edits of the channel's sketch, each about 6 s of
/// CPU: the trial with none of the directions it asks, the trial with the closing side's, and
/// the edit itself with the same relations as the second. The edit takes the second's copy: two
/// edits, the same file byte for byte, the same receipt.
#[test]
fn the_reviewers_close_in_the_channel_solves_its_edit_twice_not_three_times() {
    let ([before, now], receipt, _) = commit_both_ways(the_reviewers_staircase);
    assert_eq!(receipt, "Outline added: 11 horizontal, 10 vertical");
    assert_eq!(before, CloseCost { edits: 3, taken: 0, inspections: 2, settles: 3, held: 2 });
    assert_eq!(now, CloseCost { edits: 2, taken: 1, inspections: 2, settles: 2, held: 2 });
}

/// A close whose direction the typed lengths hold: the designer's stepped profile, whose closing
/// side along the axis is held by the steps. The direction is kept and the last step's length
/// left out (N-157, ruling 1): one trial more than `solver1` left (3 edits where it was 2), and
/// the edit takes the trade's copy.
#[test]
fn a_close_whose_direction_a_typed_length_holds_trades_it_in_one_more_trial() {
    let ([before, now], receipt, _) = commit_both_ways(the_designers_profile);
    assert_eq!(receipt, "Outline added: 4 horizontal, 4 vertical, 6 length dimension, 1 coincident with the origin. \
        The length of Line 7, 12 mm, follows from the close and was not added");
    assert_eq!(before, CloseCost { edits: 4, taken: 0, inspections: 3, settles: 4, held: 2 });
    assert_eq!(now, CloseCost { edits: 3, taken: 1, inspections: 3, settles: 3, held: 2 });
    // The designer's profile: area 1200 on the sketch, as by hand.
    let (mut doc, id, mut d, effect) = the_designers_profile();
    d.commit(&mut doc, id, effect);
    let Outline::Path { start, segments } = &doc.profile_of(id).unwrap().outlines[0] else { panic!() };
    let mut corners = vec![*start];
    corners.extend(segments.iter().map(|s| match *s { Segment::Line { to } | Segment::Arc { to, .. } => to }));
    let twice: f64 = corners.iter().zip(corners.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum();
    assert!((twice.abs() / 2. - 1200.).abs() < 1e-9, "{}", twice / 2.);
}

/// The designer's stepped profile (by-hand session 11): typed 10, 30, 5, 40, 3, 25, 12 from the
/// origin, square, and Return.
fn the_designers_profile() -> (Document, ItemId, Drawing, Effect) {
    let steps = [10., 30., 5., 40., 3., 25., 12.];
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let mut d = Drawing::default();
    d.set_reach(8. / 3.29, false);
    assert_eq!(d.place([0., 0.], 0.1, Placement { point: None, free: false }), Effect::Preview);
    let mut corner = [0., 0.];
    for (k, length) in steps.into_iter().enumerate() {
        let (dx, dy) = [(0., 1.), (1., 0.), (0., 1.), (1., 0.), (0., -1.), (1., 0.), (0., -1.)][k];
        d.hover([corner[0] + 6. * dx, corner[1] + 6. * dy]);
        assert_eq!(d.typed(leak(length as usize)), Effect::Preview);
        corner = [corner[0] + length * dx, corner[1] + length * dy];
    }
    d.hover([corner[0] - 6., corner[1]]);
    let effect = d.close();
    (doc, id, d, effect)
}

/// N-156, point 3: a chain that snaps to what is there at every corner asks every segment's
/// direction. A staircase of `n` segments whose every corner lands on one of a row of fixed
/// vertical lines, 10 apart: each level step's Horizontal takes a freedom and is kept; each
/// rising step's Vertical is held by its two ends on one line and is dropped (the receipt is the
/// open path's, which names no relation). Before: a trial
/// with none and one for each of the n directions, and the edit again: n + 2 edits. Now the edit
/// takes the last trial that holds what it stores: n + 1. Two trial copies are held at once
/// whatever n is: the last one kept and the one being asked (review Z, finding 4: every copy was
/// held until the take, n + 1 of them).
#[test]
fn a_chain_that_snaps_at_every_corner_solves_one_edit_for_each_segment_and_one() {
    for n in [4usize, 20] {
        let ([before, now], receipt, _) = commit_both_ways(|| snapping_staircase(n));
        assert_eq!(receipt, "Kept as an open path. An outline must be closed to extrude", "{n}");
        let (mut doc, id, mut d, effect) = snapping_staircase(n);
        closework::routed(&mut d, &mut doc, id, effect, move |d, doc, effect| d.commit(doc, id, effect));
        let g = doc.sketch_geometry(id).unwrap();
        let count = |f: fn(&Constraint) -> bool| g.constraints.iter().filter(|(_, c)| f(c)).count();
        assert_eq!(count(|c| matches!(c, Constraint::Horizontal(_))), n / 2, "{n}: {:?}", g.constraints);
        assert_eq!(count(|c| matches!(c, Constraint::Vertical(_))), 0, "{n}: {:?}", g.constraints);
        // Each edit here settles twice (held, then free: N-119's second stage).
        assert_eq!(before, CloseCost { edits: n + 2, taken: 0, inspections: n + 1, settles: 2 * (n + 2), held: 2 }, "{n}");
        assert_eq!(now, CloseCost { edits: n + 1, taken: 1, inspections: n + 1, settles: 2 * (n + 1), held: 2 }, "{n}");
    }
}

/// `n` segments from the origin, level and rising in turn, every corner on one of a row of
/// fixed vertical lines 10 apart, left open.
fn snapping_staircase(n: usize) -> (Document, ItemId, Drawing, Effect) {
    {
        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        let lines: Vec<u32> = (0..=n / 2).map(|k| {
            let x = 10. * k as f64;
            doc.sketch_add_curve(id, LooseCurve::Line { a: SketchPoint::At([x, -50.]), b: SketchPoint::At([x, 300.]) }).unwrap()
        }).collect();
        let g = doc.sketch_geometry(id).unwrap();
        let sk = crate::features::sketch(&doc, id).unwrap();
        let points: Vec<u32> = g.points.iter().filter(|(p, _)| !sk.is_datum_point(*p)).map(|(p, _)| *p).collect();
        for p in points { doc.sketch_constrain(id, Constraint::Fix(p)).unwrap(); }
        let mut d = Drawing::default();
        d.set_reach(8. / 3.29, false);
        let place = Placement { point: None, free: false };
        assert_eq!(d.place_tied([0., 0.], 0.1, place, vec![SketchTie::Curve(lines[0])]), Effect::Preview);
        let mut at = [0., 0.];
        for k in 0..n {
            at = if k % 2 == 0 { [at[0] + 10., at[1]] } else { [at[0], at[1] + 10.] };
            let line = lines[(at[0] / 10.) as usize];
            assert_eq!(d.place_tied(at, 0.1, place, vec![SketchTie::Curve(line)]), Effect::Preview, "{n}: corner {k}");
        }
        let effect = d.escape();
        (doc, id, d, effect)
    }
}
