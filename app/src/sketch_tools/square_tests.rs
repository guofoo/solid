//! sketch9: a segment drawn square gets the same Horizontal or Vertical whether its end was
//! clicked or its length typed (rule 1), and a chain is never given a direction it already holds
//! (rule 2). The tables are generated from the lists that define the class: the way a segment is
//! drawn, its direction, where the chain starts and how it ends. Each cell is built through the
//! tool as the window drives it and asserts on the sketch that was built: the relations on the
//! drawn segment, the receipt word for word, and the degrees of freedom the cell's shape must
//! have (counted by hand from what holds it), which a redundant direction would leave one too
//! many. The sketch's redundant list is not asserted: it does not list a redundant direction.
use super::*;
use solid_engine::{Constraint, Plane};
use solid_model::{Document, ItemId};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Clicks,
    Typed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Start {
    Origin,
    Free,
    LineEnd,
    ArcEnd,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    Open,
    Return,
    FirstPoint,
    /// The last length typed back to the first corner (typed chains only).
    TypedBack,
}

const WAYS: [Way; 2] = [Way::Clicks, Way::Typed];
const STARTS: [Start; 4] = [Start::Origin, Start::Free, Start::LineEnd, Start::ArcEnd];

/// Degrees from the sketch's horizontal axis, and the relation a square segment gets (by hand).
const DIRECTIONS: [(f64, Option<&str>); 9] = [
    (0., Some("horizontal")),
    (180., Some("horizontal")),
    (90., Some("vertical")),
    (270., Some("vertical")),
    (1., Some("horizontal")),
    (89., Some("vertical")),
    (3., None),
    (87., None),
    (30., None),
];

/// The sketch with what the chain starts from: the point it starts at, the id of an existing
/// point there, and how many points the start adds (0 where it reuses one).
fn sketch(start: Start) -> (Document, ItemId, P2, Option<u32>) {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let at = match start {
        Start::Origin => [0., 0.],
        _ => [4., 7.],
    };
    let shape = match start {
        Start::LineEnd => Some(Segment::Line { to: at }),
        Start::ArcEnd => Some(Segment::Arc { through: [-3., 6.], to: at }),
        _ => None,
    };
    let existing = shape.map(|segment| {
        doc.sketch_add_path(id, [-6., -2.], &[segment], &[]).unwrap();
        doc.sketch_geometry(id).unwrap().points.iter().find(|(_, p)| *p == at).unwrap().0
    });
    (doc, id, at, existing)
}

fn first_click(d: &mut Drawing, at: P2, existing: Option<u32>) {
    assert_eq!(d.place(at, 0.1, Placement { point: existing, free: false }), Effect::Preview);
}

/// One segment from the last corner along `degrees`, 20 long: clicked at its end, or typed with
/// the pointer 6 mm along it. Returns the new corner.
fn segment(d: &mut Drawing, way: Way, from: P2, degrees: f64, length: f64) -> P2 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let along = |l: f64| [from[0] + l * cos, from[1] + l * sin];
    match way {
        Way::Clicks => assert_eq!(d.click(along(length), 0.1), Effect::Preview),
        Way::Typed => {
            d.hover(along(6.));
            assert_eq!(d.typed(&length.to_string()), Effect::Preview);
        }
    }
    *d.corners.last().unwrap()
}

fn words(parts: &[(usize, &str)]) -> String {
    parts.iter().filter(|(n, _)| *n > 0).map(|(n, w)| format!("{n} {w}")).collect::<Vec<_>>().join(", ")
}

fn directions(doc: &Document, id: ItemId) -> Vec<Constraint> {
    doc.sketch_geometry(id).unwrap().constraints.into_iter()
        .filter(|(_, c)| matches!(c, Constraint::Horizontal(_) | Constraint::Vertical(_))).map(|(_, c)| c).collect()
}

fn finish(d: &mut Drawing, end: End, start: P2, existing: Option<u32>) -> Effect {
    match end {
        End::Open => d.escape(),
        End::Return => d.close(),
        End::FirstPoint => d.place(start, 0.1, Placement { point: existing, free: false }),
        End::TypedBack => unreachable!(),
    }
}

/// What a cell built: the receipt, the direction relations on the drawn segments, the freedom
/// left and the freedom before.
pub(super) struct Built {
    pub(super) receipt: String,
    pub(super) relations: Vec<Constraint>,
    pub(super) freedom: usize,
    pub(super) before: usize,
    pub(super) first_curve: u32,
    /// Every relation of the sketch, for the tables run both ways (N-145).
    pub(super) all: Vec<Constraint>,
}

fn build(start: Start, draw: impl FnOnce(&mut Drawing, P2, Option<u32>) -> Effect) -> Built {
    build_at(start, 0., draw)
}

