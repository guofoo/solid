use super::*;

#[test]
fn each_delete_leaves_nothing_for_a_second_delete() {
    use crate::delete_question::DeleteAnswer;
    let mut failures = Vec::new();
    for route in ["Delete", "Shift+Delete", "face menu", "row menu", "only"] {
        let (mut cx, mut app, f) = fixture();
        app.pick_tree_row(&mut cx, f.fillet, false, false, false);
        match route {
            "Delete" | "Shift+Delete" => key(&mut cx, &mut app, KeyCode::Delete, route == "Shift+Delete"),
            "face menu" => app.choose_menu_entry(&mut cx, crate::tree_menu::Target::Part(top_face(&f)), "Delete this feature"),
            "row menu" => app.choose_menu_entry(&mut cx, crate::tree_menu::Target::Row(f.fillet, false), "Delete"),
            "only" => {
                // A dependent names a Boolean tool's surface, so the question has an Only answer.
                let stock = app.s.doc.add(ShapeKind::Box);
                let tool = app.s.doc.add(ShapeKind::Box);
                let cut = app.s.doc.combine(solid_model::CombineMode::Cut, &[stock, tool]).unwrap();
                let fillet = app.s.doc.fillet(cut, 1., vec![]).unwrap();
                let surface = solid_engine::SurfaceName { item: tool, role: "top".into(), curve: None, parents: vec![] };
                app.s.doc.set_pick_names(fillet, vec![Some(solid_engine::PickName::new(vec![surface], "tool face".into()))]);
                app.pick_tree_row(&mut cx, cut, false, false, false);
                key(&mut cx, &mut app, KeyCode::Delete, false);
                assert!(app.s.delete_question.as_ref().unwrap().alone_label().is_some());
            }
            _ => unreachable!(),
        }
        if app.s.delete_question.is_some() {
            app.command(&mut cx, Command::AnswerDelete(if route == "only" { DeleteAnswer::Alone } else { DeleteAnswer::All }));
        }
        let before = saved(&mut app);
        let clear = app.s.selected_value() == Default::default();
        key(&mut cx, &mut app, KeyCode::Delete, false);
        if !clear || saved(&mut app) != before || app.ui.label(&cx, ids!(status)).text() != "Select something to delete" {
            failures.push(route);
        }
    }
    assert!(failures.is_empty(), "second Delete: {failures:?}");
}

#[test]
fn dimension_receipt_names_the_feature_it_opens() {
    let (mut cx, mut app, f) = fixture();
    app.pick_tree_row(&mut cx, f.other, false, false, true);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Box 2: click a dimension to edit it. Escape closes the dimensions");
    agree(&cx, &app).unwrap();
    let expected = agreement::delete_lit(&app.s.doc.to_json(), &[(f.other,false)], End::Delete);
    end(&mut cx, &mut app, End::Delete).unwrap();
    assert_eq!(saved(&mut app), expected);
}

#[test]
fn deleting_an_unused_sketch_names_its_kind() {
    let (mut cx, mut app, f) = fixture();
    app.pick_tree_row(&mut cx, f.points, false, false, false);
    let expected = agreement::delete_lit(&app.s.doc.to_json(), &[(f.points,false)], End::DeletePart);
    end(&mut cx, &mut app, End::DeletePart).unwrap();
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Deleted 1 sketch: Sketch 1");
    assert_eq!(saved(&mut app), expected);
}
