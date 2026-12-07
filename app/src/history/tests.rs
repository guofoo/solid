use crate::*;
use solid_engine::{Engine, FacePick, Outline};
use solid_model::{CombineMode, ShapeKind};

fn hole(state: &mut State, stock: ItemId) -> ItemId {
    state
        .doc
        .hole(
            stock,
            3.,
            None,
            FacePick {
                point: [0., 10., 0.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap()
}

#[test]
fn rolling_back_or_forward_changes_only_the_view_and_keeps_other_parts_visible() {
    let mut state = State::default();
    let plate = state.doc.add(ShapeKind::Box);
    let hole = hole(&mut state, plate);
    let top = state.doc.fillet(hole, 1., vec![]).unwrap();
    let other = state.doc.add(ShapeKind::Sphere);
    let before = (
        state.doc.to_json(),
        state.doc.revision(),
        state.doc.undo_description(),
    );
    state.set_input_rows(vec![hole]);
    assert!(state.roll_back().contains("before Hole 1"));
    assert_eq!(state.rollback_body(), Some(plate));
    assert_eq!(
        state
            .displayed_items()
            .iter()
            .map(|i| i.id)
            .collect::<Vec<_>>(),
        [plate, other]
    );
    assert_eq!(state.rolled_rows(), [hole, top].into());
    assert!(
        state
            .tree_rows()
            .iter()
            .find(|r| !r.heading && r.id == top)
            .unwrap()
            .rolled_back
    );
    let requested: Vec<_> = state
        .next_job()
        .unwrap()
        .bodies
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(requested, [plate, other]);
    state.roll_forward();
    assert_eq!(state.inputs().rows(), [top]);
    assert_eq!(
        state
            .displayed_items()
            .iter()
            .map(|i| i.id)
            .collect::<Vec<_>>(),
        [top, other]
    );
    assert_eq!(
        (
            state.doc.to_json(),
            state.doc.revision(),
            state.doc.undo_description()
        ),
        before
    );
}

#[test]
fn changing_parts_removing_the_anchor_or_opening_a_file_ends_rollback() {
    let mut s = State::default();
    let c = s.doc.add(ShapeKind::Cylinder);
    let b = s.doc.add(ShapeKind::Box);
    let h = hole(&mut s, b);
    for end in 0..4 {
        s.set_input_rows(vec![h]);
        s.roll_back();
        assert_eq!(s.rollback_body(), Some(b));
        match end {
            0 => s.set_input_rows(vec![c]),
            1 => {
                assert!(s.doc.undo());
            }
            2 => {
                assert!(s.doc.release(h));
            }
            _ => s.clear_builds(),
        }
        s.retain_visible_selection();
        assert!(s.rollback.is_none());
        if end == 1 {
            assert!(s.doc.redo());
        }
        if end == 2 {
            assert!(s.doc.undo());
        }
    }
}

#[test]
fn a_rolled_back_export_refuses_before_preparation_and_when_an_older_export_is_ready() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let b = app.s.doc.add(ShapeKind::Box);
    let h = hole(&mut app.s, b);
    let mesh = MeshEngine::new()
        .build(&app.s.doc.tagged_solid_of(h).unwrap())
        .unwrap();
    app.s.accept_body(h, Ok(mesh));
    app.s.set_input_rows(vec![h]);
    app.s.prepare_stl().unwrap();
    app.s.roll_back();
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        if let Some(result) = app.s.prepared_stl() {
            assert_eq!(
                result.err().as_deref(),
                Some("Roll forward before exporting")
            );
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    for command in [Command::ExportStl, Command::ExportStep] {
        app.command(&mut cx, command);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Roll forward before exporting");
        assert!(app.s.asked.is_none() && app.s.preparing_stl.is_none());
    }
}

#[test]
fn the_sketch_and_cutter_keep_their_world_placement_under_a_rotated_translated_feature() {
    for additive in [false, true] {
        let mut s = State::default();
        let b = s.doc.add(ShapeKind::Box);
        let h = hole(&mut s, b);
        s.doc.set_position(h, [60., 30., 2.]);
        s.doc.set_rotation(h, [0., 0., 90.]);
        s.set_input_rows(vec![h]);
        s.roll_back();
        let mesh = MeshEngine::new()
            .build(&s.doc.tagged_solid_of(b).unwrap())
            .unwrap();
        let top = mesh
            .face_info
            .iter()
            .position(|f| f.normal == Some([0., 1., 0.]))
            .unwrap() as u32;
        s.accept_body(b, Ok(mesh));
        let at = [-7., 10., 0.];
        s.pick_part(
            Some(PickedPart {
                body: b,
                part: solid_viewport::Part::Face(top),
                point: at,
                normal: [0., 1., 0.],
            }),
            false,
        );
        s.sketch_on_face().unwrap();
        let sk = s.inputs().rows()[0];
        let frame = s.doc.world_matrix(sk);
        let origin = solid_viewport::math::origin(&frame);
        assert!((origin[0] - 50.).abs() < 1e-8);
        s.doc
            .sketch_add(
                sk,
                Outline::Circle {
                    center: [0., 0.],
                    radius: 2.,
                },
            )
            .unwrap();
        s.finish_sketch();
        s.set_input_rows(vec![sk, b]);
        let before = s.doc.items().to_vec();
        let (feature, expected) = if additive {
            (features::Feature::Extrude, "Union 1 made from Extrude 1. Change Depth on the right")
        } else {
            (features::Feature::Cut, "Cut 1 is Blind at 10 mm. Change End or Depth on the right")
        };
        assert_eq!(s.build_extrusion_for_test(feature), expected);
        let result = s.rollback_body().unwrap();
        let inputs = s.doc.inputs_of(result);
        assert_eq!(inputs[0].id, b);
        assert_eq!(s.doc.parent_of(sk), Some(inputs[1].id));
        let after = s.doc.world_matrix(sk);
        for (a, b) in frame.iter().flatten().zip(after.iter().flatten()) {
            assert!((a - b).abs() < 1e-8);
        }
        let mut engine = MeshEngine::new();
        let stock = engine
            .build(&s.doc.tagged_solid_of(b).unwrap())
            .unwrap()
            .volume;
        let changed = engine
            .build(&s.doc.tagged_solid_of(result).unwrap())
            .unwrap()
            .volume;
        let delta = std::f64::consts::PI * 4. * 10.;
        assert!((changed - stock - if additive { delta } else { -delta }).abs() < 1e-5);
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
        assert!(s.doc.redo());
        assert_eq!(s.rollback_body(), Some(result));
        assert!(
            matches!(s.doc.item(result).unwrap().kind,solid_model::Kind::Combine{mode,..}
            if mode==if additive {CombineMode::Union} else {CombineMode::Cut})
        );
    }
}

#[test]
fn a_late_pick_on_the_previous_top_cannot_be_used_on_the_rolled_back_stock() {
    let mut s = State::default();
    let b = s.doc.add(ShapeKind::Box);
    let h = hole(&mut s, b);
    let mut engine = MeshEngine::new();
    for id in [b, h] {
        let mesh = engine.build(&s.doc.tagged_solid_of(id).unwrap()).unwrap();
        s.accept_body(id, Ok(mesh));
    }
    s.set_input_rows(vec![h]);
    s.roll_back();
    assert!(s.pickable_body(h).is_err());
    assert!(s.pickable_body(b).is_ok());
    s.doc.set_visible(h, false);
    s.retain_visible_selection();
    assert!(s.rollback.is_none());
    assert!(s.scene_bodies().is_empty());
}

#[test]
fn a_history_reply_from_before_an_edit_or_a_change_of_view_cannot_restore_an_old_body() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let id = hole(&mut app.s, stock);
    let history = || solid_model::HistoryBuild::default();
    let document = app.s.doc.revision();
    let revision = app.s.root_builds.revision;
    app.s.doc.set_position(id, [3., 0., 0.]);
    let (send, receive) = std::sync::mpsc::channel();
    app.s.history.receive = Some(receive);
    for (document, revision) in [
        (document, revision),
        (app.s.doc.revision(), revision.wrapping_sub(1)),
    ] {
        send.send(history::EvaluatedPart {
            document,
            revision,
            root: id,
            history: history(),
            view: None,
        })
        .unwrap();
    }
    app.take_built(&mut cx);
    assert!(app.s.history.parts.is_empty());
    assert!(!app.s.bodies.contains_key(&id));
}

#[test]
fn a_selected_hole_gets_its_coordinates_when_its_stock_arrives_from_history() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let failed = app
        .s
        .doc
        .hole(
            stock,
            2.,
            None,
            FacePick {
                point: [100., 10., 0.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    let picked = FacePick {
        point: [7., 10., 2.],
        normal: [0., 1., 0.],
    };
    let top = app.s.doc.hole(failed, 3., None, picked).unwrap();
    app.s.set_input_rows(vec![top]);
    app.refresh_panels(&mut cx);
    assert!(app.s.shown_hole_face.is_none());
    let history = app
        .s
        .doc
        .build_history(top, &mut MeshEngine::new(), &|| false)
        .unwrap();
    assert_eq!(history.omitted, [failed].into());
    let view = Some(Arc::new(view_mesh(
        history.rows[&top].mesh.as_ref().unwrap(),
    )));
    let (send, receive) = std::sync::mpsc::channel();
    app.s.history.receive = Some(receive);
    app.s.nested_builds.pending.insert(failed);
    send.send(history::EvaluatedPart {
        revision: app.s.root_builds.revision,
        document: app.s.doc.revision(),
        root: top,
        history,
        view,
    })
    .unwrap();
    app.take_built(&mut cx);
    assert!(
        app.pending_hole_fields.is_some() || app.s.shown_hole_face.is_some(),
        "receiving the recovered stock should wake the selected hole panel"
    );
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.shown_hole_face.is_none() {
        app.take_built(&mut cx);
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    let uv = app.s.shown_hole_face.as_ref().unwrap().coordinates(picked);
    assert!((uv[0].abs() + uv[1].abs() - 9.).abs() < 1e-8);
    assert_eq!(
        app.ui.text_input(&cx, ids!(param2)).text(),
        show_number(uv[0])
    );
    assert_eq!(
        app.ui.text_input(&cx, ids!(param3)).text(),
        show_number(uv[1])
    );
}

#[test]
fn a_boss_added_before_a_hole_follows_the_same_face_after_roll_forward_and_thinning() {
    let mut s = State::default();
    let sketch = s.doc.add_sketch(solid_engine::Plane::Xz);
    s.doc
        .sketch_add(
            sketch,
            Outline::Rect {
                center: [0.; 2],
                size: [60., 40.],
            },
        )
        .unwrap();
    let plate = s.doc.extrude(sketch, 10.).unwrap();
    let bore = s
        .doc
        .hole(
            plate,
            3.,
            None,
            FacePick {
                point: [-15., 10., 0.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    s.set_input_rows(vec![bore]);
    s.roll_back();
    let mut engine = MeshEngine::new();
    let mesh = engine
        .build(&s.doc.tagged_solid_of(plate).unwrap())
        .unwrap();
    let pick = FacePick {
        point: [-15., 10., 0.],
        normal: [0., 1., 0.],
    };
    let entry = mesh
        .face_name(mesh.face_at(pick.point, pick.normal).unwrap() as usize)
        .unwrap();
    let (_, name) = mesh.anchored_hole_entry(entry, pick).unwrap();
    s.doc.set_pick_names(bore, vec![Some(name)]);
    let at = [10., 10., 0.];
    let face = mesh.face_at(at, [0., 1., 0.]).unwrap();
    s.accept_body(plate, Ok(mesh));
    s.pick_part(
        Some(PickedPart {
            body: plate,
            part: solid_viewport::Part::Face(face),
            point: at,
            normal: [0., 1., 0.],
        }),
        false,
    );
    s.sketch_on_face().unwrap();
    let profile = s.inputs().rows()[0];
    assert_eq!(s.doc.sketch_attachment(profile).unwrap().target, plate);
    s.doc
        .sketch_add(
            profile,
            Outline::Circle {
                center: [10., 0.],
                radius: 3.,
            },
        )
        .unwrap();
    s.finish_sketch();
    assert!(s
        .build_extrusion_for_test(features::Feature::Extrude)
        .contains("made from"));
    let boss = s.rollback_body().unwrap();
    s.roll_forward();
    assert_eq!(s.doc.inputs_of(bore)[0].id, boss);
    for thickness in [10., 4.] {
        s.doc.set_extrude(plate, thickness, false);
        let frame = engine
            .build(&s.doc.sketch_plane_query(profile).unwrap())
            .unwrap()
            .sketch_frame
            .unwrap();
        assert!((frame.position[1] - thickness).abs() < 1e-8);
        let body = engine.build(&s.doc.tagged_solid_of(bore).unwrap()).unwrap();
        let expected = 2400. * thickness + std::f64::consts::PI * (90. - 2.25 * thickness);
        assert!((body.volume - expected).abs() < 1e-6, "{}", body.volume);
    }
}

#[test]
fn an_open_base_keeps_the_last_picture_and_leaves_successors_waiting_in_either_history_view() {
    for rolled in [false, true] {
        let mut s = State::default();
        let sketch = s.doc.add_sketch(solid_engine::Plane::Xz);
        s.doc
            .sketch_add(
                sketch,
                Outline::Rect {
                    center: [0.; 2],
                    size: [60., 40.],
                },
            )
            .unwrap();
        s.doc.sketch_add(sketch, Outline::Circle { center: [-12., 0.], radius: 2. }).unwrap();
        let base = s.doc.extrude(sketch, 10.).unwrap();
        let hole = hole(&mut s, base);
        let fillet = s.doc.fillet(hole, 1., vec![[30., 5., 20.]]).unwrap();
        if rolled {
            s.set_input_rows(vec![fillet]);
            s.roll_back();
        }
        let id = s.rollback_body().unwrap_or(fillet);
        let mut engine = MeshEngine::new();
        let job = s.next_job().unwrap();
        let good = engine.build(&job.bodies[0].1).unwrap();
        s.accept_body(id, Ok(good));
        let shown = s.scene_bodies()[0].mesh.clone();
        s.doc.sketch_remove_curve(sketch, 2).unwrap();
        let job = s.next_job().unwrap();
        s.accept_body(id, engine.build(&job.bodies[0].1));
        let result = s.doc.build_history(id, &mut engine, &|| false).unwrap();
        assert!(result.rows[&base]
            .reason()
            .unwrap()
            .contains("no closed outline"));
        assert_eq!(result.rows[&hole].waiting_for, Some(base));
        if !rolled {
            assert_eq!(result.rows[&fillet].waiting_for, Some(base));
        }
        s.install_history(history::EvaluatedPart {
            root: id,
            revision: 0,
            document: s.doc.revision(),
            history: result,
            view: None,
        });
        assert!(!s.bodies[&id].current);
        assert!(Arc::ptr_eq(&shown, &s.scene_bodies()[0].mesh));
        assert!(s.prepare_stl().is_err());
    }
}

fn check_command_before_failed_hole(command: Command, click_face: bool) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let doc = &mut app.s.doc;
    let plate = doc.add(ShapeKind::Box);
    doc.set_position(plate, [0.; 3]);
    let profile = doc.add_sketch(solid_engine::Plane::Xz);
    doc.sketch_add(
        profile,
        Outline::Circle {
            center: [0.; 2],
            radius: 8.,
        },
    )
    .unwrap();
    let tool = doc.extrude(profile, 20.).unwrap();
    let hub = doc.combine(CombineMode::Union, &[plate, tool]).unwrap();
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(hub).unwrap()).unwrap();
    let entry = FacePick {
        point: [0., 20., 0.],
        normal: [0., 1., 0.],
    };
    let name = mesh
        .face_name(mesh.face_at(entry.point, entry.normal).unwrap() as usize)
        .unwrap();
    let (_, anchor) = mesh.anchored_hole_entry(name, entry).unwrap();
    let bore = doc.hole(hub, 4., None, entry).unwrap();
    doc.set_pick_names(bore, vec![Some(anchor)]);
    let last = doc.fillet(bore, 1., vec![[20., 0., 15.]]).unwrap();
    let complete = engine.build(&doc.tagged_solid_of(last).unwrap()).unwrap();
    let side = (0..complete.face_info.len())
        .find(|&i| {
            complete
                .face_name(i)
                .is_some_and(|n| n.faces[0].item == tool && complete.face_info[i].normal.is_none())
        })
        .unwrap();
    let face = PickedPart {
        body: last,
        part: solid_viewport::Part::Face(side as u32),
        point: complete.face_info[side].middle,
        normal: [0.; 3],
    };
    app.s.worker = Some(display_worker());
    app.document_changed(&mut cx);
    app.s.accept_body(last, Ok(complete));
    if click_face {
        app.command(&mut cx, Command::Part(Some(face), false));
    } else {
        app.command(&mut cx, Command::Pick(Some(hub), false));
    }
    app.command(&mut cx, command);
    if matches!(command, Command::Delete) {
        // v0.34: the bore names the hub's face, so Delete asks; the Union alone goes and the bore fails.
        assert_eq!(app.s.delete_question.as_ref().and_then(|p| p.alone_label()), Some("Delete Union 1 only"));
        app.command(&mut cx, Command::AnswerDelete(crate::delete_question::DeleteAnswer::Alone));
    }
    let receipt = if matches!(command, Command::Delete) {
        "Removed Union 1 with its tool Extrude 1"
    } else {
        "Union 1 suppressed"
    };
    assert!(app.ui.label(&cx, ids!(status)).text().starts_with(receipt));
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while !app.s.history.parts.contains_key(&last) {
        app.take_built(&mut cx);
        assert!(std::time::Instant::now() < deadline, "{:?}", app.s.failures);
        std::thread::yield_now();
    }
    let status = app.ui.label(&cx, ids!(status)).text();
    assert!(app.s.history.row(bore).unwrap().reason().is_some());
    assert!(app.s.history.row(last).unwrap().reason().is_none());
    // Union 1 suppressed is not built: the claim says so (status1, review AD finding 2).
    let built = if matches!(command, Command::Delete) { "Every other feature of Part 1 is built" }
        else { "Every other feature of Part 1 that is not suppressed is built" };
    assert!(
        status.starts_with(receipt)
            && status.contains("Hole 1 lost its face and failed")
            && status.contains(&format!("and is left out. {built}")),
        "{status} ({:?})",
        app.s.failures
    );
}

#[test]
fn deleting_the_hubs_face_names_the_removal_before_the_lost_bore() {
    check_command_before_failed_hole(Command::Delete, true);
}

#[test]
fn deleting_the_hubs_row_names_the_removal_before_the_lost_bore() {
    check_command_before_failed_hole(Command::Delete, false);
}

#[test]
fn suppressing_the_hub_names_the_suppression_before_the_lost_bore() {
    check_command_before_failed_hole(Command::Suppress(true), false);
}

#[test]
fn successive_build_reports_replace_the_detail_and_a_new_selection_ends_the_edit_receipt() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    app.build_status(&mut cx, "First build detail".into());
    app.build_status(&mut cx, "Settled build detail".into());
    assert_eq!(
        app.ui.label(&cx, ids!(status)).text(),
        "Added Box 1. Settled build detail"
    );
    // A new command's words are the receipt the report follows (status1, N-137: the receipt
    // lives until the next command writes one).
    app.command(&mut cx, Command::Pick(None, false));
    let words = app.edit_status.as_ref().unwrap().answer.clone();
    app.build_status(&mut cx, "A later report".into());
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), refresh::join_status(&[words.as_str(), "A later report"]));
}

#[test]
fn refreshing_support_frames_keeps_the_lost_sketch_failed_and_its_extrusion_waiting() {
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    s.doc.set_position(stock, [0.; 3]);
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face = mesh.face_at([0., 10., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = s.doc.add_sketch(plane);
    s.doc.attach_sketch(sketch, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    s.doc.sketch_add(sketch, Outline::Circle { center: [0.; 2], radius: 3. }).unwrap();
    let (boss, tool) = s.doc.extrude_on_body(CombineMode::Union, stock, sketch, 8.).unwrap();
    let trim = s.doc.add_sketch_placed(plane, [0., 7., 0.], [0.; 3]).unwrap();
    s.doc.sketch_add(trim, Outline::Rect { center: [0.; 2], size: [80., 60.] }).unwrap();
    let slab = s.doc.extrude(trim, 5.).unwrap();
    s.doc.combine_on_face(CombineMode::Cut, stock, slab).unwrap();
    s.nested_job().unwrap();
    let history = s.doc.build_history(boss, &mut engine, &|| false).unwrap();
    assert_eq!(history.rows[&tool].waiting_for, Some(sketch));
    let view = Some(Arc::new(crate::view_mesh(history.rows[&boss].mesh.as_ref().unwrap())));
    s.install_history(history::EvaluatedPart {
        root: boss, revision: 1, document: s.doc.revision(), history, view,
    });
    s.nested_job().unwrap();
    let rows = s.tree_rows();
    assert_eq!(rows.iter().find(|r| r.id == sketch).unwrap().name, "Sketch 1 (failed)");
    assert_eq!(rows.iter().find(|r| r.id == tool).unwrap().name, "Extrude 1 (waiting for Sketch 1)");
}

#[test]
fn the_part_heading_precedes_its_flat_history_and_the_bar_precedes_the_anchor() {
    let mut s = State::default();
    let base = s.doc.add(ShapeKind::Box);
    let tool = s.doc.add(ShapeKind::Cylinder);
    let cut = s.doc.combine(CombineMode::Cut, &[base, tool]).unwrap();
    let bore = hole(&mut s, cut);
    s.set_input_rows(vec![bore]);
    s.roll_back();
    let rows=s.tree_rows();
    assert_eq!(rows.iter().filter(|r| r.bar).map(|r| r.id).collect::<Vec<_>>(), [bore]);
    assert_eq!(rows.iter().map(|r|(r.name.as_str(),r.depth)).collect::<Vec<_>>(),
        [("Part 1",0),("Box 1",1),("Cut 1",1),("Cylinder 1",2),("Hole 1 (rolled back)",1)]);
}

#[test]
fn extrude_cut_wraps_the_moved_stock_that_is_shown_while_rolled_back() {
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    let later = hole(&mut s, stock);
    let pose = ([37., -12., 25.], [13., 22., -31.]);
    s.doc.set_position(later, pose.0);
    s.doc.set_rotation(later, pose.1);
    s.set_input_rows(vec![later]);
    s.roll_back();
    assert_eq!(s.rollback_body(), Some(stock));
    let (origin, axes) = solid_engine::compose_placements(pose, ([0., 0., 15.], [0.; 3]));
    let profile = s.doc.add_sketch_placed(Plane::Xy, origin, axes).unwrap();
    s.doc.try_sketch_add(profile, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
    s.rollback_sketches.push(profile);
    s.set_input_rows(vec![stock, profile]);
    let before = s.doc.items().to_vec();
    let note = s.build_cut_for_test();
    assert!(note.starts_with("Cut 1 is Blind at 10 mm."), "{note}");
    let cut = s.inputs().rows()[0];
    assert_eq!(s.rollback_body(), Some(cut));
    assert_eq!(s.doc.parent_of(cut), Some(later));

    let mut engine = MeshEngine::new();
    let cut_mesh = engine.build(&s.displayed_solid(cut, true).unwrap()).unwrap();
    assert!(cut_mesh.exact);
    assert!((cut_mesh.volume - (24000. - 40. * std::f64::consts::PI)).abs() < 1e-4);
    s.roll_forward();
    assert_eq!(s.inputs().rows(), [later]);
    let final_mesh = engine.build(&s.displayed_solid(later, true).unwrap()).unwrap();
    assert!(final_mesh.exact);
    assert!((final_mesh.volume - (24000. - 85. * std::f64::consts::PI)).abs() < 1e-4);
    assert!(s.doc.undo());
    assert_eq!(s.doc.items(), before);
    assert!(s.doc.redo());
    assert_eq!(s.doc.parent_of(cut), Some(later));
}

#[test]
fn an_offset_datum_history_request_delivers_the_selected_fillets_result() {
    let mut s = State::default();
    let datum = s.doc.add_reference_plane(solid_model::ReferencePlane {
        support: solid_model::PlaneSupport::Base(Plane::Xz), offset: 20.,
    }, vec![]).unwrap();
    let sk = s.doc.add_sketch_on_plane(datum).unwrap();
    s.doc.sketch_add(sk, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
    let body = s.doc.extrude(sk, 10.).unwrap();
    let hole = hole(&mut s, body);
    s.doc.set_hole_pick(hole, FacePick { point: [1000., 30., 0.], normal: [0., 1., 0.] });
    let fillet = s.doc.fillet(hole, 1., vec![]).unwrap();
    s.set_input_rows(vec![fillet]);
    let job = s.next_job().unwrap();
    s.accept_body(fillet, MeshEngine::new().build(&job.bodies[0].1));
    s.request_failed_previews().unwrap();
    let answer = s.history.receive.as_ref().unwrap().recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
    s.install_history(answer);
    assert!(s.history.has_body(fillet));
    assert!(s.failure_text(fillet).is_none());
}

#[test]
fn rolled_back_booleans_insert_at_the_shown_stock_and_keep_the_tool_in_place() {
    for (mode, expected) in [(CombineMode::Union, 36000.), (CombineMode::Cut, 12000.), (CombineMode::Intersect, 12000.)] {
        let mut s = State::default();
        let stock = s.doc.add(ShapeKind::Box);
        s.doc.set_position(stock, [0.; 3]);
        let old_tool = s.doc.add(ShapeKind::Cylinder);
        let later = s.doc.combine(CombineMode::Cut, &[stock, old_tool]).unwrap();
        let pose = ([70., 30., 10.], [0., 90., 0.]);
        s.doc.set_position(later, pose.0);
        s.doc.set_rotation(later, pose.1);
        let tool = s.doc.add(ShapeKind::Box);
        let world = solid_engine::compose_placements(pose, ([20., 0., 0.], [0.; 3]));
        s.doc.set_position(tool, world.0);
        s.doc.set_rotation(tool, world.1);
        let before = s.doc.items().to_vec();
        s.set_input_rows(vec![later]);
        s.roll_back();
        s.pick_input_row(Some(tool), true, false);
        s.retain_visible_selection();
        let message = s.combine_selected(mode);
        let result = s.inputs().rows()[0];
        assert_eq!(s.rollback_body(), Some(result), "{message}");
        assert_eq!(s.doc.inputs_of(result).iter().map(|i| i.id).collect::<Vec<_>>(), [stock, tool]);
        assert_eq!(s.doc.inputs_of(later)[1].id, old_tool);
        let mesh = MeshEngine::new().build(&s.displayed_solid(result, true).unwrap()).unwrap();
        assert!((mesh.volume - expected).abs() < 1e-5, "{mode:?}: {}", mesh.volume);
        assert!(s.prepare_stl().is_err());
        let saved = Document::from_json(&s.doc.to_json()).unwrap();
        assert_eq!(saved.items(), s.doc.items());
        s.roll_forward();
        assert_eq!(s.inputs().rows(), [later]);
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
        assert!(s.doc.redo());
        assert_eq!(s.doc.items(), saved.items());
    }
}

#[test]
fn rollback_excludes_a_cuts_tool_and_the_tools_of_its_successors_from_measurement() {
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    let tool = s.doc.add(ShapeKind::Cylinder);
    let cut = s.doc.combine(CombineMode::Cut, &[stock, tool]).unwrap();
    let next_tool = s.doc.add(ShapeKind::Box);
    let round = s.doc.fillet(next_tool, 1., vec![]).unwrap();
    let later = s.doc.combine(CombineMode::Union, &[cut, round]).unwrap();
    let separate = s.doc.add(ShapeKind::Sphere);
    let mut engine = MeshEngine::new();
    for id in [tool, round, next_tool] {
        let mesh = engine.build(&s.doc.solid_of(id).unwrap()).unwrap();
        s.cache_measure(id, &mesh);
    }
    s.set_input_rows(vec![cut]);
    s.roll_back();
    for excluded in [tool, cut, later, round, next_tool] {
        s.set_input_rows(vec![excluded]);
        s.retain_visible_selection();
        let item = s.doc.item(excluded).unwrap();
        assert_eq!(s.measure(item), super::ROLLED_MEASURE, "{}", item.name);
        assert!(s.body_mass(item).is_none() && s.mass_note(item).is_none());
        assert!(s.tree_rows().iter().find(|r| !r.heading && r.id == excluded).unwrap().rolled_back);
    }
    // The live part heading and its excluded last feature share an item id.
    assert!(!s.tree_rows().iter().find(|r| r.heading && r.id == later).unwrap().rolled_back);
    assert_eq!(s.rolled_rows(), [tool, cut, later, round, next_tool].into());
    assert!(!s.rolled_rows().contains(&separate));
    assert!(!s.rolled_rows().contains(&stock));
    s.roll_forward();
    assert!(s.rolled_rows().is_empty());
    assert_ne!(s.measure(s.doc.item(tool).unwrap()), super::ROLLED_MEASURE);
}

#[test]
fn the_panel_has_no_fields_for_a_rolled_back_tool() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let tool = app.s.doc.add(ShapeKind::Cylinder);
    let cut = app.s.doc.combine(CombineMode::Cut, &[stock, tool]).unwrap();
    app.s.set_input_rows(vec![cut]);
    app.s.roll_back();
    app.pick_row(&mut cx, tool, false, false);
    assert_eq!(app.s.props_item, Some(tool));
    assert!(app.s.shown_fields.is_empty());
    assert_eq!(app.ui.label(&cx, ids!(selection_note)).text(), super::ROLLED_MEASURE);
    app.s.roll_forward();
    app.pick_row(&mut cx, tool, false, false);
    assert_eq!(app.s.props_item, Some(tool));
}

#[test]
fn selecting_an_excluded_tool_requests_no_geometry() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let tool = app.s.doc.add(ShapeKind::Cylinder);
    let cut = app.s.doc.combine(CombineMode::Cut, &[stock, tool]).unwrap();
    app.s.set_input_rows(vec![cut]);
    app.s.roll_back();
    app.document_changed(&mut cx);
    assert!(!app.s.nested_builds.requested.contains(&tool));
    // A cold submission cache makes a replan observable even for identical geometry.
    app.s.root_builds.clear();
    app.s.nested_builds.clear();
    let revisions = (app.s.root_builds.revision, app.s.nested_builds.revision);
    app.pick_row(&mut cx, tool, false, false);
    assert_eq!(app.s.inputs().rows(), [tool]);
    assert_eq!(app.s.rollback, Some(cut));
    assert_eq!(app.ui.label(&cx, ids!(selection_note)).text(), super::ROLLED_MEASURE);
    assert!(!app.s.nested_builds.requested.contains(&tool));
    assert!(app.s.root_builds.submitted.is_none() && app.s.nested_builds.submitted.is_none());
    assert_eq!((app.s.root_builds.revision, app.s.nested_builds.revision), revisions);

    app.s.roll_forward();
    app.document_changed(&mut cx);
    app.pick_row(&mut cx, tool, false, false);
    assert!(app.s.nested_builds.requested.contains(&tool));
}

#[test]
fn selecting_a_part_heading_and_another_parts_feature_deletes_each_at_its_own_scope() {
    let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
    let plate=app.s.doc.add(ShapeKind::Box);
    let blend=app.s.doc.fillet(plate,1.,vec![]).unwrap();
    let pin=app.s.doc.add(ShapeKind::Cylinder);
    let round=app.s.doc.chamfer(pin,1.,vec![]).unwrap();
    let before=app.s.doc.items().to_vec();
    app.pick_tree_row(&mut cx,blend,true,false,false);
    app.pick_tree_row(&mut cx,round,false,true,false);
    let rows=app.s.tree_rows();
    assert!(rows.iter().any(|r|r.id==blend && r.selected && r.heading));
    assert!(rows.iter().any(|r|r.id==round && r.selected && !r.heading));
    app.command(&mut cx, Command::Delete);
    app.command(&mut cx, Command::AnswerDelete(crate::delete_question::DeleteAnswer::All));
    assert_eq!(app.s.doc.items().iter().map(|i|i.id).collect::<Vec<_>>(),[pin]);
    assert!(app.s.doc.undo());
    assert_eq!(app.s.doc.items(),before);
}

#[test]
fn imported_stock_is_a_heading_without_a_feature_and_a_later_fillet_is_its_first_row() {
    let (doc, _) = solid_model::Document::from_step(include_str!("../../../crates/engine/tests/step_fixtures/inch-tetrahedron.stp")).unwrap();
    let stock = doc.roots()[0].id;
    let mut s = State::with_document(doc);
    let rows = s.tree_rows();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].heading);
    assert_eq!(rows[0].name, s.doc.item(stock).unwrap().name);
    let round = s.doc.fillet(stock, 1., vec![]).unwrap();
    let rows = s.tree_rows();
    assert_eq!(rows.iter().map(|r| (r.id, r.depth)).collect::<Vec<_>>(), [(round, 0), (round, 1)]);
    assert_eq!(rows[0].name, s.doc.item(stock).unwrap().name);
}
