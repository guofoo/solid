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
                // three sides with lengths hold the fourth; at the close its direction outranks a
                // typed length (N-157, ruling 1), so it is vertical and the last length not
                // parallel to it, the top's 20, follows from the close and is left out.
                let shared = start == Start::LineEnd;
                let origin = usize::from(start == Start::Origin);
                let (h, v, lengths) = if way == Way::Typed { (2, 2, 2) } else { (2, 2, 0) };
                let list = words(&[(h, "horizontal"), (v, "vertical"), (usize::from(shared), "coincident"),
                    (lengths, "length dimension"), (origin, "coincident with the origin")]);
                // The top is the outline's third line (the fourth where a line was drawn before).
                let top = 3 + usize::from(shared);
                let note = if way == Way::Typed { format!(". The length of Line {top}, 20 mm, follows from the close and was not added") } else { String::new() };
                let receipt = format!("Outline added: {list}{note}");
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
    assert_eq!(built.receipt, "Outline added: 4 horizontal, 4 vertical, 6 length dimension, 1 coincident with the origin. \
        The length of Line 7, 12 mm, follows from the close and was not added");
    assert_eq!(built.freedom, 0);
    // The closing side along the axis is held horizontal; the last step's 12 follows from it
    // (N-157, ruling 1: it was left without a relation, and the axis tilted at the first edit).
    assert_eq!(built.relations.len(), 8);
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
    assert_eq!(built.receipt, "Outline added: 4 horizontal, 4 vertical, 6 length dimension, 1 coincident with the origin. \
        The length of Line 7, 12 mm, follows from the close and was not added");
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


/// N-160, ruling 1: one answer for a click with the field empty. For every click (i) the corner
/// stored is the point the cue drew and named, (ii) the corner the segment starts from is where
/// it was, in the saved file, (iii) the relations made are those the cue named and no other: a
/// direction only where it said "horizontal" or "vertical", a tie only where it said "goes on".
/// And the answer is ruling 2's: on nothing the two degrees square the click; on something
/// point-like (a point of the sketch, the origin, an end of the part's edge) it lands there and
/// is not squared; on something long (an axis, a line of the sketch, the part's edge) where the
/// square place lies on it, both; otherwise the nearer to the pointer's own place answers, the
/// squared line (squared, tied to nothing) or the thing (on it, not squared).
///
/// The table is generated from its lists: what the pointer lands on (nothing; an axis, a line of
/// the sketch and the part's edge, each running along the segment and across it; a point; the
/// origin; an end of the part's edge) by the segment (exactly square; 1 mm off at 30 mm, within
/// 2 degrees; 6 mm off, not) by the start (on that thing, 1 mm off it, 20 mm off: for a thing
/// across the segment, its distance along it; for a point, the point's distance from the square
/// line) by horizontal and vertical. Each cell's answer is worked out by hand from the scene (what
/// lies within the view's 8 pixels of the pointer) and read from the cue, the drawing and the
/// saved file. `main` stored (5,1) then a click on the axis at (35,0) as (5,0)-(35,0).
mod landing {
    use super::super::relations::{square, Axis};
    use super::super::stay_tests::{cue, drawing, finish, hover, in_progress, line_tool, open, press, press_as, return_in_field, status, type_in, viewport, REACH};
    use crate::{App, Command};
    use makepad_widgets::*;
    use solid_engine::{Constraint, Curve, Engine, MeshEngine, P2};
    use solid_model::{Document, ItemId};
    use solid_viewport::{Snap, ViewportAction};

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum On { Nothing, AxisAlong, AxisAcross, LineAlong, LineAcross, EdgeAlong, EdgeAcross, Point, Origin, EdgeEnd }
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Seg { Square, WithinTwo, Not }
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Start { On, MmOff, Far }
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Dir { H, V }

    const ONS: [On; 10] = [On::Nothing, On::AxisAlong, On::AxisAcross, On::LineAlong, On::LineAcross, On::EdgeAlong,
        On::EdgeAcross, On::Point, On::Origin, On::EdgeEnd];
    const SEGS: [Seg; 3] = [Seg::Square, Seg::WithinTwo, Seg::Not];
    const STARTS: [Start; 3] = [Start::On, Start::MmOff, Start::Far];

    /// What lies in the scene for the view to snap to and the document to tie to.
    struct Scene {
        points: Vec<P2>,
        /// Lines: two ends, and whether the line runs on past them (an axis).
        lines: Vec<(P2, P2, bool)>,
    }

