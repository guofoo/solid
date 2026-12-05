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
        Press::OwnRow => Pressed::Row(match tool { Tool::Edges => f.fillet, Tool::UsePick => f.points, _ => return None }),
        Press::SamePartRow => Pressed::Row(home_row),
        Press::OtherPartRow => Pressed::Row(away_row),
        Press::PickRow => Pressed::Row(match tool {
            Tool::Fillet | Tool::Chamfer | Tool::Shell | Tool::Mirror | Tool::Linear | Tool::Circular => f.body,
            Tool::Hole | Tool::Rib => f.points,
            Tool::Cut | Tool::Revolve | Tool::RevolveCut | Tool::Sweep => f.profile,
            Tool::Plane | Tool::UsePick | Tool::Edges => return None,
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
    let feature_tool = !matches!(tool, Tool::Plane | Tool::UsePick | Tool::Edges);
    let waits_for_picks = matches!(stage, Stage::Nothing | Stage::FirstPick | Stage::Refused);
    let view = matches!(press, Press::ViewEmpty | Press::ViewOtherBody);
    match tool {
        _ if feature_tool && waits_for_picks => true,
        Tool::Plane | Tool::UsePick | Tool::Edges => view,
        Tool::Mirror => view && stage == Stage::Question,
        _ => false,
    }
}

fn press(cx: &mut Cx, app: &mut App, what: Pressed) {
    match what {
        Pressed::Row(id) => app.pick_tree_row(cx, id, false, false, false),
        Pressed::Heading(id) => app.pick_tree_row(cx, id, true, false, false),
        Pressed::View(None) => app.view_pick(cx, None, false, false),
        // The window sends the body hit and then the part hit of the same click.
        Pressed::View(Some(hit)) => {
            app.view_pick(cx, Some(hit.body), false, true);
            app.accept_pointer_part(cx, hit, false);
        }
    }
}

/// How the cell ends: Delete, or Shift+Delete (the whole part) after a press.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End { Delete, DeletePart }

fn ends(exit: Exit) -> &'static [End] {
    if matches!(exit, Exit::Press(_)) { &[End::Delete, End::DeletePart] } else { &[End::Delete] }
}

/// Delete or Shift+Delete, and Yes to Delete's question where it asks one.
fn end(cx: &mut Cx, app: &mut App, end: End) {
    app.command(cx, if end == End::Delete { Command::Delete } else { Command::DeletePart });
    if app.s.delete_question.is_some() {
        app.command(cx, Command::AnswerDelete(crate::delete_question::DeleteAnswer::All));
    }
}

/// The rows the open tool holds as its picks: what the tree lights beyond what it lit for the
/// selection the tool opened with. None are held with no tool open.
fn held(cx: &mut Cx, app: &mut App) -> Vec<(ItemId, bool)> {
    let Some(visit) = &app.s.visit else { return Vec::new() };
    let before = app.s.lit_by(&visit.before.value);
    let first_made = visit.first_made;
    let lit = app.ui.object_list(cx, ids!(object_list)).lit_rows();
    // A row the visit made is its result, selected, not a pick.
    lit.iter().map(|row| (row.id, row.heading)).filter(|row| !before.contains(row) && row.0 < first_made).collect()
}

/// What the screen shows selected, less what a tool holds: what Delete must act on.
fn shown_selection(cx: &mut Cx, app: &mut App) -> Vec<(ItemId, bool)> {
    let held = held(cx, app);
    let lit = app.ui.object_list(cx, ids!(object_list)).lit_rows();
    lit.iter().map(|row| (row.id, row.heading)).filter(|row| !held.contains(row)).collect()
}

