//! N-357: the table of "Dimension asks for its value".
//!
//! Makers by states by keys. These fixture lists cover the following cases:
//!
//! - **Makers.** The kinds are the driving dimensions `sketch_set_dimension` takes (`KINDS`,
//!   read from `Constraint` by `kind_of`, a match with no catch-all, so a new dimension has to be
//!   given a place here), each made by both routes (`ROUTES`: the Dimension tool, and picks
//!   first then the Dimension command), with a distance to an axis, to a part edge and a double
//!   click on a label. A distance to a line is made two ways (a point and a line; two parallel
//!   lines, law 8). A distance to a rim needs a round edge of the part, and the table's part has
//!   none. It is outside the maker count.
//! - **States.** Free; the last freedom (the dimension takes the sketch's one freedom left); one
//!   too many (the same dimension is there already); reference (every operand a part edge);
//!   unreachable (the operand that moves runs on a circle of 0.5 mm, so 12 cannot be reached);
//!   the worker's (N-393): the free state's drawing with small free circles added until the
//!   sketch has `dimension_edit::LARGE_SKETCH` curves, so that a typed value is solved on the
//!   sketch worker and its answer comes back later (the table knows it took that path because the
//!   window held a worker's edit, `App::dimension_edit`, after the input: `Win::worker_seen`).
//! - **Keys.** The nine of the measurement (nothing, digits, digits and Return, Return, Tab,
//!   Escape, a click on empty canvas, a click on the next line, 12 and Return in the Size field),
//!   Escape twice, Save with digits typed and with nothing typed, digits typed before the frame
//!   that gives Value the focus, a number in Size after digits in Value, and a click on empty
//!   canvas with digits typed.
//!
//! Each cell opens a window of its own on a real document. Keys and text are real events given
//! to the window (`App::handle_event`); the platform's own turn, which moves the key focus to
//! the widget given it and tells the widgets (`Event::KeyFocus`), is made as Makepad's own tests
//! make it (`cx.handle_actions`), so a text field takes typed text only when it holds the focus.
//! A click is the view's press (its count of taps) and its pick as the view hands it to
//! `sketch_pick`, after the focus has moved to the view as a press there moves it. A cell
//! asserts on the value as saved (the file Save writes, or the document as it would be written
//! with the field's text not taken), the selection, the key focus, the bar's sentence, the drawn
//! label and the tool in hand.
use super::*;
use crate::features::SketchCommand;
use crate::fields::Field;
use makepad_widgets::*;
use solid_engine::{Outline, Plane, Segment};
use solid_model::{Document, ItemId};
use std::path::PathBuf;

// --- The lists. ---

/// The driving dimensions, as `sketch_set_dimension` writes their value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind { Length, Distance, DistanceToLine, DistanceToRound, DiameterToLine, Radius, Angle, Diameter }
const KINDS: [Kind; 8] = [Kind::Length, Kind::Distance, Kind::DistanceToLine, Kind::DistanceToRound,
    Kind::DiameterToLine, Kind::Radius, Kind::Angle, Kind::Diameter];

/// The kind of a relation of the sketch; none for a relation with no value. No catch-all: a new
/// relation is given its answer here.
fn kind_of(c: Constraint) -> Option<Kind> {
    use Constraint::*;
    match c {
        Length(..) => Some(Kind::Length),
        Distance(..) => Some(Kind::Distance),
        DistanceToLine(..) => Some(Kind::DistanceToLine),
        DistanceToRound(..) => Some(Kind::DistanceToRound),
        DiameterToLine(..) => Some(Kind::DiameterToLine),
        Radius(..) => Some(Kind::Radius),
        Angle(..) => Some(Kind::Angle),
        Diameter(..) => Some(Kind::Diameter),
        // A pattern's own spacing and offset are written by the copy, not by Dimension.
        TranslationX(..) | TranslationY(..) | OffsetRadius(..) => None,
        Fix(_) | Coincident(..) | PointOn(..) | FilletCorner(..) | Horizontal(_) | Vertical(_) | HorizontalPoints(..)
        | VerticalPoints(..) | Parallel(..) | Perpendicular(..) | Tangent(..) | TangentAt(..) | Equal(..) | Midpoint(..)
        | Symmetric(..) | ArcContact(..) => None,
    }
}

/// The two ways a dimension is made: the Dimension tool, then clicks; picks, then the command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route { Tool, Picks }
const ROUTES: [Route; 2] = [Route::Tool, Route::Picks];

impl Route {
    /// The input that names the route in the program.
    fn command(self) -> SketchCommand {
        match self {
            Route::Tool => SketchCommand::Tool(SketchTool::Dimension),
            Route::Picks => SketchCommand::Constrain(Command::Dimension),
        }
    }
}

/// What the dimension is made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// A line, then empty space (Length).
    Line,
    /// Two points.
    Points,
    /// A point and a line.
    PointLine,
    /// Two parallel lines (law 8).
    Gap,
    /// A point across a centreline (the axis's diameter).
    AcrossCentreline,
    /// An arc (Radius).
    Arc,
    /// Two lines at an angle.
    Lines,
    /// A circle (Diameter).
    Circle,
    /// A point and the sketch's horizontal axis.
    ToAxis,
    /// A sketch point and an edge of the part.
    ToPartEdge,
}

impl Shape {
    /// The kind the shape makes.
    fn kind(self) -> Kind {
        match self {
            Shape::Line => Kind::Length,
            Shape::Points => Kind::Distance,
            Shape::PointLine | Shape::Gap | Shape::ToAxis | Shape::ToPartEdge => Kind::DistanceToLine,
            Shape::AcrossCentreline => Kind::DiameterToLine,
            Shape::Arc => Kind::Radius,
            Shape::Lines => Kind::Angle,
            Shape::Circle => Kind::Diameter,
        }
    }
}

