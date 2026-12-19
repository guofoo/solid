use super::*;
use solid_engine::{Engine, MeshEngine};
use solid_model::{Kind, Shape};

#[test]
fn command_first_forms_open_for_each_supported_feature_and_escape_keeps_the_document() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    let before = app.s.doc.to_json();
    for command in [
        Command::Finish(Finish::Fillet), Command::Finish(Finish::Chamfer), Command::Finish(Finish::Shell),
        Command::Pattern(PatternTool::Linear), Command::Pattern(PatternTool::Circular), Command::Pattern(PatternTool::Mirror),
        Command::Sketch(SketchCommand::Sections(sections::Sections::Rib)),
        Command::Sketch(SketchCommand::Feature(Feature::Cut)),
    ] {
        assert!(app.command(&mut cx, command));
        assert!(app.ui.widget(&cx, ids!(feature_pick_panel)).visible(), "{command:?}");
        assert!(app.s.pending_feature_name().is_none());
        app.ui.text_input(&cx, ids!(feature_pick_value)).set_text(&mut cx, "14");
        app.command(&mut cx, Command::Pick(Some(body), false));
        assert_eq!(app.s.inputs().rows(), [body]);
        assert_eq!(app.s.doc.to_json(), before);
        assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));
        assert!(app.s.inputs().rows().is_empty());
        assert!(!app.ui.widget(&cx, ids!(feature_pick_panel)).visible());
        assert_eq!(app.s.doc.to_json(), before);
    }
}

#[test]
fn command_first_fillet_collects_edges_without_shift_and_uses_the_radius_in_its_job() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
    app.s.accept_body(body, Ok(mesh.clone()));
    app.command(&mut cx, Command::Finish(Finish::Fillet));
    let before = app.s.doc.revision();
    app.ui.text_input(&cx, ids!(feature_pick_value)).set_text(&mut cx, "3");
    for index in [0, 2] {
        app.command(&mut cx, Command::Part(Some(PickedPart {
            body, part: Part::Edge(index), point: mesh.edge_info[index as usize].middle, normal: [0.; 3],
        }), false));
    }
    assert_eq!(app.s.inputs().parts().len(), 2);
    assert_eq!(app.s.doc.revision(), before);
    assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
    assert!(app.s.feature_pick.is_none());
    let reply = next_reply(app.s.modifier_worker.as_ref().unwrap(), "the command-first Fillet");
    let message = app.s.modifier_reply(reply).unwrap();
    assert!(message.contains("Created Fillet"), "{message}");
    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
        Kind::Fillet { radius: 3., ref edges, .. } if edges.len() == 2));
}

#[test]
fn command_first_cut_preserves_both_row_picks_and_commits_the_typed_depth() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    app.s.doc.set_shape(body, Shape::Box { width: 40., height: 20., depth: 40. });
    let sketch = app.s.doc.add_sketch(Plane::Xz);
    app.s.doc.try_sketch_add(sketch, solid_engine::Outline::Circle { center: [0.; 2], radius: 4. }).unwrap();
    app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Cut)));
    app.command(&mut cx, Command::Pick(Some(body), false));
    app.command(&mut cx, Command::Pick(Some(sketch), false));
    assert_eq!(app.s.inputs().rows(), [body, sketch]);
    app.ui.text_input(&cx, ids!(feature_pick_value)).set_text(&mut cx, "6");
    assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
    assert!(app.s.feature_pick.is_none());
    app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Cut)));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(),
        "Extrude Cut is still being built. Wait for it to finish, then press the next feature");
    let reply = next_reply(app.s.extrusion_worker.as_ref().unwrap(), "the command-first Extrude Cut");
    let message = app.s.finish_extrusion(reply).unwrap();
    assert!(message.contains("Blind at 6 mm"), "{message}");
    assert_eq!(app.s.doc.extrusion_settings(app.s.inputs().rows()[0]).unwrap().height.abs(), 6.);
}

fn next_reply<R: Send + 'static>(worker: &TaskWorker<R>, purpose: &str) -> R {
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        if let Some(reply) = worker.poll() { return reply; }
        assert!(std::time::Instant::now() < until, "waiting for {purpose}");
        std::thread::yield_now();
    }
}

#[test]
fn command_first_shell_uses_its_thickness_after_picking_two_openings() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
    app.s.accept_body(body, Ok(mesh.clone()));
    app.command(&mut cx, Command::Finish(Finish::Shell));
    for normal in [[0., 1., 0.], [0., -1., 0.]] {
        let index = mesh.face_info.iter().position(|f| f.normal == Some(normal)).unwrap();
        let point = mesh.face_info[index].middle;
        app.command(&mut cx, Command::Part(Some(PickedPart {
            body, part: Part::Face(index as u32), point, normal,
        }), false));
    }
    app.ui.text_input(&cx, ids!(feature_pick_value)).set_text(&mut cx, "3");
    assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
    let reply = next_reply(app.s.modifier_worker.as_ref().unwrap(), "the command-first Shell");
    let result = app.s.modifier_reply(reply).unwrap();
    assert!(result.contains("Created Shell"), "{result}");
    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
        Kind::Shell { thickness: 3., ref open, .. } if open.len() == 2));
}

