use super::*;
use solid_engine::{Engine, Outline, Segment};
use solid_model::Kind;

fn circle(s: &mut State, plane: Plane, radius: f64) -> ItemId {
    let id = s.doc.add_sketch(plane);
    s.doc
        .sketch_add(
            id,
            Outline::Circle {
                center: [0.; 2],
                radius,
            },
        )
        .unwrap();
    id
}

fn lines(s: &mut State, path: ItemId, start: [f64; 2], corners: &[[f64; 2]]) {
    let segments = corners.iter().map(|&to| Segment::Line { to }).collect::<Vec<_>>();
    s.doc.sketch_add_path(path, start, &segments, &[]).unwrap();
}

fn build(job: SectionJob) -> SectionReply {
    job.build(&mut MeshEngine::new(), &|| false)
}

fn run(s: &mut State, command: Sections) -> String {
    match s.section_job(command) {
        Ok(job) => s.finish_section(build(job)).unwrap(),
        Err(reason) => reason,
    }
}

#[test]
fn sweeping_in_either_selection_order_names_the_profile_selects_the_result_and_takes_one_undo() {
    for reverse in [false, true] {
        let mut s = State::default();
        let profile = circle(&mut s, Plane::Yz, 2.);
        let path = s.doc.add_sketch(Plane::Xy);
        lines(&mut s, path, [0.; 2], &[[20., 0.]]);
        s.set_input_rows(if reverse {
            vec![path, profile]
        } else {
            vec![profile, path]
        });
        let before = s.doc.items().to_vec();
        let msg = run(&mut s, Sections::Sweep);
        assert_eq!(msg, "Sweep 1: Sketch 1 along Sketch 2");
        let body = s.inputs().rows()[0];
        assert_eq!(s.doc.item(body).unwrap().kind, Kind::Sweep { profile, path });
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
        assert!(s.doc.redo());
        assert!(s.doc.item(body).is_some());
    }
}

#[test]
fn sweep_prefers_the_first_selected_profile_when_both_orders_build() {
    let mut s = State::default();
    let a = circle(&mut s, Plane::Xy, 2.);
    let b = circle(&mut s, Plane::Yz, 2.);
    for id in [a, b] {
        lines(&mut s, id, [0.; 2], &[[0., 20.]]);
    }
    s.set_input_rows(vec![b, a]);
    assert_eq!(run(&mut s, Sections::Sweep), "Sweep 1: Sketch 2 along Sketch 1");
    assert!(s.doc.undo());

    // Both sketches still have a profile and a path, but only A's path will build.
    let end = s
        .doc
        .sketch_geometry(b)
        .unwrap()
        .curves
        .last()
        .unwrap()
        .1
        .ends()
        .unwrap()
        .1;
    s.doc
        .sketch_add_path(
            b,
            [0., 20.],
            &[
                Segment::Line { to: [10., 20.] },
                Segment::Line { to: [-10., 10.] },
            ],
            &[solid_model::DrawRelation::Shared(0, end)],
        )
        .unwrap();
    s.set_input_rows(vec![a, b]);
    assert_eq!(run(&mut s, Sections::Sweep), "Sweep 1: Sketch 2 along Sketch 1");
}

fn refused(s: &mut State, command: Sections, reason: &str) {
    let revision = s.doc.revision();
    let before = s.doc.to_json();
    let selection = s.inputs().rows().to_vec();
    let message = run(s, command);
    assert!(message.contains(reason), "expected {reason} in {message}");
    assert_eq!(s.doc.to_json(), before);
    assert_eq!(s.doc.revision(), revision);
    assert_eq!(s.inputs().rows(), selection);
}

