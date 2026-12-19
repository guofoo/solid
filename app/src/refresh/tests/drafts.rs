use super::*;
use crate::tests::{temp_place::TempPlace, wait_for_file, widget_tree_without_a_window};
use std::sync::mpsc;

fn field_action(app: &mut App, cx: &mut Cx, key: LiveId, action: TextInputAction) {
    let uid = app.ui.text_input(cx, &[key]).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(uid, action));
    app.handle_actions(cx, &actions);
}

fn enter(app: &mut App, cx: &mut Cx, key: LiveId) {
    let text = app.ui.text_input(cx, &[key]).text();
    field_action(
        app,
        cx,
        key,
        TextInputAction::Returned(text, Default::default()),
    );
}

fn type_in(app: &App, cx: &mut Cx, key: LiveId, text: &str) -> TextInputRef {
    let input = app.ui.text_input(cx, &[key]);
    input.set_key_focus(cx);
    app.type_into_field(&input, cx, text);
    input
}

// Hold the real failed-history response at the UI mailbox. The test chooses
// exactly where it lands relative to typing, Return, and the Save snapshot.
fn take_failed_history(app: &mut App, cx: &mut Cx) -> history::EvaluatedPart {
    let limit = std::time::Instant::now() + worker_failures::GATE_WAIT;
    loop {
        if let Some(rx) = app.s.history.receive.take() {
            let answer = rx
                .recv_timeout(worker_failures::GATE_WAIT)
                .expect("waiting for failed history");
            assert_eq!(answer.document, app.s.doc.revision());
            assert!(answer.history.rows[&CHAMFER].failure.is_some());
            return answer;
        }
        assert!(
            std::time::Instant::now() < limit,
            "waiting for the failed root to request history"
        );
        app.take_built(cx);
        std::thread::yield_now();
    }
}

fn deliver(app: &mut App, answer: history::EvaluatedPart) {
    let (tx, rx) = mpsc::channel();
    tx.send(answer).ok().unwrap();
    app.s.history.receive = Some(rx);
}

fn chamfer_size(doc: &Document) -> f64 {
    let solid_model::Kind::Chamfer { size, .. } = doc.item(CHAMFER).unwrap().kind else {
        panic!("expected Chamfer 1")
    };
    size
}

#[test]
fn failed_history_preserves_the_chamfer_draft_through_return_and_save() {
    for queued in [false, true] {
        let (mut cx, mut app) = opened(BRACKET);
        let folder = TempPlace::new("chamfer-draft");
        let path = folder.join("bracket.solid");
        app.s.path = Some(path.clone());
        app.pick_tree_row(&mut cx, CHAMFER, false, false, false);
        let key = live_id!(param0);
        let field = type_in(&app, &mut cx, key, "15");
        enter(&mut app, &mut cx, key);
        let answer = take_failed_history(&mut app, &mut cx);
        type_in(&app, &mut cx, key, "1");
        field.borrow_mut().unwrap().select_all(&mut cx);
        let selection = field.selection();
        deliver(&mut app, answer);

        if queued {
            // The signal precedes both actions in the backlog.
            app.deferred_input =
                deferred_input::DeferredInput::with_item(deferred_input::After::Replies);
        } else {
            assert_eq!(last(&round(&mut app, &mut cx)).1, ["Chamfer 1 (failed)"]);
            assert_eq!(chamfer_size(&app.s.doc), 15.);
            assert_eq!(
                field.text(),
                "1",
                "history replaced the draft before Return"
            );
            assert_eq!(field.selection().cursor, selection.cursor);
            assert_eq!(field.selection().anchor, selection.anchor);
        }
        enter(&mut app, &mut cx, key);
        app.command(&mut cx, Command::Save);
        if queued {
            assert_eq!(chamfer_size(&app.s.doc), 15.);
            assert!(app.s.file.is_none());
            app.replay_deferred_input(&mut cx);
        }
        wait_for_file(&mut cx, &mut app);
        assert_eq!(chamfer_size(&Document::open(&path).unwrap()), 1.);
        assert_eq!(chamfer_size(&app.s.doc), 1.);
        assert_round(&round(&mut app, &mut cx), &[]);
        assert!(app.s.nested_measures.contains_key(&CHAMFER));
        assert_eq!(field.text(), "1");
    }
}

