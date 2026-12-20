//! editwait1 (N-323, N-331): the table of the editor's gate.
//!
//! The rows are every input by which the editor changes its sketch, generated from the code's
//! own lists (the sketch commands, the relations, the copies, the part actions, the drawing
//! tools, the fields): `the_table_holds_every_input` reads those lists from the sources, so a
//! command added later has to be given a row. The states are those of the answer for the part
//! as it now is. Each cell starts a window of its own on a real document (the reviewers'
//! `guide.solid`: a 45 mm converted front edge in the file where the part now has 100 mm, a
//! 12 mm high rectangle tied to it, a reference length on the edge and a centreline at x=-15),
//! holds the workers' answers in the `AnswerGate` and lets them go: no clock.
//!
//! Closed: the sentence is said and the saved file is byte for byte what it was. Open: the edit
//! is taken, on the solved pose, against hand figures. Figures: "updating..." while closed, the
//! solved figure after, with no pick between.
//!
//! N-343: a sixth state, the sketch rolled back (never asked for, so never checked), closed
//! with its own sentence; a row for the large sketch's field (`start_dimension_edit`); and the
//! table of a draft in hand (`a_refusal_keeps_the_draft_in_hand`).
use super::*;
use crate::answer_gate::{Answer, AnswerGate};
use crate::dimensions::{lookup, Pick};
use crate::edit_gate::{CHECKING, UPDATING};
use crate::features::SketchCommand;
use crate::fields::{Field, FieldExit};
use crate::part_sketch::Action;
use crate::sketch_copies::CopyTool;
use makepad_widgets::*;
use solid_engine::{Constraint, Curve, Outline, Segment, P2};
use solid_model::{Document, ItemId, SketchDatum};
use solid_viewport::{Snap, SolidViewportWidgetRefExt, ViewportAction};

const GUIDE: &str = include_str!("../../../docs/notes/2026-12-14/areawait1-handback-evidence/guide.solid.unchecked");
/// Review BH's parts: the reviewers' `marked` (the loss of a draft), and `marked` with Extrude 3
/// cutting Cut 1 as Cut 2 (the rolled-back sketch).
const LOSS: &str = include_str!("../../../docs/notes/2026-12-14/review-bh-evidence/loss-input.solid.unchecked");
const ROLLED: &str = include_str!("../../../docs/notes/2026-12-14/review-bh-evidence/rollback-input.solid.unchecked");
const LARGE: &str = include_str!("../../../docs/notes/2026-12-14/areawait1-handback-evidence/large.solid.unchecked");
const CUT_2: ItemId = 8;
const SKETCH: ItemId = 6;
const EXTRUDE: ItemId = 7;
const HOLES: ItemId = 3;
/// Sketch 3's own: the rectangle's bottom line and right side, its corner points, the converted
/// front and rear edges, the reference Length 2 on the front edge, Length 1 and the centreline.
const BOTTOM: u32 = 1;
const RIGHT: u32 = 2;
const CORNER: u32 = 2;
const TOP_LEFT: u32 = 4;
const FRONT: u32 = 5;
const REAR: u32 = 6;
const CENTRELINE: u32 = 7;
const REFERENCE: u32 = 7;
const LENGTH_1: u32 = 6;
const RECTANGLE: u64 = 3;
const REACH: f64 = 1.;

#[derive(Clone, Copy, Debug, PartialEq)]
enum When {
    /// Opened, the sketch's answer for the part as it now is outstanding.
    Opened,
    /// The part changed upstream with the sketch's answer for the old part in, Edit Sketch
    /// opened at once: the pose held is solved against the part as it was.
    Upstream,
    /// The answer arrived with a solved pose.
    Solved,
    /// The answer arrived with a failure: the edge the sketch follows is gone.
    Failed,
    /// After the answer, an edit of the sketch alone, with its own answer outstanding.
    SketchAlone,
    /// Rolled back before Cut 2, which Extrude 3 cuts: the sketch is never asked for, and
    /// nothing was asked is not checked (N-343, 2).
    Rolled,
}
use When::*;
const WHENS: [When; 6] = [Opened, Upstream, Solved, Failed, SketchAlone, Rolled];
const ROLL_FORWARD: &str = "Roll forward to change Sketch 3: its support edges are checked when it is built";

impl When {
    fn closed(self) -> bool { matches!(self, Opened | Upstream | Rolled) }
    /// The sentence a refused input says.
    fn refusal(self) -> &'static str { if self == Rolled { ROLL_FORWARD } else { CHECKING } }
}

