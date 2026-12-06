//! sketch9: a segment drawn square gets the same Horizontal or Vertical whether its end was
//! clicked or its length typed (rule 1), and a chain is never given a direction it already holds
//! (rule 2). The tables are generated from the lists that define the class: the way a segment is
//! drawn, its direction, where the chain starts and how it ends. Each cell is built through the
//! tool as the window drives it and asserts on the sketch that was built: the relations on the
//! drawn segment, the receipt word for word, the degrees of freedom left, an empty redundant list.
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

/// What a cell built: (receipt, the direction relations on the drawn segments, freedom, redundant).
struct Built {
    receipt: String,
    relations: Vec<Constraint>,
    freedom: usize,
    before: usize,
    redundant: Vec<u32>,
    first_curve: u32,
}

fn build(start: Start, draw: impl FnOnce(&mut Drawing, P2, Option<u32>) -> Effect) -> Built {
    let (mut doc, id, at, existing) = sketch(start);
    let before = doc.sketch_state(id).unwrap().freedom;
    let curves = doc.sketch_geometry(id).unwrap().curves.len();
    let mut d = Drawing::default();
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
        redundant: state.redundant.clone(),
        first_curve: doc.sketch_geometry(id).unwrap().curves[curves].0,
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
                    if built.receipt != receipt || built.relations != expected_relations || built.freedom != freedom || !built.redundant.is_empty() {
                        failures.push(format!("{cell}: receipt {:?} (want {receipt:?}), relations {:?} (want {expected_relations:?}), freedom {} (want {freedom}), redundant {:?}",
                            built.receipt, built.relations, built.freedom, built.redundant));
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
                let receipt = if end == End::TypedBack { "Closed outline".to_owned() } else { format!("Outline added: {list}") };
                let freedom = built.before + 2 * (4 - usize::from(shared)) - (h + v + lengths + 2 * origin);
                let counted = (built.relations.iter().filter(|c| matches!(c, Constraint::Horizontal(_))).count(),
                    built.relations.iter().filter(|c| matches!(c, Constraint::Vertical(_))).count());
                if built.receipt != receipt || counted != (h, v) || built.freedom != freedom || !built.redundant.is_empty() {
                    failures.push(format!("{way:?} from {start:?}, {end:?}: receipt {:?} (want {receipt:?}), H/V {counted:?} (want {:?}), freedom {} (want {freedom}), redundant {:?}",
                        built.receipt, (h, v), built.freedom, built.redundant));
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
    assert!(built.redundant.is_empty());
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