#[test]
fn committed_chamfer_drops_stale_history_and_escape_restores_the_newest_size() {
    let (mut cx, mut app) = opened(BRACKET);
    app.pick_tree_row(&mut cx, CHAMFER, false, false, false);
    let key = live_id!(param0);
    let size = type_in(&app, &mut cx, key, "15");
    enter(&mut app, &mut cx, key);
    let stale = take_failed_history(&mut app, &mut cx);
    type_in(&app, &mut cx, key, "1");
    enter(&mut app, &mut cx, key);
    assert_ne!(app.s.doc.revision(), stale.document);
    type_in(&app, &mut cx, key, "2+");
    deliver(&mut app, stale);
    assert_round(&round(&mut app, &mut cx), &[]);
    assert_eq!(size.text(), "2+");
    assert_eq!(chamfer_size(&app.s.doc), 1.);
    field_action(&mut app, &mut cx, key, TextInputAction::Escaped);
    assert_eq!(size.text(), "1");
}

#[test]
fn tab_to_name_then_click_another_row_commits_both_fields_to_the_chamfer() {
    let (mut cx, mut app) = opened(BRACKET);
    app.pick_tree_row(&mut cx, CHAMFER, false, false, false);
    type_size(&mut app, &mut cx, CHAMFER, "15");
    let answer = take_failed_history(&mut app, &mut cx);
    let key = live_id!(param0);
    type_in(&app, &mut cx, key, "1");
    deliver(&mut app, answer);
    app.take_built(&mut cx);
    // Tab moves focus and produces the field's blur action.
    let name = app.ui.text_input(&cx, ids!(name));
    name.set_key_focus(&mut cx);
    field_action(&mut app, &mut cx, key, TextInputAction::KeyFocusLost);
    assert_eq!(chamfer_size(&app.s.doc), 1.);
    app.type_into_field(&name, &mut cx, "Finished edge");
    assert_round(&round(&mut app, &mut cx), &[]);
    assert_eq!(name.text(), "Finished edge");
    let uid = name.widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(uid, TextInputAction::KeyFocusLost));
    app.apply_action_batch(
        &mut cx,
        &actions,
        false,
        Some(vec![actions::TreeInput::Pick(CUT, false, false, false)]),
    );
    assert_eq!(app.s.doc.item(CHAMFER).unwrap().name, "Finished edge");
    assert_eq!(app.s.inputs().rows(), [CUT]);
    assert_eq!(name.text(), "Cut 1");
}

#[test]
fn undo_while_typing_preserves_the_draft_and_escape_uses_the_undone_value() {
    let (mut cx, mut app) = opened(BRACKET);
    app.pick_tree_row(&mut cx, CHAMFER, false, false, false);
    type_size(&mut app, &mut cx, CHAMFER, "15");
    let key = live_id!(param0);
    let field = type_in(&app, &mut cx, key, "2+3");
    app.command(&mut cx, Command::Undo);
    assert_eq!(chamfer_size(&app.s.doc), 1.);
    assert_eq!(field.text(), "2+3");
    field_action(&mut app, &mut cx, key, TextInputAction::Escaped);
    assert_eq!(field.text(), "1");
}