/// The shapes that make each kind; none for a kind the table cannot make, with the reason.
fn shapes(kind: Kind) -> Result<&'static [Shape], &'static str> {
    Ok(match kind {
        Kind::Length => &[Shape::Line],
        Kind::Distance => &[Shape::Points],
        Kind::DistanceToLine => &[Shape::PointLine, Shape::Gap],
        Kind::DistanceToRound => return Err("a distance to a rim needs a round edge of the part, and the table's part has none"),
        Kind::DiameterToLine => &[Shape::AcrossCentreline],
        Kind::Radius => &[Shape::Arc],
        Kind::Angle => &[Shape::Lines],
        Kind::Diameter => &[Shape::Circle],
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Maker {
    Made(Shape, Route),
    DoubleClick,
}

/// Every maker: each kind's shapes by both routes, the axis and the part edge by both routes,
/// and a double click on a label.
fn makers() -> Vec<Maker> {
    let mut out = Vec::new();
    for kind in KINDS {
        let Ok(list) = shapes(kind) else { continue };
        for &shape in list {
            for route in ROUTES { out.push(Maker::Made(shape, route)); }
        }
    }
    for shape in [Shape::ToAxis, Shape::ToPartEdge] {
        for route in ROUTES { out.push(Maker::Made(shape, route)); }
    }
    out.push(Maker::DoubleClick);
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State { Free, Last, Over, Reference, Unreachable, Worker }
const STATES: [State; 6] = [State::Free, State::Last, State::Over, State::Reference, State::Unreachable, State::Worker];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key {
    None, Digits, DigitsReturn, Return, Tab, Escape, ClickEmpty, ClickNextLine, SizeReturn,
    EscapeTwice, SaveTyped, SaveUntyped, DigitsBeforeFrame, SizeAfterDigits, ClickTyped,
}
const KEYS: [Key; 15] = [Key::None, Key::Digits, Key::DigitsReturn, Key::Return, Key::Tab, Key::Escape,
    Key::ClickEmpty, Key::ClickNextLine, Key::SizeReturn, Key::EscapeTwice, Key::SaveTyped, Key::SaveUntyped,
    Key::DigitsBeforeFrame, Key::SizeAfterDigits, Key::ClickTyped];

/// Why a cell is not made, if it is not.
fn not_made(maker: Maker, state: State) -> Option<&'static str> {
    match (maker, state) {
        (Maker::DoubleClick, State::Over) => Some("a double click places nothing, so there is no second of it"),
        (Maker::Made(Shape::ToPartEdge, _), State::Reference) => Some("a part point to a part edge is the point-and-line kind's reference cell"),
        (Maker::Made(shape, _), State::Reference)
            if !matches!(shape, Shape::Line | Shape::Points | Shape::PointLine | Shape::Gap) =>
            Some("the table's part has no part edge of that kind (round edges, two lines at an angle, a centreline, the axes are the sketch's)"),
        _ => None,
    }
}

/// How the bar names the dimension at its placement.
#[derive(Clone, Copy, Debug)]
enum Says {
    /// The bar begins with the name and its value (the ask, or a double click's selection).
    First,
    /// One too many: "… Conflicts with <name> = …".
    Conflicts,
    /// A reference by the tool: "Added <name> = … (reference)".
    Added,
    /// The bar does not name it, and why.
    Unnamed(&'static str),
}

/// What each maker must make on the table's own drawing, written by hand (N-386, N-389): the kind
/// of relation and its name as the bar shows it, per state where the state's drawing changes the
/// name. Never read from what was made: a relation of the wrong kind must fail here.
fn expected(maker: Maker, state: State) -> (Kind, &'static str, Says) {
    // The worker's state is the free state's drawing, with circles after it.
    let state = if state == State::Worker { State::Free } else { state };
    use self::Kind as K;
    use self::Says::*;
    use self::Shape as S;
    use self::State::*;
    const PICKS_REFERENCE: Says = Unnamed("a reference by picks is received as \"Dimension added (reference)\", as on main (law 7 asks nothing)");
    let says = |state: State, route: Route| match state {
        Free | Last | Unreachable | Worker => First,
        Over => Conflicts,
        Reference => if route == Route::Tool { Added } else { PICKS_REFERENCE },
    };
    let Maker::Made(shape, route) = maker else {
        return match state {
            Reference => (K::Length, "Length 2", First),
            _ => (K::Length, "Length 1", First),
        };
    };
    match (shape, state) {
        (_, Worker) => unreachable!("judged as the free state"),
        (S::Line, Reference) => (K::Length, "Length 3", says(state, route)),
        (S::Line, _) => (K::Length, "Length 1", says(state, route)),
        // Two points of the part's rear edge: received as "Dimension added (reference)" by both routes.
        (S::Points, Reference) => (K::Distance, "Distance 1", PICKS_REFERENCE),
        (S::Points, _) => (K::Distance, "Distance 1", says(state, route)),
        (S::PointLine, Free | Unreachable) => (K::DistanceToLine, "Distance Point 13 to Line 2", says(state, route)),
        (S::PointLine, Last | Over) => (K::DistanceToLine, "Distance Point 5 to Line 1", says(state, route)),
        (S::PointLine, Reference) => (K::DistanceToLine, "Distance Point 7 to Extrude 1 edge (Line 1 / end)", says(state, route)),
        (S::Gap, Reference) => match route {
            Route::Tool => (K::DistanceToLine, "Distance Point 11 to Extrude 1 edge (Line 3 / end)", Added),
            Route::Picks => (K::DistanceToLine, "Distance Point 5 to Extrude 1 edge (Line 3 / end)", PICKS_REFERENCE),
        },
        (S::Gap, _) => (K::DistanceToLine, "Distance Point 1 to Line 2", says(state, route)),
        // The tool's label placed across the centreline makes the diameter; picks and then the
        // command have no label to place and make the radius. One too many is the tool's diameter
        // placed first, by both routes.
        (S::AcrossCentreline, Unreachable) if route == Route::Tool => (K::DiameterToLine, "Diameter 2", First),
        (S::AcrossCentreline, Over) => (K::DiameterToLine, "Diameter 1", Conflicts),
        (S::AcrossCentreline, _) if route == Route::Tool => (K::DiameterToLine, "Diameter 1", First),
        (S::AcrossCentreline, Free | Unreachable) => (K::DistanceToLine, "Radius Point 13 to Line 5", First),
        (S::AcrossCentreline, _) => (K::DistanceToLine, "Radius Point 3 to Line 2", First),
        (S::Arc, _) => (K::Radius, "Radius 1", says(state, route)),
        (S::Lines, _) => (K::Angle, "Angle 1", says(state, route)),
        (S::Circle, Unreachable) => (K::Diameter, "Diameter 2", First),
        (S::Circle, _) => (K::Diameter, "Diameter 1", says(state, route)),
        (S::ToAxis, Free | Unreachable) => (K::DistanceToLine, "Distance Point 13 to Horizontal axis", First),
        (S::ToAxis, _) => (K::DistanceToLine, "Distance Point 3 to Horizontal axis", says(state, route)),
        (S::ToPartEdge, Over) => (K::DistanceToLine, "Distance Point 11 to Extrude 1 edge (Line 3 / end)",
            Unnamed("one too many on a part edge is refused as on main, whose sentence names it \"Distance Point 11 to Line 8\" by the tool and not at all by picks")),
        (S::ToPartEdge, _) => (K::DistanceToLine, "Distance Point 11 to Extrude 1 edge (Line 3 / end)", says(state, route)),
    }
}

// --- The documents. ---

/// The part of review BH's guide: Sketch 3 on Extrude 1's top face, with the front and rear edges
/// converted (curves 5 and 6, Points 5 to 8), a reference Length 2 on the front edge, the
/// rectangle tied to it and a centreline at x = -15 (curve 7, Points 9 and 10).
pub(super) const GUIDE: &str = include_str!("../../../docs/notes/2026-12-14/areawait1-handback-evidence/guide.solid.unchecked");
pub(super) const GUIDE_SKETCH: ItemId = 6;
const FRONT: u32 = 5;
const REAR: u32 = 6;
const REAR_START: u32 = 7;
const REAR_END: u32 = 8;
const CENTRELINE: u32 = 7;
const REFERENCE_LENGTH: u32 = 7;

/// The plain sketch's geometry by name.
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Ids { pub(super) l1: u32, pub(super) l2: u32, l3: u32, l4: u32, pub(super) circle: u32, pub(super) arc: u32, point: u32, centreline: u32 }

/// A document and what the cell needs of it.
pub(super) struct Made { pub(super) json: String, pub(super) sketch: ItemId, pub(super) ids: Ids, pub(super) part: bool }

fn line_ends(doc: &Document, sketch: ItemId, curve: u32) -> (u32, u32) {
    match lookup(&doc.sketch_geometry(sketch).unwrap().curves, curve) {
        Some(Curve::Line { a, b }) => (a, b),
        other => panic!("curve {curve} is not a line: {other:?}"),
    }
}

fn centre(doc: &Document, sketch: ItemId, curve: u32) -> u32 {
    lookup(&doc.sketch_geometry(sketch).unwrap().curves, curve).and_then(Curve::center).unwrap()
}

pub(super) fn new_curve(doc: &Document, sketch: ItemId, known: &[u32]) -> u32 {
    doc.sketch_geometry(sketch).unwrap().curves.iter().map(|c| c.0).find(|k| !known.contains(k)).unwrap()
}

pub(super) fn curve_ids(doc: &Document, sketch: ItemId) -> Vec<u32> {
    doc.sketch_geometry(sketch).unwrap().curves.iter().map(|c| c.0).collect()
}

fn line(doc: &mut Document, sketch: ItemId, a: P2, b: P2) -> u32 {
    doc.sketch_add_path(sketch, a, &[Segment::Line { to: b }], &[]).unwrap()[0]
}

/// Where the plain sketch's geometry is drawn; the last-freedom sketches move a few of them so
/// that their relations hold as drawn.
#[derive(Clone, Copy)]
pub(super) struct Places { l3_end: P2, arc_through: P2, point: P2, centreline: (P2, P2) }
pub(super) const FREE_PLACES: Places = Places { l3_end: [-20., 35.], arc_through: [30., -30.], point: [50., 20.], centreline: ([70., -50.], [70., 50.]) };

/// A sketch on Top of a new document with the geometry wanted (the next line, L4, always).
pub(super) fn plain(want: &[&str], places: Places) -> (Document, ItemId, Ids) {
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    let mut ids = Ids::default();
    let has = |name: &str| want.contains(&name);
    if has("l1") { ids.l1 = line(&mut doc, s, [20., 20.], [30., 20.]); }
    if has("l2") { ids.l2 = line(&mut doc, s, [20., 40.], [40., 40.]); }
    if has("l3") { ids.l3 = line(&mut doc, s, [-40., 20.], places.l3_end); }
    ids.l4 = line(&mut doc, s, [-40., 50.], [-20., 50.]);
    if has("circle") {
        let known = curve_ids(&doc, s);
        doc.sketch_add(s, Outline::Circle { center: [-30., -30.], radius: 10. }).unwrap();
        ids.circle = new_curve(&doc, s, &known);
    }
    if has("arc") {
        ids.arc = doc.sketch_add_path(s, [20., -40.], &[Segment::Arc { through: places.arc_through, to: [40., -40.] }], &[]).unwrap()[0];
    }
    if has("point") { ids.point = doc.sketch_add_point(s, places.point, &[]).unwrap(); }
    if has("centreline") {
        let (a, b) = places.centreline;
        ids.centreline = line(&mut doc, s, a, b);
        let (pa, pb) = line_ends(&doc, s, ids.centreline);
        let json = doc.to_json();
        let drawn = format!("\"type\": \"line\", \"a\": {pa}, \"b\": {pb}, \"drawing\": true");
        assert_eq!(json.matches(&drawn).count(), 1, "the centreline's line in the file");
        doc = Document::from_json(&json.replace(&drawn, &format!("\"type\": \"line\", \"a\": {pa}, \"b\": {pb}, \"construction\": true"))).unwrap();
    }
    (doc, s, ids)
}

const ALL: [&str; 7] = ["l1", "l2", "l3", "circle", "arc", "point", "centreline"];

fn constrain(doc: &mut Document, sketch: ItemId, cs: &[Constraint]) {
    for &c in cs {
        doc.sketch_constrain_many(sketch, &[c]).unwrap_or_else(|e| panic!("{c:?}: {e}"));
    }
}

/// A circle of 0.5 mm, held where it is, through the point at `p`, its centre `toward` from it
/// turned by 30 degrees: off the circle's extremes along the axes, where the solver takes a
/// dimension of the point for one the circle already holds.
fn cage(doc: &mut Document, sketch: ItemId, point: u32, toward: P2) {
    let at = lookup(&doc.sketch_geometry(sketch).unwrap().points, point).unwrap();
    let known = curve_ids(doc, sketch);
    let n = toward[0].hypot(toward[1]);
    let (sin, cos) = std::f64::consts::FRAC_PI_6.sin_cos();
    let toward = [(toward[0] * cos - toward[1] * sin) / n, (toward[0] * sin + toward[1] * cos) / n];
    let c = [at[0] + 0.5 * toward[0], at[1] + 0.5 * toward[1]];
    doc.sketch_add(sketch, Outline::Circle { center: c, radius: 0.5 }).unwrap();
    let circle = new_curve(doc, sketch, &known);
    let centre = centre(doc, sketch, circle);
    constrain(doc, sketch, &[Constraint::Fix(centre)]);
    doc.sketch_constrain_dimension(sketch, Constraint::Diameter(circle, 1.), None).unwrap();
    constrain(doc, sketch, &[Constraint::PointOn(point, circle)]);
}

/// The guide part as opened, with a free sketch point added where `at`.
fn guide_with_point(at: P2) -> (Document, u32) {
    let mut doc = Document::from_json(GUIDE).unwrap();
    let p = doc.sketch_add_point(GUIDE_SKETCH, at, &[]).unwrap();
    (doc, p)
}

/// Small free circles, out of the way of every click, added until the sketch is solved on the
/// sketch worker (`dimension_edit::large`): N-393's state whose answer comes from the worker.
pub(super) fn fill_to_worker(doc: &mut Document, s: ItemId) {
    let mut i = 0;
    while !crate::dimension_edit::large(features::sketch(doc, s).unwrap()) {
        doc.sketch_add(s, Outline::Circle { center: [150. + 4. * f64::from(i % 16), 150. + 4. * f64::from(i / 16)], radius: 1. }).unwrap();
        i += 1;
    }
}

/// The document of a cell, before its placement.
fn document(maker: Maker, state: State) -> Made {
    if state == State::Worker {
        let made = document(maker, State::Free);
        let mut doc = Document::from_json(&made.json).unwrap();
        fill_to_worker(&mut doc, made.sketch);
        return Made { json: doc.to_json(), ..made };
    }
    let shape = match maker { Maker::Made(shape, _) => Some(shape), Maker::DoubleClick => None };
    if state == State::Reference {
        return Made { json: GUIDE.into(), sketch: GUIDE_SKETCH, ids: Ids { l4: CENTRELINE, ..Default::default() }, part: true };
    }
    if shape == Some(Shape::ToPartEdge) {
        let at = if state == State::Free { [20., 0.] } else { [-15., 0.] };
        let (mut doc, p) = guide_with_point(at);
        let s = GUIDE_SKETCH;
        match state {
            State::Last | State::Over => constrain(&mut doc, s, &[Constraint::Fix(1), Constraint::Fix(9), Constraint::Fix(10), Constraint::PointOn(p, CENTRELINE)]),
            State::Unreachable => cage(&mut doc, s, p, [1., 0.]),
            _ => {}
        }
        let ids = Ids { point: p, l4: CENTRELINE, ..Default::default() };
        return Made { json: doc.to_json(), sketch: s, ids, part: true };
    }
    // The double click's dimension is Length on L1, made by the model as setup.
    let length_on_l1 = |doc: &mut Document, s: ItemId, ids: &Ids| {
        doc.sketch_constrain_dimension(s, Constraint::Length(ids.l1, 10.), None).unwrap();
    };
    let (doc, s, ids) = match state {
        State::Free => {
            let (mut doc, s, ids) = plain(&ALL, FREE_PLACES);
            if maker == Maker::DoubleClick { length_on_l1(&mut doc, s, &ids); }
            (doc, s, ids)
        }
        State::Last | State::Over => {
            let shape = shape.unwrap_or(Shape::Line);
            let mut places = FREE_PLACES;
            let want: &[&str] = match shape {
                Shape::Line => &["l1"],
                Shape::Points | Shape::Gap => &["l1", "l2"],
                Shape::PointLine => { places.point = [20., 20.]; &["l2", "point"] }
                Shape::AcrossCentreline => { places.centreline = ([70., 20.], [70., 60.]); &["point", "centreline"] }
                Shape::ToAxis => { places.point = [-40., 20.]; &["point"] }
                Shape::Arc => { places.arc_through = [30., -35.]; &["arc"] }
                Shape::Lines => { places.l3_end = [-32., 26.]; &["l1", "l3"] }
                Shape::Circle => &["circle"],
                Shape::ToPartEdge => unreachable!(),
            };
            let (mut doc, s, ids) = plain(want, places);
            let (l4a, l4b) = line_ends(&doc, s, ids.l4);
            constrain(&mut doc, s, &[Constraint::Fix(l4a), Constraint::Fix(l4b)]);
            let ends = |doc: &Document, c| line_ends(doc, s, c);
            let cs: Vec<Constraint> = match shape {
                Shape::Line => { let (a, _) = ends(&doc, ids.l1); vec![Constraint::Fix(a), Constraint::Horizontal(ids.l1)] }
                // The second line's start moves up and down above the first line's start: off the
                // extreme of the distance, which the solver takes for a dimension it holds already.
                Shape::Points => {
                    let (a1, b1) = ends(&doc, ids.l1); let (a2, b2) = ends(&doc, ids.l2);
                    vec![Constraint::Fix(a1), Constraint::Fix(b1), Constraint::Fix(b2), Constraint::VerticalPoints(a2, a1)]
                }
                Shape::PointLine => { let (a2, b2) = ends(&doc, ids.l2); vec![Constraint::Fix(a2), Constraint::Fix(b2), Constraint::VerticalPoints(ids.point, a2)] }
                Shape::Gap => {
                    let (a1, b1) = ends(&doc, ids.l1); let (a2, _) = ends(&doc, ids.l2);
                    vec![Constraint::Fix(a1), Constraint::Fix(b1), Constraint::VerticalPoints(a2, a1), Constraint::Equal(ids.l2, ids.l1)]
                }
                Shape::AcrossCentreline => {
                    let (ca, cb) = ends(&doc, ids.centreline);
                    vec![Constraint::Fix(ca), Constraint::Fix(cb), Constraint::HorizontalPoints(ids.point, ca)]
                }
                Shape::ToAxis => vec![Constraint::VerticalPoints(ids.point, l4a)],
                Shape::Arc => {
                    let Some(Curve::Arc { start, end, .. }) = lookup(&doc.sketch_geometry(s).unwrap().curves, ids.arc) else { panic!("the arc") };
                    vec![Constraint::Fix(start), Constraint::Fix(end)]
                }
                Shape::Lines => {
                    let (a1, b1) = ends(&doc, ids.l1); let (a3, _) = ends(&doc, ids.l3);
                    vec![Constraint::Fix(a1), Constraint::Fix(b1), Constraint::Fix(a3), Constraint::Equal(ids.l3, ids.l1)]
                }
                Shape::Circle => vec![Constraint::Fix(centre(&doc, s, ids.circle))],
                Shape::ToPartEdge => unreachable!(),
            };
            constrain(&mut doc, s, &cs);
            if maker == Maker::DoubleClick { length_on_l1(&mut doc, s, &ids); }
            let freedom = doc.sketch_state(s).unwrap().freedom;
            // The dimension takes the one freedom left; a gap takes two, with its Parallel.
            let wanted = if maker == Maker::DoubleClick { 0 } else if shape == Shape::Gap { 2 } else { 1 };
            assert_eq!(freedom, wanted, "{maker:?} {state:?}: the sketch's freedoms before the placement");
            (doc, s, ids)
        }
        State::Unreachable => {
            let (mut doc, s, ids) = plain(&ALL, FREE_PLACES);
            let ends = |doc: &Document, c| line_ends(doc, s, c);
            match shape.unwrap_or(Shape::Line) {
                Shape::Line => { let (a, b) = ends(&doc, ids.l1); constrain(&mut doc, s, &[Constraint::Fix(a)]); cage(&mut doc, s, b, [0., 1.]); }
                Shape::Points => { let (a1, _) = ends(&doc, ids.l1); let (a2, _) = ends(&doc, ids.l2); constrain(&mut doc, s, &[Constraint::Fix(a1)]); cage(&mut doc, s, a2, [1., 0.]); }
                Shape::PointLine => { let (a2, b2) = ends(&doc, ids.l2); constrain(&mut doc, s, &[Constraint::Fix(a2), Constraint::Fix(b2)]); cage(&mut doc, s, ids.point, [1., 0.]); }
                Shape::Gap => { let (a1, _) = ends(&doc, ids.l1); let (a2, b2) = ends(&doc, ids.l2); constrain(&mut doc, s, &[Constraint::Fix(a2), Constraint::Fix(b2)]); cage(&mut doc, s, a1, [1., 0.]); }
                Shape::AcrossCentreline => { let (ca, cb) = ends(&doc, ids.centreline); constrain(&mut doc, s, &[Constraint::Fix(ca), Constraint::Fix(cb)]); cage(&mut doc, s, ids.point, [0., 1.]); }
                Shape::ToAxis => cage(&mut doc, s, ids.point, [1., 0.]),
                Shape::Arc => {
                    let Some(Curve::Arc { center, start, .. }) = lookup(&doc.sketch_geometry(s).unwrap().curves, ids.arc) else { panic!("the arc") };
                    constrain(&mut doc, s, &[Constraint::Fix(start)]);
                    cage(&mut doc, s, center, [0., 1.]);
                }
                Shape::Lines => {
                    let (a1, b1) = ends(&doc, ids.l1); let (a3, b3) = ends(&doc, ids.l3);
                    constrain(&mut doc, s, &[Constraint::Fix(a1), Constraint::Fix(b1), Constraint::Fix(a3)]);
                    cage(&mut doc, s, b3, [0.8, 0.6]);
                }
                Shape::Circle => {
                    // A held line along the circle's bottom, which the circle touches.
                    let t = line(&mut doc, s, [-45., -40.], [-15., -40.]);
                    let (ta, tb) = ends(&doc, t);
                    constrain(&mut doc, s, &[Constraint::Fix(ta), Constraint::Fix(tb), Constraint::Tangent(ids.circle, t)]);
                    let c = centre(&doc, s, ids.circle);
                    cage(&mut doc, s, c, [1., 0.]);
                }
                Shape::ToPartEdge => unreachable!(),
            }
            if maker == Maker::DoubleClick { length_on_l1(&mut doc, s, &ids); }
            (doc, s, ids)
        }
        State::Reference | State::Worker => unreachable!(),
    };
    Made { json: doc.to_json(), sketch: s, ids, part: false }
}

// --- The window. ---

/// 4 pixels to the millimetre, the sketch's origin at pixel (400, 400), up on the screen is +v.
struct Projection;
impl Projects for Projection {
    fn project(&self, p: [f64; 2]) -> Option<[f64; 2]> { Some([400. + p[0] * 4., 400. - p[1] * 4.]) }
    fn hit(&self, at: [f64; 2]) -> Option<([f64; 2], f64)> { Some(([(at[0] - 400.) / 4., (400. - at[1]) / 4.], 2.)) }
}

pub(super) struct Win {
    pub(super) cx: Cx,
    pub(super) app: App,
    _place: crate::tests::temp_place::TempPlace,
    pub(super) path: PathBuf,
    pub(super) sketch: ItemId,
    clock: f64,
    pub(super) withhold: bool,
    pub(super) framed: bool,
    // N-423 control window. Makepad still counts every mouse tap.
    pub(super) ignore_input: bool,
    /// Collect a sequence for a test of the input filter alone.
    pub(super) recorded: Option<Vec<Event>>,
    /// Inputs after which the window held an edit solved on the sketch worker (N-393).
    pub(super) worker_seen: usize,
}

pub(super) fn release_all(app: &mut App, cx: &mut Cx) {
    for answer in crate::answer_gate::ANSWERS { app.s.gate_release(answer); }
    crate::refresh::tests::round(app, cx);
}

impl Win {
    pub(super) fn in_part(made: &Made) -> Win {
        let place = crate::tests::temp_place::TempPlace::new("ask-table");
        let path = place.join("cell.solid");
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = Document::from_json(&made.json).unwrap();
        app.s.path = Some(path.clone());
        if made.part {
            app.s.worker = Some(crate::replies::display_worker());
            app.s.gate = Some(crate::answer_gate::AnswerGate::holding_all());
        }
        app.document_changed(&mut cx);
        Win { cx, app, _place: place, path, sketch: made.sketch, clock: 0., withhold: false, framed: false, ignore_input: false, recorded: None, worker_seen: 0 }
    }

    pub(super) fn open(made: &Made) -> Win {
        let mut win = Win::in_part(made);
        if made.part { release_all(&mut win.app, &mut win.cx); }
        win.app.pick(&mut win.cx, Some(made.sketch), false);
        assert!(win.app.command(&mut win.cx, crate::Command::Sketch(SketchCommand::Edit)));
        if made.part { release_all(&mut win.app, &mut win.cx); }
        win.draw();
        win
    }

    /// The platform's turn after an input, until nothing more happens: the key focus given is
    /// taken and the widgets are told (the blur goes in front of the handler's actions, in the
    /// same batch, as the platform runs it), then the actions are given to the window.
    fn settle(&mut self, mut actions: ActionsBuf) {
        for _ in 0..100 {
            let prev = self.cx.key_focus();
            self.cx.action(());
            self.cx.handle_actions();
            let focus = self.cx.key_focus();
            if focus != prev {
                let event = Event::KeyFocus(KeyFocusEvent { prev, focus });
                let mut moved = self.cx.capture_actions(|cx| self.app.handle_event(cx, &event));
                moved.extend(std::mem::take(&mut actions));
                actions = moved;
            }
            if actions.is_empty() {
                if focus == prev { return; }
                continue;
            }
            let event = Event::Actions(std::mem::take(&mut actions));
            actions = self.cx.capture_actions(|cx| self.app.handle_event(cx, &event));
        }
        panic!("the window did not settle");
    }

    pub(super) fn event(&mut self, event: Event) {
        if let Some(events) = &mut self.recorded { events.push(event); return; }
        if self.ignore_input && matches!(event, Event::MouseDown(_) | Event::MouseUp(_) |
            Event::TouchUpdate(_) | Event::KeyDown(_) | Event::KeyUp(_) | Event::TextInput(_)) {
            self.draw();
            return;
        }
        let actions = self.cx.capture_actions(|cx| self.app.handle_event(cx, &event));
        self.settle(actions);
        self.after_input();
    }

    /// After an input: an edit the window gave the sketch worker is counted and its answer waited
    /// for, as the window waits for it (its signal, then the input it held given back), until
    /// nothing is held; up to the gate's wait (N-078).
    pub(super) fn after_input(&mut self) {
        // A field the window gives the keys before it is drawn asks for the frame that draws it
        // (N-633): the window draws it, the keys held meanwhile.
        if self.framed || self.app.field_keys_waiting() { self.draw(); }
        if self.app.dimension_edit.is_none() { return; }
        self.worker_seen += 1;
        if self.withhold { return; }
        let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while self.app.dimension_edit.is_some() || self.app.input_is_held() {
            assert!(std::time::Instant::now() < deadline, "waiting for the sketch worker's answer and the input it held");
            // Keep the layout current between answers and earlier queued keys.
            if self.framed && self.cx.new_draw_event.will_redraw() { self.draw(); }
            let actions = self.cx.capture_actions(|cx| { self.app.handle_signal(cx); self.app.replay_deferred_input(cx); });
            self.settle(actions);
            // A placement in the replayed input gives Value the focus at the next frame, as does
            // any field the window gives the keys before it is drawn (N-633).
            if self.app.field_keys_waiting() || self.framed && self.app.dimension_edit.is_none() { self.draw(); }
            std::thread::yield_now();
        }
    }

    /// The window drawn, as a test window of 1400 by 900 points.
    pub(super) fn draw(&mut self) {
        for window in self.cx.windows.id_iter().collect::<Vec<_>>() {
            let geom = &mut self.cx.windows[window].window_geom;
            geom.inner_size = dvec2(1400., 900.);
            geom.dpi_factor = 1.;
        }
        self.cx.redraw_all();
        let event = Event::Draw(std::mem::take(&mut self.cx.new_draw_event));
        let actions = self.cx.capture_actions(|cx| self.app.handle_event(cx, &event));
        self.settle(actions);
    }

    pub(super) fn key(&mut self, key_code: KeyCode, logo: bool) {
        let press = KeyEvent { key_code, modifiers: KeyModifiers { logo, ..Default::default() }, is_repeat: false, time: 0. };
        self.event(Event::KeyDown(press.clone()));
        self.event(Event::KeyUp(press));
    }

    /// Text typed a key at a time: the key goes down, its character is typed, the key comes up.
    pub(super) fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            let key_code = match c {
                '0' => KeyCode::Key0, '1' => KeyCode::Key1, '2' => KeyCode::Key2, '3' => KeyCode::Key3,
                '4' => KeyCode::Key4, '5' => KeyCode::Key5, '6' => KeyCode::Key6, '7' => KeyCode::Key7,
                '8' => KeyCode::Key8, '9' => KeyCode::Key9,
                '-' => KeyCode::Minus, '/' => KeyCode::Slash, 'a' => KeyCode::KeyA, 'b' => KeyCode::KeyB, 'c' => KeyCode::KeyC,
                'f' => KeyCode::KeyF, 'q' => KeyCode::KeyQ, ' ' => KeyCode::Space,
                '+' => KeyCode::Equals, '(' => KeyCode::Key9, ')' => KeyCode::Key0,
                ',' => KeyCode::Comma, '.' => KeyCode::Period, other => panic!("no key for {other}"),
            };
            let press = KeyEvent { key_code, modifiers: KeyModifiers { shift: matches!(c, '+' | '(' | ')'), ..Default::default() }, is_repeat: false, time: 0. };
            self.event(Event::KeyDown(press.clone()));
            self.event(Event::TextInput(TextInputEvent { input: c.to_string(), ..Default::default() }));
            self.event(Event::KeyUp(press));
        }
    }

    /// The key focus moved to `area` as a press there moves it; what the move made (a field's
    /// blur) is handed back, for the batch it belongs to.
    pub(super) fn focus_to(&mut self, area: Area) -> ActionsBuf {
        self.cx.set_key_focus(area);
        let prev = self.cx.key_focus();
        self.cx.action(());
        self.cx.handle_actions();
        let focus = self.cx.key_focus();
        if focus == prev { return ActionsBuf::new(); }
        let event = Event::KeyFocus(KeyFocusEvent { prev, focus });
        self.cx.capture_actions(|cx| self.app.handle_event(cx, &event))
    }

    /// A click of the view at `at` (mm): the press takes the key focus to the view (a field's
    /// blur goes first, in its own batch), the view counts the press, and its pick is handed to
    /// `sketch_pick` as the view hands it. A blur the gate refuses gives the field its focus back
    /// and ends the view's press (`refuse_field`): then no pick comes.
    pub(super) fn click(&mut self, at: P2, label: Option<u32>, additive: bool, quick: bool) {
        let view = self.app.ui.widget(&self.cx, ids!(viewport)).area();
        let blur = self.focus_to(view);
        self.settle(blur);
        // The click's own pick waits, as the window holds it, for an answer its blur asked of
        // the sketch worker.
        self.after_input();
        if self.cx.key_focus() != view { return; }
        self.clock += if quick { 0.1 } else { 2. };
        let px = Projection.project(at).unwrap();
        let window_id = self.app.ui.window(&self.cx, ids!(main_window)).window_id().unwrap();
        let widget = self.app.ui.widget(&self.cx, ids!(viewport));
        let handled = std::cell::Cell::new(widget.area());
        let down = Event::MouseDown(MouseDownEvent {
            abs: dvec2(px[0], px[1]), button: MouseButton::PRIMARY, window_id, modifiers: Default::default(), handled, time: self.clock,
        });
        widget.handle_event(&mut self.cx, &down, &mut Scope::empty());
        let double = self.app.ui.solid_viewport(&self.cx, ids!(viewport)).last_press_second();
        let actions = self.cx.capture_actions(|cx| self.app.sketch_pick(cx, px, label.map(u64::from), additive, double, &Projection));
        self.settle(actions);
        self.after_input();
    }

    /// A label pressed where the view draws it, through the window as a person presses it
    /// (N-393): the press goes to the view, which takes the key focus (a field's blur goes
    /// first, and what it takes is drawn again), then the release, whose pick the view hands to
    /// the app with the label it finds there. A quick second press is a double click. A label
    /// drawn over its curve is the curve's on a single press, as on `main`; the double click opens
    /// the label (the view keeps the first press's label).
    pub(super) fn press_label(&mut self, id: u32, quick: bool) {
        // The frame a person sees before pressing: the plates as drawn now.
        self.draw();
        let view = self.app.ui.solid_viewport(&self.cx, ids!(viewport));
        let plate = view.label_plate(u64::from(id)).unwrap_or_else(|| panic!("label {id} is not drawn: {}", self.bar()));
        self.touch(plate.center(), quick);
    }

    pub(super) fn touch(&mut self, at: DVec2, quick: bool) {
        self.stroke(at, at, quick);
    }

    // A press in the canvas released outside it gives the view focus without picking.
    pub(super) fn canvas(&mut self) {
        let rect = self.app.ui.widget(&self.cx, ids!(viewport)).area().rect(&self.cx);
        self.stroke(rect.pos + dvec2(2., 30.), rect.pos + dvec2(-2., 30.), false);
    }

    fn stroke(&mut self, at: DVec2, end: DVec2, quick: bool) {
        self.clock += if quick { 0.1 } else { 2. };
        let window_id = self.app.ui.window(&self.cx, ids!(main_window)).window_id().unwrap();
        // Retire this test touch after its final event, as the platform does.
        use makepad_widgets::makepad_draw::event::TouchState;
        for (state, time) in [(TouchState::Start, self.clock), (TouchState::Stop, self.clock + 0.01)] {
            use makepad_widgets::makepad_draw::event::{TouchPoint, TouchUpdateEvent};
            let touch = || TouchPoint { state, abs: if state == TouchState::Start { at } else { end }, time, uid: 1, rotation_angle: 0., force: 0., radius: dvec2(1., 1.),
                handled: std::cell::Cell::new(Area::Empty), sweep_lock: std::cell::Cell::new(Area::Empty) };
            self.event(Event::TouchUpdate(TouchUpdateEvent { time, window_id, modifiers: Default::default(), touches: vec![touch()] }));
            if state == TouchState::Stop { self.cx.release_touch_captures(1); }
        }
    }

    /// A row of the tree clicked: a field that holds the focus loses it in the same batch as the
    /// row's pick, as the tree delivers it.
    pub(super) fn tree_row(&mut self, item: ItemId) {
        let blur = self.focus_to(Area::Empty);
        let actions = self.cx.capture_actions(|cx| self.app.apply_action_batch(cx, &blur, false, Some(vec![crate::actions::TreeInput::Pick(item, false, false, false)])));
        self.settle(actions);
        self.after_input();
    }

    /// The window's close asked for (a command that takes the fields' text first), and its
    /// question answered with Cancel.
    pub(super) fn close_and_cancel(&mut self) {
        let window_id = self.app.ui.window(&self.cx, ids!(main_window)).window_id().unwrap();
        self.event(Event::WindowCloseRequested(WindowCloseRequestedEvent { window_id, accept_close: std::rc::Rc::new(std::cell::Cell::new(true)) }));
        if self.app.close_prompt.is_some() { self.press(ids!(close_cancel)); }
    }

    /// A dimension selected alone by its label, as the view's label click selects it (a label
    /// drawn across its own line is not taken by a click there, which picks the line).
    pub(super) fn select_label(&mut self, id: u32) {
        let view = self.app.ui.widget(&self.cx, ids!(viewport)).area();
        let blur = self.focus_to(view);
        self.settle(blur);
        self.after_input();
        let uid = self.app.ui.widget(&self.cx, ids!(viewport)).widget_uid();
        let actions = self.cx.capture_actions(|cx| cx.widget_action(uid, ViewportAction::LabelClick { id: u64::from(id), additive: false, plane_hit: None }));
        self.settle(actions);
        self.after_input();
    }

    /// A toolbar button pressed: a field that holds the focus loses it in the same batch.
    pub(super) fn press(&mut self, button: &[LiveId]) {
        let mut actions = self.focus_to(Area::Empty);
        let uid = self.app.ui.button(&self.cx, button).widget_uid();
        actions.extend(self.cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default()))));
        self.settle(actions);
        self.after_input();
    }

    /// The Size field clicked: the field takes the focus.
    pub(super) fn click_size(&mut self) {
        let area = self.app.ui.text_input(&self.cx, ids!(sketch_size)).area();
        let blur = self.focus_to(area);
        self.settle(blur);
        self.after_input();
    }

    pub(super) fn save(&mut self) {
        self.key(KeyCode::KeyS, true);
        crate::tests::wait_for_file(&mut self.cx, &mut self.app);
    }

    pub(super) fn geometry(&self) -> solid_engine::SketchGeometry {
        self.app.s.display_geometry(self.sketch).unwrap()
    }

    pub(super) fn point(&self, id: u32) -> P2 { lookup(&self.geometry().points, id).unwrap() }

    /// A place on a curve: a third along a line, the top of a circle, the middle of an arc.
    pub(super) fn on(&self, curve: u32) -> P2 {
        let g = self.geometry();
        let at = |p| lookup(&g.points, p).unwrap();
        match lookup(&g.curves, curve).unwrap() {
            Curve::Line { a, b } => { let (a, b) = (at(a), at(b)); [a[0] + 0.3 * (b[0] - a[0]), a[1] + 0.3 * (b[1] - a[1])] }
            Curve::Circle { center, radius } => { let c = at(center); [c[0], c[1] + radius] }
            Curve::Arc { center, start, end, clockwise } => {
                let (c, s, e) = (at(center), at(start), at(end));
                let r = (s[0] - c[0]).hypot(s[1] - c[1]);
                let (a0, mut a1) = ((s[1] - c[1]).atan2(s[0] - c[0]), (e[1] - c[1]).atan2(e[0] - c[0]));
                if clockwise { while a1 > a0 { a1 -= std::f64::consts::TAU; } } else { while a1 < a0 { a1 += std::f64::consts::TAU; } }
                let m = 0.5 * (a0 + a1);
                [c[0] + r * m.cos(), c[1] + r * m.sin()]
            }
        }
    }

    pub(super) fn picked(&self) -> Vec<Pick> { self.app.s.editor.as_ref().map(|e| e.picked.clone()).unwrap_or_default() }
    pub(super) fn tool(&self) -> Option<SketchTool> { self.app.s.editor.as_ref().map(|e| e.drawing.tool) }
    pub(super) fn bar(&self) -> String { self.app.status_text() }

    /// The Value field of a dimension, if Properties shows it.
    pub(super) fn value_key(&self) -> Option<LiveId> {
        self.app.s.shown_fields.iter().find(|(_, f, _)| matches!(f, Field::Dimension(_))).map(|(k, ..)| *k)
    }

    pub(super) fn value_text(&self) -> Option<String> {
        self.value_key().map(|k| self.app.ui.text_input(&self.cx, &[k]).text())
    }

    /// The widget the key focus is with.
    pub(super) fn focus(&self) -> &'static str {
        let focus = self.cx.key_focus();
        if focus.is_empty() { return "none"; }
        if self.value_key().is_some_and(|k| self.app.ui.text_input(&self.cx, &[k]).area() == focus) { return "Value"; }
        if self.app.ui.widget(&self.cx, ids!(viewport)).area() == focus { return "view"; }
        if self.app.ui.text_input(&self.cx, ids!(sketch_size)).area() == focus { return "Size"; }
        "another widget"
    }

    pub(super) fn size_text(&self) -> String { self.app.ui.text_input(&self.cx, ids!(sketch_size)).text() }
}

