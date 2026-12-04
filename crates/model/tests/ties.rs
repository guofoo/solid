//! Which curves a point placed at a place is tied to, decided by the document (N-093, N-095),
//! and the relation that ties it: review I's findings 3, 4 and 5 and their neighbours.
use solid_engine::{Constraint, Plane, P2};
use solid_model::{Document, DrawRelation, ItemId, LooseCurve, PlacedOn, SketchDatum, SketchPoint::At, SketchTie};

fn sketch() -> (Document, ItemId) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    (d, s)
}

fn line(d: &mut Document, s: ItemId, a: P2, b: P2) -> u32 {
    d.sketch_add_curve(s, LooseCurve::Line { a: At(a), b: At(b) }).unwrap()
}

fn place(d: &Document, s: ItemId, pointer: P2, grid: P2, reach: f64) -> Option<PlacedOn> {
    d.sketch_place_on(s, None, pointer, grid, reach, None)
}

fn near(a: P2, b: P2, tolerance: f64) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) <= tolerance
}

fn curves(ties: &[SketchTie]) -> Vec<u32> {
    let mut v: Vec<_> = ties.iter().filter_map(|t| match t { SketchTie::Curve(c) => Some(*c), _ => None }).collect();
    v.sort();
    v
}

/// A Point placed with these ties, as the window's Point tool commits it.
fn point_with(d: &mut Document, s: ItemId, on: &PlacedOn) -> u32 {
    let relations: Vec<_> = on.ties.iter().filter_map(|t| t.relation(0)).collect();
    d.sketch_add_point(s, on.at, &relations).unwrap()
}

fn position(d: &Document, s: ItemId, p: u32) -> P2 {
    d.sketch_geometry(s).unwrap().points.iter().find(|(k, _)| *k == p).unwrap().1
}

#[test]
fn a_sketch_axis_takes_a_point_only_where_the_grid_puts_it_on_the_axis() {
    let (d, s) = sketch();
    // A grid place one beside the axis stays where it is, untied, though the pointer is near.
    assert_eq!(place(&d, s, [-0.6, 12.2], [-1., 12.], 1.), None);
    let on = place(&d, s, [0.3, 12.2], [0., 12.], 1.).unwrap();
    assert_eq!((on.at, on.ties), ([0., 12.], vec![SketchTie::Axis(SketchDatum::VerticalAxis)]));
}

#[test]
fn a_click_beside_a_curve_lands_on_it_where_the_grid_put_it_across() {
    let (mut d, s) = sketch();
    let l = line(&mut d, s, [0., 3.5], [10., 3.5]);
    let on = place(&d, s, [4.2, 3.8], [4., 4.], 1.).unwrap();
    assert_eq!((on.at, on.ties), ([4., 3.5], vec![SketchTie::Curve(l)]));
    assert_eq!(place(&d, s, [4.2, 5.8], [4., 6.], 1.), None);
}

/// Finding 4: a click at a crossing off the grid goes to the crossing and is tied to both;
/// moving one line takes the point with it.
#[test]
fn a_click_at_a_crossing_off_the_grid_is_tied_to_both_lines() {
    let (mut d, s) = sketch();
    let h = line(&mut d, s, [2., 10.3], [20., 10.3]);
    let v = line(&mut d, s, [8.3, 2.], [8.3, 20.]);
    let on = place(&d, s, [8.3, 10.3], [8., 10.], 1.).unwrap();
    assert!(near(on.at, [8.3, 10.3], 1e-12), "{:?}", on.at);
    assert_eq!(curves(&on.ties), [h, v]);
    let p = point_with(&mut d, s, &on);
    // An end of the vertical moves 2 mm: the point stays on both lines.
    let g = d.sketch_geometry(s).unwrap();
    let (a, _) = g.curves.iter().find(|(k, _)| *k == v).unwrap().1.ends().unwrap();
    d.sketch_move_point(s, a, [10.3, 2.]).unwrap();
    let at = position(&d, s, p);
    let g = d.sketch_geometry(s).unwrap();
    for l in [h, v] {
        let (a, b) = g.curves.iter().find(|(k, _)| *k == l).unwrap().1.ends().unwrap();
        let [pa, pb] = [a, b].map(|k| position(&d, s, k));
        let side = ((pb[0] - pa[0]) * (at[1] - pa[1]) - (pb[1] - pa[1]) * (at[0] - pa[0])) / (pb[0] - pa[0]).hypot(pb[1] - pa[1]);
        assert!(side.abs() < 1e-6, "the point stays on Line {l}: {at:?}");
    }
    // On the grid the crossing is the grid's own place, and both are tied there too.
    let (mut d, s) = sketch();
    line(&mut d, s, [2., 10.], [20., 10.]);
    line(&mut d, s, [8., 2.], [8., 20.]);
    let on = place(&d, s, [8.2, 10.3], [8., 10.], 1.).unwrap();
    assert_eq!((on.at, on.ties.len()), ([8., 10.], 2));
}

