use super::*;
use solid_engine::Engine;
use solid_viewport::{math::apply, LabelLook, SketchLook};

fn point(point: P3) -> Endpoint {
    Endpoint {
        anchor: Anchor { hit: Hit { body: 0, point, part: None }, section: None },
        revision: 0,
        point,
        face: None,
        edge: None,
        name: "test body".into(),
        geometry: None,
        shape: MeasureShape::point(point),
    }
}

fn box_at(state: &mut State, at: P3, rotation: P3) -> ItemId {
    let id = state.doc.add(ShapeKind::Box);
    state.doc.set_position(id, at);
    state.doc.set_rotation(id, rotation);
    state.accept_body(
        id,
        MeshEngine::new().build(&state.doc.solid_of(id).unwrap()),
    );
    id
}

fn face(state: &State, body: ItemId, normal: P3, point: P3) -> Hit {
    let i = state.bodies[&body]
        .mesh
        .face_info
        .iter()
        .position(|face| face.normal == Some(normal))
        .unwrap();
    Hit {
        body,
        point,
        part: Some(Part::Face(i as u32)),
    }
}

#[test]
fn the_first_click_prompts_for_the_second_the_second_measures_and_the_third_restarts() {
    let mut measured = Measurement::default();
    assert_eq!(measured.status(), "Pick the first point to measure");
    assert_eq!(
        measured.pick(point([0.; 3])),
        "Pick the second point to measure"
    );
    assert!(measured.overlay().is_none());
    let mark = measured.first_mark().unwrap();
    assert_eq!(mark.look, SketchLook::OverlayGuide);
    assert!(mark.lines.is_empty());
    assert_eq!(mark.points.iter().map(|p| apply(&mark.matrix, p.map(f64::from))).collect::<Vec<_>>(), [[0.; 3]]);
    assert_eq!(
        measured.pick(point([3., -4., 12.])),
        "Distance 13 mm (dX 3, dY -4, dZ 12)"
    );
    assert!(measured.overlay().is_some());
    assert!(measured.first_mark().is_none());
    assert_eq!(
        measured.pick(point([4., 1., 12.])),
        "Pick the second point to measure"
    );
    assert!(measured.overlay().is_none());
    assert_eq!(
        measured.pick(point([4., 4., 16.])),
        "Distance 5 mm (dX 0, dY 3, dZ 4)"
    );
}

#[test]
fn leaving_measure_or_clearing_it_drops_both_picks_and_preserves_document_and_selection() {
    let mut state = State::default();
    let id = state.doc.add(ShapeKind::Box);
    state.set_input_rows(vec![id]);
    let revision = state.doc.revision();
    state.choose_tool(Tool::Measure);
    state.measurement.pick(point([0.; 3]));
    state.measurement.pick(point([1.; 3]));
    assert!(matches!(state.measurement, Measurement::Two(..)));
    state.clear_measurement();
    assert!(matches!(state.measurement, Measurement::Empty));
    assert_eq!(state.tool, Tool::Measure);
    state.measurement.pick(point([0.; 3]));
    assert!(matches!(state.measurement, Measurement::One(_)));
    state.choose_tool(Tool::Move);
    assert!(matches!(state.measurement, Measurement::Empty));
    assert_eq!(state.inputs().rows(), [id]);
    assert_eq!(state.doc.revision(), revision);
    assert!(state.doc.undo());
    assert!(!state.doc.can_undo());
}

#[test]
fn placed_faces_measure_their_gap_and_angle_independently_of_click_locations()
{
    let mut state = State::default();
    let a = box_at(&mut state, [10., 10., 0.], [0.; 3]);
    let b = box_at(&mut state, [42., 10., 0.], [0., 0., 90.]);
    let first = face(&state, a, [1., 0., 0.], [20., 0., 0.]);
    let second = face(&state, b, [0., 1., 0.], [3., 10., 0.]);
    let mut measured = Measurement::default();
    measured.pick(state.measurement_point(first).unwrap());
    assert_eq!(
        measured.pick(state.measurement_point(second).unwrap()),
        "Face of Box 1 to Face of Box 2: 2 mm. Face angle 180°. Faces parallel, 2 mm apart"
    );
    assert_eq!(measured.overlay().unwrap().1.text, "2 mm");
    let third = face(&state, b, [0., 0., 1.], [0., 0., 15.]);
    measured.pick(state.measurement_point(third).unwrap());
    assert_eq!(
        measured.pick(state.measurement_point(first).unwrap()),
        "Face of Box 2 to Face of Box 1: 2 mm; 0 mm to the first face's plane. Face angle 90°"
    );
    assert_eq!(measured.overlay().unwrap().1.text, "2 mm");
}