    fn face_sketch(app: &mut App, id: ItemId) {
        let stock = app.s.doc.add(solid_model::ShapeKind::Box);
        let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        let face = mesh.face_info.iter().position(|f| f.normal == Some([0., 1., 0.])).unwrap();
        let (name, grid, plane) = mesh.sketch_support(face).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        app.s.doc.attach_sketch(id, stock, name.clone(), grid, plane, (frame.position, frame.rotation)).unwrap();
        app.s.part_sketches.insert(id, crate::part_sketch::Support::on_face(&mesh, &name, frame).unwrap());
    }

    fn scene(app: &App, id: ItemId) -> Scene {
        let sk = crate::features::sketch(&app.s.doc, id).unwrap();
        let g = app.s.doc.sketch_geometry(id).unwrap();
        let mut points: Vec<P2> = sk.points.iter().filter(|(k, _)| !sk.is_datum_point(*k)).map(|(_, p)| *p).collect();
        if !points.contains(&[0.; 2]) { points.push([0.; 2]); }
        let mut lines = vec![([-1., 0.], [1., 0.], true), ([0., -1.], [0., 1.], true)];
        for (k, c) in &g.curves {
            if sk.datum_axis(*k).is_some() { continue; }
            if let (Curve::Line { .. }, Some((a, b))) = (c, c.ends()) {
                let at = |q| g.points.iter().find(|(p, _)| *p == q).unwrap().1;
                lines.push((at(a), at(b), false));
            }
        }
        if let Some(support) = app.s.part_sketches.get(&id) {
            for c in support.edges.iter().filter_map(|e| e.curve) {
                if let Some([a, b]) = c.ends() {
                    for p in [a, b] { if !points.contains(&p) { points.push(p); } }
                    if !lines.contains(&(a, b, false)) && !lines.contains(&(b, a, false)) { lines.push((a, b, false)); }
                }
            }
        }
        Scene { points, lines }
    }

    fn to_line(p: P2, (a, b, endless): (P2, P2, bool)) -> (f64, P2) {
        let v = [b[0] - a[0], b[1] - a[1]];
        let t = ((p[0] - a[0]) * v[0] + (p[1] - a[1]) * v[1]) / (v[0] * v[0] + v[1] * v[1]);
        let t = if endless { t } else { t.clamp(0., 1.) };
        let q = [a[0] + t * v[0], a[1] + t * v[1]];
        ((p[0] - q[0]).hypot(p[1] - q[1]), q)
    }

    /// The view's snap of the pointer: the nearest point within its 8 pixels, else the place.
    fn snap(scene: &Scene, p: P2) -> (P2, Snap) {
        scene.points.iter().enumerate().map(|(i, q)| (i, (q[0] - p[0]).hypot(q[1] - p[1])))
            .filter(|(_, d)| *d <= REACH).min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or((p, Snap::Grid), |(i, _)| (scene.points[i], Snap::Point(i)))
    }

    fn hover_at(cx: &mut Cx, app: &mut App, p: P2) {
        let (point, snap) = snap(&scene(app, app.s.editor.as_ref().unwrap().id), p);
        app.sketch_hover_at(cx, p, point, snap, REACH);
    }

    fn click_at(cx: &mut Cx, app: &mut App, p: P2) {
        hover_at(cx, app, p);
        let (point, snap) = snap(&scene(app, app.s.editor.as_ref().unwrap().id), p);
        viewport(cx, app, ViewportAction::SketchClick { point, raw: p, reach: REACH, snap, additive: false, double: false });
    }

    /// The answer by hand: the corner, whether it is tied, whether it gets a direction.
    #[derive(Debug, PartialEq)]
    struct Answer { corner: P2, tied: bool, direction: bool }