/// Neighbours: three lines through one point; a line crossing an arc; an arc's end on a line.
#[test]
fn three_lines_through_a_point_a_line_across_an_arc_and_an_arc_ending_on_a_line() {
    let (mut d, s) = sketch();
    let ls = [line(&mut d, s, [0., 0.], [10., 10.]), line(&mut d, s, [0., 10.], [10., 0.]), line(&mut d, s, [5., 0.], [5., 10.])];
    let on = place(&d, s, [5.2, 4.9], [5., 5.], 1.).unwrap();
    assert_eq!((on.at, curves(&on.ties)), ([5., 5.], ls.to_vec()));

    let (mut d, s) = sketch();
    let arc = d.sketch_add_curve(s, LooseCurve::Arc { center: At([0., 0.]), start: At([10., 0.]), end: At([0., 10.]), clockwise: false }).unwrap();
    let l = line(&mut d, s, [0., 6.], [12., 6.]);
    let on = place(&d, s, [8.1, 6.1], [8., 6.], 1.).unwrap();
    assert!(near(on.at, [8., 6.], 1e-9), "{:?}", on.at);
    assert_eq!(curves(&on.ties), [arc, l]);

    // The arc's end (10, 0) on a line through it: a click there is on the end, a point of the
    // sketch, which wins over the curves through it (N-095: the status names the point).
    line(&mut d, s, [10., -5.], [10., 5.]);
    let end = d.sketch_geometry(s).unwrap().points.iter().find(|(_, p)| *p == [10., 0.]).unwrap().0;
    let on = place(&d, s, [10.3, 0.2], [10., 0.], 1.).unwrap();
    assert_eq!((on.at, on.ties), ([10., 0.], vec![SketchTie::Point(end)]));
}

/// Finding 5: two parallel lines 0.0008 mm apart are not a crossing, near the origin or a
/// million millimetres from it; the point is tied to the nearer only.
#[test]
fn parallel_lines_are_not_a_crossing_at_any_distance_from_the_origin() {
    for x in [10., 1_000_000.] {
        let (mut d, s) = sketch();
        let first = line(&mut d, s, [x - 8., 10.], [x + 8., 10.]);
        line(&mut d, s, [x - 8., 10.0008], [x + 8., 10.0008]);
        let on = place(&d, s, [x, 10.], [x, 10.], 1.).unwrap();
        assert_eq!(on.ties, [SketchTie::Curve(first)], "at x = {x}");
        let p = point_with(&mut d, s, &on);
        let g = d.sketch_geometry(s).unwrap();
        assert!(g.points.iter().filter(|(k, _)| *k != p).all(|(_, at)| at[1] == 10. || at[1] == 10.0008), "{:?}", g.points);
    }
}

/// A tie a million millimetres out and a thousandth of a millimetre from the origin.
#[test]
fn a_tie_far_from_the_origin_and_very_near_it() {
    for (x, reach) in [(1_000_000., 1.), (0.001, 0.0001)] {
        let (mut d, s) = sketch();
        // Long enough that its ends are out of reach: the click is on the line itself.
        let l = line(&mut d, s, [x - 100. * reach, x], [x + 100. * reach, x]);
        let pointer = [x + 0.002, x + reach / 4.];
        let on = place(&d, s, pointer, pointer, reach).unwrap();
        assert_eq!(on.ties, [SketchTie::Curve(l)], "at {x}");
        assert!(near(on.at, [x + 0.002, x], reach * 1e-6), "{:?}", on.at);
        let p = point_with(&mut d, s, &on);
        assert!(d.sketch_geometry(s).unwrap().constraints.iter().any(|(_, c)| *c == Constraint::PointOn(p, l)));
    }
}

/// Finding 3 and the review's test 4: a point placed on a drawn arc (or a circle) is held on
/// it: through a drag, a radius edit, Undo and Redo, and a file saved and opened.
#[test]
fn a_point_on_an_arc_or_a_circle_is_held_on_it() {
    for circle in [false, true] {
        let (mut d, s) = sketch();
        let curve = if circle {
            d.sketch_add_curve(s, LooseCurve::Circle { center: At([10., 10.]), radius: 5. }).unwrap()
        } else {
            d.sketch_add_curve(s, LooseCurve::Arc { center: At([10., 10.]), start: At([15., 10.]), end: At([10., 15.]), clockwise: false }).unwrap()
        };
        let pointer = [10. + 5. * 0.6, 10. + 5. * 0.8 + 0.2];
        let on = place(&d, s, pointer, [13., 14.], 1.).unwrap();
        assert_eq!(on.ties, [SketchTie::Curve(curve)]);
        let p = point_with(&mut d, s, &on);
        let saved = d.sketch_geometry(s).unwrap();
        assert!(saved.constraints.iter().any(|(_, c)| *c == Constraint::PointOn(p, curve)), "{circle}: {:?}", saved.constraints);
        let on_curve = |d: &Document| {
            let g = d.sketch_geometry(s).unwrap();
            let c = g.curves.iter().find(|(k, _)| *k == curve).unwrap().1;
            let centre = position(d, s, c.center().unwrap());
            let radius = match c { solid_engine::Curve::Circle { radius, .. } => radius,
                solid_engine::Curve::Arc { start, .. } => { let a = position(d, s, start); (a[0] - centre[0]).hypot(a[1] - centre[1]) }
                _ => unreachable!() };
            let at = position(d, s, p);
            ((at[0] - centre[0]).hypot(at[1] - centre[1]) - radius).abs()
        };
        // A drag toward (19, 19) slides it round, never off.
        let _ = d.sketch_move_point(s, p, [19., 19.]);
        assert!(on_curve(&d) < 1e-6, "{circle}: {}", on_curve(&d));
        // A radius edit takes it with the curve.
        let r = d.sketch_constrain(s, if circle { Constraint::Diameter(curve, 10.) } else { Constraint::Radius(curve, 5.) }).unwrap();
        d.sketch_set_dimension(s, r, if circle { 14. } else { 7. }).unwrap();
        assert!(on_curve(&d) < 1e-6, "{circle} after the radius: {}", on_curve(&d));
        let edited = d.sketch_geometry(s);
        assert!(d.undo());
        assert!(on_curve(&d) < 1e-6);
        assert!(d.redo());
        assert_eq!(d.sketch_geometry(s), edited);
        let reopened = Document::from_json(&d.to_json()).unwrap();
        assert_eq!(reopened.sketch_geometry(s), edited);
    }
}