#[test]
fn overlapping_coplanar_faces_touch_regardless_of_where_each_was_clicked() {
    let mut state = State::default();
    let body = box_at(&mut state, [0.; 3], [0.; 3]);
    let nearly_coplanar = box_at(&mut state, [0., 1e-10, 0.], [0.; 3]);
    let first = face(&state, body, [0., 1., 0.], [0., 10., 0.]);
    for second_body in [body, nearly_coplanar] {
        let second = face(&state, second_body, [0., 1., 0.], [3., 10., 4.]);
        let mut measured = Measurement::default();
        measured.pick(state.measurement_point(first).unwrap());
        let status = measured.pick(state.measurement_point(second).unwrap());
        assert!(status.ends_with(": 0 mm. Face angle 0°. Faces parallel, 0 mm apart"), "{status}");
        assert_eq!(measured.overlay().unwrap().1.text, "0 mm");
    }
}

#[test]
fn oblique_faces_report_the_angle_between_their_normals_and_no_parallel_gap() {
    let mut state = State::default();
    let a = box_at(&mut state, [0.;3], [0.;3]);
    let b = box_at(&mut state, [1.,0.,0.], [0.,0.,60.]);
    let a = face(&state,a,[1.,0.,0.],[20.,0.,0.]);
    let b = face(&state,b,[1.,0.,0.],[20.,0.,0.]);
    let m = Measurement::pair(state.measurement_point(a).unwrap(), state.measurement_point(b).unwrap());
    assert!(m.status().ends_with("Face angle 60°"), "{}", m.status());
}

#[test]
fn a_point_to_a_straight_edge_uses_the_perpendicular_distance_and_marks_the_edge_length_on_first_pick() {
    let mut state = State::default();
    let id = box_at(&mut state, [10., 10., 0.], [0.; 3]);
    let i = state.bodies[&id].mesh.edge_at([2., -10., 15.]).unwrap();
    let edge = Hit {
        body: id,
        point: [2., -10., 15.],
        part: Some(Part::Edge(i as u32)),
    };
    let cap = Hit {
        body: id,
        point: [2., -7., 11.],
        part: None,
    };
    let mut measured = Measurement::default();
    assert_eq!(
        measured.pick(state.measurement_point(edge).unwrap()),
        "Pick the second point to measure. Edge of Box 1, 40 mm"
    );
    assert_eq!(
        measured.pick(state.measurement_point(cap).unwrap()),
        "Edge of Box 1 to Point on Box 1: 5 mm"
    );
}

#[test]
fn the_overlay_joins_the_two_world_points_with_a_distance_label_at_the_midpoint() {
    let mut measured = Measurement::default();
    measured.pick(point([10., 11., 12.]));
    measured.pick(point([13., 15., 12.]));
    let (guide, label, reference) = measured.overlay().unwrap();
    assert!(reference.is_none());
    assert_eq!(guide.look, SketchLook::OverlayGuide);
    assert_eq!(guide.lines.len(), 1);
    assert_eq!(
        guide.lines[0].map(|p| apply(&guide.matrix, p.map(f64::from))),
        [[10., 11., 12.], [13., 15., 12.]]
    );
    assert!(guide.fill_indices.is_empty());
    assert_eq!(
        guide.points.iter().map(|p| apply(&guide.matrix, p.map(f64::from))).collect::<Vec<_>>(),
        [[10., 11., 12.], [13., 15., 12.]]
    );
    assert_eq!(label.at, [11.5, 13., 12.]);
    assert_eq!(label.look, LabelLook::Dimension);
    assert_eq!(label.text, "5 mm");
    assert_eq!(label.clear_of, Some([[10., 11., 12.], [13., 15., 12.]]));
}

