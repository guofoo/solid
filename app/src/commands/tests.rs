use super::*;
use crate::tests;
use crate::tests::widget_tree_without_a_window;

#[test]
fn the_window_checks_id_capacity_before_one_or_two_item_edits() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let a = app.s.doc.add(ShapeKind::Box);
    let b = app.s.doc.add_sketch(Plane::Xz);
    app.s.doc.try_sketch_add(b, solid_engine::Outline::Circle { center: [0.; 2], radius: 1. }).unwrap();
    let json = app.s.doc.to_json().replace(r#""next_id": 3"#, r#""next_id": 9223372036854775805"#);
    app.s.doc = Document::from_json(&json).unwrap();
    app.s.set_input_rows(vec![a, b]);
    assert!(!app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Cut))));
    assert_eq!(app.s.doc.items().len(), 2);
    assert!(app.command(&mut cx, Command::Add(ShapeKind::Box)));
    assert!(!app.command(&mut cx, Command::Add(ShapeKind::Box)));
    use patterns::PatternTool::{Circular, Linear, Mirror};
    app.s.set_input_rows(vec![a]);
    for tool in [Linear, Circular, Mirror] {
        assert!(!app.command(&mut cx, Command::Pattern(tool)));
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "There are not enough item ids for this edit");
        assert!(app.s.pending_pattern.is_none());
    }
    assert_eq!(Document::from_json(&app.s.doc.to_json()).unwrap().items().len(), 3);
}

#[test]
fn toolbar_buttons_dispatch_each_operation_and_report_why_a_command_cannot_run() {
    // Instantiate the widget tree and dispatch button actions without starting an OS event loop.
    let (mut cx, mut app) = widget_tree_without_a_window();
    let save_as = app.ui.button(&cx, ids!(save_as)).widget_uid();
    let tree = cx.widget_tree();
    // A toolbar's buttons in order, in its runs too (toolwrap1: a toolbar's buttons stand in
    // runs that wrap; the top toolbar is the parent of the run that holds Save As).
    fn buttons(row: &WidgetRef, names: &mut Vec<String>) {
        row.children(&mut |_, child| {
            if child.borrow::<Button>().is_some() { names.push(child.text()); }
            else if child.visible() && child.borrow::<View>().is_some() { buttons(&child, names); }
        });
    }
    let names = |row: WidgetRef| {
        let mut names = Vec::new();
        buttons(&row, &mut names);
        names
    };
    assert_eq!(names(tree.widget(tree.parent_of(tree.parent_of(save_as).unwrap()).unwrap())), [
        "New", "Open", "Recent", "Import STEP", "Save", "Save As", "Export STL", "Export STEP", "Undo", "Redo",
        "Select", "Move", "Rotate", "Measure", "Duplicate", "Delete", "Fit", "Front", "Back", "Top", "Bottom", "Right", "Left", "Iso", "Perspective", "Section",
        "Shaded Edges", "Shaded", "Wireframe",
    ]);
    assert_eq!(names(app.ui.widget(&cx, ids!(feature_bar))), [
        "Box", "Cylinder", "Sphere", "Cone", "Torus", "Sketch Front", "Sketch Top", "Sketch Right",
        "Sketch on Face", "Edit Sketch", "Rib",
    ]);
    assert_eq!(names(app.ui.widget(&cx, ids!(operation_bar))), [
        "Extrude", "Extrude Cut", "Revolve", "Revolve Cut", "Sweep", "Loft", "Fillet", "Chamfer", "Shell", "Hole",
        "Linear Pattern", "Circular Pattern", "Mirror", "Union", "Cut", "Intersect", "Plane",
    ]);
    assert_eq!(names(app.ui.widget(&cx, ids!(sketch_bar))), [
        "Line", "Rectangle", "Circle", "Arc", "Centreline", "Slot", "Path", "Pick", "Finish Sketch", "Trim", "Centre Rectangle", "Point",
        "Extrude", "Extrude Cut", "Revolve", "Rib", "Sweep", "Loft", "Hole",
    ]);
    assert_eq!(names(app.ui.widget(&cx, ids!(relation_bar))), [
        "Horizontal", "Vertical", "Coincident", "Parallel", "Perpendicular", "Tangent", "Equal", "Fix",
        "Dimension", "Sketch Fillet", "Midpoint", "Sketch Ring", "Sketch Row", "Offset", "Sketch Mirror", "Revolve Cut",
    ]);
    for (path, label) in [
        (ids!(combine_union), "Union"), (ids!(combine_cut), "Cut"),
        (ids!(combine_intersect), "Intersect"), (ids!(export_stl), "Export STL"),
    ] {
        let button = app.ui.button(&cx, path);
        assert_eq!(button.text(), label);
        let press = |cx: &mut Cx| cx.capture_actions(|cx| {
            cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()));
        });
        if label == "Export STL" {
            app.s.doc.add(ShapeKind::Box);
        }
        let actions = press(&mut cx);
        app.handle_actions(&mut cx, &actions);
        let expected = if label == "Export STL" { "Box 1 is still building" } else {
            "Select two or more bodies: the first one selected is the base"
        };
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), expected);
        app.s.drag_begin();
        let actions = press(&mut cx);
        app.handle_actions(&mut cx, &actions);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Release the handle to use this command");
        app.drag_end(&mut cx);
        if label != "Export STL" {
            let a = app.s.doc.add(ShapeKind::Box);
            let b = app.s.doc.add(ShapeKind::Cylinder);
            app.pick(&mut cx, Some(b), false);
            app.pick(&mut cx, Some(a), true);
            let actions = press(&mut cx);
            app.handle_actions(&mut cx, &actions);
            let id = app.s.inputs().rows()[0];
            assert!(app.s.doc.item(id).unwrap().name.starts_with(label));
            assert_eq!(app.s.doc.inputs_of(id)[0].id, b);
            assert_eq!(app.ui.label(&cx, ids!(size_heading)).text(), format!("{label} of 2 bodies"));
            assert_eq!(app.ui.label(&cx, ids!(measure)).text(), "building");
            app.pick(&mut cx, Some(b), false);
            assert_eq!(app.ui.label(&cx, ids!(position_heading)).text(), format!("{} position in Part 2 (mm)", app.s.doc.item(b).unwrap().name));
            assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "15");
        }
        app.new_document(&mut cx);
    }
}