/// The values of the sketch's dimensions, by id, in a document.
pub(super) fn dims(doc: &Document, sketch: ItemId) -> Vec<(u32, f64)> {
    features::sketch(doc, sketch).unwrap().constraints.iter().filter_map(|&(k, c)| Some((k, value(c)?))).collect()
}

// --- A cell. ---

/// The operands of a shape, in the order they are picked, and the places clicked for them.
fn operands(win: &Win, shape: Shape, ids: &Ids, state: State) -> Vec<(Pick, P2)> {
    let s = win.sketch;
    let doc = &win.app.s.doc;
    let point = |p: u32| (Pick::Point(p), win.point(p));
    let curve = |c: u32| (Pick::Curve(c), win.on(c));
    if state == State::Reference {
        return match shape {
            Shape::Line => vec![curve(REAR)],
            Shape::Points => vec![point(REAR_START), point(REAR_END)],
            Shape::PointLine => vec![point(REAR_START), curve(FRONT)],
            Shape::Gap => vec![curve(FRONT), curve(REAR)],
            _ => unreachable!(),
        };
    }
    match shape {
        Shape::Line => vec![curve(ids.l1)],
        Shape::Points => vec![point(line_ends(doc, s, ids.l1).0), point(line_ends(doc, s, ids.l2).0)],
        Shape::PointLine => vec![point(ids.point), curve(ids.l2)],
        Shape::Gap => vec![curve(ids.l1), curve(ids.l2)],
        Shape::AcrossCentreline => vec![point(ids.point), curve(ids.centreline)],
        Shape::Arc => vec![curve(ids.arc)],
        Shape::Lines => vec![curve(ids.l1), curve(ids.l3)],
        Shape::Circle => vec![curve(ids.circle)],
        Shape::ToAxis => { let p = win.point(ids.point); vec![point(ids.point), (Pick::Datum(SketchDatum::HorizontalAxis), [p[0] - 5., 0.])] }
        Shape::ToPartEdge => vec![point(ids.point), curve(REAR)],
    }
}

