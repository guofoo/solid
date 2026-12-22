//! The table of every tool, each stage of its visit and each exit (review I3, test to keep 1).
//!
//! At each prefix, replay the gestures on independent windows, then press Delete or Shift+Delete.
//! Both saved documents must match ordinary deletion of exactly the rows shown in blue.
//! Compare the entire selection across each visit, also while the status names an amber pick.

use crate::commands::picking::FeaturePicker;
use crate::patterns::PatternTool;
use crate::*;
use solid_engine::{Engine, MeshEngine};
use solid_model::ShapeKind;
use solid_viewport::Part;

/// Every tool a visit opens. A feature tool comes from `FeaturePicker` by an exhaustive match
/// (`of`), so that a new one does not build without a row here.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tool { Fillet, Chamfer, Shell, Hole, Mirror, Linear, Circular, Rib, Cut, Revolve, RevolveCut, Sweep, Loft, Plane, UsePick, Edges, HoleEdges }

const TOOLS: [Tool; 17] = [
    Tool::Fillet, Tool::Chamfer, Tool::Shell, Tool::Hole, Tool::Mirror, Tool::Linear, Tool::Circular, Tool::Rib,
    Tool::Cut, Tool::Revolve, Tool::RevolveCut, Tool::Sweep, Tool::Loft, Tool::Plane, Tool::UsePick, Tool::Edges, Tool::HoleEdges,
];

#[allow(dead_code)]
fn of(picker: FeaturePicker) -> Tool {
    match picker {
        FeaturePicker::Finish(Finish::Fillet) => Tool::Fillet,
        FeaturePicker::Finish(Finish::Chamfer) => Tool::Chamfer,
        FeaturePicker::Finish(_) => Tool::Shell,
        FeaturePicker::Pattern(PatternTool::Mirror) => Tool::Mirror,
        FeaturePicker::Pattern(PatternTool::Linear) => Tool::Linear,
        FeaturePicker::Pattern(PatternTool::Circular) => Tool::Circular,
        FeaturePicker::Rib => Tool::Rib,
        FeaturePicker::Cut => Tool::Cut,
        FeaturePicker::Hole => Tool::Hole,
        FeaturePicker::Revolve => Tool::Revolve,
        FeaturePicker::RevolveCut => Tool::RevolveCut,
        FeaturePicker::Sections(sections::Sections::Loft) => Tool::Loft,
        FeaturePicker::Sections(sections::Sections::Sweep) => Tool::Sweep,
        FeaturePicker::Sections(sections::Sections::Rib) => Tool::Rib,
    }
}

/// How far into its visit the tool is taken.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    /// Pressed, nothing picked.
    Nothing,
    /// One pick the tool takes.
    FirstPick,
    /// A pick the tool refuses in the window.
    Refused,
    /// A question on the way: Plane's second face, Mirror's plane, Revolve's axis.
    Question,
    /// Applied, with the worker reply still outstanding.
    Building,
    /// Applied, and refused by the worker.
    WorkerRefused,
}

fn stages(tool: Tool) -> &'static [Stage] {
    use Stage::*;
    match tool {
        Tool::HoleEdges => &[Nothing, FirstPick, Refused, Building],
        Tool::Fillet => &[Nothing, FirstPick, Refused, Building, WorkerRefused],
        Tool::Chamfer | Tool::Shell | Tool::Hole => &[Nothing, FirstPick, Refused],
        Tool::Mirror | Tool::Circular => &[Nothing, FirstPick, Question],
        Tool::Linear | Tool::Rib | Tool::Cut | Tool::Sweep | Tool::Loft | Tool::UsePick | Tool::Edges => &[Nothing, FirstPick],
        Tool::Revolve => &[Nothing, Refused, Question],
        Tool::RevolveCut => &[Nothing, Refused, Question, Building, WorkerRefused],
        Tool::Plane => &[Nothing, Refused, Question],
    }
}

