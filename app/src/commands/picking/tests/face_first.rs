//! The next click belongs to Sketch on Face until another command takes it.
use super::*;
use crate::tests::{temp_place::TempPlace, wait_for_file, widget_tree_without_a_window};
use solid_model::{PlaneSupport, ReferencePlane};

const PRESS: Command = Command::Finish(Finish::SketchOnFace);
const CUE: &str = "Click a flat face or a plane to start a sketch on it.";
fn refusal(click: Click) -> String {
    match click {
        Round => format!("The wall of Hole 1 is curved. {CUE}"),
        Edge => "You picked Box 1 edge (front / right). Click inside a flat face.".into(),
        Nested => "Box 1 is not displayed separately. Click a face on the displayed part.".into(),
        Body => format!("You clicked the Hole 1 row. {CUE}"),
        Heading => format!("Part 1 is a heading. {CUE}"),
        Empty => format!("No face here. {CUE}"),
        Flat | PlaneView | PlaneRow => unreachable!(),
    }
}

const CANCEL: &str = "Sketch on Face cancelled";

#[derive(Debug, Clone, Copy)]
enum Click { Flat, PlaneView, PlaneRow, Round, Edge, Nested, Body, Heading, Empty }
use Click::*;
const CLICKS: &[Click] = &[Flat, PlaneView, PlaneRow, Round, Edge, Nested, Body, Heading, Empty];

#[derive(Debug, Clone, Copy)]
enum Exit { Take, Escape, Button(Command), Row, OnFace }

struct Scene {
    source: String,
    f: Fixture,
    plane: ItemId,
    stock: ItemId,
    meshes: Vec<(ItemId, Arc<Mesh>)>,
}

impl Scene {
    fn new() -> Self {
        let (_, mut app) = widget_tree_without_a_window();
        let f = two_parts_and_a_point_sketch(&mut app);
        let stock = app.s.doc.inputs_of(f.body)[0].id;
        let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        let mut meshes = vec![(stock, mesh)];
        meshes.extend(app.s.bodies.iter().map(|(&id, b)| (id, b.mesh.clone())));
        let source = app.s.doc.to_json();
        let plane = add_plane(&mut app.s.doc);
        Self { source, f, plane, stock, meshes }
    }

    fn open(&self) -> (Cx, App) {
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.s.doc = Document::from_json(&self.source).unwrap();
        assert_eq!(add_plane(&mut app.s.doc), self.plane);
        app.document_changed(&mut cx);
        for (id, mesh) in &self.meshes { app.s.accept_body(*id, Ok(mesh.clone())); }
        app.document_changed(&mut cx);
        (cx, app)
    }

    fn click(&self, cx: &mut Cx, app: &mut App, click: Click) {
        let f = &self.f;
        let hit = match click {
            PlaneView => return app.view_pick(cx, Some(self.plane), false, false),
            PlaneRow => return app.pick_tree_row(cx, self.plane, false, false, false),
            Body | Heading => return app.pick_tree_row(cx, f.body, matches!(click, Heading), false, false),
            Empty => return app.view_pick(cx, None, false, false),
            Round => f.bore,
            Edge => PickedPart { body: f.body, part: Part::Edge(0), point: f.mesh.edge_info[0].middle, normal: [0.; 3] },
            Flat | Nested => {
                let body = if matches!(click, Nested) { self.stock } else { f.body };
                let normal = [0., 1., 0.];
                let i = app.s.bodies[&body].mesh.face_info.iter().position(|face| face.normal == Some(normal)).unwrap();
                PickedPart { body, part: Part::Face(i as u32), point: [8., 10., 0.], normal }
            }
        };
        app.view_pick(cx, Some(hit.body), false, true);
        app.accept_pointer_part(cx, hit, false);
    }
}

fn add_plane(doc: &mut Document) -> ItemId {
    doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Yz), offset: 17. }, vec![]).unwrap()
}

fn words(_cx: &Cx, app: &App) -> String { app.status_text() }