    /// What the document finds under the pointer is its own table's (`on_curve::tests`); the
    /// answer from it is worked out here by hand.
    fn by_hand(app: &App, scene: &Scene, from: P2, p: P2) -> Result<Answer, String> {
        // A click the two degrees do not weigh: the thing's place where the pointer is on it.
        if !drawing(app).squares_clicks() {
            let (point, snapped) = snap(scene, p);
            return Ok(match app.s.on_curve_at(p, point, REACH, snapped) {
                Some(on) => Answer { corner: on.at, tied: true, direction: false },
                None => Answer { corner: point, tied: false, direction: false },
            });
        }
        let axis = square(from, p);
        let on_axis = |q: P2| match axis {
            Some(Axis::Horizontal) => [q[0], from[1]],
            Some(Axis::Vertical) => [from[0], q[1]],
            None => q,
        };
        let squared = on_axis(p);
        let exact = |q: P2| match square(from, q) {
            Some(Axis::Horizontal) => q[1] == from[1],
            Some(Axis::Vertical) => q[0] == from[0],
            None => false,
        };
        let (point, snapped) = snap(scene, p);
        let Some(on) = app.s.on_curve_at(p, point, REACH, snapped) else {
            return Ok(Answer { corner: squared, tied: false, direction: axis.is_some() });
        };
        use crate::sketch_tools::on_curve::Tie;
        let long = |t: &Tie| matches!(t, Tie::Axis(_) | Tie::Curve(_) | Tie::Edge(_, solid_model::EdgeAnchor::Curve));
        if on.ties.len() != 1 || !long(&on.ties[0]) {
            return Ok(Answer { corner: on.at, tied: true, direction: exact(on.at) });
        }
        // The square place on the same line as the thing's place: both.
        let lies_on = |s: P2| scene.lines.iter().any(|&l| to_line(s, l).0 < 1e-9 && to_line(on.at, l).0 < 1e-9);
        if axis.is_some() && lies_on(squared) { return Ok(Answer { corner: squared, tied: true, direction: true }); }
        let to_square = match axis {
            Some(Axis::Horizontal) => (p[1] - from[1]).abs(),
            Some(Axis::Vertical) => (p[0] - from[0]).abs(),
            None => f64::INFINITY,
        };
        let to_thing = (p[0] - on.at[0]).hypot(p[1] - on.at[1]);
        if to_square <= to_thing { Ok(Answer { corner: squared, tied: false, direction: true }) }
        else { Ok(Answer { corner: on.at, tied: true, direction: exact(on.at) }) }
    }

    /// The scene, the start and the pointer of a cell.
    fn set_up(on: On, seg: Seg, start: Start, dir: Dir) -> (Cx, App, ItemId, P2, P2) {
        let (cx, mut app, id) = open();
        let t = match start { Start::On => 0., Start::MmOff => 1., Start::Far => 20. };
        let o = match seg { Seg::Square => 0., Seg::WithinTwo => 1., Seg::Not => 6. };
        let path = |app: &mut App, a: P2, b: P2| { app.s.doc.sketch_add_path(id, a, &[solid_engine::Segment::Line { to: b }], &[]).unwrap(); };
        let h = dir == Dir::H;
        let (s, p) = match on {
            On::Nothing => if h { ([-70., -30.], [-40., -30. + o]) } else { ([-70., -60.], [-70. + o, -30.]) },
            On::AxisAlong => if h { ([5., t], [35., t - o]) } else { ([t, 5.], [t - o, 35.]) },
            On::AxisAcross => if h { ([-30. - t, 7.], [-t, 7. + o]) } else { ([7., -30. - t], [7. + o, -t]) },
            On::LineAlong => if h {
                path(&mut app, [-30., -30.], [30., -30.]);
                ([-16., -30. + t], [14., -30. + t - o])
            } else {
                path(&mut app, [40., -30.], [40., 30.]);
                ([40. + t, -21.], [40. + t - o, 9.])
            },
            On::LineAcross => if h {
                path(&mut app, [50., -45.], [50., -15.]);
                ([20. - t, -30.], [50. - t, -30. + o])
            } else {
                path(&mut app, [-45., 50.], [-15., 50.]);
                ([-30., 20. - t], [-30. + o, 50. - t])
            },
            On::Point => if h {
                path(&mut app, [42., -43.], [35., -30.]);
                ([5., -30. - t], [35., -30. - t + o])
            } else {
                path(&mut app, [-43., 42.], [-30., 35.]);
                ([-30. - t, 5.], [-30. - t + o, 35.])
            },
            On::Origin => if h { ([-30., -t], [0., -t + o]) } else { ([-t, -30.], [-t + o, 0.]) },
            On::EdgeAlong | On::EdgeAcross | On::EdgeEnd => {
                face_sketch(&mut app, id);
                match (on, h) {
                    // The part's top face is 40 x 30, its corners at (+-20, +-15).
                    (On::EdgeAlong, true) => ([-16., 15. + t], [14., 15. + t - o]),
                    (On::EdgeAlong, false) => ([20. + t, -21.], [20. + t - o, 9.]),
                    (On::EdgeAcross, true) => ([-10. - t, 3.], [20. - t, 3. + o]),
                    (On::EdgeAcross, false) => ([7., -15. - t], [7. + o, 15. - t]),
                    (_, true) => ([-10., 15. - t], [20., 15. - t + o]),
                    (_, false) => ([20. + t, -45.], [20. + t + o, -15.]),
                }
            }
        };
        (cx, app, id, s, p)
    }