// Discover pattern questions from the real command, independently of the table's
// stage list. Removing a live question must fail even when both large tables shrink.
#[test]
fn every_pattern_question_the_window_opens_is_in_the_visit_tables() {
    for pattern in PatternTool::ALL {
        let (mut cx, mut app, f) = fixture();
        app.pick_tree_row(&mut cx, f.body, false, false, false);
        app.command(&mut cx, Command::Pattern(pattern));
        let tool = of(FeaturePicker::Pattern(pattern));
        assert_eq!(menus::questions().any(|listed| listed == tool), app.s.pattern_waiting(), "{tool:?}");
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Exit { Escape, Cancel, Select, Plane, Delete, Undo, Redo, Open, OpenAnyway, New, Press(Press) }

/// The person selecting while the tool is open (review M, finding M1): a row or a heading pressed
/// in the tree, or a click in the view. A press the tool takes is its pick; one it does not take
/// ends the visit, and what was pressed is the selection afterwards.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Press {
    /// The row the tool is open on (Edges' Fillet, Use Pick's sketch).
    OwnRow,
    /// Another row of the part the tool works on.
    SamePartRow,
    /// A row of the other part.
    OtherPartRow,
    /// A row the tool would take as a pick.
    PickRow,
    /// The heading of the part the tool works on.
    SameHeading,
    OtherHeading,
    /// A click on empty space in the view.
    ViewEmpty,
    /// A click on an edge of the other part's body in the view.
    ViewOtherBody,
}

const PRESSES: [Press; 8] = [Press::OwnRow, Press::SamePartRow, Press::OtherPartRow, Press::PickRow,
    Press::SameHeading, Press::OtherHeading, Press::ViewEmpty, Press::ViewOtherBody];

/// What the person pressed with: a row, a heading, or the view (a body's part, or empty space).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pressed { Row(ItemId), Heading(ItemId), View(Option<PickedPart>) }

/// The row or the click of a press for a tool; none where the tool has no such row. Edges works
/// on the filleted part; every other tool on the drilled block.
fn pressed(f: &Fixture, tool: Tool, press: Press) -> Option<Pressed> {
    let edges = tool == Tool::Edges;
    let (home, home_row, away, away_row) = if edges { (f.fillet, f.other, f.body, f.block) } else { (f.body, f.block, f.fillet, f.other) };
    Some(match press {
        Press::OwnRow => Pressed::Row(match tool { Tool::Edges => f.fillet, Tool::UsePick => f.points, Tool::HoleEdges => f.body, _ => return None }),
        Press::SamePartRow => Pressed::Row(home_row),
        Press::OtherPartRow => Pressed::Row(away_row),
        Press::PickRow => Pressed::Row(match tool {
            Tool::Fillet | Tool::Chamfer | Tool::Shell | Tool::Mirror | Tool::Linear | Tool::Circular => f.body,
            Tool::Hole | Tool::Rib => f.points,
            Tool::Cut | Tool::Revolve | Tool::RevolveCut | Tool::Sweep | Tool::Loft => f.profile,
            Tool::Plane | Tool::UsePick | Tool::Edges | Tool::HoleEdges => return None,
        }),
        Press::SameHeading => Pressed::Heading(home),
        Press::OtherHeading => Pressed::Heading(away),
        Press::ViewEmpty => Pressed::View(None),
        Press::ViewOtherBody => Pressed::View(Some(if edges { edge(f) } else {
            PickedPart { body: f.fillet, part: Part::Edge(0), point: f.fillet_mesh.edge_info[0].middle, normal: [0.; 3] }
        })),
    })
}

/// Whether the open tool takes the press as its pick, from the lists that define the class: a
/// feature tool waiting for its picks takes rows, headings and view clicks; Edges, Use Pick's wait
/// for a face, Plane's wait for a face and Mirror's wait for its plane take only the view's clicks;
/// a question that lists its answers (Revolve's axis), or a tool the worker refused, takes none.
fn takes(tool: Tool, stage: Stage, press: Press) -> bool {
    if press == Press::ViewEmpty { return tool == Tool::Circular && stage == Stage::Question; }
    let feature_tool = !matches!(tool, Tool::Plane | Tool::UsePick | Tool::Edges | Tool::HoleEdges);
    let waits_for_picks = matches!(stage, Stage::Nothing | Stage::FirstPick | Stage::Refused);
    let view = matches!(press, Press::ViewEmpty | Press::ViewOtherBody);
    match tool {
        _ if feature_tool && waits_for_picks => true,
        Tool::Plane | Tool::UsePick | Tool::Edges | Tool::HoleEdges => view,
        Tool::Mirror | Tool::Circular => view && stage == Stage::Question,
        _ => false,
    }
}

fn press(cx: &mut Cx, app: &mut App, what: Pressed) {
    match what {
        Pressed::Row(id) => app.pick_tree_row(cx, id, false, false, false),
        Pressed::Heading(id) => app.pick_tree_row(cx, id, true, false, false),
        Pressed::View(None) => {
            let viewport = app.ui.solid_viewport(cx, ids!(viewport)).widget_uid();
            let batch = cx.capture_actions(|cx| cx.widget_action(viewport, ViewportAction::Pick { id: None, additive: false }));
            app.handle_actions(cx, &batch);
        }
        // The window sends the body hit and then the part hit of the same click.
        Pressed::View(Some(hit)) => {
            app.view_pick(cx, Some(hit.body), false, true);
            app.accept_pointer_part(cx, hit, false);
        }
    }
}

/// How the cell ends: Delete, or Shift+Delete (the whole part) after a press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum End { Delete, DeletePart }

/// Delete or Shift+Delete, and Yes to Delete's question where it asks one. With a list open
/// (Revolve's axes) the key does nothing (N-656 law A): the person closes the list with a click
/// elsewhere, as the window's click closes it, and the Delete that follows is the cell's. A list
/// whose command an exit ended is closed first, as the window closes it after the exit's event
/// (law B; the cell's exit is given by `command`, not by an event).
fn end(cx: &mut Cx, app: &mut App, end: End) -> Result<(), String> {
    let mut agreement = Ok(());
    let mut listed = Ok(());
    app.close_list_of_ended_command(cx);
    if app.open_menu_target(cx).is_some() {
        let bytes = saved(app);
        key(cx, app, KeyCode::Delete, end == End::DeletePart);
        if saved(app) != bytes || app.open_menu_target(cx).is_none() {
            listed = Err(format!("Delete with the list open changed the part or closed the list: {}", app.status_text()));
        }
        app.close_tree_menu(cx);
    }
    let lit = shown_selection(cx, app);
    key(cx, app, KeyCode::Delete, end == End::DeletePart);
    if let Some(question) = &app.s.delete_question {
        let mut asked = question.selected.clone();
        asked.sort_unstable();
        let mut selected = lit.iter().map(|r| r.0).collect::<Vec<_>>();
        selected.sort_unstable();
        selected.dedup();
        agreement = if asked == selected { agree(cx, app) }
            else { Err(format!("asked about {asked:?} when the tree lit {selected:?}")) };
        app.command(cx, Command::AnswerDelete(crate::delete_question::DeleteAnswer::All));
    }
    listed.and(agreement).and_then(|_| agree(cx, app))
}

mod agreement;
mod operands;
mod face_fields;
use agreement::{agree, saved, shown_selection};

/// Plane stands for another tool that reads picks (review I3, finding 10: a repair's face made a plane).
/// Open, Open Anyway and New replace the document (review K, finding K1): Open reads a file by
/// `open_from`, Open Anyway answers the bar for a file open in another copy, New is the command.
/// A recent file and recovery read it the way Open does, and Import as a new document goes
/// through the same `replace_document`; they are not rows of their own.
const EXITS: [Exit; 10] = [Exit::Escape, Exit::Cancel, Exit::Select, Exit::Plane, Exit::Delete, Exit::Undo, Exit::Redo,
    Exit::Open, Exit::OpenAnyway, Exit::New];

/// Whether the exit swaps the document for another.
fn replaces(exit: Exit) -> bool {
    matches!(exit, Exit::Open | Exit::OpenAnyway | Exit::New)
}

mod other_file;
use other_file::other_file;

/// A row the person selected before the visit, with which the tool still opens.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Control { None, BodyFace, Body, PlaneRow, Sketch, FilletRow }

fn controls(tool: Tool) -> &'static [Control] {
    match tool {
        Tool::Fillet | Tool::Chamfer => &[Control::None, Control::BodyFace],
        Tool::Shell | Tool::Mirror => &[Control::None, Control::PlaneRow],
        Tool::Rib | Tool::Cut | Tool::Plane => &[Control::None, Control::Body],
        Tool::HoleEdges => &[Control::Body],
        Tool::UsePick => &[Control::Sketch],
        Tool::Edges => &[Control::FilletRow],
        Tool::Hole | Tool::Linear | Tool::Circular | Tool::Revolve | Tool::RevolveCut | Tool::Sweep | Tool::Loft => &[Control::None],
    }
}