#[test]
fn measure_consumes_viewport_picks_escape_and_tool_changes_and_is_refused_in_a_sketch() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id = box_at(&mut app.s, [10., 10., 0.], [0.; 3]);
    let button = app.ui.button(&cx, ids!(tool_measure));
    let press_measure = |app: &mut App, cx: &mut Cx| {
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(
                button.widget_uid(),
                ButtonAction::Clicked(Default::default()),
            )
        });
        app.handle_actions(cx, &actions);
    };
    press_measure(&mut app, &mut cx);
    assert!(button.open());
    assert_eq!(app.s.tool, Tool::Measure);
    let viewport = app.ui.solid_viewport(&cx, ids!(viewport)).widget_uid();
    let hit = face(&app.s, id, [0., 0., 1.], [0., 0., 15.]);
    let actions = cx.capture_actions(|cx| {
        cx.widget_action(
            viewport,
            ViewportAction::Pick {
                id: Some(id),
                additive: false,
            },
        );
        cx.widget_action(
            viewport,
            ViewportAction::PickPart {
                body: id,
                part: hit.part.unwrap(),
                point: hit.point,
                normal: [0., 0., 1.],
                additive: false,
            },
        );
        cx.widget_action(
            viewport,
            ViewportAction::Pick {
                id: Some(id),
                additive: false,
            },
        );
        cx.widget_action(
            viewport,
            ViewportAction::PickSurface {
                body: id,
                point: [3., 4., 15.],
                cap: None,
            },
        );
    });
    app.handle_actions(&mut cx, &actions);
    assert!(app.s.inputs().rows().is_empty());
    assert_eq!(
        app.ui.widget(&cx, ids!(status)).text(),
        "Face of Box 1 to Point on Box 1: 0 mm"
    );
    app.command(&mut cx, Command::View(StandardView::Right));
    assert_eq!(
        app.ui.widget(&cx, ids!(status)).text(),
        "Face of Box 1 to Point on Box 1: 0 mm"
    );
    app.command(
        &mut cx,
        Command::Display(solid_viewport::Display::Wireframe),
    );
    assert_eq!(
        app.ui.widget(&cx, ids!(status)).text(),
        "Face of Box 1 to Point on Box 1: 0 mm"
    );
    let escape = Event::KeyDown(KeyEvent {
        key_code: KeyCode::Escape,
        modifiers: Default::default(),
        is_repeat: false,
        time: 0.,
    });
    app.handle_event(&mut cx, &escape);
    assert!(app.s.measurement.overlay().is_none());
    assert_eq!(
        app.ui.widget(&cx, ids!(status)).text(),
        "Pick the first point to measure"
    );
    app.command(&mut cx, Command::Tool(Tool::Select));
    assert!(!button.open());
    app.command(&mut cx, Command::Sketch(SketchCommand::New(Plane::Xy)));
    press_measure(&mut app, &mut cx);
    assert_eq!(
        app.ui.widget(&cx, ids!(status)).text(),
        "Finish the sketch first"
    );
    assert_eq!(app.s.tool, Tool::Select);
}

#[test]
fn feature_replies_preserve_a_newer_measure_readout_and_section_edit() {
    use std::time::Instant;
    for (command, completion) in [
        (Command::Pattern(patterns::PatternTool::Linear), "Linear Pattern 1: 3 of Box 1 along X, 50 mm apart"),
        (Command::Sketch(SketchCommand::Feature(Feature::Cut)), "Cut 1 is Blind at 10 mm. Change End or Depth on the right"),
        (Command::Sketch(SketchCommand::Feature(Feature::Revolve)), "Created Revolve 1"),
        (Command::Finish(Finish::Fillet), "Created Fillet 1"),
        (Command::Sketch(SketchCommand::Sections(sections::Sections::Sweep)), "Sweep 1: Sketch 1 along Sketch 2"),
        (Command::Sketch(SketchCommand::Sections(sections::Sections::Loft)), "Loft 1: 2 sections: Sketch 1, Sketch 2"),
    ] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let base = box_at(&mut app.s, [0.; 3], [0.; 3]);
        let rows = match command {
            Command::Sketch(SketchCommand::Feature(feature)) => {
                let sketch = app.s.doc.add_sketch(Plane::Xy);
                app.s.doc.try_sketch_add(sketch, solid_engine::Outline::Circle { center: [6., 0.], radius: 2. }).unwrap();
                if feature == Feature::Revolve { app.s.doc.sketch_add_curve(sketch, solid_model::LooseCurve::Line { a: solid_model::SketchPoint::At([0., 0.]), b: solid_model::SketchPoint::At([0., 1.]) }).unwrap(); }
                if feature == Feature::Cut { vec![base, sketch] } else { vec![sketch] }
            }
            Command::Sketch(SketchCommand::Sections(command)) => {
                let circle = solid_engine::Outline::Circle { center: [0.; 2], radius: 2. };
                let a = app.s.doc.add_sketch(Plane::Yz);
                app.s.doc.try_sketch_add(a, circle.clone()).unwrap();
                let b = if command == sections::Sections::Sweep {
                    let rail = app.s.doc.add_sketch(Plane::Xy);
                    app.s.doc.sketch_add_path(rail, [0.; 2], &[solid_engine::Segment::Line { to: [10., 0.] }], &[]).unwrap();
                    rail
                } else {
                    let top = app.s.doc.add_sketch_placed(Plane::Yz, [10., 0., 0.], [0.; 3]).unwrap();
                    app.s.doc.try_sketch_add(top, circle).unwrap();
                    top
                };
                vec![a, b]
            }
            _ => vec![base],
        };
        app.s.set_input_rows(rows);
        app.s.worker = Some(display_worker());
        app.document_changed(&mut cx);
        // This test changes Measure while the feature worker owns the command.
        // Finish the independent display of the operands before starting it.
        let deadline = Instant::now() + crate::worker_failures::GATE_WAIT;
        while !app.s.root_builds.pending.is_empty() {
            assert!(Instant::now() < deadline, "waiting for the displayed operands of {command:?}");
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        app.command(&mut cx, Command::Section);
        app.command(&mut cx, command);
        // Fillet with the part selected opens and asks; Return takes every edge (smalls1 item 1).
        if matches!(command, Command::Finish(_)) { assert!(app.feature_pick_key(&mut cx, KeyCode::ReturnKey)); }
        assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Building"));
        app.command(&mut cx, Command::Tool(Tool::Measure));
        for point in [[0., 0., 0.], [3., 4., 0.]] {
            app.measure_click(&mut cx, Hit { body: base, part: None, point });
        }
        let measure = "Distance 5 mm (dX 3, dY 4, dZ 0)";
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), measure);
        assert!(app.s.measurement.overlay().is_some());
        let offset = app.ui.text_input(&cx, ids!(section_offset));
        offset.set_key_focus(&mut cx);
        app.type_into_field(&offset, &mut cx, "-");
        let revision = app.s.doc.revision();
        let deadline = Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.s.doc.revision() == revision || !app.ui.widget(&cx, ids!(mass_note)).visible() {
            assert!(Instant::now() < deadline, "{:?}: {}", command, app.ui.label(&cx, ids!(status)).text());
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        assert_eq!(offset.text(), "-");
        assert!(app.s.view_section().is_some());
        assert!(matches!(app.s.measurement, Measurement::Empty));
        if matches!(command, Command::Pattern(_)) {
            let body = &app.s.bodies[&app.s.inputs().rows()[0]].mesh;
            let expected = if body.exact { "area 15600 mm2, centre (50, 0, 0)" }
                else { "about 15600 mm2, centre (50, 0, 0) (approximate)" };
            assert_eq!(app.ui.label(&cx, ids!(mass_note)).text(), expected);
        }
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), completion, "{command:?}");
        // A measurement picked on the committed revision survives later display refreshes.
        let body = app.s.inputs().rows()[0];
        for point in [[0.; 3], [3., 4., 0.]] {
            app.measure_click(&mut cx, Hit { body, part: None, point });
        }
        app.take_built(&mut cx);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), measure);
        assert!(app.s.measurement.overlay().is_some());
    }
}