/// A relation the tool asks for and the sketch cannot make is said, not dropped in silence;
/// one that adds nothing is left out without a word.
#[test]
fn a_tie_that_adds_nothing_is_left_out_and_one_that_cannot_be_made_is_refused() {
    let (mut d, s) = sketch();
    let l = line(&mut d, s, [0., 0.], [10., 0.]);
    let (a, _) = d.sketch_geometry(s).unwrap().curves[0].1.ends().unwrap();
    // A point placed on the line where it already is by Coincident: the tie adds nothing.
    let p = d.sketch_add_point(s, [0., 0.], &[DrawRelation::Coincident(0, a), DrawRelation::PointOn(0, l)]).unwrap();
    let g = d.sketch_geometry(s).unwrap();
    assert!(!g.constraints.iter().any(|(_, c)| *c == Constraint::PointOn(p, l)), "{:?}", g.constraints);
    // A tie to a curve that is not there is refused in words.
    assert!(d.sketch_add_point(s, [3., 0.], &[DrawRelation::PointOn(0, 999)]).is_err());
}

/// Review L, point 3 and the ruling that completes N-095: more specific on the same thing wins,
/// otherwise the nearer. An end or a crossing ON the curve under the pointer wins over it; a
/// point, an end of another curve or the origin, off that curve and farther, loses to it.
#[test]
fn more_specific_on_the_same_curve_wins_otherwise_the_nearer() {
    // The end of another line 0.92 away, a line 0.3 under the pointer: the line.
    let (mut d, s) = sketch();
    let under = line(&mut d, s, [0., 20.3], [30., 20.3]);
    line(&mut d, s, [12.9, 21.], [12.9, 40.]);
    let on = place(&d, s, [12.6, 20.1], [13., 20.], 1.).unwrap();
    assert_eq!((on.kind, on.ties.clone()), (solid_model::TargetKind::Curve, vec![SketchTie::Curve(under)]), "{on:?}");
    // The end of the line under the pointer, 0.9 along it: the end (an outline stays closable).
    let (mut d, s) = sketch();
    line(&mut d, s, [0., 20.], [12.9, 20.]);
    let end = d.sketch_geometry(s).unwrap().points.iter().find(|(_, p)| *p == [12.9, 20.]).unwrap().0;
    let on = place(&d, s, [12., 20.], [12., 20.], 1.).unwrap();
    assert_eq!((on.at, on.ties), ([12.9, 20.], vec![SketchTie::Point(end)]));
    // A crossing on the line dead under the pointer, 0.9 along it: the crossing.
    let (mut d, s) = sketch();
    let h = line(&mut d, s, [0., 20.], [30., 20.]);
    let v = line(&mut d, s, [12.9, 10.], [12.9, 30.]);
    let on = place(&d, s, [12., 20.], [12., 20.], 1.).unwrap();
    assert_eq!((on.at, curves(&on.ties)), ([12.9, 20.], vec![h, v]));
    // The origin 0.76 away, off a line dead under the pointer: the line.
    let (mut d, s) = sketch();
    let l = line(&mut d, s, [-10., 0.7], [10., 0.7]);
    let on = place(&d, s, [0.2, 0.7], [0., 1.], 1.).unwrap();
    assert_eq!(on.ties, [SketchTie::Curve(l)], "{on:?}");
    // A point nearer the pointer than the curve is: the point.
    let (mut d, s) = sketch();
    line(&mut d, s, [0., 5.], [30., 5.]);
    let p = d.sketch_add_point(s, [10., 5.6], &[]).unwrap();
    let on = place(&d, s, [10., 5.5], [10., 6.], 1.).unwrap();
    assert_eq!(on.ties, [SketchTie::Point(p)]);
}
