
// Review E probes: lists left open while the document changes.
#[cfg(test)]
#[test]
fn probe_e_lists_left_open() {
    use solid_model::{PlaneSupport, ReferencePlane, FacePick, ShapeKind};
    use crate::patterns::PatternTool;
    // 1. Mirror waiting; the plane list is open; Undo removes the reference plane; choose it.
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let box_id = app.s.doc.add(ShapeKind::Box);
    let plane = app.s.doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(solid_engine::Plane::Yz), offset: 5. }, vec![]).unwrap();
    app.document_changed(&mut cx);
    app.s.selection = vec![box_id];
    app.command(&mut cx, Command::Pattern(PatternTool::Mirror));
    let entries = mirror_plane_entries(&app.s.doc);
    app.open_mirror_choices(&mut cx, dvec2(10., 10.), entries);
    app.s.doc.undo();
    app.document_changed(&mut cx);
    let menu = app.ui.widget(&cx, ids!(tree_menu)).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(menu, tree_menu::MenuAction::Chosen(0)));
    app.take_menu_command(&mut cx, &actions);
    eprintln!("PROBE list 1: plane exists {} mirror items {} status {:?}", app.s.doc.item(plane).is_some(),
        app.s.doc.items().iter().filter(|i| matches!(i.kind, Kind::Mirror { .. })).count(), app.ui.label(&cx, ids!(status)).text());
    // 2. A field list opened, then a second list opened over it, then the first entry chosen.
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let plate = app.s.doc.add(ShapeKind::Box);
    let hole = app.s.doc.hole(plate, 2., None, FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    app.document_changed(&mut cx);
    app.pick_row(&mut cx, hole, false, false);
    app.open_field_choice(&mut cx, live_id!(param4));
    app.open_field_choice(&mut cx, live_id!(param5));
    let menu = app.ui.widget(&cx, ids!(tree_menu)).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(menu, tree_menu::MenuAction::Chosen(1)));
    app.take_menu_command(&mut cx, &actions);
    let kind = &app.s.doc.item(hole).unwrap().kind;
    eprintln!("PROBE list 2: after the second list, entry 1 chosen: {:?}", kind);
    // 3. Escape with a list open changes nothing.
    let rev = app.s.doc.revision();
    app.open_field_choice(&mut cx, live_id!(param4));
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent { key_code: KeyCode::Escape, ..Default::default() }));
    let actions = cx.capture_actions(|cx| cx.widget_action(menu, tree_menu::MenuAction::Chosen(2)));
    app.take_menu_command(&mut cx, &actions);
    eprintln!("PROBE list 3: after Escape a stale Chosen applied: {}", app.s.doc.revision() != rev);
    assert_eq!(app.s.doc.revision(), rev, "a list dismissed with Escape still applied a choice");
}