#[test]
fn fit_keeps_a_measurement_until_the_document_changes() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id = box_at(&mut app.s, [0.; 3], [0.; 3]);
    app.pick(&mut cx, Some(id), false);
    app.command(&mut cx, Command::Tool(Tool::Measure));
    for point in [[-20., 0., 0.], [20., 0., 0.]] {
        app.measure_click(&mut cx, Hit { body: id, part: None, point });
    }
    app.command(&mut cx, Command::Fit);
    assert!(app.ui.label(&cx, ids!(status)).text().contains("Distance 40 mm"));
    assert!(app.s.measurement.overlay().is_some());
    app.command(&mut cx, Command::Delete);
    assert!(app.s.doc.items().is_empty());
    app.command(&mut cx, Command::Fit);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Fit to view");
    assert!(matches!(app.s.measurement, Measurement::Empty));

    app.command(&mut cx, Command::Undo);
    app.s.accept_body(id, MeshEngine::new().build(&app.s.doc.solid_of(id).unwrap()));
    app.measure_click(&mut cx, Hit { body: id, part: None, point: [0.; 3] });
    assert!(app.s.measurement.first_mark().is_some());
    app.command(&mut cx, Command::Redo);
    assert!(app.s.measurement.first_mark().is_none());
}

#[test]
fn a_point_to_a_flat_face_uses_the_projection_inside_and_clamps_outside() {
    let mut s = State::default();
    let slab = box_at(&mut s, [0.;3], [0.;3]);
    let top = face(&s,slab,[0.,1.,0.],[4.,10.,5.]);
    for (p, nearest, mm) in [
        ([0.,22.,0.],[0.,10.,0.],12.),
        ([25.,22.,0.],[20.,10.,0.],13.),
    ] {
        for reverse in [false,true] {
            let [a,b] = [point(p),s.measurement_point(top).unwrap()];
            let pair = if reverse { Measurement::pair(b,a) } else { Measurement::pair(a,b) };
            let (guide,label,reference) = pair.overlay().unwrap();
            let [u,v] = label.clear_of.unwrap();
            let expected = if reverse { [nearest,p] } else { [p,nearest] };
            assert!(length(sub(u,expected[0])) < 1e-9 && length(sub(v,expected[1])) < 1e-9);
            assert_eq!(label.text,format!("{mm} mm"));
            assert_eq!(guide.lines.len(),1);
            assert!(reference.is_none());
            if mm == 13. { assert!(pair.status().contains("13 mm to the face; 12 mm to its plane")); }
        }
    }
}