    /// A tool of the table: every tool that draws from a first click to a second, by a match that
    /// names each tool, so that a tool added later has no row until it is given one; and the
    /// Line's arc, its ends near-square. Which of them the add gives a direction is not written
    /// here: the table reads it from the saved files (`every_click_stores_...`).
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum Tool { Line, Path, Centreline, Slot, Rectangle, CentreRectangle, Circle, Arc }

    fn tools() -> Vec<Tool> {
        use crate::SketchTool as S;
        let row = |t: S| match t {
            S::Line => Some(Tool::Line),
            S::Path => Some(Tool::Path),
            S::Centreline => Some(Tool::Centreline),
            S::Slot => Some(Tool::Slot),
            S::Rectangle => Some(Tool::Rectangle),
            S::CentreRectangle => Some(Tool::CentreRectangle),
            S::Circle => Some(Tool::Circle),
            // One click, or no drawing: nothing runs from a first click to a second.
            S::Pick | S::Dimension | S::Trim | S::Point => None,
        };
        [S::Line, S::Path, S::Centreline, S::Slot, S::Rectangle, S::CentreRectangle, S::Circle, S::Pick, S::Dimension, S::Trim, S::Point]
            .into_iter().filter_map(row).chain([Tool::Arc]).collect()
    }

    fn choose(cx: &mut Cx, app: &mut App, tool: Tool) {
        use crate::SketchTool as S;
        let t = match tool {
            Tool::Line | Tool::Arc => S::Line,
            Tool::Path => S::Path,
            Tool::Centreline => S::Centreline,
            Tool::Slot => S::Slot,
            Tool::Rectangle => S::Rectangle,
            Tool::CentreRectangle => S::CentreRectangle,
            Tool::Circle => S::Circle,
        };
        if t == S::Line { line_tool(cx, app); return; }
        assert!(app.command(cx, Command::Sketch(crate::SketchCommand::Tool(t))));
    }

    fn save(cx: &mut Cx, app: &mut App, name: &str) -> Document {
        let place = crate::tests::temp_place::TempPlace::new(name);
        let path = place.join(format!("{name}.solid"));
        app.s.path = Some(path.clone());
        assert!(app.command(cx, Command::Save));
        crate::tests::wait_for_file(cx, app);
        Document::open(&path).unwrap()
    }