#[test]
fn command_first_circular_pattern_uses_the_typed_sweep_and_count() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let seed = app.s.doc.add(ShapeKind::Box);
    app.s.doc.set_position(seed, [80., 0., 0.]);
    app.command(&mut cx, Command::Pattern(PatternTool::Circular));
    app.ui.text_input(&cx, ids!(feature_pick_value)).set_text(&mut cx, "120");
    app.ui.text_input(&cx, ids!(feature_pick_count)).set_text(&mut cx, "4");
    app.command(&mut cx, Command::Pick(Some(seed), false));
    assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
    assert!(app.s.circular_waiting());
    app.circular_chosen(&mut cx, solid_model::Axis::Y);
    let mut result = None;
    for _ in 0..2 {
        let reply = next_reply(app.s.modifier_worker.as_ref().unwrap(), "the command-first Circular Pattern");
        result = app.s.modifier_reply(reply);
        if result.is_some() { break; }
    }
    assert!(result.unwrap().contains("4 of Box 1 about Y"));
    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
        Kind::Pattern { pattern: solid_model::PatternKind::Circular { count: 4, angle: 120., .. }, .. }));
}

#[test]
fn command_first_rib_takes_the_open_sketch_and_uses_the_entered_thickness() {
    use solid_engine::Segment;

    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let section = app.s.doc.add_sketch(Plane::Xy);
    let corners = [[60., 0.], [60., 6.], [6., 6.], [6., 60.], [0., 60.], [0., 0.]];
    app.s.doc.sketch_add_path(section, [0.; 2], &corners.map(|to| Segment::Line { to }), &[]).unwrap();
    let stock = app.s.doc.extrude(section, 80.).unwrap();
    app.s.doc.set_extrude(stock, 80., true);
    let path = app.s.doc.add_sketch(Plane::Xy);
    app.s.doc.sketch_add_path(path, [6., 36.], &[Segment::Line { to: [36., 6.] }], &[]).unwrap();
    app.command(&mut cx, Command::Sketch(SketchCommand::Sections(sections::Sections::Rib)));
    app.command(&mut cx, Command::Pick(Some(path), false));
    app.command(&mut cx, Command::Pick(Some(stock), false));
    app.ui.text_input(&cx, ids!(feature_pick_value)).set_text(&mut cx, "7");
    assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
    app.command(&mut cx, Command::Sketch(SketchCommand::Sections(sections::Sections::Rib)));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(),
        "Rib is still being built. Wait for it to finish, then press the next feature");
    let reply = next_reply(app.s.section_worker.as_ref().unwrap(), "the command-first Rib");
    let result = app.s.finish_section(reply).unwrap();
    assert!(result.contains("Rib 1"), "{result}");
    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
        Kind::Rib { source, sketch, thickness: 7., .. } if source == stock && sketch == path));
}

#[test]
fn command_first_mirror_replaces_the_seed_face_with_the_next_flat_face() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
    app.s.accept_body(body, Ok(mesh.clone()));
    app.command(&mut cx, Command::Pattern(PatternTool::Mirror));
    for normal in [[0., 1., 0.], [1., 0., 0.]] {
        let index = mesh.face_info.iter().position(|f| f.normal == Some(normal)).unwrap();
        app.command(&mut cx, Command::Part(Some(PickedPart {
            body, part: Part::Face(index as u32), point: mesh.face_info[index].middle, normal,
        }), false));
        assert_eq!(app.s.inputs().rows(), [body]);
        assert!(matches!(app.s.inputs().parts(), [picked] if picked.normal == normal));
    }
    assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
    let reply = next_reply(app.s.modifier_worker.as_ref().unwrap(), "the command-first Mirror");
    let result = app.s.modifier_reply(reply).unwrap();
    assert!(result.contains("across the picked face"), "{result}");
    let mirror = app.s.doc.item(app.s.inputs().rows()[0]).unwrap();
    assert!(matches!(mirror.kind, Kind::Mirror { source, .. } if source == body));
    assert!(mirror.pick_names.first().and_then(Option::as_ref).is_some());
}

#[test]
fn a_second_press_leaves_a_staged_feature_and_cannot_cancel_its_build() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
    app.s.accept_body(body, Ok(mesh.clone()));
    let fillet = Command::Finish(Finish::Fillet);
    let before = app.s.doc.to_json();
    for build in [false, true] {
        app.command(&mut cx, fillet);
        app.command(&mut cx, Command::Part(Some(PickedPart {
            body, part: Part::Edge(0), point: mesh.edge_info[0].middle, normal: [0.; 3],
        }), false));
        if build { assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey)); }
        app.command(&mut cx, fillet);
        assert!(app.s.feature_pick.is_none());
        assert_eq!(app.s.doc.to_json(), before);
        if build {
            assert_eq!(app.ui.label(&cx, ids!(status)).text(),
                "Fillet is still being built. Wait for it to finish, then press the next feature");
            let reply = next_reply(app.s.modifier_worker.as_ref().unwrap(), "Fillet after a second press");
            assert!(app.s.modifier_reply(reply).unwrap().contains("Created Fillet"));
        } else {
            assert!(app.s.pending_modifier.is_none());
            assert!(app.s.inputs().rows().is_empty());
        }
    }
}