struct Fixture {
    /// A block with a 4 mm through Hole: the Hole's row is the part's.
    body: ItemId,
    /// The block's own row, under the Hole.
    block: ItemId,
    /// The second box's own row, under its Fillet.
    other: ItemId,
    mesh: std::sync::Arc<solid_engine::Mesh>,
    /// A second box, filleted on one edge.
    fillet: ItemId,
    fillet_mesh: std::sync::Arc<solid_engine::Mesh>,
    points: ItemId,
    profile: ItemId,
    plane: ItemId,
}

fn fixture() -> (Cx, App, Fixture) {
    use std::sync::OnceLock;
    static CORNER: OnceLock<[f64; 3]> = OnceLock::new();
    static MESHES: OnceLock<(Arc<Mesh>, Arc<Mesh>)> = OnceLock::new();
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let s = &mut app.s;
    let block = s.doc.add(ShapeKind::Box);
    let body = s.doc.hole(block, 4., None, solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    let other = s.doc.add(ShapeKind::Box);
    let corner = *CORNER.get_or_init(|| MeshEngine::new().build(&s.doc.tagged_solid_of(other).unwrap()).unwrap().edge_info[0].middle);
    let fillet = s.doc.fillet(other, 2., vec![corner]).unwrap();
    let points = s.doc.add_sketch(Plane::Xz);
    s.doc.sketch_add_point(points, [0.; 2], &[]).unwrap();
    let profile = s.doc.add_sketch(Plane::Xy);
    s.doc.try_sketch_add(profile, solid_engine::Outline::Rect { center: [-60., 40.], size: [10., 10.] }).unwrap();
    let plane = s.doc.add_reference_plane(
        solid_model::ReferencePlane { support: solid_model::PlaneSupport::Base(solid_engine::Plane::Yz), offset: 0. }, vec![]).unwrap();
    let (mesh, fillet_mesh) = MESHES.get_or_init(|| {
        let mut engine = MeshEngine::new();
        (engine.build(&s.doc.tagged_solid_of(body).unwrap()).unwrap(), engine.build(&s.doc.tagged_solid_of(fillet).unwrap()).unwrap())
    }).clone();
    s.accept_body(body, Ok(mesh.clone()));
    s.accept_body(fillet, Ok(fillet_mesh.clone()));
    s.set_input_rows(Vec::new());
    s.set_input_parts(Vec::new());
    // The window as a person first sees it: the tree, Properties and the status drawn.
    app.refresh_panels(&mut cx);
    (cx, app, Fixture { body, block, other, mesh, fillet, fillet_mesh, points, profile, plane })
}

fn top_face(f: &Fixture) -> PickedPart {
    let top = f.mesh.face_info.iter().position(|face| face.normal == Some([0., 1., 0.])).unwrap();
    PickedPart { body: f.body, part: Part::Face(top as u32), point: f.mesh.face_info[top].middle, normal: [0., 1., 0.] }
}

fn side_face(f: &Fixture) -> PickedPart {
    let side = f.mesh.face_info.iter().position(|face| face.normal == Some([1., 0., 0.])).unwrap();
    PickedPart { body: f.body, part: Part::Face(side as u32), point: f.mesh.face_info[side].middle, normal: [1., 0., 0.] }
}

fn edge(f: &Fixture) -> PickedPart {
    PickedPart { body: f.body, part: Part::Edge(0), point: f.mesh.edge_info[0].middle, normal: [0.; 3] }
}

fn bore(f: &Fixture) -> PickedPart {
    let wall = (0..f.mesh.face_info.len()).find(|&i| f.mesh.round_face(i).is_some_and(|r| (r.diameter - 4.).abs() < 1e-6)).unwrap();
    PickedPart { body: f.body, part: Part::Face(wall as u32), point: [2., 0., 0.], normal: [-1., 0., 0.] }
}

fn key(cx: &mut Cx, app: &mut App, key_code: KeyCode, shift: bool) {
    let modifiers = KeyModifiers { shift, ..Default::default() };
    app.handle_event(cx, &Event::KeyDown(KeyEvent { key_code, modifiers, is_repeat: false, time: 0. }));
    // A key the window holds while a reply it waits for is out is played when the reply comes.
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.input_is_held() {
        assert!(std::time::Instant::now() < until, "waiting for the window to take the key");
        crate::tests::frame_for_asked_field(cx, app);
        app.handle_event(cx, &Event::Signal);
        std::thread::yield_now();
    }
}

/// Replies from the workers, as the window takes them, until no build is in flight.
fn drain(cx: &mut Cx, app: &mut App) {
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.pending_feature_name().is_some() {
        assert!(std::time::Instant::now() < until, "waiting for the worker's reply");
        app.handle_event(cx, &Event::Signal);
        std::thread::yield_now();
    }
}

fn select_control(cx: &mut Cx, app: &mut App, f: &Fixture, control: Control) {
    match control {
        Control::None => {}
        Control::BodyFace => { app.command(cx, Command::Part(Some(top_face(f)), false)); }
        Control::Body => { app.command(cx, Command::Pick(Some(f.body), false)); }
        Control::PlaneRow => { app.command(cx, Command::Pick(Some(f.plane), false)); }
        Control::Sketch => { app.command(cx, Command::Pick(Some(f.points), false)); }
        Control::FilletRow => { app.command(cx, Command::Pick(Some(f.fillet), false)); }
    }
}

fn open(cx: &mut Cx, app: &mut App, tool: Tool) {
    let command = match tool {
        Tool::Fillet => Command::Finish(Finish::Fillet),
        Tool::Chamfer => Command::Finish(Finish::Chamfer),
        Tool::Shell => Command::Finish(Finish::Shell),
        Tool::Hole => Command::Finish(Finish::Hole),
        Tool::Mirror => Command::Pattern(PatternTool::Mirror),
        Tool::Linear => Command::Pattern(PatternTool::Linear),
        Tool::Circular => Command::Pattern(PatternTool::Circular),
        Tool::Rib => Command::Sketch(SketchCommand::Sections(sections::Sections::Rib)),
        Tool::Cut => Command::Sketch(SketchCommand::Feature(Feature::Cut)),
        Tool::Revolve => Command::Sketch(SketchCommand::Feature(Feature::Revolve)),
        Tool::RevolveCut => Command::Sketch(SketchCommand::Feature(Feature::RevolveCut)),
        Tool::Loft => Command::Sketch(SketchCommand::Sections(sections::Sections::Loft)),
        Tool::Sweep => Command::Sketch(SketchCommand::Sections(sections::Sections::Sweep)),
        Tool::Plane => Command::Plane,
        Tool::UsePick => Command::UsePick,
        Tool::Edges => Command::EditEdges,
        Tool::HoleEdges => {
            let source = app.s.doc.inputs_of(app.s.props_item.unwrap())[0].id;
            let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(source).unwrap()).unwrap();
            app.s.hole_inputs.insert(source, mesh);
            app.toggle_edge_hole(cx);
            return;
        }
    };
    app.command(cx, command);
}