    /// A cell: the start, the pointer brought to `p`, the cue read, the click, the shape ended,
    /// the document saved and read back. Returns the Horizontals and Verticals the add made, and
    /// whether the two degrees weighed the click.
    fn cell(tool: Tool, on: On, seg: Seg, start: Start, dir: Dir) -> Result<(usize, bool), String> {
        let (mut cx, mut app, id, s, p) = set_up(on, seg, start, dir);
        choose(&mut cx, &mut app, tool);
        let before: Vec<u32> = app.s.doc.sketch_geometry(id).unwrap().constraints.iter().map(|(k, _)| *k).collect();
        let curves_before = app.s.doc.sketch_geometry(id).unwrap().curves.len();
        click_at(&mut cx, &mut app, s);
        let from = *drawing(&app).corners.first().ok_or("the start placed nothing")?;
        if tool == Tool::Arc { assert!(app.command(&mut cx, Command::Sketch(crate::SketchCommand::Arc))); }
        // Away, so that the next click is not on the last one's place.
        hover_at(&mut cx, &mut app, [from[0] + 13., from[1] + 17.]);
        hover_at(&mut cx, &mut app, p);
        let squares = drawing(&app).squares_clicks();
        let want = by_hand(&app, &scene(&app, id), from, p)?;
        let lines = scene(&app, id).lines;
        let near = |a: P2, b: P2| (a[0] - b[0]).abs() <= 1e-9 && (a[1] - b[1]).abs() <= 1e-9;
        let said = status(&cx, &app);
        let said_tie = said.contains("goes on") || said.contains("puts the last corner on");
        let segment = matches!(tool, Tool::Line | Tool::Path | Tool::Centreline | Tool::Slot);
        let end = if segment {
            let cued = cue(&cx, &app);
            let said_direction = said.contains(", horizontal") || said.contains(", vertical");
            let end = cued.end.ok_or_else(|| format!("no segment cued: {said:?}"))?;
            if !near(end, want.corner) || said_direction != want.direction || said_tie != want.tied {
                return Err(format!("the cue {said:?} drew to {end:?}; by hand {want:?}"));
            }
            end
        } else {
            let end = drawing(&app).pointer().ok_or("no pointer")?;
            if !near(end, want.corner) || (said_tie && !want.tied) {
                return Err(format!("the cue {said:?} at {end:?}; by hand {want:?}"));
            }
            end
        };
        click_at(&mut cx, &mut app, p);
        let (u, v) = (end[0] - from[0], end[1] - from[1]);
        let k = 5. / u.hypot(v);
        match tool {
            // The width, 5 mm to the side of the second centre; the arc's point, off its middle.
            Tool::Slot => click_at(&mut cx, &mut app, [end[0] - v * k, end[1] + u * k]),
            Tool::Arc => click_at(&mut cx, &mut app, [(from[0] + end[0]) / 2. - v * k, (from[1] + end[1]) / 2. + u * k]),
            // The Path ends with Return; Escape cancels it.
            Tool::Path => { app.sketch_key(&mut cx, KeyCode::ReturnKey, false); }
            _ => {}
        }
        finish(&mut cx, &mut app);
        let done = status(&cx, &app);
        let saved = save(&mut cx, &mut app, &format!("landing-{tool:?}-{on:?}-{seg:?}-{start:?}-{dir:?}"));
        let g = saved.sketch_geometry(id).unwrap();
        let datum = |q: u32| crate::features::sketch(&saved, id).unwrap().is_datum_point(q);
        let at = |q: u32| g.points.iter().find(|(k, _)| *k == q).unwrap().1;
        let added: Vec<Constraint> = g.constraints.iter().filter(|(k, _)| !before.contains(k)).map(|(_, c)| *c).collect();
        let directions = added.iter().filter(|c| matches!(c, Constraint::Horizontal(_) | Constraint::Vertical(_))).count();
        let point_at = |q: P2| g.points.iter().find(|(_, x)| near(*x, q)).map(|(k, _)| *k);
        match tool {
            Tool::Line | Tool::Path | Tool::Centreline => {
                // (i) and (ii): the side from the start, where it was, to the cue's point.
                let Some(&(line, (a, b))) = g.curves.iter().filter_map(|(k, c)| match c {
                    Curve::Line { .. } => c.ends().map(|e| (*k, e)),
                    _ => None,
                }).collect::<Vec<_>>().iter().find(|(_, (a, b))| near(at(*a), from) && near(at(*b), end)) else {
                    let all: Vec<_> = g.curves.iter().filter_map(|(_, c)| c.ends()).map(|(a, b)| (at(a), at(b))).collect();
                    return Err(format!("no saved side {from:?}-{end:?} (cue {said:?}, {done:?}); saved {all:?}"));
                };
                // (iii): what the commit added is the start's own ties, the side's direction where
                // the cue said one, and the end's ties where it said one.
                let mut direction = false;
                let mut tied = g.curves.iter().any(|(k, c)| *k != line && c.ends().is_some_and(|(x, y)| x == b || y == b));
                for c in &added {
                    match *c {
                        Constraint::Horizontal(l) | Constraint::Vertical(l) if l == line => direction = true,
                        // An axis is made where it is first used: its ends are fixed.
                        Constraint::Fix(q) if datum(q) => {}
                        Constraint::PointOn(q, _) if q == a => {}
                        Constraint::Coincident(q, r) if q == a || r == a => {}
                        Constraint::PointOn(q, _) if q == b => tied = true,
                        Constraint::Coincident(q, r) if q == b || r == b => tied = true,
                        other => return Err(format!("the commit added {other:?}, which the cue did not name: {said:?}")),
                    }
                }
                // A direction or a tie the sketch already holds is not added (N-145): the side is
                // exactly so, the end exactly on the line it was named on (a start on an axis and
                // the side along it hold the end there).
                let (pa, pb) = (at(a), at(b));
                let level = pa[0] == pb[0] || pa[1] == pb[1];
                let held_on = lines.iter().any(|&l| to_line(pb, l).0 == 0. && to_line(pa, l).0 == 0.);
                if (direction || (want.direction && level)) != want.direction || (tied || (want.tied && held_on)) != want.tied {
                    return Err(format!("saved: direction {direction} (level {level}), tied {tied}; by hand {want:?}; cue {said:?}"));
                }
            }
            Tool::Slot => {
                // (i) and (ii): the centres where the start was and where the cue said; (iii) its
                // sides' directions where the cue said one, the centre's ties where it said one.
                let (Some(a), Some(b)) = (point_at(from), point_at(end)) else {
                    return Err(format!("no saved centres {from:?}, {end:?} ({done:?}): {:?}", g.points));
                };
                let mut tied = added.iter().any(|c| matches!(*c, Constraint::PointOn(q, _) if q == b)
                    || matches!(*c, Constraint::Coincident(q, r) if (q == b || r == b) && q != a && r != a));
                tied |= g.curves.iter().take(curves_before).any(|(_, c)| c.ends().is_some_and(|(x, y)| x == b || y == b));
                let level = from[0] == end[0] || from[1] == end[1];
                let held_on = lines.iter().any(|&l| to_line(end, l).0 == 0. && to_line(from, l).0 == 0.);
                if (directions > 0 || (want.direction && level)) != want.direction || (tied || (want.tied && held_on)) != want.tied {
                    return Err(format!("saved: {directions} directions (level {level}), tied {tied}; by hand {want:?}; cue {said:?}; {done:?}"));
                }
            }
            Tool::Rectangle | Tool::CentreRectangle | Tool::Circle | Tool::Arc => {
                // Nothing moves: the first click and the second are where they were placed.
                let made = g.curves.len() > curves_before;
                let flat = matches!(tool, Tool::Rectangle | Tool::CentreRectangle) && (u == 0. || v == 0.);
                if flat {
                    // A rectangle of no height is refused, and nothing is made.
                    if made { return Err(format!("a flat rectangle was made: {done:?}")); }
                    return Ok((directions, squares));
                }
                let found = match tool {
                    Tool::Circle => point_at(from).is_some() && g.curves.iter().any(|(_, c)| matches!(c,
                        Curve::Circle { radius, .. } if (*radius - u.hypot(v)).abs() <= 1e-9)),
                    Tool::CentreRectangle => point_at(end).is_some() && point_at([2. * from[0] - end[0], 2. * from[1] - end[1]]).is_some(),
                    _ => point_at(from).is_some() && point_at(end).is_some(),
                };
                if !made || !found {
                    return Err(format!("moved or not made ({done:?}): from {from:?}, end {end:?}; saved {:?}", g.points));
                }
                // The arc and the circle are given no direction.
                if matches!(tool, Tool::Circle | Tool::Arc) && directions > 0 {
                    return Err(format!("{directions} directions on an arc or a circle: {done:?}"));
                }
            }
        }
        Ok((directions, squares))
    }