/// What the person sees selected, measured on the window, at every step whether a tool is open
/// or not (review M, M1 and V1): the rows the status names, the rows the tree draws lit, the row
/// Properties shows, and the rows Delete and Shift+Delete would act on (asked of the state as
/// Delete would end the open visit, without pressing it). A pick a tool holds is lit and said
/// "Picked", and Delete never acts on it. Err names the disagreement.
fn agree(cx: &mut Cx, app: &mut App) -> Result<(), String> {
    // While Delete asks, the tree lights what would go and the status asks.
    if app.s.delete_question.is_some() { return Ok(()); }
    let status = app.ui.label(cx, ids!(status)).text();
    let lit = app.ui.object_list(cx, ids!(object_list)).lit_rows();
    let names: Vec<_> = lit.iter().map(|row| row.name.clone()).collect();
    let props = app.ui.view(cx, ids!(props)).visible().then(|| app.ui.text_input(cx, ids!(name)).text());
    let held = held(cx, app);
    let shown = shown_selection(cx, app);
    let picks = !app.s.inputs().parts().is_empty();
    let disagree = |what: &str| Err(format!("{what}: status {status:?}, tree lights {names:?}, Properties {props:?}, held {held:?}, selection {:?}", app.s.inputs().rows()));
    if status.starts_with("Nothing selected") && !lit.is_empty() { return disagree("the status says nothing is selected"); }
    if let Some(rest) = status.strip_prefix("Selected ") {
        let words = rest.split(". ").next().unwrap().trim_end_matches('.').to_string();
        if !held.is_empty() { return disagree("a tool's pick is said to be selected"); }
        match words.strip_suffix(" objects").and_then(|n| n.parse::<usize>().ok()) {
            Some(count) if count != lit.len() => return disagree("the status counts other rows"),
            // A face or an edge is named by its words; the tree lights the feature that made it.
            None if !picks && names != [words.clone()] => return disagree("the status names another row"),
            None if picks && lit.is_empty() => return disagree("the status names a face the tree does not light"),
            _ => {}
        }
    }
    // Properties shows the one row selected, never a pick a tool holds. A face or an edge the
    // person picked with no tool open lights the feature that made it, while Properties shows the
    // selected row the face may be a reference for (Up to Face): that, and only that, is let pass.
    if let Some(shown_name) = &props {
        let selected: Vec<_> = lit.iter().filter(|row| shown.contains(&(row.id, row.heading))).map(|row| &row.name).collect();
        let face_of_selected = picks && held.is_empty() && match app.s.inputs().rows() {
            [id] => app.s.doc.item(*id).is_some_and(|item| &item.name == shown_name) && app.s.inputs().parts().iter().all(|p| p.body == *id),
            _ => false,
        };
        if selected != [shown_name] && !face_of_selected { return disagree("Properties shows a row the tree does not light as the one selected"); }
    }
    let mut want: Vec<_> = shown.iter().map(|&(id, _)| id).collect();
    want.sort();
    want.dedup();
    let mut delete = app.s.delete_preview(false);
    delete.sort();
    delete.dedup();
    if delete != want {
        return disagree(&format!("Delete would act on rows {delete:?}, the screen shows {want:?} selected"));
    }
    let mut parts: Vec<_> = want.iter().filter_map(|&id| crate::combine::root_of(&app.s.doc, id).map(|root| root.id)).collect();
    parts.sort();
    parts.dedup();
    let mut whole = app.s.delete_preview(true);
    whole.sort();
    whole.dedup();
    if whole != parts {
        return disagree(&format!("Shift+Delete would remove parts {whole:?}, the screen shows parts {parts:?}"));
    }
    Ok(())
}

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
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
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
    s.inputs_mut().rows_mut().clear();
    s.inputs_mut().parts_mut().clear();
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
            assert!(app.s.plane_waiting() && !app.s.inputs().parts().is_empty(), "Plane asks for a second face");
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
            else if app.s.plane_waiting() { app.cancel_plane(cx); }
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
        Exit::Press(_) => unreachable!("a press is made by `press`"),
    }
}

/// The document as the exit left it (`saved`, the exit's own edit included: Undo, Redo, Delete),
/// with no tool open: the rows the screen showed selected pressed in the tree (the first plainly,
/// the others added), then Delete or Shift+Delete.
fn expected(saved: &str, shown: &[(ItemId, bool)], last: End) -> String {
    let (mut cx, mut app, _) = fixture();
    app.s.doc = Document::from_json(saved).unwrap();
    app.refresh_panels(&mut cx);
    for (i, &(id, heading)) in shown.iter().enumerate() {
        app.pick_tree_row(&mut cx, id, heading, i > 0, false);
    }
    end(&mut cx, &mut app, last);
    app.s.doc.to_json()
}