#[test]
fn missing_multiple_branched_crossing_and_sharp_paths_leave_the_sweep_inputs_untouched() {
    for (paths, reason) in [
        (vec![], "Sketch 2 has no path"),
        (
            vec![vec![[0., 0.], [10., 0.]], vec![[20., 0.], [30., 0.]]],
            "Sketch 2 has more than one path",
        ),
        (vec![vec![[0., 0.], [20., 20.], [0., 20.], [20., 0.]]], "cross"),
        (vec![vec![[0., 0.], [10., 0.], [0., 0.1]]], "corner"),
        (vec![vec![[0., 0.], [10., 0.], [20., 0.]]], "branch"),
    ] {
        let mut s = State::default();
        let profile = circle(&mut s, Plane::Yz, 2.);
        let path = s.doc.add_sketch(Plane::Xy);
        for points in paths {
            lines(&mut s, path, points[0], &points[1..]);
        }
        if reason == "branch" {
            s.doc
                .sketch_add_path(
                    path,
                    [10., 0.],
                    &[Segment::Line { to: [10., 20.] }],
                    &[solid_model::DrawRelation::Shared(0, 2)],
                )
                .unwrap();
        }
        s.set_input_rows(vec![profile, path]);
        refused(&mut s, Sections::Sweep, reason);
    }
}

#[test]
fn sweep_rejects_missing_extra_duplicate_body_and_owned_inputs() {
    let mut s = State::default();
    let a = circle(&mut s, Plane::Yz, 2.);
    let b = s.doc.add_sketch(Plane::Xy);
    lines(&mut s, b, [0.; 2], &[[10., 0.]]);
    let empty = s.doc.add_sketch(Plane::Xy);
    s.set_input_rows(vec![b, empty]);
    refused(&mut s, Sections::Sweep, "closed outline");
    let body = s.doc.extrude(a, 4.).unwrap();
    let extra = circle(&mut s, Plane::Yz, 1.);
    for ids in [
        vec![],
        vec![b],
        vec![b, empty, extra],
        vec![b, b],
        vec![b, body],
        vec![a, b],
    ] {
        s.set_input_rows(ids);
        let reason = if s.inputs().rows().len() == 2 {
            "Choose different sketches"
        } else {
            "Sweep needs a profile sketch and a path sketch"
        };
        refused(&mut s, Sections::Sweep, reason);
    }
}

#[test]
fn a_new_command_an_edit_or_a_selection_change_discards_a_pending_sweep() {
    for change in 0..3 {
        let mut s = State::default();
        let a = circle(&mut s, Plane::Yz, 2.);
        let b = s.doc.add_sketch(Plane::Xy);
        lines(&mut s, b, [0.; 2], &[[20., 0.]]);
        s.set_input_rows(vec![a, b]);
        let reply = build(s.section_job(Sections::Sweep).unwrap());
        match change {
            0 => {
                let _ = s.section_job(Sections::Loft);
            }
            1 => s.doc.rename(a, "New profile"),
            _ => s.set_input_rows(vec![b, a]),
        }
        assert!(s.finish_section(reply).is_none());
        assert_eq!(s.doc.roots().len(), 2);
    }
}

#[test]
fn loft_orders_three_sections_by_signed_distance_along_the_first_selected_normal_in_one_undo() {
    for reversed_normal in [false, true] {
        let mut s = State::default();
        let mut ids = Vec::new();
        for (x, z) in [(20., -40.), (0., 100.), (40., 3.)] {
            let id = circle(&mut s, Plane::Xy, 4.);
            s.doc.set_position(id, [x, 0., z]);
            s.doc.set_rotation(
                id,
                [
                    0.,
                    if reversed_normal && ids.is_empty() {
                        -90.
                    } else {
                        90.
                    },
                    0.,
                ],
            );
            ids.push(id);
        }
        let [middle, low, high] = ids[..] else {
            unreachable!()
        };
        s.set_input_rows(vec![middle, high, low]);
        let order = if reversed_normal {
            [high, middle, low]
        } else {
            [low, middle, high]
        };
        let before = s.doc.items().to_vec();
        let expected = if reversed_normal {
            "Sketch 3, Sketch 1, Sketch 2"
        } else {
            "Sketch 2, Sketch 1, Sketch 3"
        };
        assert_eq!(
            run(&mut s, Sections::Loft),
            format!("Loft 1: 3 sections: {expected}")
        );
        assert_eq!(
            s.doc
                .inputs_of(s.inputs().rows()[0])
                .iter()
                .map(|i| i.id)
                .collect::<Vec<_>>(),
            order
        );
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
    }
}

