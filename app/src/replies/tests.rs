use super::*;
use crate::tests;
use crate::tests::widget_tree_without_a_window;

#[test]
fn returning_from_revolve_applies_the_angle_field_and_discards_stale_replies() {
    use solid_engine::Outline;
    let (mut cx, mut app) = widget_tree_without_a_window();
    let sketch = app.s.doc.add_sketch(Plane::Yz);
    app.s.doc.sketch_add(sketch, Outline::Rect { center: [5., 6.], size: [2., 4.] }).unwrap();
    // One centreline, on the sketch's vertical axis: Revolve takes it without asking (N-088).
    use solid_model::{LooseCurve, SketchPoint::At};
    let centreline = app.s.doc.sketch_add_curve(sketch, LooseCurve::Line { a: At([0., 0.]), b: At([0., 1.]) }).unwrap();
    app.pick(&mut cx, Some(sketch), false);
    let job = app.s.revolve_job().unwrap();
    let reply = job.build(&mut MeshEngine::new(), &|| false);
    app.s.doc.rename(sketch, "Ring profile");
    assert!(app
        .s
        .finish_revolve(reply)
        .is_none());
    app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Revolve)));
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.inputs().rows() == [sketch] {
        assert!(std::time::Instant::now() < deadline, "the Revolve was not built");
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    let feature = app.s.inputs().rows()[0];
    assert_eq!(app.ui.label(&cx, ids!(param0_label)).text(), "Angle");
    assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "360");
    let bad = apply_field(&mut app.s.doc, feature, Field::Size(0), "361");
    assert!(bad.contains("360"));
    apply_field(&mut app.s.doc, feature, Field::Size(0), "90");
    assert_eq!(app.s.doc.item(feature).unwrap().kind, solid_model::Kind::Revolve { sketch, angle: 90., axis: Some(centreline) });
}

#[cfg(test)]
#[test]
fn mirror_reply_preserves_the_source_name_being_typed() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    app.s.set_input_rows(vec![id]);
    app.document_changed(&mut cx);
    let name = app.ui.text_input(&mut cx, ids!(name));
    name.set_key_focus(&mut cx);
    name.set_text(&mut cx, "Base plate");
    app.command(&mut cx, Command::Pattern(patterns::PatternTool::Mirror));
    app.mirror_chosen(&mut cx, Some(solid_model::Plane3::Yz));
    assert_eq!(app.s.props_item, Some(id));
    name.set_text(&mut cx, "Typed after Mirror");
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.pending_pattern.is_some() {
        assert!(std::time::Instant::now() < deadline, "the Mirror was not built");
        app.take_built(&mut cx);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(app.s.doc.item(id).unwrap().name, "Base plate");
    assert_eq!(app.s.doc.parent_of(id), Some(app.s.inputs().rows()[0]), "Mirror must still complete");
}

#[test]
fn a_feature_reply_waits_for_the_focused_property_to_be_committed() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    app.pick(&mut cx, Some(body), false);
    let name = app.ui.text_input(&cx, ids!(name));
    name.set_key_focus(&mut cx);
    name.set_text(&mut cx, "Base");
    let revision = app.s.doc.revision();
    let command = Command::Pattern(patterns::PatternTool::Mirror);
    assert!(!app.ready_for_reply(&mut cx, command));
    assert_eq!(app.s.doc.revision(), revision);
    assert_eq!(app.s.doc.item(body).unwrap().name, "Box 1");
    assert_eq!(name.text(), "Base");
    let actions = cx.capture_actions(|cx| cx.widget_action(name.widget_uid(),
        TextInputAction::Returned(name.text(), Default::default())));
    app.handle_actions(&mut cx, &actions);
    assert_eq!(app.s.doc.item(body).unwrap().name, "Base");
    assert!(app.waiting_for_field.is_none());
    assert!(app.s.mirror_waiting());
}

/// The review's part with its row: Row 5 cuts 1 of its 2 holes (the other lands in the
/// pocket), at a spacing of 20 typed over 21, so that Undo and Redo have a step.
fn row_over_a_pocket() -> (solid_model::Document, ItemId) {
    use solid_model::{Axis, CombineMode, PatternKind, Shape, ShapeKind};
    let mut doc = solid_model::Document::default();
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 80., height: 20., depth: 40. });
    doc.set_position(block, [0., 10., 0.]);
    let tool = doc.add(ShapeKind::Box);
    doc.rename(tool, "Pocket tool");
    doc.set_shape(tool, Shape::Box { width: 10., height: 8., depth: 10. });
    doc.set_position(tool, [0., 16., 0.]);
    let pocket = doc.combine(CombineMode::Cut, &[block, tool]).unwrap();
    let hole = doc.hole(pocket, 4., Some(5.), solid_engine::FacePick { point: [-20., 20., 0.], normal: [0., 1., 0.] }).unwrap();
    let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 21., count: 2 }).unwrap();
    doc.rename(row, "Row 5");
    assert!(doc.set_pattern(row, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }));
    (doc, row)
}

