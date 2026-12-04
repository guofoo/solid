//! The table of every tool, each stage of its visit and each exit (review I3, test to keep 1).
//!
//! Every cell: a fresh document; the control (a row the person selected before the visit, where
//! the tool still opens with it) or none; the tool pressed; taken to the stage; left by the exit;
//! then Delete. The saved bytes must equal those of the same document where the person selected
//! the control and pressed Delete with no tool in between (after Undo or Redo for those exits):
//! a visit leaves no trace but what it made, and a tool's pick is never what Delete removes.

use crate::commands::picking::FeaturePicker;
use crate::patterns::PatternTool;
use crate::*;
use solid_engine::{Engine, MeshEngine};
use solid_model::ShapeKind;
use solid_viewport::Part;

/// Every tool a visit opens. A feature tool comes from `FeaturePicker` by an exhaustive match
/// (`of`), so that a new one does not build without a row here.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tool { Fillet, Chamfer, Shell, Hole, Mirror, Linear, Circular, Rib, Cut, Revolve, RevolveCut, Sweep, Plane, UsePick, Edges }

const TOOLS: [Tool; 15] = [
    Tool::Fillet, Tool::Chamfer, Tool::Shell, Tool::Hole, Tool::Mirror, Tool::Linear, Tool::Circular, Tool::Rib,
    Tool::Cut, Tool::Revolve, Tool::RevolveCut, Tool::Sweep, Tool::Plane, Tool::UsePick, Tool::Edges,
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
        FeaturePicker::Sections(_) => Tool::Sweep,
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
    /// Applied, and refused by the worker.
    WorkerRefused,
}

fn stages(tool: Tool) -> &'static [Stage] {
    use Stage::*;
    match tool {
        Tool::Fillet => &[Nothing, FirstPick, Refused, WorkerRefused],
        Tool::Chamfer | Tool::Shell | Tool::Hole => &[Nothing, FirstPick, Refused],
        Tool::Mirror => &[Nothing, FirstPick, Question],
        Tool::Linear | Tool::Circular | Tool::Rib | Tool::Cut | Tool::Sweep | Tool::UsePick | Tool::Edges => &[Nothing, FirstPick],
        Tool::Revolve => &[Nothing, Refused, Question],
        Tool::RevolveCut => &[Nothing, Refused, Question, WorkerRefused],
        Tool::Plane => &[Nothing, Refused, Question],
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Exit { Escape, Cancel, Select, Plane, Delete, Undo, Redo, Open, OpenAnyway, New }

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

/// The other document: two boxes, a sphere and a cylinder, with ids 1 to 4, the ids the first
/// document's rows have too.
fn other_file(folder: &crate::tests::temp_place::TempPlace) -> std::path::PathBuf {
    let mut d = Document::new();
    for kind in [ShapeKind::Box, ShapeKind::Sphere, ShapeKind::Cylinder, ShapeKind::Box] {
        let id = d.add(kind);
        d.set_position(id, [id as f64 * 50., 0., 0.]);
    }
    let path = folder.join("other.solid");
    d.save(&path).unwrap();
    path
}

/// A row the person selected before the visit, with which the tool still opens.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Control { None, BodyFace, Body, PlaneRow, Sketch, FilletRow }

fn controls(tool: Tool) -> &'static [Control] {
    match tool {
        Tool::Fillet | Tool::Chamfer => &[Control::None, Control::BodyFace],
        Tool::Shell | Tool::Mirror => &[Control::None, Control::PlaneRow],
        Tool::Rib | Tool::Cut | Tool::Plane => &[Control::None, Control::Body],
        Tool::UsePick => &[Control::Sketch],
        Tool::Edges => &[Control::FilletRow],
        Tool::Hole | Tool::Linear | Tool::Circular | Tool::Revolve | Tool::RevolveCut | Tool::Sweep => &[Control::None],
    }
}

struct Fixture {
    /// A block with a 4 mm through Hole: the Hole's row is the part's.
    body: ItemId,
    mesh: std::sync::Arc<solid_engine::Mesh>,
    /// A second box, filleted on one edge.
    fillet: ItemId,
    fillet_mesh: std::sync::Arc<solid_engine::Mesh>,
    points: ItemId,
    profile: ItemId,
    plane: ItemId,
}