#[test]
fn hole_first_drills_at_the_flat_face_click_and_a_second_press_during_build_waits() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
    app.s.accept_body(body, Ok(mesh.clone()));
    let command = Command::Finish(Finish::Hole);
    let before = app.s.doc.to_json();
    app.command(&mut cx, command);
    assert!(app.s.hole_picking());
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), FeaturePicker::Hole.prompt());
    app.command(&mut cx, Command::Part(Some(PickedPart {
        body, part: Part::Edge(0), point: mesh.edge_info[0].middle, normal: [0.; 3],
    }), false));
    assert!(app.s.pending_modifier.is_none());
    assert_eq!(app.s.doc.to_json(), before);

    let normal = [0., 1., 0.];
    let index = mesh.face_info.iter().position(|f| f.normal == Some(normal)).unwrap();
    let [_, y, _] = mesh.face_info[index].middle;
    let point = [5., y, -8.];
    app.accept_pointer_part(&mut cx, PickedPart { body, part: Part::Face(index as u32), point, normal }, false);
    assert_eq!(app.s.feature_in_flight().as_deref(), Some("Hole"));
    app.command(&mut cx, command);
    assert!(app.s.hole_picking());
    assert_eq!(app.ui.label(&cx, ids!(status)).text(),
        "Hole is still being built. Wait for it to finish, then press the next feature");
    let reply = next_reply(app.s.modifier_worker.as_ref().unwrap(), "the command-first Hole");
    let result = app.s.modifier_reply(reply).unwrap();
    assert!(result.contains("Created Hole"), "{result}");
    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
        Kind::Hole { at, sketch: None, .. } if at.point == point));
    app.command(&mut cx, command);
    assert!(!app.s.hole_picking());
    assert!(app.s.doc.undo());
    assert_eq!(app.s.doc.items(), Document::from_json(&before).unwrap().items());
}

#[test]
fn hole_first_accepts_a_point_sketch_row_and_remains_ready_after_an_empty_sketch() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    let sketch = app.s.doc.add_sketch_placed(Plane::Xz, [0., 25., 0.], [0.; 3]).unwrap();
    let command = Command::Finish(Finish::Hole);
    app.command(&mut cx, command);
    let before = app.s.doc.revision();
    app.pick_row(&mut cx, sketch, false, false);
    assert_eq!(app.s.doc.revision(), before);
    assert!(app.ui.label(&cx, ids!(status)).text().contains("has no points"));
    assert!(app.s.hole_picking());

    app.s.doc.sketch_add_point(sketch, [-4., 0.], &[]).unwrap();
    app.s.doc.sketch_add_point(sketch, [4., 0.], &[]).unwrap();
    let before = app.s.doc.to_json();
    app.pick_row(&mut cx, sketch, false, false);
    assert!(app.s.hole_picking());
    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
        Kind::Hole { source, sketch: Some(input), .. } if source == body && input == sketch));
    assert!(app.ui.label(&cx, ids!(status)).text().contains("at the 2 points of sketch 1"));
    assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));
    assert!(!app.s.hole_picking());
    assert!(app.s.doc.undo());
    assert_eq!(app.s.doc.items(), Document::from_json(&before).unwrap().items());
}

#[test]
fn hole_first_asks_which_part_to_drill_when_a_point_sketch_has_two_candidates() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    let target = app.s.doc.add(ShapeKind::Box);
    let sketch = app.s.doc.add_sketch(Plane::Xz);
    app.s.doc.sketch_add_point(sketch, [0.; 2], &[]).unwrap();
    let before = app.s.doc.to_json();
    app.command(&mut cx, Command::Finish(Finish::Hole));
    app.pick_row(&mut cx, sketch, false, false);
    assert_eq!(app.s.doc.to_json(), before);
    assert!(app.ui.label(&cx, ids!(status)).text().contains("Shift-click the part's row"));
    app.pick_tree_row(&mut cx, target, true, true, false);
    assert!(matches!(app.s.doc.item(app.s.properties_row().unwrap().0).unwrap().kind,
        Kind::Hole { source, sketch: Some(input), .. } if source == target && input == sketch));
}