#[test]
fn shortcuts_belong_to_the_document_only_outside_a_text_field() {
    let mods = KeyModifiers { logo: true, ..Default::default() };
    assert!(matches!(shortcut(KeyCode::KeyZ, mods, false), Some(Command::Undo)));
    assert!(shortcut(KeyCode::KeyZ, mods, true).is_none());
    assert!(shortcut(KeyCode::Escape, mods, true).is_none());
}

#[cfg(test)]
#[test]
fn revolve_command_asks_between_two_centrelines_and_lists_first_the_one_the_profile_does_not_cross() {
    use solid_model::{LooseCurve, SketchPoint::At};
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let id = app.s.doc.add_sketch(Plane::Xy);
    app.s.doc.try_sketch_add(id, solid_engine::Outline::Circle { center: [10., 0.], radius: 2. }).unwrap();
    let mut valid = 0;
    for x in [10., 0.] {
        valid = app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([x,0.]), b: At([x,10.]) }).unwrap();
    }
    app.s.set_input_rows(vec![id]);
    app.document_changed(&mut cx);
    app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Revolve)));
    // Two centrelines: Revolve asks (N-088) and offers first an axis the circle does not cross.
    assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Revolve needs an axis"));
    let first = app.s.revolve_ask.as_ref().unwrap().choices[0].1;
    assert_eq!(first, solid_model::RevolveAxis::Line(valid));
    app.revolve_axis_chosen(&mut cx, first);
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.ui.label(&cx, ids!(status)).text().contains("Building") {
        assert!(std::time::Instant::now() < until, "the Revolve was not built");
        app.take_built(&mut cx);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let name = app.s.doc.sketch_curve_name(id, valid).unwrap();
    assert!(matches!(app.s.doc.item(app.s.inputs().rows()[0]).unwrap().kind,
        solid_model::Kind::Revolve { axis: Some(axis), .. } if axis == valid));
    assert!(app.ui.label(&cx, ids!(status)).text().contains(&name));
}