fn fixture() -> (Cx, App, Fixture) {
    let (cx, mut app) = crate::tests::widget_tree_without_a_window();
    let s = &mut app.s;
    let block = s.doc.add(ShapeKind::Box);
    let body = s.doc.hole(block, 4., None, solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    let other = s.doc.add(ShapeKind::Box);
    let corner = MeshEngine::new().build(&s.doc.tagged_solid_of(other).unwrap()).unwrap().edge_info[0].middle;
    let fillet = s.doc.fillet(other, 2., vec![corner]).unwrap();
    let points = s.doc.add_sketch(Plane::Xz);
    s.doc.sketch_add_point(points, [0.; 2], &[]).unwrap();
    let profile = s.doc.add_sketch(Plane::Xy);
    s.doc.try_sketch_add(profile, solid_engine::Outline::Rect { center: [-60., 40.], size: [10., 10.] }).unwrap();
    let plane = s.doc.add_reference_plane(
        solid_model::ReferencePlane { support: solid_model::PlaneSupport::Base(solid_engine::Plane::Yz), offset: 0. }, vec![]).unwrap();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(body).unwrap()).unwrap();
    let fillet_mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(fillet).unwrap()).unwrap();
    s.accept_body(body, Ok(mesh.clone()));
    s.accept_body(fillet, Ok(fillet_mesh.clone()));
    s.selection.clear();
    s.picks.clear();
    (cx, app, Fixture { body, mesh, fillet, fillet_mesh, points, profile, plane })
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
        Tool::Sweep => { app.begin_feature_pick(cx, FeaturePicker::Sections(sections::Sections::Sweep)); return; }
        Tool::Plane => Command::Plane,
        Tool::UsePick => Command::UsePick,
        Tool::Edges => Command::EditEdges,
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
        (Stage::FirstPick, Tool::Cut | Tool::Sweep) => { app.command(cx, Command::Pick(Some(f.profile), false)); }
        (Stage::FirstPick, Tool::UsePick) => app.accept_pointer_part(cx, side_face(f), false),
        (Stage::FirstPick, Tool::Edges) => {
            let hit = PickedPart { body: f.fillet, part: Part::Edge(0), point: f.fillet_mesh.edge_info[0].middle, normal: [0.; 3] };
            app.command(cx, Command::Part(Some(hit), false));
        }
        (Stage::Refused, Tool::Fillet | Tool::Chamfer | Tool::Shell | Tool::Hole) => { app.command(cx, Command::Part(Some(bore(f)), false)); }
        (Stage::Refused, Tool::Plane) => app.accept_pointer_part(cx, bore(f), false),
        (Stage::Refused, Tool::Revolve | Tool::RevolveCut) => { app.command(cx, Command::Pick(Some(f.points), false)); }
        (Stage::Question, Tool::Mirror) => {
            app.command(cx, Command::Pick(Some(f.body), false));
            assert!(app.feature_pick_key(cx, KeyCode::ReturnKey));
            assert!(app.s.mirror_waiting(), "Mirror asks for its plane: {}", app.ui.label(cx, ids!(status)).text());
        }
        (Stage::Question, Tool::Revolve | Tool::RevolveCut) => {
            app.command(cx, Command::Pick(Some(f.profile), false));
            assert!(app.s.revolve_waiting(), "{tool:?} asks for its axis: {}", app.ui.label(cx, ids!(status)).text());
        }
        (Stage::Question, Tool::Plane) => {
            app.accept_pointer_part(cx, top_face(f), true);
            assert!(app.s.plane_waiting() && !app.s.picks.is_empty(), "Plane asks for a second face");
        }
        (Stage::WorkerRefused, Tool::RevolveCut) => {
            // The profile lies away from the part: about either axis it cuts nothing.
            app.command(cx, Command::Pick(Some(f.profile), false));
            let axis = app.s.revolve_ask.as_ref().unwrap().choices[0].1;
            app.revolve_axis_chosen(cx, axis);
            drain(cx, app);
            app.handle_event(cx, &Event::Signal);
        }
        (Stage::WorkerRefused, Tool::Fillet) => {
            app.command(cx, Command::Part(Some(edge(f)), false));
            app.ui.text_input(cx, ids!(feature_pick_value)).set_text(cx, "500");
            assert!(app.feature_pick_key(cx, KeyCode::ReturnKey));
            drain(cx, app);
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
            else if app.s.plane_waiting() { app.cancel_plane_pick(cx); }
            else if app.s.mirror_waiting() { app.cancel_mirror_pick(cx); }
            else if app.s.feature_pick.is_some() { app.feature_pick_key(cx, KeyCode::Escape); }
            else { key(cx, app, KeyCode::Escape, false); }
            app.settle_visit(cx);
        }
        Exit::Select => { app.command(cx, Command::Tool(crate::measurement::Tool::Select)); }
        Exit::Plane => { app.command(cx, Command::Plane); }
        Exit::Delete => { app.command(cx, Command::Delete); }
        Exit::Undo => { app.command(cx, Command::Undo); }
        Exit::Redo => { app.command(cx, Command::Redo); }
    }
}