#[test]
fn fillet_or_chamfer_keeps_the_selected_faces_maker_in_properties() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let hole = app.s.doc.hole(stock, 3., None, solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(hole).unwrap()).unwrap();
    app.s.accept_body(hole, Ok(mesh.clone()));
    app.document_changed(&mut cx);
    for command in [Command::Finish(Finish::Fillet), Command::Finish(Finish::Chamfer)] {
        // A face of the Hole picked first: its feature's fields fill the panel.
        let face = (0..mesh.face_info.len()).find(|&i| mesh.face_info[i].normal.is_some()).unwrap();
        app.command(&mut cx, Command::Part(Some(PickedPart {
            body: hole, part: Part::Face(face as u32), point: mesh.face_info[face].middle, normal: [0., 1., 0.],
        }), false));
        assert_eq!(app.s.inputs().rows(), [hole]);
        assert!(app.ui.view(&cx, ids!(props)).visible());
        // The tool asks for edges while Properties continues to show the face's maker.
        assert!(app.command(&mut cx, command));
        assert!(app.ui.widget(&cx, ids!(feature_pick_panel)).visible(), "{command:?}");
        assert_eq!(app.ui.text_input(&cx, ids!(name)).text(), "Box 1");
        assert_eq!(app.s.tree_selection(), [(stock, false)]);
        // Escape leaves the tool and the panel shows what is selected again.
        app.command(&mut cx, command);
        assert!(!app.ui.widget(&cx, ids!(feature_pick_panel)).visible());
        app.command(&mut cx, Command::Pick(Some(hole), false));
        assert!(app.ui.view(&cx, ids!(props)).visible());
    }
}

/// Every command-first tool that can be open, with one pick held where it takes one.
const PRESSED_FIRST: [Command; 12] = [
    Command::Finish(Finish::Fillet), Command::Finish(Finish::Chamfer), Command::Finish(Finish::Shell),
    Command::Pattern(PatternTool::Mirror), Command::Pattern(PatternTool::Linear), Command::Pattern(PatternTool::Circular),
    Command::Sketch(SketchCommand::Sections(sections::Sections::Rib)), Command::Sketch(SketchCommand::Feature(Feature::Cut)),
    Command::Finish(Finish::Hole), Command::Sketch(SketchCommand::Feature(Feature::Revolve)), Command::Plane,
    Command::Sketch(SketchCommand::Sections(sections::Sections::Sweep)),
];

/// `body` is a block with a 4 mm through Hole (Hole 1, the part's last row); `bore` is a click
/// on the inside of that bore, which every tool refuses (review I2, finding 1).
struct Fixture { body: ItemId, sketch: ItemId, mesh: std::sync::Arc<solid_engine::Mesh>, bore: PickedPart }