#[test]
fn a_loft_refuses_coincident_tilted_empty_multiple_nested_and_repeated_sections_without_an_edit() {
    let mut s = State::default();
    let a = circle(&mut s, Plane::Xy, 2.);
    let b = circle(&mut s, Plane::Xy, 4.);
    s.set_input_rows(vec![a]);
    refused(&mut s, Sections::Loft, "two or more sketches");
    s.set_input_rows(vec![a, b]);
    refused(&mut s, Sections::Loft, "same plane");
    s.doc.set_position(b, [0., 0., 40.]);
    s.doc.set_rotation(b, [5., 0., 0.]);
    refused(&mut s, Sections::Loft, "parallel");
    s.doc.set_rotation(b, [0.; 3]);
    s.doc
        .sketch_add(
            b,
            Outline::Circle {
                center: [12., 0.],
                radius: 1.,
            },
        )
        .unwrap();
    refused(&mut s, Sections::Loft, "one closed outline");
    let empty = s.doc.add_sketch(Plane::Xy);
    s.set_input_rows(vec![a, empty]);
    refused(&mut s, Sections::Loft, "one closed outline");
    s.doc.extrude(a, 5.).unwrap();
    s.set_input_rows(vec![b, a]);
    refused(&mut s, Sections::Loft, "not yet used by a feature");
    s.set_input_rows(vec![b, b]);
    refused(&mut s, Sections::Loft, "not yet used by a feature");
}