/// The dimension made by a route: its clicks with the Dimension tool, or its picks and then the
/// Dimension command. A label placed where the bar asks for it.
fn place(win: &mut Win, shape: Shape, route: Route, ids: &Ids, state: State) {
    let ops = operands(win, shape, ids, state);
    match route {
        Route::Tool => {
            win.press(ids!(sketch_dimension));
            assert_eq!(win.tool(), Some(SketchTool::Dimension), "the Dimension tool in hand: {}", win.bar());
            for &(_, at) in &ops { win.click(at, None, false, false); }
            if shape == Shape::Line {
                let at = ops[0].1;
                win.click([at[0], at[1] - 8.], None, false, false);
            }
        }
        Route::Picks => {
            for (i, &(_, at)) in ops.iter().enumerate() { win.click(at, None, i > 0, false); }
            assert_eq!(win.picked(), ops.iter().map(|o| o.0).collect::<Vec<_>>(), "picked before the command: {}", win.bar());
            assert!(matches!(route.command(), SketchCommand::Constrain(Command::Dimension)));
            win.press(ids!(sketch_dimension));
        }
    }
    if win.bar().starts_with("Click to place the label") {
        let p = ops[0].1;
        let q = ops[1].1;
        // Across a centreline the label goes on its far side, which makes the diameter; on the
        // point's side it would make the radius (`axis_dimension_measure`).
        let x = if shape == Shape::AcrossCentreline { q[0] + 0.5 * (q[0] - p[0]) } else { 0.5 * (p[0] + q[0]) };
        win.click([x, p[1] + 10.], None, false, false);
    }
}