fn reach(cx: &mut Cx, app: &mut App, f: &Fixture, tool: Tool, stage: Stage) {
    match (stage, tool) {
        (Stage::Nothing, _) => {}
        (Stage::FirstPick, Tool::Fillet | Tool::Chamfer) => { app.command(cx, Command::Part(Some(edge(f)), false)); }
        (Stage::FirstPick, Tool::Shell) => { app.command(cx, Command::Part(Some(top_face(f)), false)); }
        (Stage::FirstPick, Tool::Hole) => {
            // The point sketch could drill either part: the Hole holds it and asks which.
            app.pick_row(cx, f.points, false, false);
        }
        (Stage::FirstPick, Tool::Mirror | Tool::Linear | Tool::Circular) => { app.command(cx, Command::Pick(Some(f.body), false)); }
        (Stage::FirstPick, Tool::Rib) => { app.command(cx, Command::Pick(Some(f.points), false)); }
        (Stage::FirstPick, Tool::Cut | Tool::Sweep | Tool::Loft) => { app.command(cx, Command::Pick(Some(f.profile), false)); }
        (Stage::FirstPick, Tool::UsePick) => app.accept_pointer_part(cx, side_face(f), false),
        (Stage::FirstPick | Stage::Building, Tool::HoleEdges) => {
            app.accept_pointer_part(cx, edge(f), false);
            assert!(app.s.edge_hole.as_ref().unwrap().first.is_some());
            if stage == Stage::Building { app.accept_pointer_part(cx, edge(f), false); assert!(app.edge_reply.is_some()); }
        }
        (Stage::Refused, Tool::HoleEdges) => app.accept_pointer_part(cx, top_face(f), false),
        (Stage::FirstPick, Tool::Edges) => {
            let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f.other).unwrap()).unwrap();
            app.s.accept_body(f.other, Ok(mesh.clone()));
            app.s.seed_edge_edit();
            let i = (0..mesh.edge_info.len()).find(|&i| !app.s.inputs().parts().iter().any(|p| p.part == Part::Edge(i as u32))).unwrap();
            let hit = PickedPart { body: f.other, part: Part::Edge(i as u32), point: mesh.edge_info[i].middle, normal: [0.; 3] };
            app.command(cx, Command::Part(Some(hit), false));
            assert!(app.status_text().starts_with("Picked: "), "Edges must take the first pick");
        }
        (Stage::Refused, Tool::Fillet | Tool::Chamfer | Tool::Shell | Tool::Hole) => { app.command(cx, Command::Part(Some(bore(f)), false)); }
        (Stage::Refused, Tool::Plane) => app.accept_pointer_part(cx, bore(f), false),
        (Stage::Refused, Tool::Revolve | Tool::RevolveCut) => { app.command(cx, Command::Pick(Some(f.points), false)); }
        (Stage::Question, Tool::Mirror | Tool::Circular) => {
            app.command(cx, Command::Pick(Some(f.body), false));
            assert!(app.feature_pick_key(cx, KeyCode::ReturnKey));
            assert!(app.s.pattern_waiting() || tool == Tool::Mirror && app.s.pending_pattern.is_some(), "{tool:?} must ask or build: {}", app.status_text());
            drain(cx, app);
        }
        (Stage::Question, Tool::Revolve | Tool::RevolveCut) => {
            app.command(cx, Command::Pick(Some(f.profile), false));
            assert!(app.s.revolve_waiting(), "{tool:?} asks for its axis: {}", app.status_text());
        }
        (Stage::Question, Tool::Plane) => {
            app.accept_pointer_part(cx, top_face(f), true);
            assert!(app.s.plane_waiting() && !app.s.inputs().parts().is_empty(), "Plane asks for a second face");
        }
        (Stage::Building | Stage::WorkerRefused, Tool::RevolveCut) => {
            // The profile lies away from the part: about either axis it cuts nothing.
            app.command(cx, Command::Pick(Some(f.profile), false));
            let axis = app.s.revolve_ask.as_ref().unwrap().choices[0].1;
            // Chosen from the list, which the choice closes.
            app.close_tree_menu(cx);
            app.revolve_axis_chosen(cx, axis);
            if stage == Stage::WorkerRefused { drain(cx, app); app.handle_event(cx, &Event::Signal); }
        }
        (Stage::Building | Stage::WorkerRefused, Tool::Fillet) => {
            app.command(cx, Command::Part(Some(edge(f)), false));
            app.ui.text_input(cx, ids!(feature_pick_value)).set_text(cx, "500");
            assert!(app.feature_pick_key(cx, KeyCode::ReturnKey));
            if stage == Stage::WorkerRefused { drain(cx, app); }
        }
        (stage, tool) => unreachable!("{tool:?} has no stage {stage:?}"),
    }
}