#[test]
fn every_tool_at_every_stage_left_by_every_exit_leaves_only_what_the_person_selected() {
    let mut oracle = std::collections::HashMap::new();
    let mut cells = 0;
    // The ids of the fixture's rows, the same in every fresh fixture.
    let ids = fixture().2;
    let mut failures = Vec::new();
    for tool in TOOLS {
        for &control in controls(tool) {
            // With a plane selected first, Mirror has its plane and builds: no question.
            for &stage in stages(tool).iter().filter(|&&stage| !(tool == Tool::Mirror && control == Control::PlaneRow && stage == Stage::Question)) {
                // Plane pressed in Plane's own visit is that tool's own command, not another tool.
                let exits = EXITS.into_iter().chain(PRESSES.map(Exit::Press));
                for exit in exits.filter(|&exit| !(tool == Tool::Plane && exit == Exit::Plane)) {
                  let pressed_with = match exit {
                      Exit::Press(kind) => match pressed(&ids, tool, kind) { Some(what) => Some((kind, what)), None => continue },
                      _ => None,
                  };
                  for &last in ends(exit) {
                    cells += 1;
                    let cell = format!("{tool:?} / {stage:?} / {exit:?} / {last:?} / control {control:?}");
                    // The invariant, after every step of the walk, with a tool open too.
                    let check = |cx: &mut Cx, app: &mut App, step: &str, failures: &mut Vec<String>| {
                        if let Err(why) = agree(cx, app) { failures.push(format!("{cell}: after {step}, {why}")); }
                    };
                    let (mut cx, mut app, f) = fixture();
                    select_control(&mut cx, &mut app, &f, control);
                    check(&mut cx, &mut app, "the control", &mut failures);
                    open(&mut cx, &mut app, tool);
                    check(&mut cx, &mut app, "the tool opened", &mut failures);
                    reach(&mut cx, &mut app, &f, tool, stage);
                    check(&mut cx, &mut app, "the stage", &mut failures);
                    if stage == Stage::WorkerRefused && app.s.visit.is_some() {
                        failures.push(format!("{cell}: the worker's refusal did not end the visit"));
                    }
                    let first = app.s.doc.identity();
                    match pressed_with {
                        Some((_, what)) => press(&mut cx, &mut app, what),
                        None => leave(&mut cx, &mut app, tool, exit),
                    }
                    check(&mut cx, &mut app, "the exit", &mut failures);
                    // From the lists: a press the tool takes leaves it open; a row or a heading
                    // it does not take is then the one row the tree lights.
                    if let Some((kind, what)) = pressed_with {
                        let lit = app.ui.object_list(&cx, ids!(object_list)).lit_rows();
                        let lit: Vec<_> = lit.iter().map(|row| (row.id, row.heading)).collect();
                        let taken = takes(tool, stage, kind);
                        if taken && app.s.visit.is_none() {
                            failures.push(format!("{cell}: the tool did not take the press"));
                        }
                        match what {
                            Pressed::Row(id) if !taken && lit != [(id, false)] => failures.push(format!("{cell}: the row pressed is not what is lit: {lit:?}")),
                            Pressed::Heading(id) if !taken && lit != [(id, true)] => failures.push(format!("{cell}: the heading pressed is not what is lit: {lit:?}")),
                            _ => {}
                        }
                    }
                    // What Delete must act on: what the screen shows selected now, less what the
                    // open tool holds as its picks.
                    let shown = shown_selection(&mut cx, &mut app);
                    // A document replaced: nothing is selected, and Delete removes nothing of it.
                    let want = if replaces(exit) {
                        assert_ne!(app.s.doc.identity(), first, "{tool:?} {exit:?}: the document was not replaced");
                        if !shown.is_empty() { failures.push(format!("{cell}: rows lit in the new document: {shown:?}")); }
                        app.s.doc.to_json()
                    } else {
                        let saved = app.s.doc.to_json();
                        oracle.entry((saved.clone(), shown.clone(), format!("{last:?}"))).or_insert_with(|| expected(&saved, &shown, last)).clone()
                    };
                    end(&mut cx, &mut app, last);
                    check(&mut cx, &mut app, "Delete", &mut failures);
                    if app.s.visit.is_some() { failures.push(format!("{cell}: the visit did not end")); }
                    if app.s.doc.to_json() != want {
                        let names = |text: &str| Document::from_json(text).unwrap().items().iter().map(|i| i.name.clone()).collect::<Vec<_>>();
                        failures.push(format!("{cell}: rows {:?}, expected {:?} (the screen showed {shown:?})", names(&app.s.doc.to_json()), names(&want)));
                    }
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
        assert_eq!(app.s.inputs().rows(), [made.id]);
        assert!(app.s.visit.is_none());
    }
}

/// A record of a selection belongs to its document: put back in another, it puts back nothing,
/// even when the other has rows of the same ids, and even if a path swapped the document
/// without `replace_document` (review K, finding K1).
#[test]
fn a_selection_taken_in_one_document_restores_nothing_in_another() {
    let (_cx, mut app, f) = fixture();
    app.s.set_input_rows(vec![f.body]);
    let record = app.s.pick_state();
    let mut other = Document::new();
    for _ in 0..6 { other.add(ShapeKind::Box); }
    assert!(other.item(f.body).is_some(), "the other document has a row of the same id");
    app.s.doc = other;
    app.s.restore_pick_state(record);
    assert!(app.s.inputs().rows().is_empty() && app.s.inputs().parts().is_empty());
    // In its own document it puts back what it held, through edits and Undo.
    let (_cx, mut app, f) = fixture();
    app.s.set_input_rows(vec![f.body]);
    let record = app.s.pick_state();
    app.s.inputs_mut().rows_mut().clear();
    app.s.doc.add(ShapeKind::Box);
    assert!(app.s.doc.undo());
    app.s.restore_pick_state(record);
    assert_eq!(app.s.inputs().rows(), [f.body]);
}
