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
    state.selection = vec![hole];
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
            .find(|r| r.id == top)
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
    assert_eq!(state.selection, [top]);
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
        s.selection = vec![h];
        s.roll_back();
        assert_eq!(s.rollback_body(), Some(b));
        match end {
            0 => s.selection = vec![c],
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
    app.s.selection = vec![h];
    app.s.prepare_stl().unwrap();
    app.s.roll_back();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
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
    app.command(&mut cx, Command::ExportStl);
    assert_eq!(
        app.ui.label(&cx, ids!(status)).text(),
        "Roll forward before exporting"
    );
    assert!(app.s.asked.is_none() && app.s.preparing_stl.is_none());
}

#[test]
fn the_sketch_and_cutter_keep_their_world_placement_under_a_rotated_translated_feature() {
    for additive in [false, true] {
        let mut s = State::default();
        let b = s.doc.add(ShapeKind::Box);
        let h = hole(&mut s, b);
        s.doc.set_position(h, [60., 30., 2.]);
        s.doc.set_rotation(h, [0., 0., 90.]);
        s.selection = vec![h];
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
        let sk = s.selection[0];
        let frame = features::world_matrix(&s.doc, sk);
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
        s.selection = vec![sk, b];
        let before = s.doc.items().to_vec();
        let message = if additive {
            s.make_feature(features::Feature::Extrude)
        } else {
            s.build_cut_for_test()
        };
        assert!(message.contains("made from"), "{message}");
        let result = s.rollback_body().unwrap();
        let inputs = s.doc.inputs_of(result);
        assert_eq!(inputs[0].id, b);
        assert_eq!(s.doc.parent_of(sk), Some(inputs[1].id));
        let after = features::world_matrix(&s.doc, sk);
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
    s.selection = vec![h];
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
    app.s.selection = vec![top];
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
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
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