#[test]
fn only_replacing_a_measured_body_clears_the_preview_rim_and_explains_why() {
    let mut s = State::default();
    let id = s.doc.add(ShapeKind::Cylinder);
    let other = s.doc.add(ShapeKind::Box);
    let shape = solid_engine::Solid::Cylinder { radius: 3., top_radius: 3., height: 20. };
    let preview = MeshEngine::mesh_only().build(&shape).unwrap();
    let exact = MeshEngine::new().build(&shape).unwrap();
    s.accept_body(id, Ok(preview.clone()));
    let rim = [3., 10., 0.];
    s.measurement.pick(s.measurement_point(Hit { body: id, point: rim, part: preview.edge_at(rim).map(Part::Edge) }).unwrap());
    s.measurement.pick(s.measurement_point(Hit { body: id, point: [0., 10., 0.], part: None }).unwrap());
    assert!(s.measurement.status().contains("18.844 mm"));
    s.accept_body(other, Ok(exact.clone()));
    s.accept_body(id, Ok(preview));
    assert!(s.measurement.overlay().is_some());
    assert!(s.accept_body(id, Ok(exact)).is_none());
    assert!(s.measurement.status().starts_with("Axis of circular edge of Cylinder 1 to "));
    assert!(s.measurement.status().ends_with(": 0 mm"));
    let smaller = solid_engine::Solid::Cylinder { radius: 1., top_radius: 1., height: 20. };
    let notice = s.accept_body(id, MeshEngine::new().build(&smaller));
    assert!(s.measurement.overlay().is_none(), "preview rim still on screen");
    assert!(notice.unwrap().contains("Measurement cleared"));
}

#[test]
fn replacing_a_curved_face_also_invalidates_its_measured_surface_point() {
    let mut s = State::default();
    let body = s.doc.add(ShapeKind::Cylinder);
    let solid = s.doc.solid_of(body).unwrap();
    let preview = MeshEngine::mesh_only().build(&solid).unwrap();
    let exact = MeshEngine::new().build(&solid).unwrap();
    let (i, face) = preview.face_info.iter().enumerate().find(|(_, f)| f.normal.is_none()).unwrap();
    let hit = Hit { body, part: Some(Part::Face(i as u32)), point: face.middle };
    s.accept_body(body, Ok(preview));
    s.measurement.pick(s.measurement_point(hit).unwrap());
    assert!(s.accept_body(body, Ok(exact)).is_none());
    assert!(s.measurement.first_mark().is_some());
    let smaller = solid_engine::Solid::Sphere { radius: 1. };
    let notice = s.accept_body(body, MeshEngine::new().build(&smaller));
    assert!(matches!(s.measurement, Measurement::Empty));
    assert!(notice.unwrap().starts_with("Measurement cleared"));
}

#[test]
fn the_same_two_rim_picks_are_remeasured_on_the_exact_cylinder() {
    let mut s = State::default();
    let id = s.doc.add(ShapeKind::Cylinder);
    let solid = solid_engine::Solid::Cylinder { radius: 3., top_radius: 3., height: 20. };
    let preview = MeshEngine::mesh_only().build(&solid).unwrap();
    s.accept_body(id, Ok(preview.clone()));
    let rim = [3., 10., 0.];
    for hit in [Hit { body: id, point: rim, part: preview.edge_at(rim).map(Part::Edge) },
                Hit { body: id, point: [0., 10., 0.], part: preview.face_at([0.,10.,0.], [0.,1.,0.]).map(Part::Face) }] {
        s.measurement.pick(s.measurement_point(hit).unwrap());
    }
    assert!(s.measurement.status().contains("18.844 mm"));
    let notice = s.accept_body(id, MeshEngine::new().build(&solid));
    assert!(notice.is_none(), "{notice:?}");
    assert!(s.measurement.status().starts_with("Axis of circular edge of Cylinder 1 to "));
    assert!(s.measurement.status().ends_with(": 0 mm"));
    assert!(s.measurement.overlay().is_some());
}

#[test]
fn a_section_cap_point_survives_only_while_its_section_still_contains_material() {
    let mut s = State::default();
    let id = s.doc.add(ShapeKind::Box);
    let solid = s.doc.solid_of(id).unwrap();
    s.accept_body(id, MeshEngine::mesh_only().build(&solid));
    s.toggle_section();
    let hit = Hit { body: id, point: [0.; 3], part: None };
    let mut point = s.measurement_point(hit).unwrap();
    point.anchor.section = s.view_section();
    s.measurement.pick(point);
    assert!(s.accept_body(id, MeshEngine::new().build(&solid)).is_none());
    assert!(s.measurement.first_mark().is_some());
    let hollow = solid_engine::Solid::Shell { solid: Box::new(solid), thickness: 1., open: vec![] };
    assert!(s.accept_body(id, MeshEngine::new().build(&hollow)).unwrap().contains("Measurement cleared"));
    assert!(s.measurement.first_mark().is_none());
}