/// What the window showed.
#[derive(Debug, Clone)]
struct Seen {
    bar: String,
    focus: &'static str,
    picked: Vec<Pick>,
    tool: Option<SketchTool>,
    value_text: Option<String>,
    size_text: String,
}

fn seen(win: &Win) -> Seen {
    Seen { bar: win.bar(), focus: win.focus(), picked: win.picked(), tool: win.tool(), value_text: win.value_text(), size_text: win.size_text() }
}

#[derive(Debug)]
struct Outcome {
    /// The dimension the cell is about: the one placed, or the one there already.
    target: Option<u32>,
    /// The kind of relation the target is, as made.
    kind: Option<Kind>,
    label: String,

    placed: Seen,
    after: Seen,
    /// The target's value as saved (the file Save wrote, or the document as it would be written).
    saved: Option<f64>,
    placed_value: Option<f64>,
    /// The dimensions there before the placement, and as saved after.
    before: Vec<(u32, f64)>,
    placed_dims: Vec<(u32, f64)>,
    after_dims: Vec<(u32, f64)>,
    drawn: Option<String>,
    route: Option<Route>,
    /// The line a click on the next line picks.
    next_line: u32,
    /// Inputs after which the window held an edit on the sketch worker.
    worker_seen: usize,
    /// N-393, law A: after the key, a digit typed on the canvas and a Save; the target's value in
    /// the file then.
    epilogue: Option<f64>,
}

/// The empty canvas, clear of the sketches and of the part.
pub(super) const EMPTY: P2 = [-70., -60.];

fn run(maker: Maker, state: State, key: Key) -> Outcome {
    let made = document(maker, state);
    let mut win = Win::open(&made);
    let ids = made.ids;
    if state == State::Over {
        // The same dimension placed first, by the tool; then the tool put down.
        let Maker::Made(shape, _) = maker else { unreachable!() };
        place(&mut win, shape, Route::Tool, &ids, state);
        win.draw();
        win.press(ids!(sketch_pick));
        win.key(KeyCode::Escape, false);
        win.key(KeyCode::Escape, false);
    }
    let before = dims(&win.app.s.doc, win.sketch);
    let route = match maker { Maker::Made(_, route) => Some(route), Maker::DoubleClick => None };
    // The placement, with digits typed before the frame that gives Value the focus.
    match maker {
        Maker::Made(shape, route) => place(&mut win, shape, route, &ids, state),
        Maker::DoubleClick => {
            let label = if state == State::Reference { REFERENCE_LENGTH } else {
                *before.iter().map(|(k, _)| k).find(|&&k| matches!(lookup(&features::sketch(&win.app.s.doc, win.sketch).unwrap().constraints, k), Some(Constraint::Length(c, _)) if c == ids.l1)).unwrap()
            };
            let at = win.on(if state == State::Reference { FRONT } else { ids.l1 });
            win.click(at, Some(label), false, false);
            win.click(at, Some(label), false, true);
        }
    }
    if key == Key::DigitsBeforeFrame { win.type_text("12"); }
    win.draw();
    let doc = &win.app.s.doc;
    let now = dims(doc, win.sketch);
    let target = match maker {
        Maker::DoubleClick => win.picked().iter().find_map(|p| match p { Pick::Label(k) => Some(*k), _ => None }),
        Maker::Made(..) => now.iter().map(|d| d.0).find(|k| !before.iter().any(|b| b.0 == *k))
            .or_else(|| (state == State::Over).then(|| before.iter().map(|d| d.0).max()).flatten()),
    };
    let label = target.and_then(|k| doc.sketch_constraint_name(win.sketch, k)).unwrap_or_default();
    let kind = target.and_then(|k| features::sketch(doc, win.sketch).and_then(|sk| lookup(&sk.constraints, k)).and_then(kind_of));
    let placed_value = target.and_then(|k| lookup(&now, k));

    let placed = seen(&win);
    let placed_dims = dims(&Document::from_json(&win.app.s.doc.to_json()).unwrap(), win.sketch);
    let mut saved_file = false;
    match key {
        Key::None | Key::DigitsBeforeFrame => {}
        Key::Digits => win.type_text("12"),
        Key::DigitsReturn => { win.type_text("12"); win.key(KeyCode::ReturnKey, false); }
        Key::Return => win.key(KeyCode::ReturnKey, false),
        Key::Tab => win.key(KeyCode::Tab, false),
        Key::Escape => win.key(KeyCode::Escape, false),
        Key::EscapeTwice => { win.key(KeyCode::Escape, false); win.key(KeyCode::Escape, false); }
        Key::ClickEmpty => win.click(EMPTY, None, false, false),
        Key::ClickNextLine => { let at = win.on(ids.l4); win.click(at, None, false, false); }
        Key::ClickTyped => { win.type_text("12"); win.click(EMPTY, None, false, false); }
        Key::SizeReturn => { win.click_size(); win.type_text("12"); win.key(KeyCode::ReturnKey, false); }
        Key::SizeAfterDigits => { win.type_text("5"); win.click_size(); win.type_text("12"); win.key(KeyCode::ReturnKey, false); }
        Key::SaveTyped => { win.type_text("12"); win.save(); saved_file = true; }
        Key::SaveUntyped => { win.save(); saved_file = true; }
    }
    if key == Key::DigitsBeforeFrame { win.key(KeyCode::ReturnKey, false); }
    let after = seen(&win);
    let after_dims = if saved_file {
        dims(&Document::from_json(&std::fs::read_to_string(&win.path).unwrap()).unwrap(), win.sketch)
    } else {
        dims(&Document::from_json(&win.app.s.doc.to_json()).unwrap(), win.sketch)
    };
    let saved = target.and_then(|k| lookup(&after_dims, k));
    let drawn = target.and_then(|k| crate::edit_gate::tests_drawn_label(u64::from(k)));
    let worker_seen = win.worker_seen;
    // Law A: whatever ended the ask, a digit on the canvas does what it did before it, and Save
    // writes the value the end left.
    // Save takes a pending edit. After that end the extra digit must leave it alone.
    if matches!(key,Key::None|Key::Digits) || state == State::Unreachable && matches!(key,Key::DigitsReturn|Key::DigitsBeforeFrame|Key::SizeReturn|Key::SizeAfterDigits) {
        win.save();
    }
    win.type_text("4");
    win.save();
    let epilogue = target.and_then(|k| lookup(&dims(&Document::from_json(&std::fs::read_to_string(&win.path).unwrap()).unwrap(), win.sketch), k));
    Outcome { target, kind, label, placed, after, saved, placed_value, before, placed_dims, after_dims, drawn, route, next_line: ids.l4, worker_seen, epilogue }
}