fn saved_sketch(cx: &mut Cx, app: &mut App, click: Click) -> (String, Vec<u8>) {
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.pending_face_sketch.is_some() {
        assert!(std::time::Instant::now() < until, "waiting for {click:?} sketch");
        app.handle_event(cx, &Event::Signal);
        std::thread::yield_now();
    }
    let answer = words(cx, app);
    let editor = app.s.editor.as_ref().unwrap_or_else(|| panic!("{click:?} did not start a sketch: {answer}"));
    assert_eq!(editor.on_picked_face, matches!(click, Flat));
    let id = editor.id;
    assert!(app.s.doc.sketch_has_support(id));
    assert!(app.s.feature_pick.is_none() && !app.ui.button(cx, ids!(sketch_on_face)).open());
    let place = TempPlace::new("face-first");
    let path = app.s.path.clone().unwrap_or_else(|| place.join("part.solid"));
    app.s.path = Some(path.clone());
    assert!(app.command(cx, Command::Save));
    wait_for_file(cx, app);
    assert!(Document::open(&path).unwrap().sketch_has_support(id));
    (answer, std::fs::read(path).unwrap())
}

fn snapshot(app: &App) -> (String, u64, bool, bool, crate::selection::Selection) {
    let s = &app.s;
    (s.doc.to_json(), s.doc.history_mark(), s.doc.can_undo(), s.doc.can_redo(), s.selected_value())
}

fn check_exit(scene: &Scene, cx: &mut Cx, app: &mut App, exit: Exit, next: Option<Click>, cell: &str) {
    let (mut control_cx, mut control) = scene.open();
    control.status(&mut control_cx, "");
    let place = TempPlace::new("face-exit");
    let run = |cx: &mut Cx, app: &mut App, armed: bool| {
        let path = place.join(if armed { "armed.solid" } else { "alone.solid" });
        app.s.path = Some(path.clone());
        match exit {
            Exit::Escape if armed => escape(cx, app),
            Exit::Button(Command::Finish(Finish::SketchOnFace)) if !armed => (),
            Exit::Button(command) => { app.command(cx, command); }
            Exit::Row => app.pick_tree_row(cx, scene.f.sketch, false, false, false),
            Exit::Escape => (),
            Exit::Take | Exit::OnFace => unreachable!(),
        }
        wait_for_file(cx, app);
        let answer = words(cx, app).replace(&*path.to_string_lossy(), "file").replace(path.file_name().unwrap().to_str().unwrap(), "file");
        let file = matches!(exit, Exit::Button(Command::Save)).then(|| std::fs::read(path).unwrap());
        (answer, file)
    };
    let (expected, alone) = run(&mut control_cx, &mut control, false);
    let (answer, file) = run(cx, app, true);
    assert_eq!(snapshot(app), snapshot(&control), "{cell}");
    assert_eq!(file, alone, "{cell}");
    assert_eq!(app.s.inputs(), control.s.inputs(), "{cell}");
    assert!(app.s.feature_pick.map(|p| p.tool) == control.s.feature_pick.map(|p| p.tool), "{cell}");
    assert_eq!(app.s.editor.as_ref().map(|e| e.id), control.s.editor.as_ref().map(|e| e.id), "{cell}");
    assert_eq!(app.s.plane_waiting(), control.s.plane_waiting(), "{cell}");
    assert_eq!(app.s.tool, control.s.tool, "{cell}");
    assert!(!app.ui.button(cx, ids!(sketch_on_face)).open(), "{cell}");
    assert!(app.pending_face_sketch.is_none(), "{cell}");
    if matches!(exit, Exit::Escape | Exit::Button(Command::Finish(Finish::SketchOnFace))) || expected.is_empty() {
        assert_eq!(answer, CANCEL, "{cell}");
    } else {
        assert!(answer == expected || answer == format!("{}. {CANCEL}", expected.trim_end_matches('.')),
            "{cell}: alone {expected:?}, after Sketch on Face {answer:?}");
    }
    // Where the target is still on screen, the same click now belongs to
    // the next command (or Select), exactly as on the control window.
    if let Some(click) = next.filter(|_| app.s.editor.is_none() && app.s.asked.is_none()
        && app.s.doc.item(scene.plane).is_some() && app.s.bodies.contains_key(&scene.f.body)) {
        scene.click(cx, app, click);
        scene.click(&mut control_cx, &mut control, click);
        assert!(app.pending_face_sketch.is_none(), "{cell}");
        assert_eq!(snapshot(app), snapshot(&control), "{cell}");
        assert_eq!(app.s.inputs(), control.s.inputs(), "{cell}");
    }
}