fn leave(cx: &mut Cx, app: &mut App, tool: Tool, exit: Exit) {
    let folder = crate::tests::temp_place::TempPlace::new("visit-replaced");
    match exit {
        Exit::Open => {
            app.open_from(cx, other_file(&folder));
            if app.s.confirm_discard.is_some() { app.command(cx, Command::Discard(Discard::Open)); }
            crate::tests::wait_for_file(cx, app);
        }
        Exit::OpenAnyway => {
            // The person asked to open a file that is open in another copy; the bar stands.
            let path = other_file(&folder);
            app.s.open_elsewhere = Some((path.clone(), crate::state::Elsewhere::Open(path)));
            app.answer_open_elsewhere(cx, true);
            if app.s.confirm_discard.is_some() { app.command(cx, Command::Discard(Discard::Open)); }
            crate::tests::wait_for_file(cx, app);
        }
        Exit::New => {
            app.command(cx, Command::Discard(Discard::New));
            if app.s.confirm_discard.is_some() { app.command(cx, Command::Discard(Discard::New)); }
            // Rows made in the new document, with the ids the old one's had.
            for kind in [ShapeKind::Box, ShapeKind::Sphere, ShapeKind::Cylinder, ShapeKind::Box] {
                app.command(cx, Command::Add(kind));
            }
            app.command(cx, Command::Pick(None, false));
        }
        Exit::Escape => key(cx, app, KeyCode::Escape, false),
        // What each tool's Cancel does.
        Exit::Cancel => {
            if tool == Tool::Edges { app.command(cx, Command::CancelEdges); }
            else if app.s.plane_waiting() { app.cancel_plane(cx); }
            else if app.s.pattern_waiting() { app.end_visit(cx); }
            else if app.s.feature_pick.is_some() { app.feature_pick_key(cx, KeyCode::Escape); }
            else { key(cx, app, KeyCode::Escape, false); }
            app.settle_visit(cx);
        }
        Exit::Select => { app.command(cx, Command::Tool(crate::measurement::Tool::Select)); }
        Exit::Plane => { app.command(cx, Command::Plane); }
        Exit::Delete => { app.command(cx, Command::Delete); }
        Exit::Undo => { app.command(cx, Command::Undo); }
        Exit::Redo => { app.command(cx, Command::Redo); }
        Exit::Press(_) => unreachable!("a press is made by `press`"),
    }
}