#[test]
fn a_point_and_its_face_on_rolled_back_stock_use_the_position_of_the_body_shown() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let s = &mut app.s;
    let stock = s.doc.add(solid_model::ShapeKind::Box);
    let round = s.doc.fillet(stock, 1., vec![]).unwrap();
    s.doc.set_position(round, [40., 30., 0.]);
    s.doc.set_rotation(round, [0., 0., 90.]);
    s.set_input_rows(vec![round]);
    s.roll_back();
    let mesh = MeshEngine::new()
        .build(&s.doc.solid_of(stock).unwrap())
        .unwrap();
    let face = mesh
        .face_info
        .iter()
        .position(|f| f.normal == Some([0., 1., 0.]))
        .unwrap();
    s.accept_body(stock, Ok(mesh));
    let end = s
        .measurement_point(Hit {
            body: stock,
            part: Some(Part::Face(face as u32)),
            point: [0., 10., 0.],
        })
        .unwrap();
    assert!(
        length(sub(end.point, [30., 30., 0.])) < 1e-8,
        "{:?}",
        end.point
    );
    let plane = end.face.unwrap();
    assert!(length(sub(plane.normal, [-1., 0., 0.])) < 1e-8);
    assert!(plane.distance_from([30., 30., 0.]) < 1e-8);
    s.toggle_section();
    app.choose_section_face(&mut cx, Some((stock, Part::Face(face as u32))));
    let cut = app.s.view_section().unwrap();
    assert!(length(sub(cut.normal, plane.normal)) < 1e-8);
    assert!(plane.distance_from(cut.point) < 1e-8);
}

#[test]
fn a_bracket_reports_the_bore_axis_spacing_and_the_distance_to_its_top_edge_and_end() {
    use solid_engine::FacePick;
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(stock, Shape::Box { width: 100., height: 60., depth: 10. });
    s.doc.set_position(stock, [0.;3]);
    let left = s.doc.hole(stock, 7., None, FacePick { point: [-30.,15.,5.], normal: [0.,0.,1.] }).unwrap();
    let root = s.doc.hole(left, 7., None, FacePick { point: [30.,15.,5.], normal: [0.,0.,1.] }).unwrap();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(root).unwrap()).unwrap();
    let axis = |x: f64| {
        let i = mesh.face_info.iter().enumerate().find_map(|(i, _)| {
            let geom = mesh.round_face(i)?;
            ((geom.center[0] - x).abs() < 1e-8).then_some(i)
        }).unwrap();
        Hit { body: root, part: Some(Part::Face(i as u32)), point: [x + 3.5,15.,0.] }
    };
    let rim = mesh.edge_at([-30.,18.5,5.]).unwrap();
    let edge = mesh.edge_at([0.,30.,5.]).unwrap();
    s.accept_body(root, Ok(mesh.clone()));
    let mut m = Measurement::default();
    assert!(m.pick(s.measurement_point(axis(-30.)).unwrap()).contains("diameter 7 mm"));
    assert_eq!(m.pick(s.measurement_point(axis(30.)).unwrap()), "Axis of Hole 1 to Axis of Hole 2: 60 mm");
    let label = m.overlay().unwrap().1;
    assert_eq!(label.at, [0., 15., 0.], "put the spacing at the bore clicks");
    m.pick(s.measurement_point(axis(-30.)).unwrap());
    let top = Hit { body: root, part: Some(Part::Edge(edge)), point: [0.,30.,5.] };
    assert!(m.pick(s.measurement_point(top).unwrap()).ends_with(": 15 mm"));
    m.pick(s.measurement_point(axis(30.)).unwrap());
    let end = face(&s, root, [1.,0.,0.], [50.,16.,0.]);
    assert!(m.pick(s.measurement_point(end).unwrap()).ends_with(": 20 mm"));
    let circular = Hit { body: root, part: Some(Part::Edge(rim)), point: [-30.,18.5,5.] };
    assert!(m.pick(s.measurement_point(circular).unwrap()).contains("diameter 7 mm"));
    let point = Hit { body: root, part: None, point: [-30.,20.,5.] };
    assert!(m.pick(s.measurement_point(point).unwrap()).ends_with(": 5 mm"));
}

#[test]
fn axis_outside_a_slab_and_edge_on_its_face_use_the_bounded_face_in_both_orders() {
    let mut s = State::default();
    let slab = box_at(&mut s, [0.; 3], [0.; 3]);
    s.doc.set_shape(slab, Shape::Box { width: 10., height: 20., depth: 30. });
    s.accept_body(slab,MeshEngine::new().build(&s.doc.solid_of(slab).unwrap()));
    let pin = s.doc.add(ShapeKind::Cylinder);
    s.doc.set_position(pin, [30., 0., 1.]);
    let mesh = MeshEngine::new().build(&s.doc.solid_of(pin).unwrap()).unwrap();
    let wall = (0..mesh.face_info.len()).find(|&i| mesh.round_face(i).is_some()).unwrap();
    s.accept_body(pin, Ok(mesh));
    let axis = Hit { body: pin, point: [12., 0., 0.], part: Some(Part::Face(wall as u32)) };
    let edge = Hit { body: slab, point: [3.,10.,15.],
        part: s.bodies[&slab].mesh.edge_at([3.,10.,15.]).map(Part::Edge) };
    for click in [[0.,10.,2.], [-4.,10.,-9.]] {
        let top = face(&s, slab, [0.,1.,0.], click);
        for reverse in [false, true] {
            for (other, mm) in [(axis, 25.), (edge, 0.)] {
                let [a,b] = if reverse { [top,other] } else { [other,top] };
                let m = Measurement::pair(s.measurement_point(a).unwrap(), s.measurement_point(b).unwrap());
                let guide = m.overlay().unwrap().1.clear_of.unwrap();
                assert!((length(sub(guide[0], guide[1])) - mm).abs() < 1e-8, "{guide:?}");
                if mm > 0. {
                    assert!(m.status().contains("25 mm to the face; 0 mm to its plane"), "{}", m.status());
                    let [a,b] = if reverse { [guide[1],guide[0]] } else { guide };
                    assert!(length(sub(a,[30.,10.,1.])) < 1e-8 && length(sub(b,[5.,10.,1.])) < 1e-8);
                }
            }
        }
    }
}