fn two_parts_and_a_point_sketch(app: &mut App) -> Fixture {
    let block = app.s.doc.add(ShapeKind::Box);
    let body = app.s.doc.hole(block, 4., None, solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    let other = app.s.doc.add(ShapeKind::Box);
    let sketch = app.s.doc.add_sketch(Plane::Xz);
    app.s.doc.sketch_add_point(sketch, [0.; 2], &[]).unwrap();
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
    app.s.accept_body(body, Ok(mesh.clone()));
    app.s.accept_body(other, MeshEngine::new().build(&app.s.doc.tagged_solid_of(other).unwrap()));
    let wall = (0..mesh.face_info.len()).find(|&i| mesh.round_face(i).is_some_and(|r| (r.diameter - 4.).abs() < 1e-6)).unwrap();
    let bore = PickedPart { body, part: Part::Face(wall as u32), point: [2., 0., 0.], normal: [-1., 0., 0.] };
    Fixture { body, sketch, mesh, bore }
}

/// Open `command`'s tool and make a first pick it refuses: the bore's inside for a tool that
/// takes faces or edges, a click on empty space or a row it does not take for the others.
/// Nothing is selected or picked afterwards, and the tool still asks.
fn open_with_a_refused_pick(cx: &mut Cx, app: &mut App, f: &Fixture, command: Command) {
    let before = app.s.doc.to_json();
    app.command(cx, command);
    match command {
        Command::Finish(Finish::Fillet | Finish::Chamfer | Finish::Shell | Finish::Hole) => { app.command(cx, Command::Part(Some(f.bore), false)); }
        Command::Plane => app.accept_pointer_part(cx, f.bore, false),
        Command::Sketch(SketchCommand::Feature(Feature::Revolve)) => { app.command(cx, Command::Pick(Some(f.sketch), false)); }
        Command::Sketch(SketchCommand::Sections(sections::Sections::Sweep)) => { app.command(cx, Command::Pick(Some(f.body), false)); }
        _ => { app.command(cx, Command::Part(None, false)); }
    }
    assert!(app.s.inputs().rows().is_empty() && app.s.inputs().parts().is_empty(), "{command:?}: a refused pick selected {:?}", app.s.inputs().rows());
    assert_eq!(app.s.doc.to_json(), before, "{command:?}");
    assert!(nothing_staged(app), "{command:?}");
    let empty = matches!(command, Command::Pattern(_) | Command::Sketch(SketchCommand::Sections(sections::Sections::Rib) | SketchCommand::Feature(Feature::Cut)));
    assert_eq!(app.s.feature_pick.is_some() || app.s.plane_waiting(), !empty, "{command:?} after its press");
}

/// Open `command`'s tool and make one pick in it, as a person would.
fn open_with_one_pick(cx: &mut Cx, app: &mut App, f: &Fixture, command: Command) {
    let edge = PickedPart { body: f.body, part: Part::Edge(0), point: f.mesh.edge_info[0].middle, normal: [0.; 3] };
    let top = f.mesh.face_info.iter().position(|face| face.normal == Some([0., 1., 0.])).unwrap();
    let face = PickedPart { body: f.body, part: Part::Face(top as u32), point: f.mesh.face_info[top].middle, normal: [0., 1., 0.] };
    app.command(cx, command);
    match command {
        Command::Finish(Finish::Fillet | Finish::Chamfer) => { app.command(cx, Command::Part(Some(edge), false)); }
        Command::Finish(Finish::Shell) => { app.command(cx, Command::Part(Some(face), false)); }
        Command::Finish(Finish::Hole) => app.pick_row(cx, f.sketch, false, false),
        Command::Plane => app.accept_pointer_part(cx, face, true),
        Command::Sketch(SketchCommand::Feature(Feature::Revolve)) => {}
        Command::Sketch(SketchCommand::Sections(sections::Sections::Sweep)) => { app.command(cx, Command::Pick(Some(f.sketch), false)); }
        _ => { app.command(cx, Command::Pick(Some(f.body), false)); }
    }
    let held = !app.s.inputs().rows().is_empty() || !app.s.inputs().parts().is_empty();
    let revolve = matches!(command, Command::Sketch(SketchCommand::Feature(Feature::Revolve)));
    assert!(held != revolve, "{command:?} should hold one pick: {:?} {:?}", app.s.inputs().rows(), app.s.inputs().parts().len());
    assert!(app.s.feature_pick.is_some() || app.s.plane_waiting(), "{command:?} left its tool on the pick");
}

fn nothing_staged(app: &App) -> bool {
    app.s.pending_modifier.is_none() && app.s.pending_pattern.is_none()
        && app.s.pending_extrusion.is_none() && app.s.pending_sections.is_none()
}

/// Review H, finding 1: a command pressed while another tool holds picks starts with nothing
/// picked. It opens its own tool and asks; nothing is built and the document is unchanged.
mod pairs;

/// The review's four cases on the window, by name, with what each did before.

#[test]
fn review_h_switching_with_a_pick_held_builds_nothing() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let f = two_parts_and_a_point_sketch(&mut app);
    let before = app.s.doc.to_json();
    for (first, next) in [
        // Was a chamfer at once on the edge picked to be rounded.
        (Command::Finish(Finish::Fillet), Command::Finish(Finish::Chamfer)),
        // Was the whole part copied three times.
        (Command::Finish(Finish::Fillet), Command::Pattern(PatternTool::Linear)),
        (Command::Finish(Finish::Fillet), Command::Pattern(PatternTool::Circular)),
        // Was the part doubled across the opening picked for the Shell.
        (Command::Finish(Finish::Shell), Command::Pattern(PatternTool::Mirror)),
        // Was refused, with no Fillet tool.
        (Command::Pattern(PatternTool::Linear), Command::Finish(Finish::Fillet)),
    ] {
        open_with_one_pick(&mut cx, &mut app, &f, first);
        assert!(app.command(&mut cx, next));
        assert_eq!(app.s.doc.to_json(), before, "{first:?} then {next:?}");
        assert!(nothing_staged(&app));
        assert!(app.s.feature_pick.map(|p| p.tool) == FeaturePicker::from_command(next));
        assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));
    }
}

/// Select first is unchanged: a body selected with no tool open is the next command's input,
/// and the command applies at once.
#[test]
fn select_first_still_applies_at_once_after_a_tool_was_left() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let f = two_parts_and_a_point_sketch(&mut app);
    open_with_one_pick(&mut cx, &mut app, &f, Command::Finish(Finish::Fillet));
    assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));
    app.command(&mut cx, Command::Pick(Some(f.body), false));
    assert!(app.command(&mut cx, Command::Pattern(PatternTool::Linear)));
    assert!(app.s.feature_pick.is_none());
    assert!(app.s.pending_pattern.is_some(), "{}", app.ui.label(&cx, ids!(status)).text());
}

/// The Hole tool's result is not a pick: a Hole it made in this visit stays selected when the
/// tool is left; a Hole that was there before, selected by a pick, does not (review I2, finding 1).
#[test]
fn only_what_the_tool_made_in_this_visit_stays_selected_when_it_is_left() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let f = two_parts_and_a_point_sketch(&mut app);
    let selected = app.s.selected_value();
    app.command(&mut cx, Command::Finish(Finish::Hole));
    app.s.set_input_rows(vec![f.body]);
    assert_eq!(app.s.selected_value(), selected);
    let made = app.s.doc.hole(f.body, 3., None, solid_engine::FacePick { point: [5., 10., 5.], normal: [0., 1., 0.] }).unwrap();
    app.s.select_result(vec![made]);
    assert_eq!(app.s.inputs().rows(), [f.body]);
    assert_eq!(app.s.properties_row(), Some((made, false)));
    assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));
    assert_eq!(app.s.inputs().rows(), [made]);
}