/// The same document, the control selected by the person, the exit if it is an edit of its own,
/// then Delete: no tool in between.
fn expected(control: Control, exit: Exit) -> String {
    let (mut cx, mut app, f) = fixture();
    select_control(&mut cx, &mut app, &f, control);
    match exit {
        Exit::Undo => { app.command(&mut cx, Command::Undo); }
        Exit::Redo => { app.command(&mut cx, Command::Redo); }
        Exit::Delete => { app.command(&mut cx, Command::Delete); }
        _ => {}
    }
    app.command(&mut cx, Command::Delete);
    app.s.doc.to_json()
}

#[test]
fn every_tool_at_every_stage_left_by_every_exit_leaves_only_what_the_person_selected() {
    let mut oracle = std::collections::HashMap::new();
    let mut cells = 0;
    let mut failures = Vec::new();
    for tool in TOOLS {
        for &control in controls(tool) {
            // With a plane selected first, Mirror has its plane and builds: no question.
            for &stage in stages(tool).iter().filter(|&&stage| !(tool == Tool::Mirror && control == Control::PlaneRow && stage == Stage::Question)) {
                // Plane pressed in Plane's own visit is that tool's own command, not another tool.
                for exit in EXITS.into_iter().filter(|&exit| !(tool == Tool::Plane && exit == Exit::Plane)) {
                    cells += 1;
                    let want = if replaces(exit) { String::new() } else {
                        oracle.entry((format!("{control:?}"), format!("{exit:?}"))).or_insert_with(|| expected(control, exit)).clone()
                    };
                    let (mut cx, mut app, f) = fixture();
                    select_control(&mut cx, &mut app, &f, control);
                    open(&mut cx, &mut app, tool);
                    reach(&mut cx, &mut app, &f, tool, stage);
                    let first = app.s.doc.identity();
                    leave(&mut cx, &mut app, tool, exit);
                    // A document replaced: Delete removes nothing of the new one.
                    let want = if replaces(exit) {
                        assert_ne!(app.s.doc.identity(), first, "{tool:?} {exit:?}: the document was not replaced");
                        app.s.doc.to_json()
                    } else { want };
                    // Plane opens a visit of its own; every other exit leaves no visit open.
                    let open_after = app.s.visit.is_some() && exit != Exit::Plane;
                    app.command(&mut cx, Command::Delete);
                    let cell = format!("{tool:?} / {stage:?} / {exit:?} / control {control:?}");
                    if open_after { failures.push(format!("{cell}: the visit did not end")); }
                    if app.s.doc.to_json() != want {
                        let names = |text: &str| Document::from_json(text).unwrap().items().iter().map(|i| i.name.clone()).collect::<Vec<_>>();
                        failures.push(format!("{cell}: rows {:?}, expected {:?}", names(&app.s.doc.to_json()), names(&want)));
                    }
                }
            }
        }
    }
    eprintln!("visit table: {} tools, {cells} cells", TOOLS.len());
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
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
        assert!(matches!(made.kind, solid_model::Kind::Fillet { .. }), "{exit:?}: {}", app.ui.label(&cx, ids!(status)).text());
        assert_eq!(app.s.selection, [made.id]);
        assert!(app.s.visit.is_none());
    }
}

/// A record of a selection belongs to its document: put back in another, it puts back nothing,
/// even when the other has rows of the same ids, and even if a path swapped the document
/// without `replace_document` (review K, finding K1).
#[test]
fn a_selection_taken_in_one_document_restores_nothing_in_another() {
    let (_cx, mut app, f) = fixture();
    app.s.selection = vec![f.body];
    let record = app.s.pick_state();
    let mut other = Document::new();
    for _ in 0..6 { other.add(ShapeKind::Box); }
    assert!(other.item(f.body).is_some(), "the other document has a row of the same id");
    app.s.doc = other;
    app.s.restore_pick_state(record);
    assert!(app.s.selection.is_empty() && app.s.picks.is_empty());
    // In its own document it puts back what it held, through edits and Undo.
    let (_cx, mut app, f) = fixture();
    app.s.selection = vec![f.body];
    let record = app.s.pick_state();
    app.s.selection.clear();
    app.s.doc.add(ShapeKind::Box);
    assert!(app.s.doc.undo());
    app.s.restore_pick_state(record);
    assert_eq!(app.s.selection, [f.body]);
}