thread_local! {
    /// What a rolled-back sketch said as it opened (the cell checks it).
    static OPENING: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// The reviewers' guide part as the cell needs it: large, areawait1's `large` (the guide's
/// centreline and 57 more, 64 curves: its fields go to the sketch worker,
/// `dimension_edit::large`); rolled back, Sketch 3 and Extrude 3 placed as in review BH's
/// `rollback-input` and its Cut 2 (Cut 1 less Extrude 3) added.
fn guide(when: When, large: bool) -> String {
    let mut text = String::from(if large { LARGE } else { GUIDE });
    if when == Rolled {
        let once = |text: &mut String, at: usize, old: &str, new: &str| {
            let i = at + text[at..].find(old).unwrap_or_else(|| panic!("no {old}"));
            text.replace_range(i..i + old.len(), new);
        };
        once(&mut text, 0, r#""position": [0.0, 0.0, 40.0]"#, r#""position": [0.0, 0.0, 0.0]"#);
        let extrude = text.find(r#""name": "Extrude 3""#).unwrap();
        once(&mut text, extrude, r#""position": [0.0, 0.0, 0.0]"#, r#""position": [0.0, 0.0, 15.0]"#);
        once(&mut text, 0, r#""next_id": 8"#, r#""next_id": 9"#);
        let cut = &ROLLED[ROLLED.find(r#"{"id": 8, "name": "Cut 2""#).unwrap()..ROLLED.len() - 2];
        assert!(text.ends_with("}]}"));
        let end = text.len() - 2;
        text.insert_str(end, &format!(", {cut}"));
    }
    text
}

/// The free geometry added to the reviewers' part, so that every relation has something to hold.
#[derive(Clone, Copy)]
struct Free {
    line: u32,
    start: u32,
    circle: u32,
    centre: u32,
    /// A diameter from the circle's centre across the centreline (110 mm), for Measure as.
    across: u32,
}

fn part(when: When, large: bool) -> (Document, Free) {
    let mut d = Document::from_json(&guide(when, large)).unwrap();
    let curves = |d: &Document| d.sketch_geometry(SKETCH).unwrap().curves;
    let line = d.sketch_add_path(SKETCH, [20., 30.], &[Segment::Line { to: [40., 34.] }], &[]).unwrap()[0];
    let Some(Curve::Line { a: start, .. }) = lookup(&curves(&d), line) else { unreachable!() };
    // A line across it at x = 30, for Trim.
    d.sketch_add_path(SKETCH, [30., 25.], &[Segment::Line { to: [30., 40.] }], &[]).unwrap();
    let known: Vec<u32> = curves(&d).iter().map(|c| c.0).collect();
    d.sketch_add(SKETCH, Outline::Circle { center: [40., -35.], radius: 4. }).unwrap();
    let (circle, centre) = curves(&d).iter().find_map(|&(k, c)| match c {
        Curve::Circle { center, .. } if !known.contains(&k) => Some((k, center)),
        _ => None,
    }).unwrap();
    let across = d.sketch_constrain_dimension(SKETCH, Constraint::DiameterToLine(centre, CENTRELINE, 110.), None).unwrap();
    match when {
        // The part as the file has it (the front edge 45 long); it moves after the first answer.
        Upstream => d.sketch_move_point(HOLES, 1, [0., -20.]).unwrap(),
        // Extrude 1 a cylinder: the block's front edge the sketch follows is gone.
        Failed => {
            assert!(d.sketch_remove(1, 1));
            d.sketch_add(1, Outline::Circle { center: [0., 0.], radius: 60. }).unwrap();
        }
        _ => {}
    }
    (Document::from_json(&d.to_json()).unwrap(), Free { line, start, circle, centre, across })
}

fn hold_nested(app: &mut App) {
    app.s.gate_hold_all();
    app.s.gate_release(Answer::Display);
    app.s.gate_release(Answer::History);
}

fn release_all(app: &mut App, cx: &mut Cx) {
    for answer in crate::answer_gate::ANSWERS { app.s.gate_release(answer); }
    crate::refresh::tests::round(app, cx);
}

/// N-382: these entries can no longer reach the inside gate. Check the
/// part's side first, then retain the old, harsher gate probes as fixtures
/// (including the pose never solved, without adding an Undo to the document).
fn closed_fixture(app: &mut App, cx: &mut Cx, rolled: bool) {
    assert!(app.s.editor.is_none() && !app.ui.view(cx,ids!(sketch_bar)).visible());
    if rolled {
        assert_eq!(app.status_text(), ROLL_FORWARD);
    } else {
        assert!(app.status_text().contains("Checking support edges for Sketch 3. Esc cancels"), "{}", app.status_text());
    }
    let status = app.s.edit_sketch();
    app.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
    app.sketch_status(cx, &status, None);
    app.document_changed(cx);
}

/// A window in the state, with Sketch 3 in Edit Sketch.
fn reach(when: When) -> (Cx, App, Free) { reach_with(when, false) }

fn reach_with(when: When, large: bool) -> (Cx, App, Free) {
    let (doc, free) = part(when, large);
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = doc;
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    hold_nested(&mut app);
    app.document_changed(&mut cx);
    if !matches!(when, Opened | Rolled) { release_all(&mut app, &mut cx); }
    if when == Upstream {
        app.pick(&mut cx, Some(SKETCH), false);
        hold_nested(&mut app);
        app.s.doc.sketch_move_point(HOLES, 1, [0., 0.]).unwrap();
        app.document_changed(&mut cx);
    }
    if when == Rolled {
        // Rolled back before the sketch's first answer, as review BH did: never checked.
        app.pick(&mut cx, Some(CUT_2), false);
        assert!(app.command(&mut cx, Command::RollBack));
        release_all(&mut app, &mut cx);
        assert!(app.s.rolled_rows().contains(&SKETCH), "Sketch 3 is rolled back");
        assert!(app.s.display_pose(SKETCH).is_none(), "Rolled: never checked");
    }
    app.pick(&mut cx, Some(SKETCH), false);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
    if when.closed() { closed_fixture(&mut app, &mut cx, when == Rolled); }
    assert_eq!(app.s.editor.as_ref().map(|e| e.id), Some(SKETCH), "{when:?}");
    if when == Rolled { OPENING.with(|o| *o.borrow_mut() = app.status_text()); }
    if !when.closed() { release_all(&mut app, &mut cx); }
    if when == Upstream {
        // The pose held is the one solved against the part as it was: the class of N-331.
        assert!(app.s.display_pose(SKETCH).is_some(), "Upstream holds the old pose");
    }
    if when == Failed {
        assert!(app.s.failures.contains_key(&SKETCH), "Failed: no failure for the sketch");
    }
    if when == SketchAlone {
        hold_nested(&mut app);
        set_picks(&mut app, vec![Pick::Label(LENGTH_1)]);
        let said = FieldExit::Return("10".into()).finish_displayed(&mut app.s, SKETCH, Field::Dimension(LENGTH_1));
        assert!(said.as_deref().is_some_and(|s| s.starts_with("Length 1 = 10 mm")), "{said:?}");
        app.document_changed(&mut cx);
        assert!(app.s.nested_builds.pending.contains(&SKETCH), "SketchAlone: its own answer is outstanding");
        set_picks(&mut app, vec![]);
    }
    // The rolled-back state's gate is the cells' to judge.
    if when != Rolled { assert_eq!(app.s.unchecked_editor().is_some(), when.closed(), "{when:?}: the gate"); }
    (cx, app, free)
}

fn set_picks(app: &mut App, picks: Vec<Pick>) {
    let e = app.s.editor.as_mut().unwrap();
    e.picked = picks;
    e.source_picks.clear();
}

fn sketch_command(app: &mut App, cx: &mut Cx, command: SketchCommand) {
    app.command(cx, Command::Sketch(command));
}

/// Runs `f` with the gate open, to set a cell up through a door that is not the cell's own.
fn opened_for<T>(app: &mut App, f: impl FnOnce(&mut App) -> T) -> T {
    let unchecked = app.s.nested_builds.unchecked.remove(&SKETCH);
    let rollback = app.s.rollback.take();
    let out = f(app);
    if unchecked { app.s.nested_builds.unchecked.insert(SKETCH); }
    app.s.rollback = rollback;
    out
}

fn viewport(app: &mut App, cx: &mut Cx, action: ViewportAction) {
    let view = app.ui.solid_viewport(cx, ids!(viewport));
    let actions = cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), action));
    app.handle_actions(cx, &actions);
}

/// A click of the view at a new place, as the view gives it (N-348): hovered, then clicked with
/// the view's own count of taps for a press the platform counts as a first one.
fn click(app: &mut App, cx: &mut Cx, at: P2) {
    entries::view_click(app, cx, at, 1);
}

fn size(app: &mut App, cx: &mut Cx, text: &str) {
    app.ui.text_input(cx, ids!(sketch_size)).set_text(cx, text);
}

/// 4 pixels to the millimetre, the sketch's origin at pixel (400, 400), up on the screen is +v.
struct Projection;
impl dimensions::Projects for Projection {
    fn project(&self, p: [f64; 2]) -> Option<[f64; 2]> { Some([400. + p[0] * 4., 400. - p[1] * 4.]) }
    fn hit(&self, at: [f64; 2]) -> Option<([f64; 2], f64)> { Some(([(at[0] - 400.) / 4., (400. - at[1]) / 4.], 2.)) }
}

/// Empty places of the sketch, clear of its curves and of the part's edges' projections.
const P1: P2 = [60., -50.];
const P2_: P2 = [75., -60.];
const P3: P2 = [70., -66.];

#[derive(Clone, Copy, Debug, PartialEq)]
enum FieldRow { Point, Dimension, Outline, AxisMeasure, RoundMeasure }

#[derive(Clone, Copy, Debug)]
enum Row {
    Relation(dimensions::Command),
    Fillet,
    Copy(CopyTool),
    ApplyPattern(CopyTool),
    Part(Action),
    Click(SketchTool),
    Drag,
    TypedSize,
    Picks,
    Delete,
    Field(FieldRow),
    /// A key given to the drawing (`edit_gate::KEYS`).
    Key(KeyCode),
    /// Length 1's Value field on the large sketch: `start_dimension_edit`'s door.
    LargeField,
}

pub(crate) const RELATIONS: [dimensions::Command; 10] = {
    use dimensions::Command::*;
    [Horizontal, Vertical, Parallel, Perpendicular, Tangent, Equal, Coincident, Fix, Dimension, Midpoint]
};
pub(crate) const COPIES: [CopyTool; 4] = [CopyTool::Mirror, CopyTool::Row, CopyTool::Ring, CopyTool::Offset];
const ACTIONS: [Action; 3] = [Action::Convert, Action::Replace, Action::Release];
const TOOLS: [SketchTool; 11] = [
    SketchTool::Line, SketchTool::Rectangle, SketchTool::Circle, SketchTool::Centreline, SketchTool::Slot,
    SketchTool::Path, SketchTool::Pick, SketchTool::Dimension, SketchTool::CentreRectangle, SketchTool::Trim,
    SketchTool::Point,
];
const FIELD_ROWS: [FieldRow; 5] = [FieldRow::Point, FieldRow::Dimension, FieldRow::Outline, FieldRow::AxisMeasure, FieldRow::RoundMeasure];

/// An editor to ask the gate's judgement of an input that needs none of its state.
fn probe() -> crate::features::Editor {
    let mut s = State::default();
    s.new_sketch(solid_engine::Plane::Xy);
    s.editor.take().unwrap()
}

/// The rows, generated from the lists; a drawing tool's row is there when the gate calls its
/// click an edit (Select's click is a pick).
fn rows() -> Vec<Row> {
    let probe = probe();
    RELATIONS.map(Row::Relation).into_iter()
        .chain([Row::Fillet])
        .chain(COPIES.map(Row::Copy))
        .chain(COPIES.map(Row::ApplyPattern))
        .chain(ACTIONS.map(Row::Part))
        .chain(TOOLS.into_iter().filter(|t| edit_gate::Input::Click(*t).edits(&probe)).map(Row::Click))
        .chain([Row::Drag, Row::TypedSize, Row::Picks, Row::Delete])
        .chain(FIELD_ROWS.map(Row::Field))
        // A key with no draft in hand: Delete; the others with one in hand are the draft's table.
        .chain(edit_gate::KEYS.into_iter().filter(|k| edit_gate::Input::Key(*k).edits(&probe)).map(Row::Key))
        .chain([Row::LargeField])
        .collect()
}

/// What an open cell's input leaves in the document: a change, or (for the inputs that only
/// open a form or answer for themselves on this part) nothing, but not the gate's sentence.
fn changes(when: When, row: Row) -> bool {
    // Row and Ring open their forms; Apply for Mirror and Offset has no form; Apply Ring waits
    // for its centre to be picked; the part has no dimension to a round edge for Measure to.
    // On the cylinder of Failed there is no straight edge to replace the rear line with. The
    // rectangle's Width is held Equal to the part's front edge: since rectsize1 (N-352, N-366)
    // it stays, and the bar says what holds it (`open_answer`).
    !matches!(row, Row::Copy(CopyTool::Row | CopyTool::Ring) | Row::ApplyPattern(CopyTool::Mirror | CopyTool::Offset | CopyTool::Ring)
        | Row::Field(FieldRow::RoundMeasure | FieldRow::Outline))
        && !matches!((when, row), (Failed, Row::Part(Action::Replace)))
}

/// An open cell's own answer where it changes nothing (`changes`): the Width held by Equal says
/// rectsize1's sentence, "Width stays ...", and names the Equal that holds it.
fn open_answer(row: Row, said: &str) -> bool {
    !matches!(row, Row::Field(FieldRow::Outline)) || said.contains("Width stays") && said.contains("Equal")
}

/// A support edge of the part not yet in the sketch: a straight one where there is one.
fn unconverted_edge(app: &App) -> solid_engine::ProjectedEdge {
    let names = &app.s.doc.item(SKETCH).unwrap().pick_names;
    let support = &app.s.part_sketches[&SKETCH];
    let free = |e: &&solid_engine::ProjectedEdge| e.unique && e.curve.is_some() && !names.iter().flatten().any(|n| *n == e.name);
    support.edges.iter().filter(free).find(|e| matches!(e.curve, Some(solid_engine::ProjectedCurve::Line { .. })))
        .or_else(|| support.edges.iter().find(free)).cloned()
        .expect("an unconverted support edge")
}

/// The input, through the window's own door.
fn drive(app: &mut App, cx: &mut Cx, free: Free, row: Row) {
    let edges = app.s.part_sketches.get(&SKETCH).is_some_and(|s| !s.edges.is_empty());
    match row {
        Row::Relation(command) => {
            use dimensions::Command::*;
            let picks = match command {
                Horizontal | Vertical => vec![Pick::Curve(free.line)],
                Fix => vec![Pick::Point(free.start)],
                Parallel => vec![Pick::Curve(free.line), Pick::Curve(BOTTOM)],
                Perpendicular => vec![Pick::Curve(free.line), Pick::Curve(BOTTOM)],
                Tangent => vec![Pick::Curve(free.line), Pick::Curve(free.circle)],
                Equal => vec![Pick::Curve(free.line), Pick::Curve(RIGHT)],
                Coincident => vec![Pick::Point(free.start), Pick::Point(free.centre)],
                Midpoint => vec![Pick::Point(free.centre), Pick::Curve(free.line)],
                // The reviewers' distance from Point 2 to the vertical axis: 22.5, not 5.
                Dimension => vec![Pick::Point(CORNER), Pick::Datum(SketchDatum::VerticalAxis)],
            };
            set_picks(app, picks);
            sketch_command(app, cx, SketchCommand::Constrain(command));
        }
        Row::Fillet => {
            set_picks(app, vec![Pick::Point(TOP_LEFT)]);
            size(app, cx, "2");
            sketch_command(app, cx, SketchCommand::Fillet);
        }
        Row::Copy(tool) => {
            set_picks(app, if tool == CopyTool::Mirror { vec![Pick::Curve(free.line), Pick::Curve(CENTRELINE)] } else { vec![Pick::Curve(free.line)] });
            if tool == CopyTool::Offset { size(app, cx, "3"); }
            sketch_command(app, cx, SketchCommand::Copy(tool));
        }
        Row::ApplyPattern(tool) => {
            set_picks(app, vec![Pick::Curve(free.line)]);
            if matches!(tool, CopyTool::Row | CopyTool::Ring) { sketch_command(app, cx, SketchCommand::Copy(tool)); }
            sketch_command(app, cx, SketchCommand::ApplyPattern(tool));
        }
        Row::Part(action) => {
            match action {
                Action::Release => set_picks(app, vec![Pick::Curve(FRONT)]),
                Action::Replace => set_picks(app, vec![Pick::Curve(REAR)]),
                Action::Convert => set_picks(app, vec![]),
            }
            if edges && !matches!(action, Action::Release) {
                let edge = unconverted_edge(app);
                app.s.editor.as_mut().unwrap().source_picks = vec![edge];
            }
            sketch_command(app, cx, SketchCommand::Part(action));
        }
        Row::Click(SketchTool::Dimension) => {
            // The reviewers' diameter from Point 2 across the centreline: 75, not 20.
            sketch_command(app, cx, SketchCommand::Tool(SketchTool::Dimension));
            set_picks(app, vec![Pick::Point(CORNER), Pick::Curve(CENTRELINE)]);
            let at = dimensions::Projects::project(&Projection, [-40., -30.]).unwrap();
            app.sketch_pick(cx, at, None, false, false, &Projection);
        }
        Row::Click(SketchTool::Trim) => {
            sketch_command(app, cx, SketchCommand::Tool(SketchTool::Trim));
            click(app, cx, [36., 33.2]);
        }
        Row::Click(tool) => {
            sketch_command(app, cx, SketchCommand::Tool(tool));
            let clicks: &[P2] = match tool {
                SketchTool::Point => &[P1],
                SketchTool::Slot => &[P1, P2_, P3],
                // A path closed on its first corner.
                SketchTool::Path => &[P1, P2_, P3, P1],
                _ => &[P1, P2_],
            };
            for &at in clicks { click(app, cx, at); }
            if tool == SketchTool::Line && app.s.unchecked_editor().is_none() {
                app.sketch_key(cx, KeyCode::Escape, false);
            }
        }
        Row::Drag => {
            let g = app.s.display_geometry(SKETCH).unwrap();
            let sk = features::sketch(&app.s.doc, SKETCH).unwrap();
            let index = g.points.iter().filter(|(id, _)| !sk.is_datum_point(*id)).position(|(id, _)| *id == free.start).unwrap();
            // The press that begins the drag, as the view hears it (N-360: a refused drag
            // forgets its own press).
            entries::press_view(app, cx, lookup(&g.points, free.start).unwrap(), entries::PAUSE);
            viewport(app, cx, ViewportAction::SketchDragBegin { index });
            viewport(app, cx, ViewportAction::SketchDrag { point: [25., 40.], snap: Snap::Free, reach: REACH });
            viewport(app, cx, ViewportAction::SketchDragEnd);
        }
        Row::TypedSize => {
            // A line begun, then its length typed and taken: the typed size's own door, so a
            // closed gate is opened for the first click alone.
            sketch_command(app, cx, SketchCommand::Tool(SketchTool::Line));
            opened_for(app, |app| click(app, cx, P1));
            assert!(app.s.editor.as_ref().unwrap().drawing.in_progress(), "the line is begun");
            size(app, cx, "10");
            app.sketch_key(cx, KeyCode::ReturnKey, false);
            if app.s.unchecked_editor().is_none() { app.sketch_key(cx, KeyCode::Escape, false); }
        }
        Row::Picks => {
            // A relation's picks taken: the command started, its line picked, Return.
            opened_for(app, |app| {
                set_picks(app, vec![]);
                sketch_command(app, cx, SketchCommand::Constrain(dimensions::Command::Horizontal));
            });
            assert!(app.s.editor.as_ref().unwrap().pick_session.is_some(), "Horizontal gathers its picks");
            app.s.editor.as_mut().unwrap().picked = vec![Pick::Curve(free.line)];
            app.apply_sketch_picks(cx);
        }
        Row::Delete => {
            set_picks(app, vec![Pick::Curve(free.line)]);
            app.command(cx, Command::Delete);
        }
        Row::Field(field) => {
            let g = app.s.display_geometry(SKETCH).unwrap();
            let (picks, field, _shown, text) = match field {
                FieldRow::Point => (vec![Pick::Point(free.start)], Field::Point(free.start, 0),
                    crate::fields::field_number(lookup(&g.points, free.start).unwrap()[0]), "33"),
                FieldRow::Dimension => (vec![Pick::Label(LENGTH_1)], Field::Dimension(LENGTH_1),
                    crate::fields::field_number(dimensions::value(lookup(&g.constraints, LENGTH_1).unwrap()).unwrap()), "11"),
                FieldRow::Outline => (vec![Pick::Curve(BOTTOM)], Field::Outline(RECTANGLE, 2),
                    app.s.sketch_panel(SKETCH).fields.iter().find(|f| f.0 == "Width").map_or(String::new(), |f| f.1.clone()), "50"),
                FieldRow::AxisMeasure => (vec![Pick::Label(free.across)], Field::AxisMeasure(free.across), "Diameter".into(), "Radius"),
                FieldRow::RoundMeasure => (vec![Pick::Label(free.across)], Field::RoundMeasure(free.across), String::new(), "Farthest"),
            };
            set_picks(app, picks);
            if let Some(words) = FieldExit::Return(text.into()).finish_displayed(&mut app.s, SKETCH, field) {
                app.field_answer(cx, &words);
            }
            app.document_changed(cx);
        }
        Row::Key(key) => {
            set_picks(app, vec![Pick::Curve(free.line)]);
            app.sketch_key(cx, key, false);
        }
        Row::LargeField => {
            // The Value field typed and left by Return, as the panel takes it (`commit_fields`):
            // a large sketch's goes to the sketch worker by `start_dimension_edit`.
            assert!(features::sketch(&app.s.doc, SKETCH).is_some_and(crate::dimension_edit::large), "the sketch is large");
            set_picks(app, vec![]);
            app.pick_label(cx, u64::from(LENGTH_1), false, None);
            app.refresh_panels(cx);
            let (key, shown) = app.s.shown_fields.iter().find(|(_, f, _)| *f == Field::Dimension(LENGTH_1))
                .map(|(k, _, shown)| (*k, shown.clone()))
                .unwrap_or_else(|| panic!("Length 1's Value field: {:?} picks {:?} props {:?} said {:?} panel {:?}", app.s.shown_fields.iter().map(|f| f.2.clone()).collect::<Vec<_>>(),
                    app.s.editor.as_ref().map(|e| e.picked.clone()), app.s.props_item, app.status_text(), app.s.sketch_panel(SKETCH).fields));
            let text = crate::fields::field_number(number(&shown).unwrap() + 2.);
            app.type_into_field(&app.ui.text_input(cx, &[key]), cx, &text);
            // A refused field stops here, as its callers do (N-360).
            if app.commit_fields(cx, None) == crate::commands::FieldCommit::Refused { return; }
            let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
            while app.dimension_edit.is_some() {
                assert!(std::time::Instant::now() < deadline, "waiting for the large sketch's dimension");
                app.finish_dimension_edit(cx);
                std::thread::yield_now();
            }
        }
    }
}

/// The figure an input took, for the three edits the reviewers measured; None for the others.
/// Release Reference: Sketch 3 finished and Extrude 3 built, its volume.
fn figure(app: &mut App, cx: &mut Cx, before: &Document, row: Row) -> Option<f64> {
    let added = || {
        let old = &features::sketch(before, SKETCH).unwrap().constraints;
        features::sketch(&app.s.doc, SKETCH).unwrap().constraints.iter()
            .filter(|(k, _)| !old.iter().any(|o| o.0 == *k)).find_map(|(_, c)| dimensions::value(*c))
    };
    match row {
        Row::Relation(dimensions::Command::Dimension) | Row::Click(SketchTool::Dimension) => added(),
        // Where Point 2 is stored: the pose the edit was made on.
        Row::LargeField => lookup(&app.s.doc.sketch_geometry(SKETCH).unwrap().points, CORNER).map(|p| p[0]),
        Row::Part(Action::Release) => {
            let sk = features::sketch(&app.s.doc, SKETCH).unwrap();
            if sk.is_part_curve(FRONT) { return None; }
            assert!(app.command(cx, Command::Sketch(SketchCommand::Finish)));
            release_all(app, cx);
            app.s.bodies.get(&EXTRUDE).filter(|b| b.current).map(|b| b.mesh.volume)
        }
        _ => None,
    }
}

/// The hand figures. Point 2 of the solved pose is at (22.5, -6): the 45 mm rectangle grows to
/// 100 about its middle, -77.5 to 22.5. Across the centreline at x = -15: 2 x (22.5 + 15) = 75.
/// Released, the front edge keeps 100 mm: 100 x 12 x 3 = 3600, or 100 x 10 x 3 = 3000 after
/// Length 1 is made 10 (SketchAlone); the free circle of radius 4 is extruded too, 16 pi x 3.
fn hand(when: When, row: Row) -> Option<f64> {
    let disc = std::f64::consts::PI * 4. * 4. * 3.;
    match (when, row) {
        (Solved | SketchAlone, Row::Relation(dimensions::Command::Dimension)) => Some(22.5),
        (Solved | SketchAlone, Row::Click(SketchTool::Dimension)) => Some(75.),
        (Solved | SketchAlone, Row::LargeField) => Some(22.5),
        (Solved, Row::Part(Action::Release)) => Some(100. * 12. * 3. + disc),
        (SketchAlone, Row::Part(Action::Release)) => Some(100. * 10. * 3. + disc),
        _ => None,
    }
}

#[test]
fn the_editor_takes_an_edit_only_on_a_pose_solved_against_the_part_as_it_now_is() {
    let rows = rows();
    let mut faults = Vec::new();
    let mut cells = 0;
    for when in WHENS {
        for &row in &rows {
            cells += 1;
            let (mut cx, mut app, free) = reach_with(when, matches!(row, Row::LargeField));
            let before = app.s.doc.to_json();
            let snapshot = Document::from_json(&before).unwrap();
            let undo = app.s.doc.can_undo();
            edit_gate::REFUSED_WITH.with(|r| r.borrow_mut().take());
            if when == Rolled && matches!(row, Row::LargeField) {
                // Properties shows no field for a row rolled back (`refresh_selection_panels`'s
                // `locked`): there is no value to give.
                app.pick_label(&mut cx, u64::from(LENGTH_1), false, None);
                app.refresh_panels(&mut cx);
                if app.s.shown_fields.iter().any(|(_, f, _)| *f == Field::Dimension(LENGTH_1)) || app.s.doc.to_json() != before {
                    faults.push(format!("{when:?} {row:?}: a field shown for a rolled-back sketch"));
                }
                app.s.gate = None;
                continue;
            }
            drive(&mut app, &mut cx, free, row);
            let kept = edit_gate::REFUSED_WITH.with(|r| r.borrow_mut().take()).is_some_and(|(picks, tool, drawing)| {
                let e = app.s.editor.as_ref().unwrap();
                e.picked == picks && e.drawing.tool == tool && e.drawing.draft_for_tests() == drawing
            });
            let said = app.status_text();
            let after = app.s.doc.to_json();
            if when == Rolled && OPENING.with(|o| o.borrow().clone()) != ROLL_FORWARD {
                faults.push(format!("{when:?} {row:?}: opened saying {:?}", OPENING.with(|o| o.borrow().clone())));
            }
            if when.closed() {
                if said != when.refusal() || after != before || app.s.doc.can_undo() != undo || !kept {
                    let took = (after != before).then(|| figure(&mut app, &mut cx, &snapshot, row)).flatten();
                    faults.push(format!("{when:?} {row:?}: said {said:?}, file {}, took {took:?}, picks and tool kept {kept}",
                        if after == before { "unchanged" } else { "CHANGED" }));
                }
            } else {
                let took = figure(&mut app, &mut cx, &snapshot, row);
                let refused = said == CHECKING || said == ROLL_FORWARD;
                let changed = after != before;
                let wrong = match (hand(when, row), took) {
                    (Some(h), Some(t)) => (h - t).abs() > 1e-6 * h.max(1.),
                    (Some(_), None) => true,
                    _ => false,
                };
                if refused || changes(when, row) && !changed || wrong || !open_answer(row, &said) {
                    faults.push(format!("{when:?} {row:?}: said {said:?}, file {}, took {took:?} for {:?}",
                        if changed { "changed" } else { "unchanged" }, hand(when, row)));
                }
            }
            app.s.gate = None;
        }
    }
    eprintln!("edit gate table: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// What is picked, and the figures it shows: Properties' picked words and fields at the window,
/// the reference row, the bar's words, the drawing's label.
#[derive(Clone, Copy, Debug)]
enum Shown { Line, Point, Reference }
const SHOWN: [Shown; 3] = [Shown::Line, Shown::Point, Shown::Reference];

fn window_rows(app: &App, cx: &Cx) -> Vec<String> {
    let view = app.ui.view(cx, ids!(constraint_rows));
    let Some(view) = view.borrow() else { return Vec::new() };
    view.children.iter().map(|(_, w)| w.text()).collect()
}

fn field_text(app: &App, name: &str) -> Option<String> {
    let panel = app.s.sketch_panel(SKETCH);
    let _ = panel;
    app.s.shown_fields.iter().find(|(_, f, _)| match (name, f) {
        ("X", Field::Point(_, 0)) | ("Y", Field::Point(_, 1)) | ("Width", Field::Outline(_, 2)) => true,
        _ => false,
    }).map(|(_, _, text)| text.clone())
}

fn number(text: &str) -> Option<f64> { text.trim().parse().ok() }

#[test]
fn no_figure_of_an_unchecked_pose_is_said_and_the_solved_one_comes_without_a_pick() {
    let mut faults = Vec::new();
    let mut cells = 0;
    for when in [Opened, Upstream, Rolled] {
        for shown in SHOWN {
            let (mut cx, mut app, _) = reach(when);
            match shown {
                Shown::Line => { let words = app.s.select_sketch(Some(Pick::Curve(BOTTOM)), false); app.complete_sketch_pick(&mut cx, words, true); }
                Shown::Point => { let words = app.s.select_sketch(Some(Pick::Point(CORNER)), false); app.complete_sketch_pick(&mut cx, words, true); }
                Shown::Reference => app.pick_label(&mut cx, u64::from(REFERENCE), false, None),
            }
            app.refresh_edited_sketch(&mut cx);
            // A sketch rolled back is masked as during a check, for as long as it is rolled back.
            for open in if when == Rolled { &[false][..] } else { &[false, true][..] } {
                let open = *open;
                cells += 1;
                if open { release_all(&mut app, &mut cx); }
                let picked = app.ui.label(&cx, ids!(sketch_picks)).text();
                let rows = window_rows(&app, &cx);
                let reference_row = rows.iter().find(|r| r.starts_with("Length 2 =")).cloned().unwrap_or_default();
                let bar = app.status_text();
                let label = edit_gate::tests_drawn_label(u64::from(REFERENCE)).unwrap_or_default();
                let mut wrong = Vec::new();
                if !open {
                    if reference_row != format!("Length 2 = {UPDATING} (reference)") { wrong.push(format!("row {reference_row:?}")); }
                    if label != format!("({UPDATING})") { wrong.push(format!("label {label:?}")); }
                    match shown {
                        Shown::Line => {
                            if picked != format!("Line 1, {UPDATING}") { wrong.push(format!("picked {picked:?}")); }
                            if let Some(w) = field_text(&app, "Width") { wrong.push(format!("Width {w}")); }
                        }
                        Shown::Point => {
                            if picked != format!("Point 2 at {UPDATING}") { wrong.push(format!("picked {picked:?}")); }
                            if let Some(x) = field_text(&app, "X") { wrong.push(format!("X {x}")); }
                        }
                        Shown::Reference => {
                            if bar != format!("Length 2 = {UPDATING} (reference)") { wrong.push(format!("bar {bar:?}")); }
                        }
                    }
                } else {
                    if reference_row != "Length 2 = 100 mm (reference)" { wrong.push(format!("row {reference_row:?}")); }
                    if label != "(100)" { wrong.push(format!("label {label:?}")); }
                    match shown {
                        Shown::Line => {
                            if picked != "Line 1, 100 mm" { wrong.push(format!("picked {picked:?}")); }
                            if field_text(&app, "Width").as_deref().and_then(number) != Some(100.) { wrong.push(format!("Width {:?}", field_text(&app, "Width"))); }
                        }
                        Shown::Point => {
                            if picked != "Point 2 at (22.5, -6)" { wrong.push(format!("picked {picked:?}")); }
                            if field_text(&app, "X").as_deref().and_then(number).is_none_or(|x| (x - 22.5).abs() > 1e-6) {
                                wrong.push(format!("X {:?}", field_text(&app, "X")));
                            }
                        }
                        Shown::Reference => {
                            if bar != "Length 2 = 100 mm (reference)" { wrong.push(format!("bar {bar:?}")); }
                        }
                    }
                }
                if !wrong.is_empty() {
                    faults.push(format!("{when:?} {shown:?} {}: {}", if open { "after" } else { "while checking" }, wrong.join(", ")));
                }
            }
            app.s.gate = None;
        }
    }
    eprintln!("edit gate figures: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The lists the table is generated from are the code's own: every variant of each has its
/// place, and every input the gate does not call an edit is named with its reason.
#[test]
fn the_table_holds_every_input() {
    fn variants(source: &str, opening: &str) -> Vec<String> {
        let body = &source[source.find(opening).unwrap_or_else(|| panic!("no {opening}")) + opening.len()..];
        let body = &body[..body.find("\n}").unwrap()];
        body.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//") && !l.starts_with('#'))
            .map(|l| l.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap().to_owned()).collect()
    }
    let names = |list: &[String]| { let mut v = list.to_vec(); v.sort(); v };
    let listed = |items: Vec<String>| { let mut v = items; v.sort(); v };
    assert_eq!(names(&variants(include_str!("../dimensions.rs"), "pub enum Command {")),
        listed(RELATIONS.iter().map(|c| format!("{c:?}")).collect()), "a relation has no row");
    assert_eq!(names(&variants(include_str!("../sketch_copies.rs"), "pub enum CopyTool {")),
        listed(COPIES.iter().map(|c| format!("{c:?}")).collect()), "a copy has no row");
    assert_eq!(names(&variants(include_str!("../part_sketch.rs"), "pub enum Action {")),
        listed(ACTIONS.iter().map(|c| format!("{c:?}")).collect()), "a part action has no row");
    assert_eq!(names(&variants(include_str!("../sketch_tools.rs"), "pub enum SketchTool {")),
        listed(TOOLS.iter().map(|c| format!("{c:?}")).collect()), "a drawing tool has no row");
    // The sketch commands: an edit has its rows above; the others are not edits of the sketch.
    let commands = [
        ("New", "a new sketch"), ("Edit", "opens the editor"), ("Finish", "closes it"),
        ("Tool", "a change of tool"), ("Arc", "a change of tool"), ("Feature", "a feature from the sketch"),
        ("Sections", "a feature from sketches"),
        ("Constrain", "rows Relation"), ("Fillet", "row Fillet"), ("Copy", "rows Copy"),
        ("ApplyPattern", "rows ApplyPattern"), ("Part", "rows Part"),
    ];
    assert_eq!(names(&variants(include_str!("../features.rs"), "pub enum SketchCommand {")),
        listed(commands.iter().map(|c| c.0.to_owned()).collect()), "a sketch command has no place");
    // The gate's inputs: each has its rows. Pick's are the sweep's pick of the view with Select in
    // hand and the named pick cells (`entries`).
    let inputs = ["Command", "Click", "Drag", "TypedSize", "Picks", "Delete", "Field", "Key", "Pick"];
    assert_eq!(names(&variants(include_str!("../edit_gate.rs"), "pub(crate) enum Input {")),
        listed(inputs.iter().map(|c| (*c).to_owned()).collect()), "an input of the gate has no rows");
    // The fields: those the gate calls edits have rows.
    let probe = probe();
    let fields = [("Outline", true), ("Point", true), ("Dimension", true), ("AxisMeasure", true), ("RoundMeasure", true),
        ("Name", false), ("PartName", false), ("Driving", false), ("Size", false), ("Position", false), ("Rotation", false),
        ("Density", false), ("ExtrusionEnd", false)];
    assert_eq!(names(&variants(include_str!("../fields.rs"), "pub(crate) enum Field {")),
        listed(fields.iter().map(|c| c.0.to_owned()).collect()), "a field has no place");
    let sample = |name: &str| match name {
        "Outline" => Field::Outline(1, 0), "Point" => Field::Point(1, 0), "Dimension" => Field::Dimension(1),
        "AxisMeasure" => Field::AxisMeasure(1), "RoundMeasure" => Field::RoundMeasure(1), "Name" => Field::Name,
        "PartName" => Field::PartName, "Size" => Field::Size(0), "Position" => Field::Position(0),
        "Rotation" => Field::Rotation(0), "Density" => Field::Density, "ExtrusionEnd" => Field::ExtrusionEnd,
        _ => Field::Driving(1, crate::feature_dimensions::Driver::Constraint(1)),
    };
    for (name, edits) in fields {
        assert_eq!(edit_gate::Input::Field(sample(name)).edits(&probe), edits, "{name}");
        if edits {
            assert!(FIELD_ROWS.iter().any(|r| format!("{r:?}") == name), "{name} has no row");
        }
    }
    // The keys: every key `sketch_key` gives the drawing is one of the gate's.
    let source = include_str!("../sketch_ui.rs");
    let body = &source[source.find("fn sketch_key(").unwrap()..];
    let body = &body[..body.find("\n    }\n").unwrap()];
    let mut named: Vec<String> = body.split("KeyCode::").skip(1)
        .map(|r| r.split(|c: char| !c.is_alphanumeric()).next().unwrap().to_owned()).collect();
    named.sort();
    named.dedup();
    assert_eq!(named, listed(edit_gate::KEYS.iter().map(|k| format!("{k:?}")).collect()), "a key of the drawing is not the gate's");
    eprintln!("edit gate rows: {}", rows().len());
}

/// Law 2's other half: what is not an edit stays available while the gate is closed (a pick, a
/// change of tool, Undo and Redo, Finish Sketch), and Undo and Redo in the sketch wait for its
/// check again, as its support edges do (`prepare_nested`'s `keep_edges`).
#[test]
fn picks_tools_undo_redo_and_finish_stay_available_while_the_edges_are_checked() {
    let length = |app: &App| dimensions::value(lookup(&features::sketch(&app.s.doc, SKETCH).unwrap().constraints, LENGTH_1).unwrap()).unwrap();
    let (mut cx, mut app, _) = reach(Opened);
    let words = app.s.select_sketch(Some(Pick::Curve(BOTTOM)), false);
    app.complete_sketch_pick(&mut cx, words, true);
    assert_eq!(app.s.editor.as_ref().unwrap().picked, vec![Pick::Curve(BOTTOM)], "a pick while checking");
    assert_eq!(app.status_text(), "Selected Line 1. Press Delete to remove it");
    sketch_command(&mut app, &mut cx, SketchCommand::Tool(SketchTool::Rectangle));
    assert_eq!(app.s.editor.as_ref().unwrap().drawing.tool, SketchTool::Rectangle, "a change of tool while checking");
    assert_ne!(app.status_text(), CHECKING);
    release_all(&mut app, &mut cx);
    assert!(app.s.unchecked_editor().is_none());
    // An edit of the sketch alone: taken, the gate stays open.
    sketch_command(&mut app, &mut cx, SketchCommand::Tool(SketchTool::Pick));
    set_picks(&mut app, vec![Pick::Label(LENGTH_1)]);
    hold_nested(&mut app);
    let said = FieldExit::Return("10".into()).finish_displayed(&mut app.s, SKETCH, Field::Dimension(LENGTH_1));
    assert!(said.as_deref().is_some_and(|s| s.starts_with("Length 1 = 10 mm")), "{said:?}");
    app.document_changed(&mut cx);
    assert!(app.s.unchecked_editor().is_none(), "an edit of the sketch alone does not close the gate");
    release_all(&mut app, &mut cx);
    // Undo and Redo are taken while closed, and close it until the check.
    hold_nested(&mut app);
    assert!(app.command(&mut cx, Command::Undo));
    assert_eq!(length(&app), 12.);
    assert!(app.s.unchecked_editor().is_some(), "Undo waits for the check");
    assert!(app.command(&mut cx, Command::Redo));
    assert_eq!(length(&app), 10.);
    assert!(app.s.unchecked_editor().is_some(), "Redo waits for the check");
    // Finish Sketch while checking.
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Finish)));
    assert!(app.s.editor.is_none(), "Finish Sketch while checking");
    release_all(&mut app, &mut cx);
    let body = &app.s.bodies[&EXTRUDE];
    let disc = std::f64::consts::PI * 4. * 4. * 3.;
    assert!((body.mesh.volume - (100. * 10. * 3. + disc)).abs() < 1e-4, "volume {}", body.mesh.volume);
    app.s.gate = None;
}

/// Law 1's "not closed by an edit of the sketch alone", across Finish Sketch: a sketch edited
/// alone, finished and opened again while its own answer is outstanding is not waited for.
#[test]
fn a_sketch_edited_alone_finished_and_opened_again_does_not_wait() {
    let (mut cx, mut app, _) = reach(SketchAlone);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Finish)));
    app.pick(&mut cx, Some(SKETCH), false);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
    assert!(app.s.nested_builds.pending.contains(&SKETCH), "its own answer is still outstanding");
    assert!(app.s.editor.is_some());
    assert!(app.s.unchecked_editor().is_none(), "opened again after an edit of itself alone");
    app.s.gate = None;
}

/// What is drawn in hand when the check starts (N-343, 1): a Line of three corners or a Path of
/// two segments, the corners review BH drew, enclosing 25 mm².
const CORNERS: [P2; 3] = [[-33., 45.], [-28., 41.], [-18., 43.]];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step { Undo, Redo }

/// The inputs that can end, commit or drop the chain in hand, from the code: every key
/// `sketch_key` gives the drawing that the gate calls an edit with a chain in hand (Escape and
/// Return end or close it, `escape` and `close_with`; Delete); a click (`place_landed` closes
/// the chain on its first corner); a typed size (`typed_with`); Coincident, which commits the
/// chain before it picks (`begin_sketch_picks`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum DraftInput { Key(KeyCode), CloseClick, TypedSize, Coincident }

fn draft_inputs(e: &crate::features::Editor) -> Vec<DraftInput> {
    edit_gate::KEYS.into_iter().filter(|k| edit_gate::Input::Key(*k).edits(e)).map(DraftInput::Key)
        .chain([DraftInput::CloseClick, DraftInput::TypedSize, DraftInput::Coincident]).collect()
}

/// Review BH's `marked`, Sketch 3 in Edit Sketch, Length 1 made 14 and checked; for Redo,
/// undone and checked; then the draft drawn and the step taken: the check runs, the draft in
/// hand.
fn draft(tool: SketchTool, step: Step) -> (Cx, App) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(LOSS).unwrap();
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    app.document_changed(&mut cx);
    release_all(&mut app, &mut cx);
    app.pick(&mut cx, Some(SKETCH), false);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
    release_all(&mut app, &mut cx);
    set_picks(&mut app, vec![Pick::Label(LENGTH_1)]);
    let said = FieldExit::Return("14".into()).finish_displayed(&mut app.s, SKETCH, Field::Dimension(LENGTH_1));
    assert!(said.as_deref().is_some_and(|s| s.starts_with("Length 1 = 14 mm")), "{said:?}");
    app.document_changed(&mut cx);
    release_all(&mut app, &mut cx);
    if step == Step::Redo {
        assert!(app.command(&mut cx, Command::Undo));
        release_all(&mut app, &mut cx);
    }
    set_picks(&mut app, vec![]);
    sketch_command(&mut app, &mut cx, SketchCommand::Tool(tool));
    for at in CORNERS { click(&mut app, &mut cx, at); }
    assert!(app.s.editor.as_ref().unwrap().drawing.in_progress(), "{tool:?}: the chain in hand");
    hold_nested(&mut app);
    assert!(app.command(&mut cx, Command::from(step)));
    assert!(app.s.editor.as_ref().unwrap().drawing.in_progress(), "{tool:?} {step:?}: the chain survives the step");
    assert!(app.s.unchecked_editor().is_some(), "{tool:?} {step:?}: the check runs");
    (cx, app)
}

impl From<Step> for Command {
    fn from(step: Step) -> Command { if step == Step::Undo { Command::Undo } else { Command::Redo } }
}

fn give(app: &mut App, cx: &mut Cx, input: DraftInput) {
    match input {
        DraftInput::Key(key) => { app.sketch_key(cx, key, false); }
        DraftInput::CloseClick => click(app, cx, CORNERS[0]),
        DraftInput::TypedSize => {
            size(app, cx, "10");
            app.sketch_key(cx, KeyCode::ReturnKey, false);
        }
        DraftInput::Coincident => sketch_command(app, cx, SketchCommand::Constrain(dimensions::Command::Coincident)),
    }
}

/// Finish Sketch, the part built: the saved file, the sketch's curves and Extrude 3's volume.
fn finished(app: &mut App, cx: &mut Cx) -> (String, usize, f64) {
    if app.s.editor.as_ref().is_some_and(|e| e.pick_session.is_some()) { app.cancel_sketch_picks(cx); }
    assert!(app.command(cx, Command::Sketch(SketchCommand::Finish)));
    release_all(app, cx);
    let curves = features::sketch(&app.s.doc, SKETCH).unwrap().curves.len();
    let volume = app.s.bodies.get(&EXTRUDE).filter(|b| b.current).map_or(f64::NAN, |b| b.mesh.volume);
    (app.s.doc.to_json(), curves, volume)
}

/// Review BH's loss, held as a class (N-343, 1): with a draft in hand while the check runs, an
/// input that can end, commit or drop it is refused and the draft, the typed text and the file
/// are as they were; the same input after the check does what it does when the check was done
/// first (the control), and the key's cells against hand figures: closed by Return or a click
/// on its first corner, the triangle's 25 mm² x 3 = 75 mm³ more (3675 after Undo, 4275 after
/// Redo), nine curves for six; left open, eight curves and the volume as it was.
#[test]
fn a_refusal_keeps_the_draft_in_hand() {
    let mut faults = Vec::new();
    let mut cells = 0;
    for tool in [SketchTool::Line, SketchTool::Path] {
        for step in [Step::Undo, Step::Redo] {
            let inputs = { let (_, app) = draft(tool, step); let inputs = draft_inputs(app.s.editor.as_ref().unwrap()); drop(app); inputs };
            for input in inputs {
                cells += 1;
                let (mut cx, mut app) = draft(tool, step);
                let before = app.s.doc.to_json();
                let drawn = app.s.editor.as_ref().unwrap().drawing.draft_for_tests();
                give(&mut app, &mut cx, input);
                let e = app.s.editor.as_ref().unwrap();
                let mut wrong = Vec::new();
                if app.status_text() != CHECKING { wrong.push(format!("said {:?}", app.status_text())); }
                if e.drawing.draft_for_tests() != drawn { wrong.push(format!("draft {} for {drawn}", e.drawing.draft_for_tests())); }
                if app.s.doc.to_json() != before { wrong.push("file CHANGED".into()); }
                if input == DraftInput::TypedSize && app.ui.text_input(&cx, ids!(sketch_size)).text() != "10" {
                    wrong.push(format!("typed {:?}", app.ui.text_input(&cx, ids!(sketch_size)).text()));
                }
                // The check ends; the same input again.
                release_all(&mut app, &mut cx);
                assert!(app.s.unchecked_editor().is_none());
                if input != DraftInput::TypedSize { give(&mut app, &mut cx, input); } else { app.sketch_key(&mut cx, KeyCode::ReturnKey, false); }
                let (saved, curves, volume) = finished(&mut app, &mut cx);
                // The control: the check done first, the input once.
                let (mut cx, mut control) = draft(tool, step);
                release_all(&mut control, &mut cx);
                give(&mut control, &mut cx, input);
                let (theirs, _, their_volume) = finished(&mut control, &mut cx);
                if saved != theirs { wrong.push(format!("file not the control's ({curves} curves, {volume} mm3 for {their_volume})")); }
                let base = if step == Step::Undo { 100. * 12. * 3. } else { 100. * 14. * 3. };
                let closes = matches!(input, DraftInput::Key(KeyCode::ReturnKey | KeyCode::NumpadEnter)) && tool == SketchTool::Line
                    || input == DraftInput::CloseClick;
                // Escape with the Path tool cancels its chain, on v0.34.4 as with the check done.
                let left_open = match input {
                    DraftInput::Key(KeyCode::Escape) => tool == SketchTool::Line,
                    DraftInput::Key(KeyCode::ReturnKey | KeyCode::NumpadEnter) => !closes,
                    _ => false,
                };
                if closes && (curves != 9 || (volume - (base + 75.)).abs() > 1e-6) {
                    wrong.push(format!("{curves} curves, {volume} mm3 for 9 and {}", base + 75.));
                }
                if left_open && (curves != 8 || (volume - base).abs() > 1e-6) {
                    wrong.push(format!("{curves} curves, {volume} mm3 for 8 and {base}"));
                }
                if !wrong.is_empty() { faults.push(format!("{tool:?} {step:?} {input:?}: {}", wrong.join(", "))); }
                app.s.gate = None;
                control.s.gate = None;
            }
        }
    }
    eprintln!("edit gate drafts: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// What is not refused with a draft in hand, by rule (N-343, 1), as on v0.34.4: Backspace takes
/// a corner back, as Undo takes a step back.
#[test]
fn backspace_takes_a_corner_back_while_the_edges_are_checked() {
    let (mut cx, mut app) = draft(SketchTool::Line, Step::Undo);
    let corners = app.s.editor.as_ref().unwrap().drawing.corner_count();
    app.sketch_key(&mut cx, KeyCode::Backspace, false);
    assert_ne!(app.status_text(), CHECKING);
    assert_eq!(app.s.editor.as_ref().unwrap().drawing.corner_count(), corners - 1);
    app.s.gate = None;
}

/// Review BH's rolled-back case end to end (N-343, 2): Roll Back before Cut 2, Edit Sketch on
/// Sketch 3: it says to roll forward, as it opens and at the Dimension from Point 2 to the
/// vertical axis, which writes nothing (it wrote 5 mm); its reference says "(updating...)".
/// Rolled forward, the same Dimension is 22.5 mm and Cut 2 builds 75269.425 mm³ (review BH's
/// checked figure; 76023.806 with the 5 mm).
#[test]
fn a_rolled_back_sketch_that_follows_the_part_says_to_roll_forward() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(ROLLED).unwrap();
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    hold_nested(&mut app);
    app.document_changed(&mut cx);
    // Rolled back at once, before Sketch 3's first answer: never checked.
    app.pick(&mut cx, Some(CUT_2), false);
    assert!(app.command(&mut cx, Command::RollBack));
    release_all(&mut app, &mut cx);
    assert!(app.s.display_pose(SKETCH).is_none(), "never checked");
    app.pick(&mut cx, Some(SKETCH), false);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
    release_all(&mut app, &mut cx);
    let opening = app.status_text();
    closed_fixture(&mut app, &mut cx, true);
    let before = app.s.doc.to_json();
    let dimension = |app: &mut App, cx: &mut Cx| {
        set_picks(app, vec![Pick::Point(CORNER), Pick::Datum(SketchDatum::VerticalAxis)]);
        sketch_command(app, cx, SketchCommand::Constrain(dimensions::Command::Dimension));
    };
    let old = features::sketch(&app.s.doc, SKETCH).unwrap().constraints.clone();
    dimension(&mut app, &mut cx);
    let written = features::sketch(&app.s.doc, SKETCH).unwrap().constraints.iter()
        .filter(|(k, _)| !old.iter().any(|o| o.0 == *k)).find_map(|(_, c)| dimensions::value(*c));
    assert!(app.s.doc.to_json() == before, "nothing written while rolled back; it wrote {written:?}");
    assert_eq!(app.status_text(), ROLL_FORWARD, "at the Dimension");
    assert_eq!(opening, ROLL_FORWARD, "as it opens");
    app.refresh_edited_sketch(&mut cx);
    assert_eq!(edit_gate::tests_drawn_label(u64::from(REFERENCE)).as_deref(), Some("(updating...)"));
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Finish)));
    assert!(app.command(&mut cx, Command::RollForward));
    release_all(&mut app, &mut cx);
    app.pick(&mut cx, Some(SKETCH), false);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
    release_all(&mut app, &mut cx);
    assert!(app.s.unchecked_editor().is_none(), "rolled forward and checked");
    let old = features::sketch(&app.s.doc, SKETCH).unwrap().constraints.clone();
    dimension(&mut app, &mut cx);
    let added = features::sketch(&app.s.doc, SKETCH).unwrap().constraints.iter()
        .filter(|(k, _)| !old.iter().any(|o| o.0 == *k)).find_map(|(_, c)| dimensions::value(*c));
    assert!(added.is_some_and(|v| (v - 22.5).abs() < 1e-6), "{added:?}");
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Finish)));
    release_all(&mut app, &mut cx);
    let cut = app.s.bodies.get(&CUT_2).filter(|b| b.current).map(|b| b.mesh.volume);
    assert!(cut.is_some_and(|v| (v - 75269.425).abs() < 1e-3), "Cut 2 {cut:?}");
    app.s.gate = None;
}

/// N-348: the table that enters where the window's inputs enter.
mod entries;
mod doors;
mod doubles;