/// Review I2, finding 1: a refused first pick, then Delete; or Escape, then Delete: nothing goes,
/// for every command-first tool. Before, the inside of a bore clicked in the Hole tool selected
/// Hole 1, and Delete removed it.
#[test]
fn a_refused_pick_then_delete_deletes_nothing_in_every_tool() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let f = two_parts_and_a_point_sketch(&mut app);
    let before = app.s.doc.to_json();
    for tool in PRESSED_FIRST {
        for escape_first in [false, true] {
            open_with_a_refused_pick(&mut cx, &mut app, &f, tool);
            if escape_first {
                if app.s.plane_waiting() { app.plane_pick_key(&mut cx, KeyCode::Escape); }
                else { app.feature_pick_key(&mut cx, KeyCode::Escape); }
            }
            app.command(&mut cx, Command::Delete);
            assert_eq!(app.s.doc.to_json(), before, "{tool:?}, escape first {escape_first}: Delete removed something");
            assert!(app.s.inputs().rows().is_empty() && app.s.feature_pick.is_none() && !app.s.plane_waiting(), "{tool:?}");
        }
    }
}

/// A feature tool left for a sketch command: the sketch starts on the plane it was given, not
/// on the face picked for the feature.
#[test]
fn a_feature_tool_left_for_a_sketch_drops_its_picks() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let f = two_parts_and_a_point_sketch(&mut app);
    open_with_one_pick(&mut cx, &mut app, &f, Command::Finish(Finish::Shell));
    let items = app.s.doc.items().len();
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::New(Plane::Xy))));
    assert!(app.s.feature_pick.is_none() && app.s.inputs().parts().is_empty());
    let editor = app.s.editor.as_ref().expect("the sketch opens").id;
    assert_eq!(app.s.doc.items().len(), items + 1);
    assert!(features::sketch(&app.s.doc, editor).is_some());
    assert!(nothing_staged(&app));
}

/// A row takes a straight edge; a ring takes a round rim. A refused pick keeps the seed.
#[test]
fn a_linear_direction_and_a_circular_axis_take_their_own_kind_of_edge() {
    use solid_model::CombineMode;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let plate = app.s.doc.add(ShapeKind::Box);
    app.s.doc.set_shape(plate, Shape::Box { width: 100., height: 10., depth: 60. });
    app.s.doc.set_position(plate, [0.; 3]);
    let boss = app.s.doc.add(ShapeKind::Cylinder);
    app.s.doc.set_shape(boss, Shape::Cylinder { radius: 8., height: 10. });
    app.s.doc.set_position(boss, [20., 10., 0.]);
    let part = app.s.doc.combine(CombineMode::Union, &[plate, boss]).unwrap();
    let hole = app.s.doc.hole(part, 4., None, solid_engine::FacePick { point: [-40., 5., -18.], normal: [0., 1., 0.] }).unwrap();
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(hole).unwrap()).unwrap();
    app.s.accept_body(hole, Ok(mesh.clone()));
    app.document_changed(&mut cx);
    let at = |point: [f64; 3]| PickedPart { body: hole, part: Part::Edge(mesh.edge_at(point).unwrap()), point, normal: [0.; 3] };
    let (rim, straight) = (at([28., 15., 0.]), at([50., 5., 0.]));
    let rim_name = mesh.edge_name_at(mesh.edge_at([28., 15., 0.]).unwrap() as usize, [28., 15., 0.]).unwrap().description;
    let point = [0., 5., 0.];
    let normal = [0., 1., 0.];
    let flat = PickedPart { body: hole, part: Part::Face(mesh.face_at(point, normal).unwrap()), point, normal };
    let before = app.s.doc.to_json();
    for tool in [PatternTool::Linear, PatternTool::Circular] {
        app.command(&mut cx, Command::Pattern(tool));
        let (refused, accepted, reason) = if tool == PatternTool::Linear {
            (rim, straight, format!("{rim_name} is not a straight edge."))
        } else {
            (flat, rim, String::new())
        };
        app.s.set_input_rows(vec![hole]);
        app.command(&mut cx, Command::Part(Some(refused), false));
        let status = app.ui.label(&cx, ids!(status)).text();
        let picker = FeaturePicker::Pattern(tool);
        let prompt = picker.next_pick(&app.s);
        assert_eq!(status, if reason.is_empty() { prompt.into() } else { format!("{reason} {prompt}") }, "{tool:?}");
        assert!(app.s.feature_pick.is_some_and(|p| p.tool == picker), "{tool:?}: the tool closed");
        assert_eq!(app.s.inputs().rows(), [hole]);
        assert!(app.s.inputs().parts().is_empty());
        app.command(&mut cx, Command::Part(Some(accepted), false));
        if tool == PatternTool::Circular {
            assert!(app.s.pending_pattern.is_some(), "a round-rim click finishes the command");
            app.end_visit(&mut cx);
        } else {
            assert_eq!(app.s.inputs().parts().len(), 1, "{tool:?}");
            assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));
        }
        assert_eq!(app.s.doc.to_json(), before);
    }
    // Select first: the Hole, the rim Shift-clicked, Linear Pattern pressed: refused at the press
    // with the rim's name, and nothing is built.
    app.s.set_input_rows(vec![hole]);
    app.command(&mut cx, Command::Part(Some(rim), true));
    assert_eq!(app.s.inputs().parts().len(), 1);
    assert_eq!(app.s.start_pattern(PatternTool::Linear), format!("{rim_name} is not a straight edge."));
    assert!(app.s.pending_pattern.is_none());
    assert_eq!(app.s.doc.to_json(), before);
}

