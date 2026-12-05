use super::*;

fn waiting(tool: Tool) -> (Cx, App, Fixture) {
    let (mut cx, mut app, f) = fixture();
    // Linear and Circular start immediately on a preselected body. Open the same picker
    // controller with a row shown to exercise its Properties boundary as well.
    let target = match tool {
        Tool::UsePick => f.points, Tool::Edges => f.fillet,
        Tool::Revolve | Tool::RevolveCut | Tool::Sweep | Tool::Loft => f.profile,
        _ => f.body,
    };
    if matches!(tool, Tool::Fillet | Tool::Chamfer) {
        app.accept_pointer_part(&mut cx, top_face(&f), false);
    } else {
        app.pick_tree_row(&mut cx, target, false, false, false);
    }
    match tool {
        Tool::Linear | Tool::Circular => {
            let kind = if tool == Tool::Linear { PatternTool::Linear } else { PatternTool::Circular };
            app.begin_feature_pick(&mut cx, FeaturePicker::Pattern(kind));
        }
        Tool::Sweep | Tool::Loft => {
            app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
            open(&mut cx, &mut app, tool);
        }
        _ => open(&mut cx, &mut app, tool),
    }
    assert!(app.s.visit.is_some(), "{tool:?} did not open: {}", app.ui.label(&cx, ids!(status)).text());
    (cx, app, f)
}

fn edit_return(cx: &mut Cx, app: &mut App, id: LiveId, value: &str) {
    let field = app.ui.text_input(cx, &[id]);
    field.set_key_focus(cx);
    field.set_text(cx, value);
    let actions = cx.capture_actions(|cx| cx.widget_action(field.widget_uid(),
        TextInputAction::Returned(value.into(), Default::default())));
    app.handle_actions(cx, &actions);
}

#[test]
fn a_properties_return_leaves_each_picker_with_its_selection_and_the_saved_edit() {
    let mut failures = Vec::new();
    let mut cells = 0;
    for from in TOOLS.map(menus::From::Tool).into_iter().chain([menus::From::End]) {
        let (mut cx, mut app) = match from {
            menus::From::Tool(tool) => {
                let (cx, app, _) = waiting(tool);
                (cx, app)
            }
            menus::From::End => { let (cx, app, _) = menus::setup(from, true); (cx, app) }
        };
        let id = app.s.props_item.unwrap();
        let previous = app.s.selected_value();
        let left = app.s.visit_cancellation().expect("waiting tool");
        let mut expected = Document::from_json(&app.s.doc.to_json()).unwrap();
        let (field, value) = if previous.parts().is_empty() {
            expected.rename_row(id, "Edited row").unwrap();
            (live_id!(name), "Edited row")
        } else {
            let index = app.s.shown_fields.iter().find(|(_, f, _)| *f == Field::Size(0)).unwrap().0;
            let shape = expected.item(id).unwrap().shape().unwrap();
            let Shape::Box { height, depth, .. } = *shape else { panic!("the selected face is on a box") };
            expected.set_shape(id, Shape::Box { width: 33., height, depth });
            (index, "33")
        };
        edit_return(&mut cx, &mut app, field, value);
        let status = app.ui.label(&cx, ids!(status)).text();
        if !status.contains(&left) || app.s.visit.is_some() || app.s.selected_value() != previous ||
            saved(&mut app) != expected.to_json().as_bytes() || agree(&cx, &app).is_err() {
            failures.push(format!("{from:?}: {status}, selected {:?}, expected {:?}", app.s.selected_value(), previous));
        }
        cells += 1;
    }
    eprintln!("Properties Return table: {cells} cells");
    assert!(failures.is_empty(), "{} failures: {}", failures.len(), failures.join("\n"));
}