#[test]
fn section_properties_name_the_live_inputs_show_the_mesh_measure_and_draw_the_owned_sketches() {
    for command in [Sections::Sweep, Sections::Loft] {
        let mut s = State::default();
        let a = circle(&mut s, Plane::Xy, 2.);
        let b = if command == Sections::Loft {
            let b = circle(&mut s, Plane::Xy, 4.);
            s.doc.set_position(b, [0., 0., 15.]);
            b
        } else {
            let b = s.doc.add_sketch(Plane::Yz);
            lines(&mut s, b, [0.; 2], &[[10., 0.]]);
            b
        };
        s.set_input_rows(vec![a, b]);
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s = s;
        app.document_changed(&mut cx);
        press(
            &mut cx,
            &mut app,
            if command == Sections::Loft {
                ids!(loft)
            } else {
                ids!(sweep)
            },
        );
        let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.s.pending_sections.is_some() {
            assert!(
                std::time::Instant::now() < deadline,
                "timed out waiting for {command:?}"
            );
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        let body = app.s.inputs().rows()[0];
        assert!(app.s.sketch_look(a).is_none() && app.s.sketch_look(b).is_none());
        app.s.doc.rename(a, "Rim");
        app.document_changed(&mut cx);
        let text = if command == Sections::Loft {
            "2 sections: Rim, Sketch 2"
        } else {
            "Rim along Sketch 2"
        };
        assert_eq!(app.ui.label(&cx, ids!(size_heading)).text(), text);
        assert_eq!(
            app.ui.text_input(&cx, ids!(name)).text(),
            format!("{command:?} 1")
        );
        assert!(app.ui.label(&cx, ids!(measure)).text().contains("mm3"));
        for path in [ids!(pos_x), ids!(rot_x), ids!(colour_row)] {
            assert!(app.ui.widget(&cx, path).visible());
        }
        assert_eq!(
            app.s
                .tree_rows()
                .iter()
                .map(|r| (r.id, r.depth))
                .collect::<Vec<_>>(),
            [(body, 0), (body, 1), (a, 2), (b, 2)]
        );
        assert!(app.committed_sketches.iter().all(|piece| piece.id != a && piece.id != b));
        app.pick_row(&mut cx, a, false, false);
        assert!(app
            .committed_sketches
            .iter()
            .any(|piece| piece.id == a && !piece.fill_indices.is_empty()));
        if command == Sections::Sweep {
            app.pick_row(&mut cx, b, false, false);
            assert!(app.committed_sketches.iter().all(|piece| piece.id != a));
            assert!(app.committed_sketches.iter().any(|piece| piece.id == b
                && piece.look == solid_viewport::SketchLook::Idle
                && !piece.lines.is_empty()
                && piece.fill_indices.is_empty()));
        }
        app.pick_row(&mut cx, b, false, true);
        assert_eq!(app.s.editor.as_ref().unwrap().id, b);
        assert!(app.s.sketch_look(a).is_none() && app.s.sketch_look(b).is_some());
    }
}

fn press(cx: &mut Cx, app: &mut App, path: &[LiveId]) {
    let uid = app.ui.button(cx, path).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
    app.handle_actions(cx, &actions);
}

#[test]
fn sweep_and_loft_buttons_keep_an_empty_sketch_open_and_report_exhaustion() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    press(&mut cx, &mut app, ids!(sketch_front));
    for path in [ids!(sweep), ids!(loft)] {
        press(&mut cx, &mut app, path);
        assert!(app.ui.label(&cx, ids!(status)).text().contains("no closed outline"));
        assert!(app.s.editor.is_some());
    }
    press(&mut cx, &mut app, ids!(finish_sketch));
    let json = app
        .s
        .doc
        .to_json()
        .replace(r#""next_id": 2"#, r#""next_id": 9223372036854775806"#);
    app.s.doc = Document::from_json(&json).unwrap();
    assert_eq!(app.s.doc.remaining_item_ids(), 0);
    for path in [ids!(sweep), ids!(loft)] {
        press(&mut cx, &mut app, path);
        assert_eq!(
            app.ui.label(&cx, ids!(status)).text(),
            "There are not enough item ids for this edit"
        );
    }
}

fn drawn_section(s: &mut State, plane: Plane, tool: SketchTool, start: [f64; 2], end: [f64; 2]) -> ItemId {
    s.new_sketch(plane);
    let e = s.editor.as_mut().unwrap();
    e.drawing.choose(tool);
    e.drawing.click(start, 0.1);
    let done = e.drawing.click(end, 0.1);
    assert!(e
        .drawing
        .commit(&mut s.doc, e.id, done)
        .to_lowercase()
        .contains("outline"));
    s.finish_sketch();
    s.inputs().rows()[0]
}

fn volume(s: &State, id: ItemId) -> f64 {
    MeshEngine::new()
        .build(&s.doc.solid_of(id).unwrap())
        .unwrap()
        .volume
}

fn near(actual: f64, expected: f64) {
    println!("Demo volume: {actual:.3} mm3 (expected {expected})");
    assert!((actual - expected).abs() < 0.1, "{actual} vs {expected}");
}

#[test]
fn the_v010_demo_builds_the_handle_funnel_and_boss_then_a_driving_path_length_changes_the_handle() {
    let mut s = State::default();
    let rim = drawn_section(&mut s, Plane::Yz, SketchTool::Circle, [0., 0.], [2., 0.]);
    s.new_sketch(Plane::Xy);
    let path = s.inputs().rows()[0];
    let d = &mut s.editor.as_mut().unwrap().drawing;
    d.choose(SketchTool::Path);
    d.click([0., 0.], 0.1);
    d.click([20., 0.], 0.1);
    d.arc();
    d.click([30., 10.], 0.1);
    d.click([26., 2.], 0.1);
    d.click([30., 30.], 0.1);
    let done = d.close();
    assert_eq!(
        d.commit(&mut s.doc, path, done),
        "Path added: 1 horizontal, 1 vertical, 2 tangent, 1 coincident with the origin"
    );
    d.choose(SketchTool::Pick);
    s.pick_sketch_at([30., 10.], 0.1, false);
    assert_eq!(s.doc.sketch_state(path).unwrap().freedom, 3);
    assert_eq!(s.constrain_picked(dimensions::Command::Fix), "Fix added. Sketch 2 has 1 degree of freedom left. Point 4 can still move");
    s.pick_sketch_at([30., 20.], 0.1, false);
    assert_eq!(s.constrain_picked(dimensions::Command::Dimension), "Dimension added. Sketch 2 is fully constrained");
    let [dimensions::Pick::Label(length)] = s.editor.as_ref().unwrap().picked[..] else {
        panic!("expected length")
    };
    assert_eq!(s.finish_sketch(), "Sketch 2: 1 path, no closed outline");
    s.set_input_rows(vec![rim, path]);
    assert_eq!(run(&mut s, Sections::Sweep), "Sweep 1: Sketch 1 along Sketch 2");
    let handle = s.inputs().rows()[0];
    // The exact tube encloses 700.047 mm3. Its 72-gon on the 18-station bend encloses 698.950 mm3.
    near(volume(&s, handle), 698.950);

    let square = drawn_section(&mut s, Plane::Xy, SketchTool::Rectangle, [-10., -10.], [10., 10.]);
    let top = drawn_section(&mut s, Plane::Xy, SketchTool::Circle, [0., 0.], [4., 0.]);
    apply_field(&mut s.doc, top, Field::Position(2), "40");
    s.set_input_rows(vec![top, square]);
    assert_eq!(
        run(&mut s, Sections::Loft),
        "Loft 1: 2 sections: Sketch 3, Sketch 4"
    );
    // The untwisted ruled surface: 7924.215 mm3 between a true circle and the square, a little
    // less for the circle's 72-sided polygon.
    near(volume(&s, s.inputs().rows()[0]), 7922.1);

    drawn_section(&mut s, Plane::Xy, SketchTool::Circle, [0., 0.], [10., 0.]);
    s.make_feature(Feature::Extrude);
    let boss = s.inputs().rows()[0];
    apply_field(&mut s.doc, boss, Field::Size(0), "20");
    apply_field(&mut s.doc, boss, Field::Size(1), "5");
    near(MeshEngine::mesh_only().build(&s.doc.solid_of(boss).unwrap()).unwrap().volume, 5240.3);

    s.set_input_rows(vec![path]);
    s.edit_sketch();
    apply_field(&mut s.doc, path, Field::Dimension(length), "30");
    s.finish_sketch();
    let rebuilt = volume(&s, handle);
    println!("Handle after the path length edit: {rebuilt:.3} mm3");
    assert!(
        (rebuilt - 698.950 - 40. * std::f64::consts::PI).abs() < 0.5,
        "{rebuilt}"
    );
    assert_eq!(s.doc.roots().len(), 3);
}

#[test]
fn a_section_reply_commits_the_focused_name_to_its_rendered_sketch_before_selecting_the_body() {
    for command in [Sections::Sweep, Sections::Loft] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let a = circle(&mut app.s, Plane::Yz, 2.);
        let b = match command {
            Sections::Rib => unreachable!("this test uses only section pairs"),
            Sections::Sweep => {
                let path = app.s.doc.add_sketch(Plane::Xy);
                lines(&mut app.s, path, [0.; 2], &[[20., 0.]]);
                path
            }
            Sections::Loft => {
                let top = circle(&mut app.s, Plane::Yz, 1.);
                app.s.doc.set_position(top, [10., 0., 0.]);
                top
            }
        };
        let base = app.s.doc.add(ShapeKind::Box);
        app.s.accept_body(base, MeshEngine::new().build(&app.s.doc.solid_of(base).unwrap()));
        app.s.set_input_rows(vec![a]);
        app.command(&mut cx, Command::Tool(Tool::Measure));
        app.document_changed(&mut cx);
        let field = app.ui.text_input(&cx, ids!(name));
        field.set_key_focus(&mut cx);
        app.type_into_field(&field, &mut cx, "Base section");
        // Deliver the worker reply with the two inputs selected and the old field still bound.
        app.s.pick_input_row(Some(b), true, false);
        assert_eq!(app.s.start_sections(command), format!("Building {command:?}"));
        for point in [[0.; 3], [3., 4., 0.]] {
            app.measure_click(&mut cx, crate::measurement::Hit { body: base, part: None, point });
        }
        let readout = app.ui.label(&cx, ids!(status)).text();
        assert!(readout.starts_with("Distance 5 mm"));
        let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.s.pending_sections.is_some() {
            assert!(std::time::Instant::now() < deadline);
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        assert_eq!(app.s.doc.item(a).unwrap().name, "Base section");
        let root = app.s.doc.parent_of(a).unwrap();
        assert_eq!(app.s.inputs().rows(), [root]);
        assert_eq!(app.s.doc.item(root).unwrap().name, format!("{command:?} 1"));
        assert!(app.s.measurement.overlay().is_none());
        let status = match command {
            Sections::Rib => unreachable!("this test uses only section pairs"),
            Sections::Sweep => "Sweep 1: Base section along Sketch 2",
            Sections::Loft => "Loft 1: 2 sections: Base section, Sketch 2",
        };
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), status);
    }
}