#[test]
fn measuring_down_a_bore_to_the_surrounding_face_uses_its_true_circle() {
    let mut s = State::default();
    let base = s.doc.add(ShapeKind::Box);
    s.doc.set_position(base,[0.;3]);
    let hole = s.doc.hole(base,12.,None,solid_engine::FacePick { point:[0.,10.,0.], normal:[0.,1.,0.] }).unwrap();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(hole).unwrap()).unwrap();
    let rim = mesh.edge_at([6.,10.,0.]).unwrap();
    let top = mesh.face_at([12.,10.,0.],[0.,1.,0.]).unwrap();
    s.accept_body(hole,Ok(mesh));
    let axis_hit = Hit { body: hole, part: Some(Part::Edge(rim)), point: [6., 10., 0.] };
    let cap_hit = Hit { body: hole, part: Some(Part::Face(top)), point: [12., 10., 0.] };
    for reverse in [false, true] {
        let [a,b] = if reverse { [cap_hit,axis_hit] } else { [axis_hit,cap_hit] };
        let measured = Measurement::pair(s.measurement_point(a).unwrap(),s.measurement_point(b).unwrap());
        let status = measured.status();
        let label = measured.overlay().unwrap().1;
        let [a,b] = label.clear_of.unwrap();
        assert!((length(sub(a,b))-6.).abs() < 1e-9, "{status}");
        assert_eq!(label.text, "6 mm");
        assert!(status.contains("6 mm to the face; 0 mm to its plane"), "{status}");
    }
    for (query, expected) in [([3.,14.,0.],[6.,10.,0.]), ([-3.,6.,0.],[-6.,10.,0.]),
                               ([9.,13.,2.],[9.,10.,2.]), ([25.,10.,4.],[20.,10.,4.])] {
        let measured = Measurement::pair(point(query),s.measurement_point(cap_hit).unwrap());
        let label = measured.overlay().unwrap().1;
        let [a,b] = label.clear_of.unwrap();
        assert_eq!(a,query);
        assert!(length(sub(b,expected)) < 1e-9, "{query:?}: {b:?}");
        assert!(!label.text.starts_with("about"));
    }
}

#[test]
fn distance_to_a_faceted_curved_surface_is_labelled_in_the_status_and_guide() {
    let mut s = State::default();
    let body = s.doc.add(ShapeKind::Sphere);
    s.doc.set_position(body,[0.;3]);
    let mesh = MeshEngine::mesh_only().build(&solid_engine::Solid::Sphere { radius: 10. }).unwrap();
    let (i,info) = mesh.face_info.iter().enumerate().find(|(_,f)| f.normal.is_none()).unwrap();
    let hit = Hit { body, part: Some(Part::Face(i as u32)), point:info.middle };
    s.accept_body(body,Ok(mesh));
    let measured = Measurement::pair(point([0.,0.,0.]), s.measurement_point(hit).unwrap());
    assert!(measured.status().contains(": about "), "{}", measured.status());
    assert!(measured.overlay().unwrap().1.text.starts_with("about "));
}

#[test]
fn measuring_the_visible_cap_during_an_offset_change_survives_exact_replacement() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    let solid = app.s.doc.solid_of(id).unwrap();
    let preview = MeshEngine::mesh_only().build(&solid).unwrap();
    let exact = MeshEngine::new().build(&solid).unwrap();
    app.s.accept_body(id, Ok(preview));
    app.show_scene(&mut cx);
    app.toggle_section(&mut cx);
    let shown = app.s.view_section().unwrap();
    assert_eq!(shown.point, [0.; 3]);
    let (release, held) = std::sync::mpsc::channel::<()>();
    app.ui.solid_viewport(&cx, ids!(viewport)).prepare_replacement(move || { let _ = held.recv(); });
    app.move_section(&mut cx, 4.);
    assert_ne!(app.s.view_section(), Some(shown));

    app.command(&mut cx, Command::Tool(Tool::Measure));
    let viewport = app.ui.widget(&cx, ids!(viewport)).widget_uid();
    for point in [[3., 4., 0.], [6., 8., 0.]] {
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(viewport, ViewportAction::PickSurface { body: id, point, cap: Some(shown) });
        });
        app.handle_actions(&mut cx, &actions);
    }
    let distance = app.s.measurement.status();
    assert!(distance.starts_with("Distance 5 mm"), "{distance}");
    app.queue_replacement(&cx, id, exact.clone(), true);
    drop(release);
    let limit = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while !Arc::ptr_eq(&app.s.bodies[&id].mesh, &exact) {
        assert!(std::time::Instant::now() < limit);
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    assert_eq!(app.s.measurement.status(), distance);
    let anchors = app.s.measurement.anchors(id).map(|a| a.unwrap());
    assert_eq!(anchors.map(|a| a.section), [Some(shown); 2]);
    assert_eq!(anchors.map(|a| a.hit.point), [[3., 4., 0.], [6., 8., 0.]]);
    assert!(app.s.measurement.overlay().is_some());
}