#[cfg(test)]
#[test]
fn cut_command_removes_material_from_a_translated_slanted_ledge() {
    use solid_engine::{placement_matrix, Engine, Outline, Plane3};
    use solid_viewport::math::{dot, sub};
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let a = &mut app.s;
    let floor = a.doc.add(ShapeKind::Box);
    a.doc.set_shape(
        floor,
        Shape::Box {
            width: 40.,
            height: 4.,
            depth: 20.,
        },
    );
    a.doc.set_position(floor, [0., 2., 0.]);
    let post = a.doc.add(ShapeKind::Box);
    a.doc.set_shape(
        post,
        Shape::Box {
            width: 8.,
            height: 20.,
            depth: 10.,
        },
    );
    a.doc.set_position(post, [14., 12., 0.]);
    let stepped = a.doc.combine(CombineMode::Union, &[floor, post]).unwrap();
    a.doc.set_rotation(stepped, [0., 0., 23.]);
    a.doc.set_position(stepped, [55., 0., 0.]);
    let base = a.doc.mirror(stepped, Plane3::Yz, 0., false).unwrap();
    a.doc.set_suppressed(base, true);
    let mut e = MeshEngine::new();
    let m = e.build(&a.doc.tagged_solid_of(base).unwrap()).unwrap();
    a.accept_body(base, Ok(m.clone()));
    let (s, c) = 23_f64.to_radians().sin_cos();
    let n = [-s, c, 0.];
    let (t, &f) = m
        .face_of
        .iter()
        .enumerate()
        .find(|(_, f)| {
            let face = &m.face_info[**f as usize];
            face.normal.is_some_and(|k| dot(k, n) > 0.99999)
                && (dot(face.middle, n) + 55. * s - 4.).abs() < 0.001
        })
        .unwrap();
    let p = std::array::from_fn(|k| {
        m.indices[3 * t..3 * t + 3]
            .iter()
            .map(|&i| f64::from(m.positions[i as usize][k]) / 3.)
            .sum()
    });
    a.set_input_rows(vec![base]);
    a.set_input_parts(vec![PickedPart {
        body: base,
        part: solid_viewport::Part::Face(f),
        point: p,
        normal: n,
    }]);
    a.sketch_on_face().unwrap();
    let id = a.inputs().rows()[0];
    let it = a.doc.item(id).unwrap();
    let plane = features::sketch_plane(
        placement_matrix(it.position, it.rotation),
        features::sketch(&a.doc, id).unwrap().plane,
    );
    let d = sub(
        [55. - 10. * c - 4. * s, -10. * s + 4. * c, 0.],
        plane.origin,
    );
    a.doc
        .try_sketch_add(
            id,
            Outline::Circle {
                center: [dot(d, plane.u), dot(d, plane.v)],
                radius: 1.,
            },
        )
        .unwrap();
    a.finish_sketch();
    a.set_input_rows(vec![base, id]);
    app.document_changed(&mut cx);
    app.command(
        &mut cx,
        Command::Sketch(SketchCommand::Feature(Feature::Cut)),
    );
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.inputs().rows().len() == 2 {
        assert!(std::time::Instant::now() < until, "the Cut was not built");
        app.take_built(&mut cx);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let a = &app.s;
    let cut = a.inputs().rows()[0];
    let after = e.build(&a.doc.solid_of(cut).unwrap()).unwrap();
    assert!(
        (m.volume - after.volume - 4. * std::f64::consts::PI).abs() < 0.05,
        "removed {}",
        m.volume - after.volume
    );
}

#[cfg(test)]
#[test]
fn an_intervening_key_disarms_every_unsaved_document_warning_even_during_a_face_pick() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    app.s.toggle_section();
    for kind in [Discard::New, Discard::Open, Discard::Quit, Discard::Close] {
        for command in [Command::Tool(Tool::Measure), Command::Section, Command::Sketch(SketchCommand::Tool(SketchTool::Pick))] {
            assert!(!app.command(&mut cx, Command::Discard(kind)));
            app.command(&mut cx, command);
            assert_eq!(app.s.confirm_discard, None);
        }
        assert!(!app.command(&mut cx, Command::Discard(kind)));
        let window_id = app.ui.window(&cx, ids!(main_window)).window_id().unwrap();
        app.handle_event(&mut cx, &Event::MouseDown(MouseDownEvent {
            abs: dvec2(1100., 200.), button: MouseButton::PRIMARY, window_id, modifiers: Default::default(),
            handled: Default::default(), time: 0.,
        }));
        assert_eq!(app.s.confirm_discard, None);
        for key_code in [KeyCode::Escape, KeyCode::KeyB] {
            assert!(!app.command(&mut cx, Command::Discard(kind)));
            app.s.section.picking_face = true;
            app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
                key_code, modifiers: Default::default(), is_repeat: false, time: 0.,
            }));
            assert_eq!(app.s.confirm_discard, None, "{kind:?} after {key_code:?}");
        }
    }
}

#[cfg(test)]
#[test]
fn the_quit_accelerator_leaves_its_own_warning_armed_for_the_native_quit_request() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    assert!(!app.command(&mut cx, Command::Discard(Discard::Quit)));
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
        key_code: KeyCode::KeyQ, modifiers: KeyModifiers { logo: true, ..Default::default() }, is_repeat: false, time: 0.,
    }));
    assert_eq!(app.s.confirm_discard, Some(Discard::Quit));
}

#[cfg(test)]
#[test]
fn wheel_navigation_interrupts_a_discard_warning_before_the_next_new() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    assert!(!app.command(&mut cx, Command::Discard(Discard::New)));
    let window_id = app.ui.window(&cx, ids!(main_window)).window_id().unwrap();
    app.handle_event(&mut cx, &Event::Scroll(makepad_widgets::makepad_platform::event::finger::ScrollEvent {
        window_id, scroll: dvec2(0., 120.), abs: dvec2(640., 400.), modifiers: Default::default(),
        handled_x: Default::default(), handled_y: Default::default(), is_mouse: true, time: 0., phase: Default::default(),
    }));
    assert!(!app.command(&mut cx, Command::Discard(Discard::New)));
}

#[cfg(test)]
#[test]
fn an_unapplied_cut_reports_its_reason_while_a_pattern_is_pending() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    app.s.set_input_rows(vec![id]);
    app.s.start_pattern(patterns::PatternTool::Linear);
    assert!(app.s.pending_pattern.is_some());
    let reply = features::ExtrusionReply {
        revision: app.s.doc.revision(),
        result: Err(solid_engine::BuildError::new("Invalid cut")),
    };
    app.apply_feature_reply(&mut cx, reply, State::finish_extrusion);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Command result could not be applied to the requested inputs");
}