fn on_face(cx: &mut Cx, app: &mut App) {
    let id = app.ui.button(cx, ids!(section_on_face)).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(id, ButtonAction::Clicked(Default::default())));
    app.handle_actions(cx, &actions);
}

/// Run every button with Fillet active. Only a button that leaves Fillet in
/// hand should leave Sketch on Face waiting for its own click too.
fn columns(scene: &Scene) -> Vec<(Exit, Option<String>)> {
    let mut columns = vec![(Exit::Take, None), (Exit::Escape, None), (Exit::Row, None)];
    let buttons = App::TOOLBAR_COMMANDS.iter().map(|&(_, cmd)| cmd)
        .chain(crate::inspect_view::DISPLAY_BUTTONS.map(|(_, mode, _)| Command::Display(mode)));
    let place = TempPlace::new("fillet-view");
    for cmd in buttons {
        let (mut cx, mut app) = scene.open();
        app.s.path = Some(place.join("part.solid"));
        app.command(&mut cx, Command::Finish(Finish::Fillet));
        app.command(&mut cx, cmd);
        wait_for_file(&mut cx, &mut app);
        let kept = app.s.feature_pick.is_some_and(|p| p.tool == FeaturePicker::Finish(Finish::Fillet));
        if kept || matches!(cmd, Command::Section) {
            println!("{cmd:?} kept Fillet = {kept}, {:?}", words(&cx, &app));
        }
        columns.push((Exit::Button(cmd), kept.then(|| words(&cx, &app))));
    }

    // On Face is available only after Section has been switched on. It
    // borrows one click for the section before the feature takes its pick.
    let (mut cx, mut app) = scene.open();
    app.command(&mut cx, Command::Section);
    app.command(&mut cx, Command::Finish(Finish::Fillet));
    on_face(&mut cx, &mut app);
    assert!(app.s.section_face_pending());
    scene.click(&mut cx, &mut app, Flat);
    assert!(app.s.feature_pick.is_some_and(|p| p.tool == FeaturePicker::Finish(Finish::Fillet)));
    assert_eq!(words(&cx, &app), "Section on face");
    println!("On Face kept Fillet after its section click");
    columns.push((Exit::OnFace, Some(words(&cx, &app))));
    columns
}

