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
        assert_eq!(app.s.selection, [body]);
        assert_eq!(app.s.doc.to_json(), before);
        assert!(app.feature_pick_key(&mut cx, KeyCode::Escape));
        assert!(app.s.selection.is_empty());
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
    assert_eq!(app.s.picks.len(), 2);
    assert_eq!(app.s.doc.revision(), before);
    assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
    assert!(app.s.feature_pick.is_none());
    let reply = next_reply(app.s.modifier_worker.as_ref().unwrap(), "the command-first Fillet");
    let message = app.s.finish_modifier(reply).unwrap();
    assert!(message.contains("Created Fillet"), "{message}");
    assert!(matches!(app.s.doc.item(app.s.selection[0]).unwrap().kind,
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
    assert_eq!(app.s.selection, [body, sketch]);
    app.ui.text_input(&cx, ids!(feature_pick_value)).set_text(&mut cx, "6");
    assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
    assert!(app.s.feature_pick.is_none());
    let reply = next_reply(app.s.extrusion_worker.as_ref().unwrap(), "the command-first Extrude Cut");
    let message = app.s.finish_extrusion(reply).unwrap();
    assert!(message.contains("Blind at 6 mm"), "{message}");
    assert_eq!(app.s.doc.extrusion_settings(app.s.selection[0]).unwrap().height.abs(), 6.);
}

fn next_reply(worker: &Worker, purpose: &str) -> solid_engine::Built {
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
    let result = app.s.finish_modifier(reply).unwrap();
    assert!(result.contains("Created Shell"), "{result}");
    assert!(matches!(app.s.doc.item(app.s.selection[0]).unwrap().kind,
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
    let mut result = None;
    for _ in 0..2 {
        let reply = next_reply(app.s.modifier_worker.as_ref().unwrap(), "the command-first Circular Pattern");
        result = app.s.modifier_reply(reply);
        if result.is_some() { break; }
    }
    assert!(result.unwrap().contains("4 of Box 1 about Y"));
    assert!(matches!(app.s.doc.item(app.s.selection[0]).unwrap().kind,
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
    let reply = next_reply(app.s.section_worker.as_ref().unwrap(), "the command-first Rib");
    let result = app.s.finish_section(reply).unwrap();
    assert!(result.contains("Rib 1"), "{result}");
    assert!(matches!(app.s.doc.item(app.s.selection[0]).unwrap().kind,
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
        assert_eq!(app.s.selection, [body]);
        assert!(matches!(app.s.picks.as_slice(), [picked] if picked.normal == normal));
    }
    assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey));
    let reply = next_reply(app.s.modifier_worker.as_ref().unwrap(), "the command-first Mirror");
    let result = app.s.modifier_reply(reply).unwrap();
    assert!(result.contains("across the picked face"), "{result}");
    let mirror = app.s.doc.item(app.s.selection[0]).unwrap();
    assert!(matches!(mirror.kind, Kind::Mirror { source, .. } if source == body));
    assert!(mirror.pick_names.first().and_then(Option::as_ref).is_some());
}