/// The same, with the Line tool's snap reach at the pointer (millimetres).
fn build_at(start: Start, reach: f64, draw: impl FnOnce(&mut Drawing, P2, Option<u32>) -> Effect) -> Built {
    let (mut doc, id, at, existing) = sketch(start);
    let before = doc.sketch_state(id).unwrap().freedom;
    let curves = doc.sketch_geometry(id).unwrap().curves.len();
    let mut d = Drawing::default();
    d.set_reach(reach, false);
    first_click(&mut d, at, existing);
    let effect = draw(&mut d, at, existing);
    let receipt = d.commit(&mut doc, id, effect);
    assert!(!d.in_progress(), "{receipt}");
    let state = doc.sketch_state(id).unwrap();
    Built {
        receipt,
        relations: directions(&doc, id),
        freedom: state.freedom,
        before,
        first_curve: doc.sketch_geometry(id).unwrap().curves[curves].0,
        all: doc.sketch_geometry(id).unwrap().constraints.into_iter().map(|(_, c)| c).collect(),
    }
}

#[test]
fn a_segment_drawn_square_gets_its_direction_by_one_rule_clicked_or_typed() {
    let mut cells = 0;
    let mut failures = Vec::new();
    for way in WAYS {
        for (degrees, relation) in DIRECTIONS {
            for start in STARTS {
                for end in [End::Open, End::Return, End::FirstPoint] {
                    cells += 1;
                    let built = build(start, |d, at, existing| {
                        let to = segment(d, way, at, degrees, 20.);
                        // A second segment that is never square, so that only the first is judged.
                        assert_eq!(d.click([to[0] - 7., to[1] + 11.], 0.1), Effect::Preview);
                        finish(d, end, at, existing)
                    });
                    // By hand: what the chain is given, and what it leaves free.
                    let shared = start == Start::LineEnd || start == Start::ArcEnd;
                    let h = usize::from(relation == Some("horizontal"));
                    let v = usize::from(relation == Some("vertical"));
                    let length = usize::from(way == Way::Typed);
                    let origin = usize::from(start == Start::Origin);
                    let list = words(&[(h, "horizontal"), (v, "vertical"), (usize::from(shared), "coincident"),
                        (length, "length dimension"), (origin, "coincident with the origin")]);
                    let receipt = match end {
                        End::Open => "Kept as an open path. An outline must be closed to extrude".to_owned(),
                        _ if list.is_empty() => "Added closed outline".to_owned(),
                        _ => format!("Outline added: {list}"),
                    };
                    let new_points = 3 - usize::from(shared);
                    let freedom = built.before + 2 * new_points - (h + v + length + 2 * origin);
                    let expected_relations: Vec<_> = match relation {
                        Some("horizontal") => vec![Constraint::Horizontal(built.first_curve)],
                        Some(_) => vec![Constraint::Vertical(built.first_curve)],
                        None => vec![],
                    };
                    let cell = format!("{way:?}, {degrees} degrees, from {start:?}, {end:?}");
                    if built.receipt != receipt || built.relations != expected_relations || built.freedom != freedom {
                        failures.push(format!("{cell}: receipt {:?} (want {receipt:?}), relations {:?} (want {expected_relations:?}), freedom {} (want {freedom})",
                            built.receipt, built.relations, built.freedom));
                    }
                }
            }
        }
    }
    assert_eq!(cells, 216);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn a_square_chain_is_never_given_a_direction_it_already_holds() {
    let mut cells = 0;
    let mut failures = Vec::new();
    for way in WAYS {
        for start in [Start::Origin, Start::Free, Start::LineEnd] {
            let ends: &[End] = if way == Way::Typed { &[End::Return, End::FirstPoint, End::TypedBack] } else { &[End::Return, End::FirstPoint] };
            for &end in ends {
                cells += 1;
                // A 20 x 10 rectangle: right, up, left, and back down to the first corner.
                let built = build(start, |d, at, existing| {
                    let mut corner = at;
                    for (degrees, length) in [(0., 20.), (90., 10.), (180., 20.)] {
                        corner = segment(d, way, corner, degrees, length);
                    }
                    match end {
                        End::TypedBack => {
                            d.hover([corner[0], corner[1] - 6.]);
                            d.typed("10")
                        }
                        _ => finish(d, end, at, existing),
                    }
                });
                // By hand. Clicked: four directions, nothing typed holds the closing side. Typed:
                // three sides with lengths hold the fourth, which is left without a relation.
                let shared = start == Start::LineEnd;
                let origin = usize::from(start == Start::Origin);
                let (h, v, lengths) = if way == Way::Typed { (2, 1, 3) } else { (2, 2, 0) };
                let list = words(&[(h, "horizontal"), (v, "vertical"), (usize::from(shared), "coincident"),
                    (lengths, "length dimension"), (origin, "coincident with the origin")]);
                let receipt = format!("Outline added: {list}");
                // The shape's freedom by hand: a 20 x 10 rectangle held whole by its three typed
                // sides and square, so it adds only what its first corner adds (2 at a free
                // point; none at the origin, or at a line's end already counted before);
                // clicked, its two sizes are free too.
                let place = if start == Start::Free { 2 } else { 0 };
                let freedom = built.before + place + if way == Way::Typed { 0 } else { 2 };
                let counted = (built.relations.iter().filter(|c| matches!(c, Constraint::Horizontal(_))).count(),
                    built.relations.iter().filter(|c| matches!(c, Constraint::Vertical(_))).count());
                if built.receipt != receipt || counted != (h, v) || built.freedom != freedom {
                    failures.push(format!("{way:?} from {start:?}, {end:?}: receipt {:?} (want {receipt:?}), H/V {counted:?} (want {:?}), freedom {} (want {freedom})",
                        built.receipt, (h, v), built.freedom));
                }
            }
        }
    }
    assert_eq!(cells, 15);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// The designer's stepped shaft (by-hand session 11, step 3): Line from the origin with typed
/// lengths 10, 30, 5, 40, 3, 25, 12 and Return, the pointer square on the grid each time.
#[test]
fn the_designers_stepped_profile_typed_square_ends_fully_constrained() {
    let built = build(Start::Origin, |d, at, _| {
        let mut corner = at;
        for (degrees, length) in [(90., 10.), (0., 30.), (90., 5.), (0., 40.), (270., 3.), (0., 25.), (270., 12.)] {
            corner = segment(d, Way::Typed, corner, degrees, length);
        }
        d.hover([corner[0] - 6., corner[1]]);
        d.close()
    });
    assert_eq!(built.receipt, "Outline added: 3 horizontal, 4 vertical, 7 length dimension, 1 coincident with the origin");
    assert_eq!(built.freedom, 0);
    // The closing side along the axis is held by the steps and gets nothing.
    assert_eq!(built.relations.len(), 7);
}

#[test]
fn the_designers_profile_is_square_and_its_area_is_1200() {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let mut d = Drawing::default();
    first_click(&mut d, [0., 0.], None);
    let mut corner = [0., 0.];
    for (degrees, length) in [(90., 10.), (0., 30.), (90., 5.), (0., 40.), (270., 3.), (0., 25.), (270., 12.)] {
        corner = segment(&mut d, Way::Typed, corner, degrees, length);
    }
    // Each corner is where the hand puts it, exactly: no trigonometric remainder off the axis.
    assert_eq!(d.corners, [[0., 0.], [0., 10.], [30., 10.], [30., 15.], [70., 15.], [70., 12.], [95., 12.], [95., 0.]]);
    let effect = d.close();
    d.commit(&mut doc, id, effect);
    let Outline::Path { start, segments } = &doc.profile_of(id).unwrap().outlines[0] else { panic!() };
    let mut corners = vec![*start];
    corners.extend(segments.iter().map(|s| match *s { Segment::Line { to } | Segment::Arc { to, .. } => to }));
    let twice: f64 = corners.iter().zip(corners.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum();
    assert!((twice.abs() / 2. - 1200.).abs() < 1e-9, "{}", twice / 2.);
}

#[test]
fn alt_on_a_typed_length_draws_where_the_pointer_shows_with_no_direction() {
    for free in [false, true] {
        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        let mut d = Drawing::default();
        first_click(&mut d, [0., 0.], None);
        d.hover([6., 0.1]);
        assert_eq!(d.typed_with("20", free), Effect::Preview);
        let to = *d.corners.last().unwrap();
        let effect = d.escape();
        d.commit(&mut doc, id, effect);
        assert_eq!(directions(&doc, id).len(), usize::from(!free));
        if free { assert!(to[1] > 0.3, "{to:?}") } else { assert_eq!(to, [20., 0.]) }
    }
}

/// Round 2, the reach of a typed segment: the pointer one, two and four grid steps off the axis
/// at 10, 18, 30 and 60 mm from the corner, at two zooms. By hand: in reach where the pointer is
/// within the snap's 8 px of the axis or within 2 degrees of it, whichever is wider.
const ZOOMS: [(f64, [[bool; 4]; 3]); 2] = [
    // 3.29 px/mm, the designer's window: 8 px is 2.43 mm, wider than 2 degrees up to 60 mm.
    (3.29, [[true; 4], [true; 4], [false; 4]]),
    // 10 px/mm: 8 px is 0.8 mm; 1 mm is within 2 degrees from 28.7 mm, 2 mm from 57.3 mm.
    (10., [[false, false, true, true], [false, false, false, true], [false; 4]]),
];
const OFF_STEPS: [f64; 3] = [1., 2., 4.];
const ALONG: [f64; 4] = [10., 18., 30., 60.];

/// The act that makes the next segment (N-140): a click, or Return with a length typed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Click,
    Return,
}

/// A click is square within 2 degrees at any zoom, by hand: 1 mm off from 28.7 mm along, 2 mm
/// from 57.3 mm.
const CLICK_IN_REACH: [[bool; 4]; 3] = [[false, false, true, true], [false, false, false, true], [false; 4]];

/// What a cell made: its end, and how many directions it was given.
fn made(doc: &Document, id: ItemId) -> (P2, usize) {
    let g = doc.sketch_geometry(id).unwrap();
    let (_, line) = g.curves.iter().find(|(_, c)| matches!(c, solid_engine::Curve::Line { .. })).unwrap();
    let (_, b) = line.ends().unwrap();
    (g.points.iter().find(|(k, _)| *k == b).unwrap().1, directions(doc, id).len())
}

/// The cue (status and preview) the drawing shows for the act that comes next, and what that act
/// then makes. `length` is typed and Returned for `Act::Return`; a click lands on the pointer.
fn cue_and_made(reach: f64, pointer: P2, act: Act, length: f64) -> (String, P2, P2, usize) {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let mut d = Drawing::default();
    d.set_reach(reach, false);
    first_click(&mut d, [0., 0.], None);
    d.set_field(&if act == Act::Return { length.to_string() } else { String::new() });
    d.hover(pointer);
    let status = d.status();
    let Outline::Path { segments, .. } = &d.preview().outlines[0] else { panic!() };
    let Segment::Line { to: shown } = segments[0] else { panic!() };
    match act {
        Act::Click => assert_eq!(d.click(pointer, 0.1), Effect::Preview),
        Act::Return => assert_eq!(d.typed(&length.to_string()), Effect::Preview),
    }
    let effect = d.escape();
    d.commit(&mut doc, id, effect);
    let (end, relations) = made(&doc, id);
    (status, shown, end, relations)
}

#[test]
fn the_cue_shows_what_the_next_act_makes_within_its_reach() {
    let n = crate::fields::show_number;
    let mut cells = 0;
    let mut failures = Vec::new();
    for act in [Act::Click, Act::Return] {
        for (px_per_mm, typed_in_reach) in ZOOMS {
            let reach = 8. / px_per_mm;
            for (s, steps) in OFF_STEPS.into_iter().enumerate() {
                for (a, along) in ALONG.into_iter().enumerate() {
                    // Right along the horizontal, steps up; and down along the vertical, steps right.
                    for (axis, pointer, unit) in [("horizontal", [along, steps], [1., 0.]), ("vertical", [steps, -along], [0., -1.])] {
                        cells += 1;
                        let square = if act == Act::Click { CLICK_IN_REACH[s][a] } else { typed_in_reach[s][a] };
                        let (status, shown, end, relations) = cue_and_made(reach, pointer, act, 20.);
                        let distance = pointer[0].hypot(pointer[1]);
                        // The segment said: a click's to where it lands, a typed one 20 long (N-144).
                        let said = if act == Act::Click { distance } else { 20. };
                        let want_status = if square {
                            format!("Segment {} mm, {axis}, 1 corner", n(if act == Act::Click { along } else { 20. }))
                        } else {
                            format!("Segment {} mm at {} degrees, 1 corner", n(said), n(pointer[1].atan2(pointer[0]).to_degrees()))
                        };
                        // Where the pointer shows the end: on the axis in reach, else at the pointer.
                        let towards = if square { [unit[0] * along, unit[1] * along] } else { pointer };
                        // What is made: a click's end where the cue showed it (the relation brings
                        // a click within 2 degrees onto the axis); a typed length along the shown
                        // direction. The preview is the segment made (N-144).
                        let want_end = match act {
                            Act::Click => towards,
                            Act::Return => {
                                let l = towards[0].hypot(towards[1]);
                                [20. * towards[0] / l, 20. * towards[1] / l]
                            }
                        };
                        let want_shown = want_end;
                        let near = |p: P2, q: P2| (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6;
                        if status != want_status || !near(shown, want_shown) || !near(end, want_end) || relations != usize::from(square) {
                            failures.push(format!("{act:?} at {px_per_mm} px/mm, {steps} off at {along} mm, {axis}: status {status:?} (want {want_status:?}), shown {shown:?} (want {want_shown:?}), made {end:?} (want {want_end:?}) with {relations} directions (want {})",
                                usize::from(square)));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cells, 96);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// N-140's cells by name, at the designer's zoom (3.29 px/mm, a reach of 2.43 mm).
#[test]
fn a_pointer_5_px_off_at_100_px_is_a_slope_to_a_click_and_level_to_a_typed_length() {
    let reach = 8. / 3.29;
    let pointer = [100. / 3.29, 5. / 3.29];
    let (status, _, end, relations) = cue_and_made(reach, pointer, Act::Click, 0.);
    assert_eq!(status, "Segment 30.433 mm at 2.862 degrees, 1 corner");
    assert_eq!((end, relations), (pointer, 0));
    let (status, _, end, relations) = cue_and_made(reach, pointer, Act::Return, 50.);
    assert_eq!(status, "Segment 50 mm, horizontal, 1 corner");
    assert_eq!((end, relations), ([50., 0.], 1));
}

#[test]
fn a_slope_of_2_mm_in_50_is_made_by_two_clicks_as_clicked() {
    let (status, _, end, relations) = cue_and_made(8. / 3.29, [50., 2.], Act::Click, 0.);
    assert_eq!(status, "Segment 50.04 mm at 2.291 degrees, 1 corner");
    assert_eq!((end, relations), ([50., 2.], 0));
}

/// 6 px from the start at 45 degrees, a length typed: within the reach of both axes, so the
/// pointer is too near to tell an axis by the reach; 45 degrees is not within 2 degrees of
/// either, and the segment is made at 45 degrees, as the cue says. Just off the diagonal, the
/// same: the angle the pointer shows.
#[test]
fn a_pointer_6_px_from_the_start_shows_its_angle_with_a_length_typed() {
    let reach = 8. / 3.29;
    let r = 6. / 3.29;
    for (pointer, want) in [([r / 2f64.sqrt(), r / 2f64.sqrt()], "Segment 50 mm at 45 degrees, 1 corner"),
                            ([1.4, 1.1], "Segment 50 mm at 38.157 degrees, 1 corner")] {
        let (status, _, end, relations) = cue_and_made(reach, pointer, Act::Return, 50.);
        assert_eq!(status, want);
        let l = pointer[0].hypot(pointer[1]);
        assert!((end[0] - 50. * pointer[0] / l).abs() < 1e-9 && (end[1] - 50. * pointer[1] / l).abs() < 1e-9, "{end:?}");
        assert_eq!(relations, 0);
    }
}

#[test]
fn alt_shows_the_angle_and_draws_free_even_in_reach() {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let mut d = Drawing::default();
    d.choose(SketchTool::Line);
    d.set_reach(8. / 3.29, true);
    first_click(&mut d, [0., 0.], None);
    d.hover([18., 1.]);
    assert_eq!(d.status(), "Segment 18.028 mm at 3.18 degrees, 1 corner");
    assert_eq!(d.typed("20"), Effect::Preview);
    let effect = d.escape();
    d.commit(&mut doc, id, effect);
    assert!(directions(&doc, id).is_empty());
}

/// Review AF's run of the designer's steps: the screen scale 1.4 % off put the pointer one grid
/// step off the vertical at the ends of the 3 and 12 mm steps (status "Segment 18.028 mm"
/// before each Return). It gave 1 degree of freedom and an area of 1200.003; at the designer's
/// zoom (3.29 px/mm, a reach of 2.43 mm) it is now square and held.
#[test]
fn the_reviewers_run_one_grid_step_off_ends_fully_constrained_with_area_1200() {
    let built = build_at(Start::Origin, 8. / 3.29, |d, at, _| {
        let mut corner = at;
        for (degrees, length, off) in [(90., 10., 0.), (0., 30., 0.), (90., 5., 0.), (0., 40., 0.), (270., 3., 1.), (0., 25., 0.), (270., 12., 1.)] {
            let (sin, cos) = f64::to_radians(degrees).sin_cos();
            // 18 mm along the step and `off` grid steps across it, as the hand put the pointer.
            // The length is in the Size field before Return: the cue follows the typed reach.
            d.set_field(&length.to_string());
            d.hover([corner[0] + 18. * cos + off, corner[1] + 18. * sin]);
            if off > 0. { assert_eq!(d.status(), format!("Segment {length} mm, vertical, {} corners", d.corners.len())); }
            assert_eq!(d.typed(&length.to_string()), Effect::Preview);
            corner = *d.corners.last().unwrap();
        }
        assert_eq!(d.corners, [[0., 0.], [0., 10.], [30., 10.], [30., 15.], [70., 15.], [70., 12.], [95., 12.], [95., 0.]]);
        d.hover([corner[0] - 6., corner[1]]);
        d.close()
    });
    assert_eq!(built.receipt, "Outline added: 3 horizontal, 4 vertical, 7 length dimension, 1 coincident with the origin");
    assert_eq!(built.freedom, 0);
}

/// N-144's second rule as N-145 says it: a direction is tried only where it can be redundant. Run
/// with the rule, and with the test-only switch that tries every direction as before: each cell of
/// the 216, the 15 and the named ones gives the same receipt, the same relations and the same
/// freedoms both ways.
pub(super) fn both_ways(cell: &str, build: impl Fn() -> Built) -> Result<(), String> {
    use super::relations::TRY_EVERY_DIRECTION;
    let rule = build();
    TRY_EVERY_DIRECTION.with(|c| c.set(true));
    let every = std::panic::catch_unwind(std::panic::AssertUnwindSafe(&build));
    TRY_EVERY_DIRECTION.with(|c| c.set(false));
    let every = every.map_err(|_| format!("{cell}: every direction tried panicked"))?;
    if (&rule.receipt, &rule.all, rule.freedom) != (&every.receipt, &every.all, every.freedom) {
        return Err(format!("{cell}: with the rule {:?} {:?} freedom {}; every direction tried {:?} {:?} freedom {}",
            rule.receipt, rule.all, rule.freedom, every.receipt, every.all, every.freedom));
    }
    Ok(())
}

#[test]
fn the_tables_give_the_same_both_ways() {
    let mut cells = 0;
    let mut failures = Vec::new();
    for way in WAYS {
        for (degrees, _) in DIRECTIONS {
            for start in STARTS {
                for end in [End::Open, End::Return, End::FirstPoint] {
                    cells += 1;
                    let cell = format!("216: {way:?}, {degrees} degrees, from {start:?}, {end:?}");
                    failures.extend(both_ways(&cell, || build(start, |d, at, existing| {
                        let to = segment(d, way, at, degrees, 20.);
                        assert_eq!(d.click([to[0] - 7., to[1] + 11.], 0.1), Effect::Preview);
                        finish(d, end, at, existing)
                    })).err());
                }
            }
        }
    }
    for way in WAYS {
        for start in [Start::Origin, Start::Free, Start::LineEnd] {
            let ends: &[End] = if way == Way::Typed { &[End::Return, End::FirstPoint, End::TypedBack] } else { &[End::Return, End::FirstPoint] };
            for &end in ends {
                cells += 1;
                let cell = format!("15: {way:?} from {start:?}, {end:?}");
                failures.extend(both_ways(&cell, || build(start, |d, at, existing| {
                    let mut corner = at;
                    for (degrees, length) in [(0., 20.), (90., 10.), (180., 20.)] {
                        corner = segment(d, way, corner, degrees, length);
                    }
                    match end {
                        End::TypedBack => {
                            d.hover([corner[0], corner[1] - 6.]);
                            d.typed("10")
                        }
                        _ => finish(d, end, at, existing),
                    }
                })).err());
            }
        }
    }
    let steps = [(90., 10., 0.), (0., 30., 0.), (90., 5., 0.), (0., 40., 0.), (270., 3., 1.), (0., 25., 0.), (270., 12., 1.)];
    for (name, reach, steps) in [("the designer's profile", 0., steps.map(|(d, l, _)| (d, l, 0.))), ("the reviewer's run one grid step off", 8. / 3.29, steps)] {
        cells += 1;
        failures.extend(both_ways(name, || build_at(Start::Origin, reach, |d, at, _| {
            let mut corner = at;
            for (degrees, length, off) in steps {
                let (sin, cos) = f64::to_radians(degrees).sin_cos();
                d.set_field(&length.to_string());
                d.hover([corner[0] + 18. * cos + off, corner[1] + 18. * sin]);
                assert_eq!(d.typed(&length.to_string()), Effect::Preview);
                corner = *d.corners.last().unwrap();
            }
            d.hover([corner[0] - 6., corner[1]]);
            d.close()
        })).err());
    }
    assert_eq!(cells, 216 + 15 + 2);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// N-157, ruling 2, through the window's own click: a squared click stores its corner where the
/// cue drew it, on the axis through the last corner, and the corner it started from does not
/// move. The table is generated from the lists that define the class: where the segment starts
/// (the origin; a free place; a corner of the same chain; a point of another outline), its
/// direction (horizontal, vertical), how the click misses the axis (one degree either way; 2 mm
/// off at 30 mm, within the view's snap reach but past two degrees, so not squared; exactly on
/// it), and what follows (a click, a typed length, a close on the first corner). Each cell saves
/// the document and reads the saved file: the start where it was clicked, the corner at the
/// cue's point, and the next side as long as its cue said. `main` stored both ends at their
/// mean: (-70, -30) then (-40, -29) was saved at (-70, -29.5).
mod squared_clicks {
    use super::super::stay_tests::{click, cue, finish, hover, line_tool, open, press, return_in_field, status, type_in};
    use crate::{App, Command};
    use makepad_widgets::*;
    use solid_engine::{Curve, P2};
    use solid_model::{Document, ItemId};

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum From { Origin, Free, ChainCorner, OtherPoint }
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Dir { Horizontal, Vertical }
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Miss { DegreeOver, DegreeUnder, InReach, On }
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Then { Click, Typed, Close }

    const FROMS: [From; 4] = [From::Origin, From::Free, From::ChainCorner, From::OtherPoint];
    const DIRS: [Dir; 2] = [Dir::Horizontal, Dir::Vertical];
    const MISSES: [Miss; 4] = [Miss::DegreeOver, Miss::DegreeUnder, Miss::InReach, Miss::On];
    const THENS: [Then; 3] = [Then::Click, Then::Typed, Then::Close];

    fn saved_lines(doc: &Document, id: ItemId) -> Vec<(P2, P2)> {
        let g = doc.sketch_geometry(id).unwrap();
        let sk = crate::features::sketch(doc, id).unwrap();
        let at = |k| g.points.iter().find(|(p, _)| *p == k).unwrap().1;
        g.curves.iter().filter(|(k, c)| matches!(c, Curve::Line { .. }) && sk.datum_axis(*k).is_none())
            .filter_map(|(_, c)| c.ends()).map(|(a, b)| (at(a), at(b))).collect()
    }

    /// The length a cue says: "Segment 12.5 mm ...".
    fn said_length(status: &str) -> Option<String> {
        Some(status.strip_prefix("Segment ")?.split(" mm").next()?.to_owned())
    }

    fn save(cx: &mut Cx, app: &mut App, name: &str) -> Document {
        let place = crate::tests::temp_place::TempPlace::new(name);
        let path = place.join(format!("{name}.solid"));
        app.s.path = Some(path.clone());
        assert!(app.command(cx, Command::Save));
        crate::tests::wait_for_file(cx, app);
        Document::open(&path).unwrap()
    }

    fn cell(from: From, dir: Dir, miss: Miss, then: Then) -> Result<(), String> {
        let (mut cx, mut app, id) = open();
        let start: P2 = if from == From::Origin { [0., 0.] } else { [-70., -30.] };
        let mut first = start;
        if from == From::OtherPoint {
            click(&mut cx, &mut app, [-100., -60.]);
            click(&mut cx, &mut app, start);
            app.sketch_key(&mut cx, KeyCode::Escape, false);
            line_tool(&mut cx, &mut app);
        }
        if from == From::ChainCorner {
            first = [-90., -10.];
            click(&mut cx, &mut app, first);
        }
        click(&mut cx, &mut app, start);
        let (along, across): (P2, P2) = match dir { Dir::Horizontal => ([1., 0.], [0., 1.]), Dir::Vertical => ([0., 1.], [1., 0.]) };
        let off = match miss {
            Miss::DegreeOver => 30. * 1f64.to_radians().tan(),
            Miss::DegreeUnder => -30. * 1f64.to_radians().tan(),
            Miss::InReach => 2.,
            Miss::On => 0.,
        };
        let pointer = [start[0] + 30. * along[0] + off * across[0], start[1] + 30. * along[1] + off * across[1]];
        hover(&mut cx, &mut app, pointer);
        let squared = cue(&cx, &app);
        let corner = squared.end.ok_or_else(|| format!("no segment cued: {:?}", squared.status))?;
        press(&mut cx, &mut app, pointer, false);
        let next = [corner[0] + 10., corner[1] + 15.];
        hover(&mut cx, &mut app, next);
        let mut cues = Vec::new();
        match then {
            Then::Click => {
                cues.push((corner, cue(&cx, &app)));
                press(&mut cx, &mut app, next, false);
                finish(&mut cx, &mut app);
            }
            Then::Typed => {
                type_in(&mut cx, &mut app, "12");
                cues.push((corner, cue(&cx, &app)));
                return_in_field(&mut cx, &mut app, "12");
                finish(&mut cx, &mut app);
            }
            Then::Close => {
                cues.push((corner, cue(&cx, &app)));
                press(&mut cx, &mut app, next, false);
                hover(&mut cx, &mut app, [first[0] + 30., first[1] + 30.]);
                hover(&mut cx, &mut app, first);
                let close = cue(&cx, &app);
                if !close.status.contains("A click here closes the outline") { return Err(format!("the close cue {:?}", close.status)); }
                cues.push((next, close));
                let done = press(&mut cx, &mut app, first, false);
                if !done.starts_with("Outline added") && done != "Added closed outline" { return Err(format!("the close said {done:?}")); }
            }
        }
        let name = format!("squared-{from:?}-{dir:?}-{miss:?}-{then:?}");
        let saved = save(&mut cx, &mut app, &name);
        let lines = saved_lines(&saved, id);
        let same = |p: P2, q: P2| (p[0] - q[0]).abs() <= 1e-9 && (p[1] - q[1]).abs() <= 1e-9;
        // The squared side: from the start, unmoved, to the cue's point.
        if !lines.iter().any(|&(a, b)| same(a, start) && same(b, corner)) {
            return Err(format!("no saved side {start:?}-{corner:?} (cued {:?}); saved {lines:?}", squared.status));
        }
        // The squared side's cue said its length to its last digit.
        let n = crate::fields::show_number;
        let squared_length = (corner[0] - start[0]).hypot(corner[1] - start[1]);
        if said_length(&squared.status) != Some(n(squared_length)) {
            return Err(format!("the cue {:?} for a side of {}", squared.status, n(squared_length)));
        }
        // Each side after it: from its corner, as long as its cue said.
        for (from, cued) in cues {
            let side = lines.iter().find(|(a, _)| same(*a, from)).ok_or_else(|| format!("no saved side from {from:?}; saved {lines:?}"))?;
            let length = (side.1[0] - side.0[0]).hypot(side.1[1] - side.0[1]);
            if said_length(&cued.status) != Some(n(length)) {
                return Err(format!("the cue {:?} for a saved side of {} from {from:?}", cued.status, n(length)));
            }
        }
        Ok(())
    }

    #[test]
    fn a_squared_click_is_saved_where_its_cue_drew_it_and_its_start_stays() {
        let mut cells = 0;
        let mut failures = Vec::new();
        for from in FROMS {
            for dir in DIRS {
                for miss in MISSES {
                    for then in THENS {
                        cells += 1;
                        let result = std::panic::catch_unwind(|| cell(from, dir, miss, then))
                            .unwrap_or_else(|_| Err("panicked".into()));
                        if let Err(why) = result { failures.push(format!("{from:?} {dir:?} {miss:?} {then:?}: {why}")); }
                    }
                }
            }
        }
        assert_eq!(cells, 96);
        assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
    }

    /// A click within the two degrees that lands on what holds its point (a point of another
    /// outline, a slanted line) is not squared: the cue draws the segment to that place at its
    /// angle and the click puts the corner there, tied, and the start stays. Before, the cue drew
    /// the end on the axis and said "The point goes on Point 1, at (-40, -29)", and the saved
    /// chain started at (-70, -29).
    #[test]
    fn a_click_held_by_a_point_or_a_line_is_not_squared() {
        for (case, other, at) in [("a point", [[-40., -29.], [-20., -10.]], [-40., -29.]), ("a line", [[-50., -40.], [-30., -18.]], [-40., -29.])] {
            let (mut cx, mut app, id) = open();
            click(&mut cx, &mut app, other[0]);
            click(&mut cx, &mut app, other[1]);
            app.sketch_key(&mut cx, KeyCode::Escape, false);
            line_tool(&mut cx, &mut app);
            click(&mut cx, &mut app, [-70., -30.]);
            hover(&mut cx, &mut app, at);
            let cued = cue(&cx, &app);
            assert!(cued.status.starts_with("Segment 30.017 mm at 1.909 degrees, 1 corner. The point goes on "), "{case}: {}", cued.status);
            assert_eq!(cued.end, Some(at), "{case}");
            press(&mut cx, &mut app, at, false);
            finish(&mut cx, &mut app);
            let saved = save(&mut cx, &mut app, &format!("held-{}", case.replace(' ', "-")));
            let lines = saved_lines(&saved, id);
            let near = |p: P2, q: P2| (p[0] - q[0]).abs() <= 1e-9 && (p[1] - q[1]).abs() <= 1e-9;
            assert!(lines.iter().any(|&(a, b)| near(a, [-70., -30.]) && near(b, at)), "{case}: {lines:?}");
        }
    }

    /// The designer's three clicks (by-hand session 12, finding 2): (-70, -30), (-40, -29),
    /// (-39, -10), Escape. Saved as the cues drew them; `main` saved (-70, -29.5), (-40, -29.5).
    #[test]
    fn the_designers_squared_clicks_are_saved_where_the_cues_drew_them() {
        let (mut cx, mut app, id) = open();
        click(&mut cx, &mut app, [-70., -30.]);
        assert_eq!(hover(&mut cx, &mut app, [-40., -29.]), "Segment 30 mm, horizontal, 1 corner");
        press(&mut cx, &mut app, [-40., -29.], false);
        assert_eq!(hover(&mut cx, &mut app, [-39., -10.]), "Segment 20.025 mm at 87.138 degrees, 2 corners");
        press(&mut cx, &mut app, [-39., -10.], false);
        finish(&mut cx, &mut app);
        let _ = status(&cx, &app);
        let saved = save(&mut cx, &mut app, "designers-squared");
        assert_eq!(saved_lines(&saved, id), [([-70., -30.], [-40., -30.]), ([-40., -30.], [-39., -10.])]);
    }
}
