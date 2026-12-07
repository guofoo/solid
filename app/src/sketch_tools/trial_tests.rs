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
    /// The Arc key.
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
                d.arc();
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
    INSPECTIONS.with(|c| c.set(0));
    let receipt = d.commit(&mut doc, id, effect);
    let inspections = INSPECTIONS.with(|c| c.get());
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
            assert_eq!(built.all.iter().filter(|c| matches!(c, Constraint::Length(..))).count(), n, "{n}, {how}: {:?}", built.all);
            assert_eq!(built.freedom, 0, "{n}, {how}: {}", built.receipt);
            rows.push((n, how, rule, every));
        }
    }
    // With the rule: the closing side alone is tried (the trial with none of it, and with it): 2
    // for a closed chain, none for an open one, whatever the length. Every direction tried: one
    // more than the directions, which grows with the length.
    for &(n, how, rule, every) in &rows {
        let want = if how == "open" { 0 } else { 2 };
        assert_eq!(rule, want, "{n} segments, {how}: {rows:?}");
        assert_eq!(every, n + if how == "open" { 1 } else { 2 }, "{n} segments, {how}: {rows:?}");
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