#[test]
fn opening_a_file_commits_the_old_names_draft_before_confirming_the_switch() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let old = app.s.doc.add(ShapeKind::Box);
    app.pick(&mut cx, Some(old), false);
    let folder = TempPlace::new("draft-open");
    let path = folder.join("replacement.solid");
    let mut replacement = Document::new();
    let new = replacement.add(ShapeKind::Cylinder);
    assert_eq!(old, new);
    replacement.save(&path).unwrap();
    let name = type_in(&app, &mut cx, live_id!(name), "Original stock");
    app.s.asked = Some(Asked::Open(app.s.doc.revision()));
    app.handle_actions(
        &mut cx,
        &[Box::new(FileDialogAction::FileSelected {
            id: id!(dialog),
            paths: vec![path],
        })],
    );
    assert_eq!(app.s.doc.item(old).unwrap().name, "Original stock");
    assert_eq!(app.s.confirm_discard, Some(Discard::Open));
    app.command(&mut cx, Command::Discard(Discard::Open));
    wait_for_file(&mut cx, &mut app);
    app.pick(&mut cx, Some(new), false);
    assert_eq!(name.text(), "Cylinder 1");
    assert_eq!(app.s.doc.items(), replacement.items());
}

#[test]
fn a_sketch_dimension_being_typed_survives_its_parts_failed_history() {
    let (mut cx, mut app) = opened(BRACKET);
    type_size(&mut app, &mut cx, CHAMFER, "15");
    let answer = take_failed_history(&mut app, &mut cx);
    app.pick(&mut cx, Some(1), false);
    app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
    app.pick_label(&mut cx, 7, false, None);
    let key = app
        .s
        .shown_fields
        .iter()
        .find(|(_, f, _)| *f == Field::Dimension(7))
        .unwrap()
        .0;
    let value = type_in(&app, &mut cx, key, "52");
    deliver(&mut app, answer);
    app.take_built(&mut cx);
    assert_eq!(value.text(), "52");
    assert!(app
        .s
        .doc
        .sketch_constraint_name(1, 7)
        .unwrap()
        .contains("50 mm"));
    enter(&mut app, &mut cx, key);
    assert!(app
        .s
        .doc
        .sketch_constraint_name(1, 7)
        .unwrap()
        .contains("52 mm"));
}

#[test]
fn pattern_count_and_placement_keep_their_drafts_across_refresh() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    let pattern = app
        .s
        .doc
        .pattern(
            body,
            solid_model::PatternKind::Linear {
                axis: solid_model::Axis::X,
                spacing: 45.,
                count: 2,
            },
        )
        .unwrap();
    app.pick(&mut cx, Some(pattern), false);
    assert_eq!(app.ui.label(&cx, ids!(param2_label)).text(), "Count");
    for (key, text) in [
        (live_id!(param2), "4"),
        (live_id!(pos_x), "3.5"),
        (live_id!(rot_y), "35"),
    ] {
        let field = type_in(&app, &mut cx, key, text);
        app.refresh_panels(&mut cx);
        assert_eq!(field.text(), text);
        enter(&mut app, &mut cx, key);
    }
    let item = app.s.doc.item(pattern).unwrap();
    assert!(matches!(
        item.kind,
        solid_model::Kind::Pattern {
            pattern: solid_model::PatternKind::Linear { count: 4, .. },
            ..
        }
    ));
    assert_eq!(item.position[0], 3.5);
    assert_eq!(item.rotation[1], 35.);
}

#[test]
fn a_radial_holes_from_end_and_angle_survive_coordinate_refreshes() {
    use solid_engine::{Engine, MeshHit, MeshPart};
    let (mut cx, mut app) = widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Cylinder);
    app.s.doc.set_shape(
        stock,
        Shape::Cylinder {
            radius: 22.5,
            height: 40.,
        },
    );
    let mesh = MeshEngine::new()
        .build(&app.s.doc.tagged_solid_of(stock).unwrap())
        .unwrap();
    let point = [22.5, 0., 0.];
    let normal = [1., 0., 0.];
    let face = mesh.face_at(point, normal).unwrap();
    let place = mesh
        .cylinder_hole_pick(MeshHit {
            part: MeshPart::Face(face),
            point,
            normal,
        })
        .unwrap()
        .unwrap();
    let hole = app.s.doc.hole_on_cylinder(stock, place, 4.2).unwrap();
    app.s.accept_measure(stock, Ok(mesh));
    app.pick(&mut cx, Some(hole), false);
    for (field, label, value) in [
        (live_id!(param2), live_id!(param2_label), "12"),
        (live_id!(param3), live_id!(param3_label), "39"),
    ] {
        assert_eq!(
            app.ui.label(&cx, &[label]).text(),
            if field == live_id!(param2) {
                "From end"
            } else {
                "Angle"
            }
        );
        let input = type_in(&app, &mut cx, field, value);
        app.queue_missing_hole_fields(&cx);
        app.refresh_panels(&mut cx);
        assert_eq!(input.text(), value);
        enter(&mut app, &mut cx, field);
    }
    let place = app.s.doc.cylinder_hole(hole).unwrap();
    assert_eq!((place.from_end, place.angle), (12., 39.));
}

