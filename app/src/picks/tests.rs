use super::*;
use crate::tests;
use crate::tests::widget_tree_without_a_window;

#[test]
fn move_and_rotate_feedback_use_a_single_space_before_the_value() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.drag_move(&mut cx, [20., 0., 0.]);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Move 20, 0, 0 mm");
    app.drag_rotate(&mut cx, 1, 15.);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Rotate 15 degrees about Y");
}

#[test]
fn selecting_another_row_reports_the_removal_of_an_unfinished_empty_sketch() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    app.command(&mut cx, Command::Sketch(SketchCommand::New(Plane::Yz)));
    let empty = app.s.inputs().rows()[0];
    app.pick_row(&mut cx, body, false, false);
    assert_eq!(app.s.inputs().rows(), [body]);
    assert!(app.s.doc.item(empty).is_none());
    assert!(app.ui.label(&cx, ids!(status)).text().contains("Removed empty Sketch 1"));
}

#[test]
fn a_plain_click_on_an_objects_row_drops_its_picked_parts_and_a_shift_click_keeps_them() {
    use solid_engine::Engine;
    use solid_viewport::Part;
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.set_tool(&mut cx, Tool::Select);
    let body = app.s.doc.add(ShapeKind::Box);
    let other = app.s.doc.add(ShapeKind::Box);
    app.document_changed(&mut cx);
    for id in [body, other] {
        app.s.accept_body(id, MeshEngine::new().build(&app.s.doc.solid_of(id).unwrap()));
    }
    app.document_changed(&mut cx);
    let face = PickedPart { body, part: Part::Face(0), point: [0.; 3], normal: [0., 1., 0.] };
    app.command(&mut cx, Command::Part(Some(face), false));
    assert_eq!(app.s.inputs().parts(), [face]);
    app.command(&mut cx, Command::Pick(Some(other), true));
    assert_eq!((app.s.inputs().parts(), app.s.inputs().rows()), ([face].as_slice(), [body, other].as_slice()));
    app.command(&mut cx, Command::Pick(Some(body), false));
    assert!(app.s.inputs().parts().is_empty());
    assert_eq!(app.s.inputs().rows(), [body]);
}

#[test]
fn undo_and_redo_restore_the_ordered_selection_on_each_side_of_an_edit() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    let a = app.s.inputs().rows()[0];
    app.command(&mut cx, Command::Add(ShapeKind::Cylinder));
    let b = app.s.inputs().rows()[0];
    app.command(&mut cx, Command::Pick(Some(a), true));
    app.command(&mut cx, Command::Delete);
    app.undo(&mut cx);
    assert_eq!(app.s.inputs().rows(), [b, a]);
    app.redo(&mut cx);
    assert!(app.s.inputs().rows().is_empty());
    app.undo(&mut cx);
    app.command(&mut cx, Command::Combine(CombineMode::Union));
    let result = app.s.inputs().rows().to_vec();
    app.command(&mut cx, Command::Pick(None, false));
    app.undo(&mut cx);
    assert_eq!(app.s.inputs().rows(), [b, a]);
    app.redo(&mut cx);
    assert_eq!(app.s.inputs().rows(), result);
}

#[test]
fn undoing_deletion_from_a_part_heading_restores_the_heading_even_when_it_shares_a_feature_id() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    let stock = app.s.inputs().rows()[0];
    let top = app.s.doc.fillet(stock, 1., vec![]).unwrap();
    app.pick_tree_row(&mut cx, top, true, false, false);
    for attempt in 0..2 {
        assert_eq!(app.s.properties_row(), Some((top, true)), "heading on attempt {attempt}");
        app.command(&mut cx, Command::Delete);
        app.command(&mut cx, Command::AnswerDelete(crate::delete_question::DeleteAnswer::All));
        assert!(app.s.doc.items().is_empty());
        if attempt == 0 { app.undo(&mut cx); }
    }
}

#[test]
fn undoing_a_parameter_edit_keeps_the_parent_selected_for_inspection() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.add(&mut cx, ShapeKind::Box);
    let base = app.s.inputs().rows()[0];
    app.add(&mut cx, ShapeKind::Cylinder);
    let cutter = app.s.inputs().rows()[0];
    app.command(&mut cx, Command::Pick(Some(base), false));
    app.command(&mut cx, Command::Pick(Some(cutter), true));
    app.command(&mut cx, Command::Combine(CombineMode::Cut));
    let cut = app.s.inputs().rows().to_vec();
    app.command(&mut cx, Command::Pick(Some(cutter), false));
    app.s.doc.set_position(cutter, [4.; 3]);
    app.document_changed(&mut cx);
    app.command(&mut cx, Command::Pick(Some(cut[0]), false));
    app.undo(&mut cx);
    assert_eq!(app.s.inputs().rows(), cut);
    app.redo(&mut cx);
    assert_eq!(app.s.inputs().rows(), cut);
}

#[cfg(test)]
#[test]
fn undo_and_redo_name_creation_edit_and_deletion() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.add(&mut cx, ShapeKind::Box);
    let id = app.s.inputs().rows()[0];
    app.s.doc.set_position(id, [42., 10., 0.]);
    app.document_changed(&mut cx);
    app.command(&mut cx, Command::Delete);
    for (cmd, note) in [(Command::Undo, "Undo deletion of Box 1"), (Command::Undo, "Undo edit to Box 1"),
        (Command::Undo, "Undo creation of Box 1"), (Command::Redo, "Redo creation of Box 1"),
        (Command::Redo, "Redo edit to Box 1"), (Command::Redo, "Redo deletion of Box 1")] {
        app.command(&mut cx, cmd);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("{note}. {}", app.s.selection_status()));
    }
}