#[test]
fn clicks_by_exits() {
    let scene = Scene::new();
    let exits = columns(&scene);
    let mut dropped = Vec::new();
    let mut cells = 0;
    for &click in CLICKS {
        let valid = matches!(click, Flat | PlaneView | PlaneRow);
        let target = if valid { click } else { Flat };
        let (mut cx, mut control) = scene.open();
        scene.click(&mut cx, &mut control, target);
        control.command(&mut cx, PRESS);
        let expected = saved_sketch(&mut cx, &mut control, target);
        for &(exit, ref view) in &exits {
            let cell = format!("{click:?} then {exit:?}");
            let (mut cx, mut app) = scene.open();
            if matches!(exit, Exit::OnFace) { app.command(&mut cx, Command::Section); }
            let before = snapshot(&app);
            let revision = app.s.doc.revision();
            app.command(&mut cx, PRESS);
            assert_eq!(words(&cx, &app), CUE, "{cell}");
            assert!(app.s.feature_pick.is_some() && app.ui.button(&cx, ids!(sketch_on_face)).open(), "{cell}");
            // Refusals precede the exit. A usable pick itself ends the visit,
            // so each other exit must get there before that click.
            if !valid {
                scene.click(&mut cx, &mut app, click);
                let reason = refusal(click);
                assert_eq!(words(&cx, &app), reason, "{cell}");
                assert!(app.s.feature_pick.is_some() && app.ui.button(&cx, ids!(sketch_on_face)).open(), "{cell}");
            }
            assert_eq!(app.s.doc.revision(), revision, "{cell}");
            assert_eq!(snapshot(&app), before, "{cell}");
            assert!(app.pending_face_sketch.is_none() && app.s.editor.is_none() && nothing_staged(&app), "{cell}");
            let save = matches!(exit, Exit::Button(Command::Save));
            let place = save.then(|| TempPlace::new("face-first-save"));
            if let Some(place) = &place {
                app.s.path = Some(place.join("part.solid"));
            }
            if let Some(view) = view {
                match exit {
                    Exit::Button(command) => { app.command(&mut cx, command); }
                    Exit::OnFace => {
                        on_face(&mut cx, &mut app);
                        assert!(app.s.section_face_pending(), "{cell}");
                        scene.click(&mut cx, &mut app, Flat);
                        assert!(!app.s.section_face_pending(), "{cell}");
                    }
                    _ => unreachable!(),
                }
                assert_eq!(snapshot(&app), before, "{cell}");
                assert_eq!(app.s.doc.revision(), revision, "{cell}");
                if !app.s.picking_sketch_support() {
                    dropped.push(format!("{cell}: {}", words(&cx, &app)));
                    continue;
                }
                assert!(app.ui.button(&cx, ids!(sketch_on_face)).open(), "{cell}");
                if save {
                    // N-307. Save keeps the picker and repeats its cue.
                    wait_for_file(&mut cx, &mut app);
                    let path = app.s.path.as_ref().unwrap();
                    assert_eq!(words(&cx, &app), format!("Saved {}. {CUE}", path.display()), "{cell}");
                    assert_eq!(std::fs::read_to_string(path).unwrap(), before.0, "{cell}");
                } else {
                    assert_eq!(words(&cx, &app), format!("{view}. {CUE}"), "{cell}");
                }
            }
            if view.is_some() || matches!(exit, Exit::Take) {
                scene.click(&mut cx, &mut app, target);
                assert_eq!(saved_sketch(&mut cx, &mut app, target), expected, "{cell}");
            } else {
                check_exit(&scene, &mut cx, &mut app, exit, valid.then_some(click), &cell);
            }
            cells += 1;
        }
    }
    assert!(dropped.is_empty(), "{} dropped the tool:\n{}", dropped.len(), dropped.join("\n"));
    let views = exits.iter().filter(|(_, view)| view.is_some()).count();
    println!("{} clicks x {} columns = {cells} cells, {} through views", CLICKS.len(), exits.len(), CLICKS.len() * views);
}

/// Exercise the window's own commands, including the reference pick which
/// lives on the Section panel. A normal blue selection is not a tool pick.
#[test]
fn commands_asking_for_a_pick() {
    let scene = Scene::new();
    let mut seen = std::collections::HashSet::new();
    for command in App::TOOLBAR_COMMANDS.iter().map(|&(_, command)| command).chain([Command::Delete, Command::DeletePart]) {
        if !seen.insert(format!("{command:?}")) { continue; }
        if matches!(command, Command::Save | Command::SaveAs | Command::ExportStl | Command::ExportStep | Command::Discard(_)) { continue; }
        let (mut cx, mut app) = scene.open();
        let sketch = app.s.doc.add_sketch(Plane::Xy);
        app.s.doc.try_sketch_add(sketch, solid_engine::Outline::Circle { center: [6., 0.], radius: 2. }).unwrap();
        app.document_changed(&mut cx);
        // Sketch-only buttons are not offered outside the editor.
        if matches!(command, Command::Sketch(SketchCommand::Finish | SketchCommand::Copy(_) | SketchCommand::Fillet)) { continue; }
        let fillet = if matches!(command, Command::EditEdges) {
            Some(app.s.doc.fillet(scene.f.body, 1., vec![]).unwrap())
        } else { None };
        app.command(&mut cx, command);
        if matches!(command, Command::Section) {
            on_face(&mut cx, &mut app);
        }
        let cue = words(&cx, &app);
        if !["Pick ", "Select ", "Click ", "Plane: click ", "Choose "].iter().any(|w| cue.starts_with(w)) {
            assert!(!app.s.pick_tool_active(), "{command:?}: {cue}");
            continue;
        }
        let rev = app.s.doc.revision();
        match command {
            Command::Finish(Finish::Fillet | Finish::Chamfer) => scene.click(&mut cx, &mut app, Edge),
            Command::Finish(_) | Command::Plane | Command::Section | Command::Tool(_) => scene.click(&mut cx, &mut app, Flat),
            Command::Sketch(SketchCommand::Sections(sections::Sections::Rib)) => scene.click(&mut cx, &mut app, Body),
            Command::Sketch(_) => app.pick_tree_row(&mut cx, sketch, false, false, false),
            Command::EditEdges => app.pick_tree_row(&mut cx, fillet.unwrap(), false, false, false),
            _ => scene.click(&mut cx, &mut app, Body),
        }
        let taken = app.s.doc.revision() != rev || app.pending_face_sketch.is_some() || app.pending_plane.is_some()
            || app.s.pending_feature_name().is_some() || app.s.revolve_waiting()
            || app.s.feature_pick.is_some() && !app.s.inputs().rows().is_empty()
            || app.s.measurement.first_mark().is_some() || words(&cx, &app) == "Section on face";
        if FeaturePicker::from_command(command).is_some() || matches!(command, Command::Plane | Command::Section | Command::Tool(Tool::Measure)) {
            assert!(taken, "{command:?} did not take its pick: {}", words(&cx, &app));
        }
        println!("AUDIT {command:?} {taken}: {cue} -> {}", words(&cx, &app));
    }
}