/// Review H, finding 7: the same edge clicked twice in a command-first Fillet leaves the picks,
/// says so, and the selection does not fall to the part's last row; Return with nothing picked
/// asks once; a flat face clicked twice in Mirror leaves the row picked before it.
#[test]
fn the_same_part_clicked_twice_in_a_tool_leaves_the_picks_and_says_so() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let f = two_parts_and_a_point_sketch(&mut app);
    let edge = PickedPart { body: f.body, part: Part::Edge(0), point: f.mesh.edge_info[0].middle, normal: [0.; 3] };
    let words = app.s.part_words(&edge).unwrap();
    let fillet = FeaturePicker::Finish(Finish::Fillet);
    app.command(&mut cx, Command::Finish(Finish::Fillet));
    for _ in 0..2 { app.command(&mut cx, Command::Part(Some(edge), false)); }
    assert!(app.s.inputs().parts().is_empty() && app.s.inputs().rows().is_empty(), "{:?}", app.s.inputs().rows());
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("Removed {words} from the picks. {}", fillet.next_pick(&app.s)));
    assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), fillet.next_pick(&app.s));
    assert!(app.s.feature_pick.is_some_and(|p| p.tool == fillet));
    assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));

    // Mirror: a row, then a flat face twice: the row stays, alone.
    let top = f.mesh.face_info.iter().position(|face| face.normal == Some([0., 1., 0.])).unwrap();
    let face = PickedPart { body: f.body, part: Part::Face(top as u32), point: f.mesh.face_info[top].middle, normal: [0., 1., 0.] };
    app.command(&mut cx, Command::Pattern(PatternTool::Mirror));
    app.command(&mut cx, Command::Pick(Some(f.sketch), false));
    for _ in 0..2 { app.command(&mut cx, Command::Part(Some(face), false)); }
    assert_eq!(app.s.inputs().rows(), [f.sketch]);
    assert!(app.s.inputs().parts().is_empty());
    assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Removed "));
    assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));

    // Select first, the neighbour: a part selected by its row keeps its row when the edge
    // Shift-clicked on it is Shift-clicked off.
    app.command(&mut cx, Command::Pick(Some(f.body), false));
    for _ in 0..2 { app.command(&mut cx, Command::Part(Some(edge), true)); }
    assert_eq!(app.s.inputs().rows(), [f.body]);
    assert!(app.s.inputs().parts().is_empty());
}

/// The neighbour of finding 1 on the window: a command-first Mirror whose Return found no plane
/// waits for one. Leaving that wait, by Escape or by another command, drops what was picked
/// for the Mirror, so the next command does not take it select first.
#[test]
fn leaving_a_command_first_mirrors_wait_for_a_plane_drops_its_picks() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let f = two_parts_and_a_point_sketch(&mut app);
    let before = app.s.doc.to_json();
    for leave in [Command::Pattern(PatternTool::Linear), Command::Finish(Finish::Fillet)] {
        app.command(&mut cx, Command::Pattern(PatternTool::Mirror));
        app.command(&mut cx, Command::Pick(Some(f.body), false));
        assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
        assert!(app.s.mirror_waiting(), "{}", app.ui.label(&cx, ids!(status)).text());
        app.command(&mut cx, leave);
        assert!(!app.s.mirror_waiting());
        assert_eq!(app.s.doc.to_json(), before);
        assert!(nothing_staged(&app));
        assert!(app.s.feature_pick.map(|p| p.tool) == FeaturePicker::from_command(leave), "{leave:?}");
        assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));
    }
    // Select first, the wait is the Mirror's own: Escape leaves the selection as it was.
    app.command(&mut cx, Command::Pick(Some(f.body), false));
    app.command(&mut cx, Command::Pattern(PatternTool::Mirror));
    assert!(app.s.mirror_waiting());
    app.cancel_pattern_pick(&mut cx);
    assert_eq!(app.s.inputs().rows(), [f.body]);
}