mod machined_part;

#[test]
fn a_patterned_hole_is_named_as_its_copy_in_the_status_and_in_measure() {
    use solid_engine::FacePick;
    use solid_model::{Axis, PatternKind};
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    s.doc.set_position(stock, [0.; 3]);
    let hole = s.doc.hole(stock, 3., None, FacePick { point: [-10., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    let row = s.doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 3 }).unwrap();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(row).unwrap()).unwrap();
    assert!(mesh.exact);
    let wall = |x: f64| mesh.face_info.iter().enumerate().find_map(|(i, _)| {
        ((mesh.round_face(i)?.center[0] - x).abs() < 1e-8).then_some(i)
    }).unwrap();
    s.accept_body(row, Ok(mesh.clone()));
    let at = |x: f64| Hit { body: row, part: Some(Part::Face(wall(x) as u32)), point: [x + 1.5, 5., 0.] };
    let mut m = Measurement::default();
    // The seed is Hole 1 itself; the third in the row is its third copy.
    assert!(m.pick(s.measurement_point(at(-10.)).unwrap()).starts_with("Axis of Hole 1:"));
    assert_eq!(m.pick(s.measurement_point(at(6.)).unwrap()), "Axis of Hole 1 to Axis of Hole 1, copy 3 of Linear Pattern 1: 16 mm");
    assert_eq!(mesh.face_description(wall(-2.)).unwrap(), "the wall of Hole 1, copy 2 of Linear Pattern 1");
    let hit = crate::parts::PickedPart { body: row, part: Part::Face(wall(6.) as u32), point: [7.5, 5., 0.], normal: [1., 0., 0.] };
    let (caption, _) = s.part_caption(&hit).unwrap();
    assert!(caption.starts_with("Curved face of Hole 1, copy 3 of Linear Pattern 1,"), "{caption}");
    assert_eq!(s.pick_part(Some(hit), false), "Selected the wall of Hole 1, copy 3 of Linear Pattern 1");
}

#[test]
fn a_mirrored_hole_is_named_as_the_mirrors_copy() {
    use solid_engine::FacePick;
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    s.doc.set_position(stock, [0.; 3]);
    let hole = s.doc.hole(stock, 3., None, FacePick { point: [-10., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    let mirror = s.doc.mirror_with_mode(hole, solid_model::Plane3::Yz, 0., true, false).unwrap();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(mirror).unwrap()).unwrap();
    let wall = |x: f64| mesh.face_info.iter().enumerate().find_map(|(i, _)| {
        ((mesh.round_face(i)?.center[0] - x).abs() < 1e-8).then_some(i)
    }).unwrap_or_else(|| panic!("no wall at {x}: {:?}", (0..mesh.face_info.len()).filter_map(|i| mesh.round_face(i)).collect::<Vec<_>>()));
    assert_eq!(mesh.face_description(wall(-10.)).unwrap(), "the wall of Hole 1");
    assert_eq!(mesh.face_description(wall(10.)).unwrap(), "the wall of Hole 1, the copy of Mirror 1");
    s.accept_body(mirror, Ok(mesh.clone()));
    let hit = Hit { body: mirror, part: Some(Part::Face(wall(10.) as u32)), point: [11.5, 5., 0.] };
    assert!(Measurement::default().pick(s.measurement_point(hit).unwrap()).starts_with("Axis of Hole 1, the copy of Mirror 1:"));
}


#[test]
fn first_measure_pick_does_not_report_zero_length() {
    let mut state = State::default();
    let body = state.doc.add(ShapeKind::Box);
    state.doc.set_shape(body, solid_model::Shape::Box { width: 0.0004, height: 0.0004, depth: 0.0004 });
    state.accept_body(body, MeshEngine::mesh_only().build(&state.doc.solid_of(body).unwrap()));
    let hit = Hit { body, point: [0., 0.0002, 0.0002], part: Some(Part::Edge(0)) };
    let mut measured = Measurement::default();
    assert_eq!(measured.pick(state.measurement_point(hit).unwrap()),
        "Pick the second point to measure. Edge of Box 1, length unavailable");
}