#[test]
fn refused_selections_survive_escape_and_the_next_command_reads_them() {
    let scene = Scene::new();
    for selection in [Round, Edge, Body, Heading] {
        let (mut cx, mut app) = scene.open();
        scene.click(&mut cx, &mut app, selection);
        let before = snapshot(&app);
        assert!(!app.s.inputs().rows().is_empty());
        for exit in [None, Some(Command::Undo)] {
            app.command(&mut cx, PRESS);
            assert_eq!(words(&cx, &app), refusal(selection));
            scene.click(&mut cx, &mut app, Empty);
            scene.click(&mut cx, &mut app, Round);
            assert_eq!(snapshot(&app), before);
            if let Some(command) = exit {
                let (mut other_cx, mut other) = scene.open();
                scene.click(&mut other_cx, &mut other, selection);
                other.command(&mut other_cx, command);
                app.command(&mut cx, command);
                assert_eq!(snapshot(&app), snapshot(&other), "{selection:?}");
            } else {
                escape(&mut cx, &mut app);
                assert_eq!(snapshot(&app), before);
                assert_eq!(app.s.inputs(), &before.4);
            }
        }
    }
}

fn escape(cx: &mut Cx, app: &mut App) {
    app.handle_event(cx, &Event::KeyDown(KeyEvent {
        key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0.,
    }));
}

#[test]
fn on_face_returns_the_next_click_to_the_sketch_after_a_plane_or_cancel() {
    let scene = Scene::new();
    let (mut cx, mut control) = scene.open();
    scene.click(&mut cx, &mut control, Flat);
    control.command(&mut cx, PRESS);
    let expected = saved_sketch(&mut cx, &mut control, Flat);
    for end in ["plane", "escape", "repeat"] {
        let (mut cx, mut app) = scene.open();
        app.command(&mut cx, Command::Section);
        let before = snapshot(&app);
        app.command(&mut cx, PRESS);
        on_face(&mut cx, &mut app);
        assert_eq!(words(&cx, &app), "Pick a flat face for Section");
        match end {
            "plane" => scene.click(&mut cx, &mut app, PlaneView),
            "escape" => escape(&mut cx, &mut app),
            _ => on_face(&mut cx, &mut app),
        }
        let message = if end == "plane" { "Section on Plane 1" } else { "Section face pick cancelled" };
        assert_eq!(words(&cx, &app), format!("{message}. {CUE}"), "{end}");
        assert_eq!(snapshot(&app), before, "{end}");
        scene.click(&mut cx, &mut app, Flat);
        assert_eq!(saved_sketch(&mut cx, &mut app, Flat), expected, "{end}");
    }
}