    /// N-160, ruling 3 (review AF's F2): no click makes a line of no length. Where the origin or
    /// an end of the part's edge lies at the chain's last corner (a typed end landed on it, or an
    /// Alt click placed it there), the cue says the click puts the last corner on it and ends
    /// the line, and the click does: the saved corner is tied to it and no side of 0 mm is made.
    /// `main` drew "Segment 0 mm" and the click added a side of no length.
    #[test]
    fn a_click_on_the_origin_or_an_edge_end_at_the_last_corner_joins_it_and_ends_the_line() {
        let mut failures = Vec::new();
        for (what, target) in [("the origin", [0., 0.]), ("the part's corner", [20., 15.])] {
            for typed in [false, true] {
                let (mut cx, mut app, id) = open();
                if what != "the origin" { face_sketch(&mut app, id); }
                line_tool(&mut cx, &mut app);
                let (s1, s2) = ([target[0] - 30., target[1] + 30.], [target[0] - 30., target[1]]);
                click_at(&mut cx, &mut app, s1);
                click_at(&mut cx, &mut app, s2);
                if typed {
                    hover(&mut cx, &mut app, [target[0] - 10., target[1]]);
                    type_in(&mut cx, &mut app, "30");
                    return_in_field(&mut cx, &mut app, "30");
                } else {
                    hover(&mut cx, &mut app, target);
                    press_as(&mut cx, &mut app, target, Snap::Free, false);
                }
                hover(&mut cx, &mut app, [target[0] - 13., target[1] + 17.]);
                hover_at(&mut cx, &mut app, target);
                let said = status(&cx, &app);
                let pointer = drawing(&app).pointer().unwrap();
                let done = press(&mut cx, &mut app, pointer, false);
                let saved = save(&mut cx, &mut app, &format!("join-{}-{typed}", what.len()));
                let g = saved.sketch_geometry(id).unwrap();
                let at = |q: u32| g.points.iter().find(|(k, _)| *k == q).unwrap().1;
                let sides: Vec<(P2, P2)> = g.curves.iter().filter(|(k, _)| crate::features::sketch(&saved, id).unwrap().datum_axis(*k).is_none())
                    .filter_map(|(_, c)| c.ends()).map(|(a, b)| (at(a), at(b))).collect();
                let short = sides.iter().any(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6);
                // The chain's last side, from its second corner: its end is tied to the target by
                // a relation, or is the part's corner's own point (a snap to the part).
                let near_to = |q: P2, r: P2| (q[0] - r[0]).hypot(q[1] - r[1]) < 1e-6;
                let last = g.curves.iter().filter_map(|(k, c)| c.ends().map(|e| (*k, e)))
                    .find(|&(_, (a, b))| near_to(at(a), s2) && near_to(at(b), target));
                let tied = last.is_some_and(|(k, (_, b))| g.constraints.iter().any(|(_, c)| matches!(*c,
                    Constraint::Coincident(p, q) if p == b || q == b) || matches!(*c, Constraint::PointOn(p, _) if p == b))
                    || g.curves.iter().any(|(j, c)| *j != k && c.ends().is_some_and(|(p, q)| p == b || q == b)));
                if !said.contains(", and ends the line") || in_progress(&app) || short || !tied {
                    failures.push(format!("{what}, typed {typed}: the cue {said:?}; the click {done:?}; open {}; sides {sides:?}; tied {tied}", in_progress(&app)));
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }


    /// The answer weighs the square only for a click that makes a straight segment the add can
    /// give a direction: every other click takes the thing's place where the pointer is on it, as
    /// before, though the pointer is level with the last corner (an arc's end beside a line goes
    /// on the line, at (21, -10), not at (20, -10)).
    #[test]
    fn another_tool_s_click_on_a_line_level_with_its_first_corner_goes_on_the_line() {
        let (mut cx, mut app, id) = open();
        app.s.doc.sketch_add_path(id, [21., -40.], &[solid_engine::Segment::Line { to: [21., 40.] }], &[]).unwrap();
        line_tool(&mut cx, &mut app);
        click_at(&mut cx, &mut app, [-10., -10.]);
        assert!(app.command(&mut cx, Command::Sketch(crate::SketchCommand::Arc)));
        hover_at(&mut cx, &mut app, [20., -10.]);
        let said = status(&cx, &app);
        assert!(said.contains("goes on Line 1, at (21, -10)"), "{said}");
        click_at(&mut cx, &mut app, [20., -10.]);
        click_at(&mut cx, &mut app, [5., 5.]);
        finish(&mut cx, &mut app);
        let g = app.s.doc.sketch_geometry(id).unwrap();
        assert!(g.points.iter().any(|(_, p)| *p == [21., -10.]), "{:?}", g.points);
    }


    /// N-161, G2: a click whose Alt differs from the cue's (no key event told the cue of it, as
    /// through the remote control) makes the cue again with its own before it stores. A squared
    /// cue then an Alt click stores the free place; an Alt cue then a plain click stores the
    /// square. The branch stored the first free while the cue said "horizontal".
    #[test]
    fn a_click_whose_alt_differs_from_the_cue_s_stores_by_its_own() {
        for alt_click in [true, false] {
            let (mut cx, mut app, id) = open();
            line_tool(&mut cx, &mut app);
            click_at(&mut cx, &mut app, [5., 1.]);
            hover_at(&mut cx, &mut app, [20., 20.]);
            let (cue_snap, click_snap) = if alt_click { (Snap::Grid, Snap::Free) } else { (Snap::Free, Snap::Grid) };
            app.sketch_hover_at(&mut cx, [35., 1.5], [35., 1.5], cue_snap, REACH);
            let said = status(&cx, &app);
            viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: [35., 1.5], raw: [35., 1.5], reach: REACH, snap: click_snap, additive: false, double: false });
            finish(&mut cx, &mut app);
            let saved = save(&mut cx, &mut app, &format!("alt-{alt_click}"));
            let g = saved.sketch_geometry(id).unwrap();
            let at = |q: u32| g.points.iter().find(|(k, _)| *k == q).unwrap().1;
            let side = g.curves.iter().find_map(|(_, c)| c.ends()).map(|(a, b)| (at(a), at(b))).unwrap();
            let level = g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Horizontal(_)));
            let want = if alt_click { ([5., 1.], [35., 1.5], false) } else { ([5., 1.], [35., 1.], true) };
            assert_eq!((side.0, side.1, level), want, "Alt click {alt_click}; the cue before it {said:?}");
        }
    }


    /// N-161: what is typed keeps what it has on `main`. The Centreline reads no size (Return
    /// says so and makes nothing, a length and an angle of 90 alike); the Slot reads only its
    /// width, after both centres are clicked: centres clicked square and within the two degrees
    /// take the Horizontal as on `main`, and the centres stay where the cue drew them.
    #[test]
    fn a_typed_centreline_or_slot_keeps_what_it_has_on_main() {
        for text in ["30", "30 90"] {
            let (mut cx, mut app, id) = open();
            choose(&mut cx, &mut app, Tool::Centreline);
            click_at(&mut cx, &mut app, [0., 0.]);
            hover_at(&mut cx, &mut app, [5., 20.]);
            type_in(&mut cx, &mut app, text);
            return_in_field(&mut cx, &mut app, text);
            let g = app.s.doc.sketch_geometry(id).unwrap();
            assert!(g.curves.iter().all(|(k, _)| crate::features::sketch(&app.s.doc, id).unwrap().datum_axis(*k).is_some()),
                "{text}: {} made {:?}", status(&cx, &app), g.curves);
        }
        for (second, centres) in [([35., 0.], [35., 0.]), ([35., 0.5], [35., 0.])] {
            let (mut cx, mut app, id) = open();
            choose(&mut cx, &mut app, Tool::Slot);
            click_at(&mut cx, &mut app, [5., -10.]);
            hover_at(&mut cx, &mut app, [10., 10.]);
            hover_at(&mut cx, &mut app, [second[0], second[1] - 10.]);
            assert_eq!(status(&cx, &app), "Slot centres 30 mm, horizontal. Click the other centre");
            click_at(&mut cx, &mut app, [second[0], second[1] - 10.]);
            type_in(&mut cx, &mut app, "6");
            return_in_field(&mut cx, &mut app, "6");
            assert_eq!(status(&cx, &app), "Slot added: 2 horizontal, 4 tangent, 1 parallel, 1 diameter dimension");
            let g = app.s.doc.sketch_geometry(id).unwrap();
            assert!(g.points.iter().any(|(_, p)| *p == [5., -10.]) && g.points.iter().any(|(_, p)| *p == [centres[0], centres[1] - 10.]), "{:?}", g.points);
        }
    }

    #[test]
    fn every_click_stores_what_its_cue_said_and_its_start_stays() {
        use std::collections::BTreeMap;
        let mut cells = 0;
        let mut failures = Vec::new();
        // For each tool: the directions the add made on nothing within two degrees, and on
        // nothing not square; and whether the two degrees weighed its click.
        let mut reads: BTreeMap<Tool, (usize, usize, bool)> = BTreeMap::new();
        for tool in tools() {
            for on in ONS {
                for seg in SEGS {
                    for start in STARTS {
                        for dir in [Dir::H, Dir::V] {
                            cells += 1;
                            let result = std::panic::catch_unwind(|| cell(tool, on, seg, start, dir))
                                .unwrap_or_else(|_| Err("panicked".into()));
                            match result {
                                Err(why) => failures.push(format!("{tool:?} {on:?} {seg:?} {start:?} {dir:?}: {why}")),
                                Ok((directions, squares)) if on == On::Nothing && start == Start::On && dir == Dir::H => {
                                    let read = reads.entry(tool).or_default();
                                    if seg == Seg::WithinTwo { read.0 = directions; read.2 = squares; }
                                    if seg == Seg::Not { read.1 = directions; }
                                }
                                Ok(_) => {}
                            }
                        }
                    }
                }
            }
        }
        // The tools whose add gives a direction a near-square click did not show, read from the
        // saved files: the two degrees weigh exactly their clicks.
        let directed: Vec<Tool> = reads.iter().filter(|(_, r)| r.0 > r.1).map(|(t, _)| *t).collect();
        let weighed: Vec<Tool> = reads.iter().filter(|(_, r)| r.2).map(|(t, _)| *t).collect();
        eprintln!("{cells} cells; the add gives a direction in {directed:?}; the click is squared in {weighed:?}");
        assert_eq!(cells, 180 * tools().len());
        assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
        assert_eq!(directed, weighed);
    }
}