#[test]
fn finishing_a_sketch_counts_both_its_outlines_and_its_paths() {
    let mut s = State::default();
    s.new_sketch(Plane::Xy);
    let id = s.inputs().rows()[0];
    s.doc.sketch_add(id, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
    lines(&mut s, id, [9., 0.], &[[12., 0.]]);
    assert_eq!(s.finish_sketch(), "Sketch 1: 1 closed outline and 1 path. Extrude makes a body from it");
}


#[test]
fn the_v010_boss_built_from_its_sketch_has_the_exact_frustum_volume() {
    let mut s = State::default();
    drawn_section(&mut s, Plane::Xy, SketchTool::Circle, [0., 0.], [10., 0.]);
    s.make_feature(Feature::Extrude);
    let boss = s.inputs().rows()[0];
    apply_field(&mut s.doc, boss, Field::Size(0), "20");
    apply_field(&mut s.doc, boss, Field::Size(1), "5");
    let mesh = MeshEngine::new().build(&s.doc.solid_of(boss).unwrap()).unwrap();
    let top = 10. - 20. * 5_f64.to_radians().tan();
    let volume = std::f64::consts::PI * 20. * (100. + 10. * top + top * top) / 3.;
    assert!(mesh.exact && (mesh.volume - volume).abs() < 1e-4);
}

#[test]
fn section_commands_refuse_planes_in_either_slot_without_changing_selection() {
    let mut s = State::default();
    let mut plane = || s.doc.add_reference_plane(solid_model::ReferencePlane {
        support: solid_model::PlaneSupport::Base(Plane::Xz),
        offset: 20.,
    }, vec![]).unwrap();
    let a = plane();
    let b = plane();
    let sketch = circle(&mut s, Plane::Xz, 2.);
    for command in [Sections::Loft, Sections::Sweep] {
        for pair in [[a,b], [a,sketch], [sketch,a]] {
            s.set_input_rows(pair.to_vec());
            refused(&mut s, command, "sketch");
        }
    }
    s.set_input_rows(vec![a]);
    for feature in [Feature::Extrude, Feature::Revolve, Feature::Cut] {
        let before = s.doc.to_json();
        assert!(s.make_feature(feature).to_lowercase().contains("sketch"));
        assert_eq!(s.doc.to_json(), before);
        assert_eq!(s.inputs().rows(), [a]);
    }
}

/// smalls1 item 10c: a centreline is said as a centreline, not as a path ("5 closed outlines
/// and 1 path" for the designer's plate, whose one open chain was its centreline).
#[test]
fn finishing_a_sketch_says_a_centreline_as_a_centreline() {
    for (path, centrelines, words) in [
        (false, 1, "Sketch 1: 1 closed outline and 1 centreline. Extrude makes a body from it"),
        (false, 2, "Sketch 1: 1 closed outline and 2 centrelines. Extrude makes a body from it"),
        (true, 1, "Sketch 1: 1 closed outline, 1 path and 1 centreline. Extrude makes a body from it"),
    ] {
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.inputs().rows()[0];
        s.doc.sketch_add(id, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        if path { lines(&mut s, id, [9., 0.], &[[12., 0.]]); }
        for i in 0..centrelines {
            let y = 20. + 10. * f64::from(i);
            s.doc.sketch_add_curve(id, solid_model::LooseCurve::Line {
                a: solid_model::SketchPoint::At([-20., y]), b: solid_model::SketchPoint::At([20., y]) }).unwrap();
        }
        assert_eq!(s.finish_sketch(), words);
    }
}