/// What a build's notice may do to the status that stands (review R's fourth read, finding
/// 3): a receipt that is not a row's (Save, Undo, Redo) is followed by the notice of a build
/// that reports after it, never replaced by it, even when the display has already drawn the
/// revision (the window's "Saved ..." was replaced by "Row 5: 1 of 2 holes cut ...").
#[test]
fn a_notice_follows_the_receipt_of_save_undo_and_redo() {
    let mut wrong = Vec::new();
    for receipt in ["Save", "Undo", "Redo"] {
        let test = std::panic::catch_unwind(|| {
            let (mut cx, mut app) = widget_tree_without_a_window();
            let (doc, row) = row_over_a_pocket();
            app.s.doc = doc;
            let place = crate::tests::temp_place::TempPlace::new("notice-after-receipt");
            app.displayed_revision = app.s.doc.revision();
            match receipt {
                "Save" => {
                    app.save_to(&mut cx, place.join("row.solid"));
                    tests::wait_for_file(&mut cx, &mut app);
                }
                "Undo" => app.undo(&mut cx),
                _ => {
                    app.undo(&mut cx);
                    app.redo(&mut cx);
                }
            }
            let stands = app.ui.label(&cx, ids!(status)).text();
            assert!(stands.starts_with(match receipt { "Save" => "Saved ", other => other }), "{stands}");
            // The display has drawn this revision; its row's measure reports afterwards.
            app.displayed_revision = app.s.doc.revision();
            let result = solid_engine::Engine::build(&mut MeshEngine::new(), &app.s.doc.tagged_solid_of(row).unwrap());
            let failed: Vec<_> = app.s.accept_measure(row, result).into_iter().collect();
            let notice = format!("Row 5: {}", app.s.copies_cut(row).unwrap().1);
            assert!(notice.starts_with("Row 5: 1 of 2 holes cut"), "{notice}");
            // This measure is the round's last answer (the builds the edit asked for are taken as
            // answered): the row's count is new against the last settled state, so it is said
            // when the round settles (N-139).
            app.s.settled_notices.key = None;
            app.s.nested_builds.pending.clear();
            app.s.root_builds.pending.clear();
            app.publish_build_notices(&mut cx, failed);
            let shown = app.ui.label(&cx, ids!(status)).text();
            assert_eq!(shown, refresh::join_status(&[stands, notice]));
        });
        if let Err(e) = test {
            let why = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
            wrong.push(format!("{receipt}: {why}"));
        }
    }
    assert!(wrong.is_empty(), "{} of 3 receipts lost:\n{}", wrong.len(), wrong.join("\n"));
}

/// The settled-receipt invariant runs for every document and at every notice, a file
/// operation in progress included (review R's fourth read, finding 2: it was skipped while one
/// was pending). A notice that reports while Save writes is checked against Save's receipt.
#[test]
fn the_receipt_invariant_runs_while_a_save_is_in_progress() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (doc, row) = row_over_a_pocket();
    app.s.doc = doc;
    let place = crate::tests::temp_place::TempPlace::new("receipt-while-saving");
    app.displayed_revision = app.s.doc.revision();
    let (release, held) = std::sync::mpsc::channel::<()>();
    app.start_file(&mut cx, place.join("row.solid"), crate::FileOperation::Save, move |_| {
        held.recv().map_err(|e| e.to_string())?;
        Err("The test stopped this save.".into())
    });
    assert!(app.s.file.is_some());
    let before = crate::tests::status::receipts_checked();
    let result = solid_engine::Engine::build(&mut MeshEngine::new(), &app.s.doc.tagged_solid_of(row).unwrap());
    let failed: Vec<_> = app.s.accept_measure(row, result).into_iter().collect();
    app.publish_build_notices(&mut cx, failed);
    assert_eq!(crate::tests::status::receipts_checked(), before + 1, "the notice during Save was not checked");
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Saving ...");
    release.send(()).unwrap();
    tests::wait_for_file(&mut cx, &mut app);
}