/// Walk each distinct prefix of the table twice. The two copies take the same real
/// gestures up to this step, including the open tool, then take different Delete keys.
#[test]
fn every_tool_at_every_stage_left_by_every_exit_leaves_only_what_the_person_selected() {
    let mut oracle = std::collections::HashMap::new();
    let mut failures = Vec::new();
    let mut cells = 0;
    let ids = fixture().2;
    let rows = |doc: &Document| doc.items().iter().map(|i| i.id).collect::<Vec<_>>();
    for tool in TOOLS {
        for &control in controls(tool) {
            for stage in std::iter::once(None).chain(stages(tool).iter().copied().map(Some)) {
                let exits = EXITS.into_iter().chain(PRESSES.map(Exit::Press)).filter(|exit| match *exit {
                    Exit::Press(kind) => pressed(&ids, tool, kind).is_some(),
                    _ => true,
                });
                for exit in std::iter::once(None).chain(exits.filter(|_| stage.is_some()).map(Some)) {
                    for &opened in if stage.is_none() { &[false,true][..] } else { &[true][..] } {
                      for last in [End::Delete, End::DeletePart] {
                        cells += 1;
                        let cell = format!("{tool:?}/{control:?}/open={opened}/{stage:?}/{exit:?}/{last:?}");
                        let (mut cx, mut app, f) = fixture();
                        select_control(&mut cx, &mut app, &f, control);
                        let original = app.s.selected_value();
                        let initial_rows = rows(&app.s.doc);
                        if opened { open(&mut cx, &mut app, tool); }
                        if let Some(stage) = stage { reach(&mut cx, &mut app, &f, tool, stage); }
                        let before = if rows(&app.s.doc) == initial_rows { original } else { app.s.selected_value() };
                        if app.s.selected_value() != before { failures.push(format!("{cell}: the tool changed the selection")); }
                        if stage == Some(Stage::WorkerRefused) && app.s.visit.is_some() {
                            failures.push(format!("{cell}: the worker's refusal left the visit open"));
                        }
                        if stage == Some(Stage::FirstPick) && !app.status_text().starts_with("Picked: ") {
                            failures.push(format!("{cell}: a taken pick was reported as {}", app.status_text()));
                        }
                        let old_rows = rows(&app.s.doc);
                        let identity = app.s.doc.identity();
                        let visit_open = app.s.visit.is_some();
                        let mut keeps = true;
                        if let Some(exit) = exit {
                            if let Exit::Press(kind) = exit {
                                // A completed Mirror can become the part's new root while
                                // answering the question. Click the heading now in the tree.
                                let what = match pressed(&f, tool, kind).unwrap() {
                                    Pressed::Heading(id) => Pressed::Heading(app.s.doc.part_of(id).unwrap()),
                                    what => what,
                                };
                                let taken = app.s.visit.is_some() && takes(tool, stage.unwrap(), kind);
                                press(&mut cx, &mut app, what);
                                keeps = taken;
                                let shown = shown_selection(&cx, &app);
                                if taken && app.s.visit.is_none() { failures.push(format!("{cell}: pick ended the visit")); }
                                if !taken && !matches!(what, Pressed::View(Some(_))) {
                                    let mut expected = crate::selection::Selection::default();
                                    match what {
                                        Pressed::Row(id) => expected.pick_row(Some(id), false, false),
                                        Pressed::Heading(id) => expected.pick_row(Some(id), false, true),
                                        _ => {}
                                    }
                                    if app.s.selected_value() != expected { failures.push(format!("{cell}: an ordinary press kept hidden operands")); }
                                }
                                if !taken && match what {
                                    Pressed::Row(id) => shown != [(id,false)],
                                    Pressed::Heading(id) => shown != [(id,true)],
                                    Pressed::View(None) => !shown.is_empty(),
                                    Pressed::View(Some(hit)) => app.s.selected_value().parts() != [hit],
                                } { failures.push(format!("{cell}: the press selected {shown:?}")); }
                            } else {
                                leave(&mut cx, &mut app, tool, exit);
                                if !visit_open && matches!(exit, Exit::Escape | Exit::Cancel) {
                                    // Once a command has finished, Escape is an ordinary empty selection.
                                    keeps = false;
                                    if app.s.selected_value() != Default::default() { failures.push(format!("{cell}: idle Escape kept a selection")); }
                                }
                                if replaces(exit) {
                                    keeps = false;
                                    if identity == app.s.doc.identity() || app.s.selected_value() != Default::default() {
                                        failures.push(format!("{cell}: replacing the document kept a selection"));
                                    }
                                }
                            }
                        }
                        if keeps && rows(&app.s.doc) == old_rows && app.s.selected_value() != before {
                            failures.push(format!("{cell}: the exit changed the selection"));
                        }
                        if let Err(reason) = agree(&cx, &app) { failures.push(format!("{cell}: {reason}")); }
                        let shown = shown_selection(&cx, &app);
                        let bytes = app.s.doc.to_json();
                        let want = oracle.entry((bytes.clone(), shown.clone(), last)).or_insert_with(|| {
                            agreement::delete_lit(&bytes, &shown, last)
                        });
                        if let Err(reason) = end(&mut cx, &mut app, last) { failures.push(format!("{cell}: {reason}")); }
                        if saved(&mut app) != *want || app.s.visit.is_some() {
                            failures.push(format!("{cell}: Delete on the window differed from Delete on {shown:?}"));
                        }
                      }
                    }
                }
            }
        }
    }
    eprintln!("visit table: {} tools, {cells} cells", TOOLS.len());
    assert!(failures.is_empty(), "{} failures in {cells} cells:\n{}", failures.len(), failures.join("\n"));
}
/// A command pressed while the feature a visit asked for is on the worker ends the visit but
/// not the build: the Fillet is still made, and Delete pressed meanwhile removed nothing.
#[test]
fn a_build_on_the_worker_outlives_the_visit_that_asked_for_it() {
    for exit in [Command::Tool(crate::measurement::Tool::Select), Command::Delete] {
        let (mut cx, mut app, f) = fixture();
        let before = app.s.doc.items().len();
        open(&mut cx, &mut app, Tool::Fillet);
        app.command(&mut cx, Command::Part(Some(edge(&f)), false));
        assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
        app.command(&mut cx, exit);
        assert_eq!(app.s.doc.items().len(), before, "{exit:?} removed something");
        drain(&mut cx, &mut app);
        let made = app.s.doc.items().last().unwrap();
        assert!(matches!(made.kind, solid_model::Kind::Fillet { .. }), "{exit:?}: {}", app.status_text());
        assert_eq!(app.s.inputs().rows(), [made.id]);
        assert!(app.s.visit.is_none());
    }
}

#[test]
fn replacing_the_document_drops_the_visit_even_when_row_ids_coincide() {
    let (mut cx, mut app, f) = fixture();
    app.s.set_input_rows(vec![f.body]);
    open(&mut cx, &mut app, Tool::Plane);
    reach(&mut cx, &mut app, &f, Tool::Plane, Stage::Question);
    let other = Document::from_json(&app.s.doc.to_json()).unwrap();
    app.replace_document(&mut cx, other);
    assert!(app.s.visit.is_none());
    assert_eq!(app.s.selected_value(), Default::default());
}

mod boolean_delete;
mod menus;
mod question_escape;
mod field_returns;
mod receipts;
mod repairs;
mod history_delete;
mod body_timing;

mod savehand;