// --- The laws, as each cell expects them. ---

const ASK: &str = "Type its value and press Return, or Escape to keep";

fn near(a: Option<f64>, b: f64) -> bool { a.is_some_and(|a| (a - b).abs() < 1e-6) }

/// The dimensions of the fixtures above, in millimetres (or degrees). The
/// shallow arc has chord 20 and sagitta 5. The sloping line has slope 3/4.
/// In Over the previous dimension was placed by the tool, even for Picks.
fn figure(maker: Maker, state: State) -> (&'static str, &'static str) {
    use self::Shape::*;
    match (maker, state) {
        (Maker::DoubleClick, State::Reference) => ("45","45"),
        (Maker::Made(Line | Points, _), State::Reference) => ("55","55"),
        (Maker::Made(PointLine | Gap, _), State::Reference) => ("40","40"),
        (Maker::Made(AcrossCentreline, Route::Tool), _) | (Maker::Made(AcrossCentreline, _), State::Over) => ("40","40"),
        (Maker::Made(Arc, _), State::Last | State::Over) => ("12.5","12.5"),
        (Maker::Made(Line | Arc, _), _) | (Maker::DoubleClick, _) => ("10","10"),
        (Maker::Made(Lines, _), _) => ("36.869898","36.869898"),
        (Maker::Made(Points | PointLine | Gap | AcrossCentreline | Circle | ToAxis | ToPartEdge, _), _) => ("20","20"),
    }
}

fn freedom_words(maker: Maker, state: State) -> String {
    use self::Shape::*;
    use self::State::*;
    let shape = match maker { Maker::Made(s, _) => s, Maker::DoubleClick => Line };
    let n = match (shape, state) {
        (ToPartEdge, Last | Over) => return "Sketch 3 is fully constrained".into(),
        (_, Last | Over) => return "Sketch 1 is fully constrained".into(),
        (_, Reference) | (ToPartEdge, Unreachable) => return "Sketch 3 has 6 degrees of freedom left. Point 1 can still move".into(),
        (ToPartEdge, Free) => return "Sketch 3 has 7 degrees of freedom left. Point 1 can still move".into(),
        (ToPartEdge, Worker) => return "Sketch 3 has 178 degrees of freedom left. Circle 1 can still change radius".into(),
        (Gap, Worker) => 199, (_, Worker) => 200,
        (Gap, Free) => 28, (_, Free) => 29,
        (Line | Points | Arc, Unreachable) => 26,
        (PointLine | AcrossCentreline, Unreachable) => 24,
        (Gap, Unreachable) => 23, (Lines, Unreachable) => 22,
        (Circle, Unreachable) => 27, (ToAxis, Unreachable) => 28,
    };
    let hint = match (shape, state) {
        (Arc, Unreachable) => "Arc 1 can still turn about its centre",
        (Arc, _) => "Arc 1 still has a free centre",
        (Circle, _) => "Arc 1 can still change radius",
        _ => "Circle 1 can still change radius",
    };
    format!("Sketch 1 has {n} degrees of freedom left. {hint}")
}

#[test]
fn reference_placements_leave_standing_size_alone() {
    for route in ROUTES {
        let made = document(Maker::Made(Shape::Line,route),State::Reference);
        let mut w = Win::open(&made);
        if route == Route::Tool { w.press(ids!(sketch_dimension)); }
        let at = w.on(REAR);
        w.click(at,None,false,false);
        w.click_size();
        w.type_text("18");
        assert_eq!(w.size_text(),"18");
        match route {
            Route::Tool => w.click([at[0],at[1]-8.],None,false,false),
            Route::Picks => w.press(ids!(sketch_dimension)),
        }
        w.draw();
        let after = (w.app.ask().is_some(),w.size_text(),w.value_text());
        w.save();
        let file = Document::from_json(&std::fs::read_to_string(&w.path).unwrap()).unwrap();
        assert_eq!(lookup(&dims(&file,w.sketch),8),Some(55.));
        assert_eq!(after,(false,"18".into(),None),"{route:?}");
    }
}

pub(crate) fn guide_length_ask() -> String {
    let note = freedom_words(Maker::DoubleClick, State::Reference);
    format!("Length 1 = 12 mm. {ASK} 12. {note}")
}

