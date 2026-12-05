#[cfg(test)]
#[test]
fn escaping_a_move_or_rotation_restores_every_selected_pose_and_preserves_undo_and_redo() {
    use crate::*;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let a = app.s.doc.add(ShapeKind::Box);
    let b = app.s.doc.add(ShapeKind::Cylinder);
    app.s.doc.set_position(a, [3., 5., 8.]);
    app.s.doc.set_rotation(b, [-35., 8., 90.]);
    app.s.doc.add(ShapeKind::Sphere);
    assert!(app.s.doc.undo());
    for id in [a, b] {
        let recipe = app.s.doc.solid_of(id).unwrap();
        app.s.accept_body(id, solid_engine::Engine::build(&mut MeshEngine::new(), &recipe));
    }
    app.s.set_input_rows(vec![a, b]);
    let original = app.s.doc.items().to_vec();
    let undo = app.s.doc.undo_description();
    let redo = app.s.doc.redo_description();
    for tool in [Tool::Move, Tool::Rotate] {
        app.s.tool = tool;
        app.s.drag_begin();
        if tool == Tool::Move {
            app.drag_move(&mut cx, [10., 2., -3.]);
        } else {
            app.drag_rotate(&mut cx, 2, -45.);
        }
        assert_ne!(app.s.doc.items(), original);
        app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
            key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0.,
        }));
        assert_eq!(app.s.doc.items(), original);
        assert!(app.s.drag.is_none());
        assert_eq!(app.s.doc.undo_description(), undo);
        assert_eq!(app.s.doc.redo_description(), redo);
        assert_eq!(app.s.inputs().rows(), [a, b]);
    }
}