#[test]
fn a_save_confirmation_refreshes_the_panel_without_taking_the_next_draft() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    app.pick(&mut cx, Some(body), false);
    let folder = TempPlace::new("draft-after-save");
    let path = folder.join("part.solid");
    app.s.path = Some(path.clone());
    app.command(&mut cx, Command::Save);
    let key = live_id!(name);
    let field = type_in(&app, &mut cx, key, "Gusset");
    wait_for_file(&mut cx, &mut app);
    assert_eq!(
        Document::open(&path).unwrap().item(body).unwrap().name,
        "Box 1"
    );
    assert_eq!(app.s.doc.item(body).unwrap().name, "Box 1");
    assert_eq!(field.text(), "Gusset");
    enter(&mut app, &mut cx, key);
    app.command(&mut cx, Command::Save);
    wait_for_file(&mut cx, &mut app);
    assert_eq!(
        Document::open(&path).unwrap().item(body).unwrap().name,
        "Gusset"
    );
}

#[test]
fn changing_the_section_plane_preserves_an_uncommitted_offset() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.toggle_section(&mut cx);
    let key = live_id!(section_offset);
    let field = type_in(&app, &mut cx, key, "2+3");
    app.choose_section_plane(&mut cx, "Top");
    assert_eq!(field.text(), "2+3");
    assert_eq!(app.ui.text_input(&cx, ids!(section_plane)).text(), "Top");
    enter(&mut app, &mut cx, key);
    assert_eq!(field.text(), "5");
}

/// smalls1 item 3a: the Angle field of a Hole on a round face shows the number its sentence
/// says, made by one function: the field read "180" where the sentence read "Angle 0°".
#[test]
fn a_radial_holes_angle_field_and_its_sentence_say_one_number() {
    use solid_engine::{Engine, MeshHit, MeshPart};
    for (point, normal) in [([22.5, 0., 0.], [1., 0., 0.]), ([-22.5, 0., 0.], [-1., 0., 0.]),
        ([0., 0., 22.5], [0., 0., 1.]), ([0., 0., -22.5], [0., 0., -1.]), ([15.909903, 5., 15.909903], [0.707107, 0., 0.707107])] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let stock = app.s.doc.add(ShapeKind::Cylinder);
        app.s.doc.set_shape(stock, Shape::Cylinder { radius: 22.5, height: 40. });
        let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        let face = mesh.face_at(point, normal).unwrap();
        let place = mesh.cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point, normal }).unwrap().unwrap();
        let hole = app.s.doc.hole_on_cylinder(stock, place, 4.2).unwrap();
        app.s.hole_inputs.insert(stock, mesh.clone());
        app.s.accept_measure(stock, Ok(mesh));
        app.pick(&mut cx, Some(hole), false);
        app.refresh_panels(&mut cx);
        assert_eq!(app.ui.label(&cx, ids!(param3_label)).text(), "Angle");
        let field = app.ui.text_input(&cx, ids!(param3)).text();
        let sentence = app.ui.label(&cx, ids!(cylinder_zero_words)).text();
        assert_eq!(sentence.split('°').next(), Some(format!("Angle {field}").as_str()), "{point:?}: field {field:?}, sentence {sentence:?}");
    }
}