/// What the cell found against what the laws say: one line per fault.
fn judge(maker: Maker, state: State, key: Key, o: &Outcome) -> Vec<String> {
    let mut f = Vec::new();
    let mut check = |ok: bool, what: String| if !ok { f.push(what) };
    let name = o.label.split(" = ").next().unwrap();
    // What was made against what the maker must make, written by hand.
    let (kind, wanted, says) = expected(maker, state);
    // The worker's state is judged as the free state, and on its path.
    let (shown,drawn) = figure(maker,state);
    let note = freedom_words(maker,state);
    let v = shown.parse::<f64>().unwrap();
    check(near(o.placed_value,v),format!("placed {:?}, expected {shown}",o.placed_value));
    let worker = state == State::Worker;
    let state = if worker { State::Free } else { state };
    check(o.kind == Some(kind), format!("made a {:?}, not a {kind:?}", o.kind));
    check(name == wanted, format!("made {name:?}, not {wanted:?}"));
    let bar = &o.placed.bar;
    let answered_at_once = state == State::Reference && key == Key::DigitsBeforeFrame;
    match says {
        Says::Unnamed(_) => {}
        // Digits typed before the frame are answered at once: the reference names itself.
        Says::First | Says::Added if answered_at_once =>
            check(bar.starts_with(&format!("{wanted} is a reference dimension")), format!("the bar says {bar:?}, not {wanted:?} as a reference")),
        Says::First => check(bar.starts_with(&format!("{wanted} = ")), format!("the bar names {bar:?}, not {wanted:?} first")),
        Says::Conflicts => check(bar.contains(&format!("Conflicts with {wanted} = ")), format!("the bar says {bar:?}, not a conflict with {wanted:?}")),
        Says::Added => check(bar.starts_with(&format!("Added {wanted} = ")), format!("the bar says {bar:?}, not \"Added {wanted} = …\"")),
    }
    let sign = if kind == self::Kind::DiameterToLine { "Ø" } else { "" };
    let unit = if kind == self::Kind::Angle { "°" } else { " mm" };
    let twelve = format!("{wanted} = {sign}12{unit}");
    let picked_alone = |s: &Seen| o.target.is_some_and(|k| s.picked == [Pick::Label(k)]);
    let asks = matches!(state, State::Free | State::Last | State::Unreachable);
    let reach = matches!(state, State::Free | State::Last);
    let whole = format!("{sign}{shown}{unit}");
    let ask_words = format!("{wanted} = {whole}. {ASK} {shown}. {note}");
    let tool_route = o.route == Some(Route::Tool);
    let tool_in_hand = if tool_route { Some(SketchTool::Dimension) } else { Some(SketchTool::Pick) };
    if asks {
        // Law 1: the placement asks.
        check(o.target.is_some(), format!("law 1: nothing placed; said {:?}", o.placed.bar));
        check(picked_alone(&o.placed), format!("law 1: not selected alone at the placement: {:?}", o.placed.picked));
        check(o.placed.focus == "Value", format!("law 1: the focus at the placement is with {}", o.placed.focus));
        check(o.placed.bar == ask_words,
            format!("law 1: at the placement the bar says {:?}, expected {ask_words:?}", o.placed.bar));
        if key != Key::DigitsBeforeFrame {
            check(o.placed.value_text.as_deref() == Some(shown), format!("law 1: Value shows {:?}", o.placed.value_text));
        }
        let typed12 = |f: &mut Vec<String>, law: &str, s: &Seen, prefix_only: bool| {
            if reach {
                if !near(o.saved, 12.) { f.push(format!("{law}: saved {:?}, not 12", o.saved)); }
                if !s.bar.starts_with(&twelve) { f.push(format!("{law}: the bar says {:?}, not {twelve} first", s.bar)); }
            } else {
                if !near(o.saved, v) { f.push(format!("{law}: saved {:?}, not the placed {v}", o.saved)); }
                let stays = format!("{wanted} stays {whole}");
                if !s.bar.starts_with(&stays) { f.push(format!("{law}: the bar says {:?}, not {stays:?} first", s.bar)); }
            }
            if prefix_only { return; }
            if !picked_alone(s) { f.push(format!("{law}: not selected alone after: {:?}", s.picked)); }
            if reach {
                if s.focus != "view" { f.push(format!("{law}: reached, the focus is with {}, not the canvas", s.focus)); }
                if s.tool != tool_in_hand { f.push(format!("{law}: reached, the tool in hand is {:?}", s.tool)); }
                if !o.drawn.as_deref().is_some_and(|d| d.contains("12")) { f.push(format!("{law}: the drawn label is {:?}", o.drawn)); }
            } else {
                if s.focus != "Value" { f.push(format!("{law}: not reached, the focus is with {}, not Value", s.focus)); }
                if s.value_text.as_deref() != Some("12") { f.push(format!("{law}: not reached, Value shows {:?}, not the typed 12", s.value_text)); }
            }
        };
        match key {
            Key::None => {
                check(near(o.saved, v), format!("law 1: saved {:?}", o.saved));
                // The drawing's figure, as the label's words round it.
                let figure = drawn;
                check(o.drawn.as_deref().is_some_and(|d| d.contains(figure)), format!("law 1: the drawn label is {:?}, not {figure}", o.drawn));
            }
            Key::Digits => {
                check(o.after.value_text.as_deref() == Some("12"), format!("law 2: Value shows {:?} after 12 typed", o.after.value_text));
                check(o.after.focus == "Value", format!("law 2: the focus is with {}", o.after.focus));
                check(near(o.saved, v), format!("law 2: saved {:?} with 12 only typed", o.saved));
                check(o.after.bar.starts_with(&ask_words), format!("law 2: typing changed the bar to {:?}", o.after.bar));
            }
            Key::DigitsReturn => typed12(&mut f, "law 3 (Return)", &o.after, false),
            Key::DigitsBeforeFrame => typed12(&mut f, "law 2 (before the frame)", &o.after, false),
            Key::SizeReturn | Key::SizeAfterDigits => {
                typed12(&mut f, "law 2 (Size)", &o.after, true);
                // Law B: reached, the ask ends and Size lets go of its text; refused, the ask
                // stays open with its one text, which Size shows as Value does (law 3).
                let size = if reach { "" } else { "12" };
                if o.after.size_text != size { f.push(format!("law 2 (Size): the Size field holds {:?}, not {size:?}", o.after.size_text)); }
            }
            Key::Return | Key::Tab => {
                let law = if key == Key::Tab { "law 3 (Tab)" } else { "law 3 (Return)" };
                check(near(o.saved, v), format!("{law}: saved {:?}", o.saved));
                let reached = format!("{wanted} = {whole}");
                check(o.after.bar.starts_with(&reached), format!("{law}: the bar says {:?}, not {reached:?} first", o.after.bar));
                check(o.after.focus == "view", format!("{law}: the focus is with {}", o.after.focus));
                check(picked_alone(&o.after), format!("{law}: not selected alone: {:?}", o.after.picked));
                check(o.after.tool == tool_in_hand, format!("{law}: the tool in hand is {:?}", o.after.tool));
            }
            Key::Escape => {
                let kept = format!("{wanted} kept at {whole}");
                check(near(o.saved, v), format!("law 4: saved {:?}", o.saved));
                check(o.after.bar.starts_with(&kept), format!("law 4: the first Escape says {:?}, not {kept:?}", o.after.bar));
                check(o.after.focus == "view", format!("law 4: the focus is with {}", o.after.focus));
                check(picked_alone(&o.after), format!("law 4: not selected alone: {:?}", o.after.picked));
                check(o.after.tool == tool_in_hand, format!("law 4: the first Escape put the tool down: {:?}", o.after.tool));
            }
            Key::EscapeTwice => {
                check(near(o.saved, v), format!("law 4: saved {:?}", o.saved));
                if tool_route {
                    check(o.after.tool == Some(SketchTool::Pick), format!("law 4: the second Escape left {:?} in hand", o.after.tool));
                    check(o.after.bar.starts_with("Dimension cancelled"), format!("law 4: the second Escape says {:?}", o.after.bar));
                } else {
                    check(o.after.picked.is_empty(), format!("law 4: the second Escape left the picks {:?}", o.after.picked));
                    check(o.after.bar.starts_with("Picks cleared"), format!("law 4: the second Escape says {:?}", o.after.bar));
                }
            }
            Key::ClickEmpty | Key::ClickNextLine => {
                check(near(o.saved, v), format!("law 5: saved {:?}", o.saved));
                check(!o.after.bar.contains(ASK), format!("law 5: the click left the ask's words: {:?}", o.after.bar));
                check(o.after.focus == "view", format!("law 5: the focus is with {}", o.after.focus));
                if key == Key::ClickNextLine {
                    check(o.after.picked == [Pick::Curve(o.next_line)], format!("law 5: the next line is not picked: {:?}", o.after.picked));
                    if tool_route { check(o.after.bar.starts_with("Dimension: click another line"), format!("law 5: the click on the next line says {:?}", o.after.bar)); }
                } else {
                    check(o.after.picked.is_empty(), format!("law 5: the empty click left the picks {:?}", o.after.picked));
                    if tool_route { check(o.after.bar.starts_with(tool::MISSED), format!("law 5: the empty click says {:?}", o.after.bar)); }
                }
            }
            Key::ClickTyped => {
                typed12(&mut f, "law 5 (typed)", &o.after, true);
                if tool_route && !o.after.bar.contains(tool::MISSED) { f.push(format!("law 5 (typed): the click's own words are not said: {:?}", o.after.bar)); }
                if !o.after.picked.is_empty() { f.push(format!("law 5 (typed): the empty click left the picks {:?}", o.after.picked)); }
                if o.after.focus != "view" { f.push(format!("law 5 (typed): the focus is with {}", o.after.focus)); }
            }
            Key::SaveTyped => {
                typed12(&mut f, "law 6 (typed)", &o.after, true);

                let words = if reach { twelve.clone() } else { format!("{wanted} stays {whole}") };
                if !o.after.bar.contains(&words) || !o.after.bar.contains("Saved") {
                    f.push(format!("law 6 (typed): Save says {:?}, not {words:?} and Saved", o.after.bar));
                }
            }
            Key::SaveUntyped => {
                check(near(o.saved, v), format!("law 6: saved {:?}", o.saved));
                check(o.after.bar.contains("Saved") && !o.after.bar.contains("stays"), format!("law 6: a plain Save says {:?}", o.after.bar));
            }
        }
        // The path (N-393): a typed value taken goes to the sketch worker in the worker's state
        // and is settled at once in the others.
        if matches!(key, Key::DigitsReturn | Key::DigitsBeforeFrame | Key::SizeReturn | Key::SizeAfterDigits | Key::ClickTyped | Key::SaveTyped) {
            if (o.worker_seen > 0) != worker { f.push(format!("the path: {} inputs held a worker's edit in the {} state", o.worker_seen, if worker { "worker's" } else { "free or small" })); }
        }
        // Law A (N-393): after an end, a digit on the canvas reaches no dimension and Save writes
        // the value the end left. The ask stays open only with nothing taken, or a value refused.

        let sent = matches!(key, Key::DigitsReturn | Key::DigitsBeforeFrame | Key::SizeReturn | Key::SizeAfterDigits | Key::ClickTyped | Key::SaveTyped);
        let expected = if reach && (sent || key == Key::Digits) { 12. } else { v };
        if !near(o.epilogue, expected) { f.push(format!("law A: after the end a digit and Save wrote {:?}, expected {expected}", o.epilogue)); }
    } else if state == State::Over {
        // One too many: refused as now, on each route; nothing asks, and no key changes the file.
        check(o.placed.bar.contains("redundant"), format!("one too many: the placement says {:?}", o.placed.bar));
        check(o.placed_dims.len() == o.before.len(), format!("one too many: a dimension was added"));
        check(o.after_dims == o.placed_dims, format!("one too many: {key:?} changed the dimensions {:?} to {:?}", o.placed_dims, o.after_dims));
        check(!o.after.bar.contains(ASK) && !o.placed.bar.contains(ASK), format!("one too many: an ask was said: {:?}", o.after.bar));
    } else {
        // Law 7: a reference dimension asks nothing; digits or Return after it say it measures
        // the part, and nothing changes.
        check(o.target.is_some(), format!("law 7: nothing placed or picked: {:?}", o.placed.bar));
        check(o.placed.focus != "Value", format!("law 7: the reference dimension gave Value the focus"));
        check(!o.placed.bar.contains(ASK), format!("law 7: the reference dimension asked: {:?}", o.placed.bar));
        check(o.after_dims == o.placed_dims, format!("law 7: {key:?} changed the dimensions {:?} to {:?}", o.placed_dims, o.after_dims));
        check(o.placed_value.is_none() || near(o.saved, v), format!("law 7: the reference's value changed: {:?}", o.saved));
        if matches!(key, Key::Digits | Key::DigitsReturn | Key::Return | Key::DigitsBeforeFrame) {
            check(o.after.bar.contains("measures the part"), format!("law 7: {key:?} after a reference says {:?}", o.after.bar));
        }
    }
    if (state == State::Over || state == State::Reference) && !near(o.epilogue,v) {
        f.push(format!("law A: a digit on the canvas and Save wrote {:?}, expected {v}", o.epilogue));
    }
    f
}

// --- The table. ---

/// The table's size: what its lists make, counted from the lists.
#[test]
fn the_table_holds_every_maker_state_and_key() {
    // Every relation that carries a value is a kind, and every kind is made or has its reason.
    let value_kinds: Vec<Kind> = KINDS.to_vec();
    assert_eq!(value_kinds.len(), 8);
    for kind in KINDS { assert!(shapes(kind).is_ok() || shapes(kind).unwrap_err().contains("rim")); }
    assert_eq!(kind_of(Constraint::Length(1, 1.)), Some(Kind::Length));
    let makers = makers();
    // 8 shapes of the seven kinds made (distance to a line two ways) by 2 routes, the axis and the
    // part edge by 2 routes, and the double click.
    assert_eq!(makers.len(), 8 * 2 + 2 * 2 + 1);
    let cells = makers.len() * STATES.len() * KEYS.len();
    assert_eq!(cells, 21 * 6 * 15);
    let skipped: usize = makers.iter().flat_map(|&m| STATES.map(|s| (m, s))).filter(|&(m, s)| not_made(m, s).is_some()).count() * KEYS.len();
    // Not made: the double click's one too many; the part edge's reference; the reference of
    // the five shapes the part has no edges for, by two routes.
    assert_eq!(cells - skipped, (21 * 6 - 1 - 2 - 5 * 2) * 15, "cells made");
    for &m in &makers { for &s in &STATES { if let Maker::Made(shape, _) = m { assert_eq!(kind_of_shape_constraint(shape), Some(shape.kind())); } let _ = (m, s); } }
    // Every made cell has its kind and name written by hand, and a bar that does not name it says why.
    for &m in &makers { for s in STATES {
        if not_made(m, s).is_some() { continue; }
        let (_, name, says) = expected(m, s);
        assert!(!name.is_empty() && !name.contains(" = "), "{m:?} {s:?}: {name:?}");
        if let Says::Unnamed(why) = says { assert!(!why.is_empty(), "{m:?} {s:?}"); }
    } }
}

/// The constraint a shape writes, as `kind_of` reads it (a check that the shapes' kinds are the
/// program's).
fn kind_of_shape_constraint(shape: Shape) -> Option<Kind> {
    kind_of(match shape {
        Shape::Line => Constraint::Length(1, 1.),
        Shape::Points => Constraint::Distance(1, 2, 1.),
        Shape::PointLine | Shape::Gap | Shape::ToAxis | Shape::ToPartEdge => Constraint::DistanceToLine(1, 1, 1.),
        Shape::AcrossCentreline => Constraint::DiameterToLine(1, 1, 1.),
        Shape::Arc => Constraint::Radius(1, 1.),
        Shape::Lines => Constraint::Angle(1, 2, 1.),
        Shape::Circle => Constraint::Diameter(1, 1.),
    })
}

/// One maker's cells: every state by every key. Prints each fault as "RED maker state key: why"
/// and fails with the count.
fn maker_cells(maker: Maker) {
    let mut red = Vec::new();
    let mut made = 0;
    for state in STATES {
        if not_made(maker, state).is_some() { continue; }
        for key in KEYS {
            made += 1;
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let o = run(maker, state, key);
                judge(maker, state, key, &o)
            }));
            match outcome {
                Ok(faults) => for fault in faults { red.push(format!("RED {maker:?} {state:?} {key:?}: {fault}")); }
                Err(panic) => {
                    let why = panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default();
                    red.push(format!("RED {maker:?} {state:?} {key:?}: the cell failed: {why}"));
                }
            }
        }
    }
    let cells: std::collections::BTreeSet<_> = red.iter().map(|l| l.split(':').next().unwrap().to_owned()).collect();
    for line in &red { eprintln!("{line}"); }
    eprintln!("CELLS {maker:?}: {made} made, {} red", cells.len());
    assert!(red.is_empty(), "{maker:?}: {} of {made} cells red", cells.len());
}

