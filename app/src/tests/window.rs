use super::*;

#[test]
fn back_bottom_and_left_are_available_on_the_standard_view_toolbar() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    for (id, name) in [
        (ids!(view_back), "Back"),
        (ids!(view_bottom), "Bottom"),
        (ids!(view_left), "Left"),
    ] {
        let button = app.ui.button(&cx, id);
        assert_eq!(button.text(), name);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()));
        });
        app.handle_actions(&mut cx, &actions);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("{name} view"));
    }
}

#[test]
fn a_double_click_edits_an_owned_sketch_and_backspace_removes_only_its_picked_outline() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let a = app.s.doc.add_sketch(Plane::Xz);
    let outline = solid_engine::Outline::Circle { center: [6., 4.], radius: 3. };
    app.s.doc.sketch_add(a, outline.clone()).unwrap();
    let feature = app.s.doc.extrude(a, 10.).unwrap();
    app.pick_row(&mut cx, a, false, true);
    assert_eq!(app.s.editor.as_ref().unwrap().drawing.tool, SketchTool::Pick);
    app.drawing_effect(&mut cx, Effect::Pick([9., 4.], 0.5));
    assert!(app.sketch_key(&mut cx, KeyCode::Backspace, false));
    assert!(app.s.doc.profile_of(a).unwrap().outlines.is_empty());
    assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
    assert!(app.s.editor.is_some());
    app.sketch_command(&mut cx, SketchCommand::Finish);
    assert!(app.s.editor.is_none());
    assert!(app.ui.label(&cx, ids!(status)).text().contains("feature needs"));
    assert_eq!(app.s.doc.parent_of(a), Some(feature));
    app.undo(&mut cx);
    assert_eq!(app.s.doc.profile_of(a).unwrap().outlines, [outline]);
}

#[cfg(test)]
#[test]
fn alt_return_closes_the_outline_at_the_free_coordinates() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let s = app.s.inputs().rows()[0];
    let points = [[0.,0.], [10.,4.], [0.2,10.]];
    for p in points {
        app.s.editor.as_mut().unwrap().drawing.place(p, 0.1, sketch_tools::Placement { point: None, free: true });
    }
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
        key_code: KeyCode::ReturnKey, modifiers: KeyModifiers { alt: true, ..Default::default() },
        is_repeat: false, time: 0.,
    }));
    let geometry = app.s.doc.sketch_geometry(s).unwrap();
    assert!(geometry.constraints.is_empty());
    assert_eq!(geometry.points.into_iter().map(|(_, p)| p).collect::<Vec<_>>(), points);
}

#[cfg(test)]
#[test]
fn alt_return_in_the_size_field_completes_a_free_rectangle() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let id = app.s.inputs().rows()[0];
    let drawing = &mut app.s.editor.as_mut().unwrap().drawing;
    drawing.choose(SketchTool::Rectangle);
    drawing.place([0., 0.], 0.1, Default::default());
    let input = app.ui.text_input(&mut cx, ids!(sketch_size));
    let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(),
        TextInputAction::Returned("10x5".into(), KeyModifiers { alt: true, ..Default::default() })));
    app.size_action(&mut cx, &actions);
    let geometry = app.s.doc.sketch_geometry(id).unwrap();
    assert_eq!(geometry.curves.len(), 4);
    use solid_engine::Constraint::*;
    assert_eq!(geometry.constraints, [(1, Fix(5)), (2, Coincident(1, 5)), (3, Length(1, 10.)), (4, Length(2, 5.))]);
}

#[cfg(test)]
#[test]
fn the_section_strip_follows_both_sets_of_toolbar_rows() {
    let (cx, app) = tests::widget_tree_without_a_window();
    let mut rows = Vec::new();
    let body = app.ui.widget(&cx, ids!(body));
    body.children(&mut |id, _| {
        if [id!(feature_bar), id!(operation_bar), id!(sketch_bar), id!(relation_bar), id!(section_bar)].contains(&id) {
            rows.push(id);
        }
    });
    assert_eq!(rows, [id!(feature_bar), id!(operation_bar), id!(sketch_bar), id!(relation_bar), id!(section_bar)]);
}