/// smalls1 item 1: Fillet and Chamfer act at once only on picked edges. With a part, a
/// feature's row or nothing selected the tool opens, builds nothing and says what it wants
/// and what Return does; Return with nothing clicked takes every edge of the part; Escape
/// leaves the document as it was with no step to undo. The table is the two tools by what
/// is selected when the tool is pressed.
#[test]
fn fillet_and_chamfer_act_at_once_only_on_picked_edges() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Selected { Part, FeatureRow, Nothing, Edge }
    let mut wrong = Vec::new();
    let mut cells = 0;
    for finish in [Finish::Fillet, Finish::Chamfer] {
        let name = if finish == Finish::Fillet { "Fillet" } else { "Chamfer" };
        for selected in [Selected::Part, Selected::FeatureRow, Selected::Nothing, Selected::Edge] {
            for leave in [KeyCode::Escape, KeyCode::ReturnKey] {
                cells += 1;
                let cell = format!("{name}, {selected:?} selected, {leave:?}");
                let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
                // A 40 x 20 x 30 box with a hole in it: the part is Hole 1, its first row Box 1.
                let stock = app.s.doc.add(ShapeKind::Box);
                app.s.doc.set_shape(stock, Shape::Box { width: 40., height: 20., depth: 30. });
                let part = app.s.doc.hole(stock, 10., Some(5.), solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
                let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(part).unwrap()).unwrap();
                app.s.accept_body(part, Ok(mesh.clone()));
                app.document_changed(&mut cx);
                match selected {
                    Selected::Part => { app.command(&mut cx, Command::Pick(Some(part), false)); }
                    Selected::FeatureRow => { app.command(&mut cx, Command::Pick(Some(stock), false)); }
                    Selected::Nothing => {}
                    Selected::Edge => { app.command(&mut cx, Command::Part(Some(PickedPart {
                        body: part, part: Part::Edge(0), point: mesh.edge_info[0].middle, normal: [0.; 3] }), false)); }
                }
                let (before, revision, undo) = (app.s.doc.to_json(), app.s.doc.revision(), app.s.doc.undo_description());
                app.command(&mut cx, Command::Finish(finish));
                if selected == Selected::Edge {
                    // A picked edge: built at once, as before.
                    let message = app.s.modifier_reply(next_reply(app.s.modifier_worker.as_ref().unwrap(), &cell)).unwrap();
                    if !message.contains(&format!("Created {name} 1")) { wrong.push(format!("{cell}: {message}")); }
                    continue;
                }
                let status = app.ui.label(&cx, ids!(status)).text();
                let words = if selected == Selected::Nothing {
                    format!("Pick edges on one body to {}, or select the body for all sharp edges. Press Return or Apply.",
                        if finish == Finish::Fillet { "round" } else { "bevel" })
                } else {
                    // Named as the part Return takes, not as its last row (review AJ F3).
                    format!("{name}: click the edges. Return takes every edge of Part 1")
                };
                if app.s.doc.revision() != revision || app.s.pending_feature_name().is_some()
                    || !app.ui.widget(&cx, ids!(feature_pick_panel)).visible() || status != words {
                    wrong.push(format!("{cell}: built or did not ask: {status:?}"));
                    continue;
                }
                // A feature's row clicked is not renamed as the part's last row, and the
                // part's last row clicked is said as the part Return takes (review AN: the
                // panel said "Picked: Hole 1" where Return rounds every edge of Part 1).
                let picked = app.s.picked_status();
                if matches!(selected, Selected::FeatureRow | Selected::Part) && picked != "Picked: Part 1" {
                    wrong.push(format!("{cell}: the pick is said as {picked:?}"));
                }
                app.feature_pick_key(&mut cx, leave);
                if leave == KeyCode::Escape || selected == Selected::Nothing {
                    if app.s.doc.to_json() != before || app.s.doc.undo_description() != undo || app.s.pending_feature_name().is_some() {
                        wrong.push(format!("{cell}: the document changed"));
                    }
                    continue;
                }
                // Return with nothing clicked takes every edge of the part.
                let message = app.s.modifier_reply(next_reply(app.s.modifier_worker.as_ref().unwrap(), &cell)).unwrap();
                let made = app.s.properties_row().and_then(|row| app.s.doc.item(row.0)).map(|item| item.kind.clone());
                let every = match made {
                    Some(Kind::Fillet { source, ref edges, .. }) | Some(Kind::Chamfer { source, ref edges, .. }) => source == part && edges.is_empty(),
                    _ => false,
                };
                if !message.contains(&format!("Created {name} 1")) || !every {
                    wrong.push(format!("{cell}: {message}, {made:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {cells} cells wrong:\n{}", wrong.len(), wrong.join("\n"));
}

mod face_first;

// An Edit Sketch request can stay live only with its sketch selected.
// Supply the other diagnoses at the picker's entry, before it writes the bar.
impl App {
    pub(crate) fn start_support_picker_for_test(&mut self, cx: &mut Cx, reason: Obstacle) {
        self.open_picker(cx, FeaturePicker::Finish(Finish::SketchOnFace), "", Some(reason));
    }
}