macro_rules! cells {
    ($($name:ident: $maker:expr;)*) => { $( #[test] fn $name() { maker_cells($maker); } )* };
}

use Route::{Picks as P, Tool as T};
cells! {
    length_by_the_tool: Maker::Made(Shape::Line, T);
    length_by_picks: Maker::Made(Shape::Line, P);
    distance_by_the_tool: Maker::Made(Shape::Points, T);
    distance_by_picks: Maker::Made(Shape::Points, P);
    point_to_line_by_the_tool: Maker::Made(Shape::PointLine, T);
    point_to_line_by_picks: Maker::Made(Shape::PointLine, P);
    gap_by_the_tool: Maker::Made(Shape::Gap, T);
    gap_by_picks: Maker::Made(Shape::Gap, P);
    across_a_centreline_by_the_tool: Maker::Made(Shape::AcrossCentreline, T);
    across_a_centreline_by_picks: Maker::Made(Shape::AcrossCentreline, P);
    radius_by_the_tool: Maker::Made(Shape::Arc, T);
    radius_by_picks: Maker::Made(Shape::Arc, P);
    angle_by_the_tool: Maker::Made(Shape::Lines, T);
    angle_by_picks: Maker::Made(Shape::Lines, P);
    diameter_by_the_tool: Maker::Made(Shape::Circle, T);
    diameter_by_picks: Maker::Made(Shape::Circle, P);
    to_an_axis_by_the_tool: Maker::Made(Shape::ToAxis, T);
    to_an_axis_by_picks: Maker::Made(Shape::ToAxis, P);
    to_a_part_edge_by_the_tool: Maker::Made(Shape::ToPartEdge, T);
    to_a_part_edge_by_picks: Maker::Made(Shape::ToPartEdge, P);
    a_double_click_on_a_label: Maker::DoubleClick;
}

/// The harness itself, on the cell that works today: Length by the tool, digits and Return.
#[test]
fn smoke() {
    let o = run(Maker::Made(Shape::Line, T), State::Free, Key::DigitsReturn);
    eprintln!("{o:#?}");
}

// --- The ask under the gate of Edit Sketch (N-373): three orders. ---

/// The guide's driving Length 1 (12 mm) on the rectangle's right side.
const GUIDE_LENGTH_1: u32 = 6;
const GUIDE_RIGHT: u32 = 2;

/// The guide part in Edit Sketch, the answers let go.
fn guide_window() -> Win { Win::open(&document(Maker::DoubleClick, State::Reference)) }

fn hold_nested(win: &mut Win) {
    win.app.s.gate_hold_all();
    win.app.s.gate_release(crate::answer_gate::Answer::Display);
    win.app.s.gate_release(crate::answer_gate::Answer::History);
}

fn length_1(win: &Win) -> f64 { lookup(&dims(&win.app.s.doc, win.sketch), GUIDE_LENGTH_1).unwrap() }

pub(super) fn double_click_length_1(win: &mut Win) {
    let at = win.on(GUIDE_RIGHT);
    win.click(at, Some(GUIDE_LENGTH_1), false, false);
    win.click(at, Some(GUIDE_LENGTH_1), false, true);
}

/// Length 1 made 16 with the gate open, then Undo with the answers held: the check of the
/// sketch's support edges starts, as doors.rs starts it (an Undo inside Edit Sketch).
fn check_started_by_undo(win: &mut Win) {
    double_click_length_1(win);
    win.draw();
    win.type_text("16");
    win.key(KeyCode::ReturnKey, false);
    assert_eq!(length_1(win), 16., "the setup's 16: {}", win.bar());
    hold_nested(win);
    win.press(ids!(undo));
    win.draw();
    assert_eq!(length_1(win), 12., "the Undo: {}", win.bar());
    assert!(win.app.s.unchecked_editor().is_some(), "the check runs");
}

/// (a) A placement pressed while the check runs: refused with the check's sentence, and no ask
/// opens, by the tool, by picks and then the command, and by a double click on a label.
#[test]
fn no_ask_opens_on_a_placement_the_gate_refuses() {
    let mut win = guide_window();
    check_started_by_undo(&mut win);
    let before = dims(&win.app.s.doc, win.sketch);
    // The tool: nothing picked, the Dimension tool, then the rear edge and a place for the label.
    win.press(ids!(sketch_pick));
    win.key(KeyCode::Escape, false);
    assert!(win.picked().is_empty(), "{:?}", win.picked());
    win.press(ids!(sketch_dimension));
    assert_eq!(win.tool(), Some(SketchTool::Dimension), "the tool, which the gate lets through");
    let at = win.on(REAR);
    win.click(at, None, false, false);
    win.click([at[0], at[1] + 8.], None, false, false);
    assert_eq!(win.bar(), crate::edit_gate::CHECKING, "the tool's placement");
    assert!(win.app.ask().is_none() && !win.app.value_awaited(), "the tool: an ask opened");
    win.key(KeyCode::Escape, false);
    win.press(ids!(sketch_pick));
    // Picks and then the command.
    let at = win.on(REAR);
    win.click(at, None, false, false);
    assert_eq!(win.picked(), [Pick::Curve(REAR)], "the pick, which the gate lets through: {}", win.bar());
    win.press(ids!(sketch_dimension));
    assert_eq!(win.bar(), crate::edit_gate::CHECKING, "the command");
    assert!(win.app.ask().is_none(), "the command: an ask opened");
    // A double click on a label: Value takes the focus as it did; nothing asks.
    double_click_length_1(&mut win);
    win.draw();
    assert!(win.app.ask().is_none() && !win.bar().contains(ASK), "the double click asked: {}", win.bar());
    assert_eq!(dims(&win.app.s.doc, win.sketch), before, "nothing placed");
}

/// (b) The check starts under an open ask (an Undo pressed with nothing typed, the dimension
/// still selected alone). Return, Tab, a click elsewhere and Save follow the gate: refused with
/// its sentence, the typed text stays in Value. When the check answers the ask is still open,
/// with its text, and its Return then sets the value.
#[test]
fn an_ask_open_when_the_check_starts_follows_the_gate_and_keeps_its_text() {
    let mut win = guide_window();
    double_click_length_1(&mut win);
    win.draw();
    win.type_text("16");
    win.key(KeyCode::ReturnKey, false);
    assert_eq!(length_1(&win), 16.);
    double_click_length_1(&mut win);
    win.draw();
    assert!(win.app.ask().is_some() && win.bar().contains(ASK), "the ask: {}", win.bar());
    hold_nested(&mut win);
    win.press(ids!(undo));
    win.draw();
    assert!(win.app.s.unchecked_editor().is_some(), "the check runs: {}", win.bar());
    assert_eq!(win.picked(), [Pick::Label(GUIDE_LENGTH_1)], "the dimension selected alone after the Undo");
    assert!(win.app.ask().is_some(), "the ask open after the Undo");
    // Digits on the canvas go to the ask's Value (law 2).
    win.type_text("14");
    assert_eq!(win.value_text().as_deref(), Some("14"), "the digits in Value");
    let gate = |win: &Win, what: &str| {
        assert_eq!(win.bar(), crate::edit_gate::CHECKING, "{what}");
        assert_eq!(win.value_text().as_deref(), Some("14"), "{what}: the text");
        assert_eq!(length_1(win), 12., "{what}: the value");
        assert!(win.app.ask().is_some(), "{what}: the ask");
    };
    win.key(KeyCode::ReturnKey, false);
    gate(&win, "Return");
    win.key(KeyCode::Tab, false);
    gate(&win, "Tab");
    win.click(EMPTY, None, false, false);
    gate(&win, "a click elsewhere");
    assert_eq!(win.picked(), [Pick::Label(GUIDE_LENGTH_1)], "the click was refused whole");
    win.key(KeyCode::KeyS, true);
    gate(&win, "Save");
    assert!(!win.path.exists(), "Save wrote the file");
    release_all(&mut win.app, &mut win.cx);
    win.draw();
    assert!(win.app.s.unchecked_editor().is_none(), "the check answered");
    assert!(win.app.ask().is_some(), "the ask open after the answer");
    assert_eq!(win.value_text().as_deref(), Some("14"), "the text after the answer");
    win.key(KeyCode::ReturnKey, false);
    assert_eq!(length_1(&win), 14., "{}", win.bar());
    assert!(win.bar().starts_with("Length 1 = 14 mm"), "{}", win.bar());
}

/// (c) Keys held by law 2 that the gate refuses: a double click on a label while the check runs
/// gives Value the focus at the next frame; digits and Return typed before it are held, then
/// given to Value, where the gate refuses the Return: the text stays, nothing is set.
#[test]
fn keys_held_for_the_value_meet_the_gate_at_its_door() {
    let mut win = guide_window();
    check_started_by_undo(&mut win);
    double_click_length_1(&mut win);
    win.type_text("14");
    win.key(KeyCode::ReturnKey, false);
    assert_eq!(length_1(&win), 12., "held, not applied");
    win.draw();
    assert_eq!(win.value_text().as_deref(), Some("14"), "the held digits in Value");
    assert_eq!(win.focus(), "Value");
    assert_eq!(win.bar(), crate::edit_gate::CHECKING);
    assert_eq!(length_1(&win), 12.);
    release_all(&mut win.app, &mut win.cx);
    win.draw();
    assert_eq!(length_1(&win), 12., "nothing set by the answer");
}

/// Law 4 with the focus on the canvas: an ask whose dimension is still selected alone after a
/// button that takes no value (Fit) is ended by the first Escape, at its value, the tool in hand;
/// the second Escape puts the tool down. Law 2 on the canvas: digits typed there go to Value.
#[test]
fn escape_and_digits_on_the_canvas_go_to_an_open_ask() {
    let made = document(Maker::Made(Shape::Line, Route::Tool), State::Free);
    let mut win = Win::open(&made);
    place(&mut win, Shape::Line, Route::Tool, &made.ids, State::Free);
    win.draw();
    let label = win.picked();
    assert!(win.bar().contains(ASK), "{}", win.bar());
    win.press(ids!(view_fit));
    assert_eq!(win.picked(), label, "Fit keeps the selection");
    assert_ne!(win.focus(), "Value");
    win.key(KeyCode::Escape, false);
    assert!(win.bar().starts_with("Length 1 kept at 10 mm"), "the first Escape: {}", win.bar());
    assert_eq!(win.tool(), Some(SketchTool::Dimension), "the tool in hand");
    win.key(KeyCode::Escape, false);
    assert!(win.bar().starts_with("Dimension cancelled"), "the second Escape: {}", win.bar());
    // Digits on the canvas, the ask open again by a double click.
    let at = win.on(made.ids.l1);
    let Pick::Label(k) = label[0] else { panic!("{label:?}") };
    win.click(at, Some(k), false, false);
    win.click(at, Some(k), false, true);
    win.draw();
    win.press(ids!(view_fit));
    win.type_text("12");
    assert_eq!(win.focus(), "Value");
    assert_eq!(win.value_text().as_deref(), Some("12"));
    win.key(KeyCode::ReturnKey, false);
    assert!(win.bar().starts_with("Length 1 = 12 mm"), "{}", win.bar());
}
