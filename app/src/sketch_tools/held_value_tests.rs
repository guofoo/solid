//! N-276. A rejected input carrying work must say so. Every other
//! answer is a complete press, including names and repeated words.
use super::*;
use crate::{
    deferred_input::After,
    fields::{Field, FieldExit},
};
use solid_viewport::{SceneBody, SolidViewportWidgetRefExt, ViewportAction};

#[derive(Debug, Clone, Copy)]
enum Value {
    Field,
    Set,
    Replace,
    Choice,
    Pick,
    Keys,
    Text,
}

fn lost(value: Value, warning: &str) {
    let run = |here| {
        let place = TempPlace::new("held-value");
        let path = place.join("value.solid");
        let (mut cx, mut app, other, _) = background(Case::Boundary(20));
        let part = matches!(value, Value::Pick).then(|| app.s.doc.add(solid_model::ShapeKind::Box));
        let dimension = app
            .s
            .doc
            .sketch_constrain(1, Constraint::Radius(6, 3.))
            .unwrap();
        app.document_changed(&mut cx);
        app.pick_label(&mut cx, dimension.into(), false, None);
        let key = app
            .s
            .shown_fields
            .iter()
            .find(|(_, f, _)| *f == Field::Dimension(dimension))
            .expect("selected radius")
            .0;
        app.s
            .editor
            .as_mut()
            .unwrap()
            .drawing
            .choose(SketchTool::Line);
        draft(&mut app, Finish, false);
        crate::dimension_edit::DRAW_HERE.set(here);
        act(&mut cx, &mut app, Finish, other);
        if here {
            answered(&mut cx, &mut app);
        } else {
            assert_eq!(status(&cx, &app), "Solving sketch");
        }
        // A real answer between the receipt and the rejected value.
        app.pick_tree_row(&mut cx, other, false, false, false);
        if !here {
            match value {
                Value::Field => assert!(app.hold_input(After::Field(
                    1,
                    key,
                    Field::Dimension(dimension),
                    FieldExit::Return("12".into())
                ))),
                Value::Set | Value::Replace => {
                    use a11y_tree::{ActionArg, ActionRequest, Actions, NodeId};
                    let uid = app.ui.text_input(&cx, &[key]).widget_uid();
                    let (action, arg) = match value {
                        Value::Set => (Actions::SET_VALUE, ActionArg::Text("12".into())),
                        _ => (Actions::REPLACE_TEXT, ActionArg::Replace(0, 0, "12".into())),
                    };
                    app.handle_event(
                        &mut cx,
                        &Event::A11yAction(ActionRequest {
                            req: 0,
                            node: NodeId::widget(uid.0),
                            action,
                            arg,
                        }),
                    );
                }
                Value::Choice => assert!(app.hold_input(After::FieldChoice(key))),
                Value::Pick => {
                    let part = part.unwrap();
                    let history = app
                        .s
                        .doc
                        .build_history(part, &mut MeshEngine::new(), &|| false)
                        .unwrap();
                    let mesh =
                        crate::replies::view_mesh(history.rows[&part].mesh.as_ref().unwrap());
                    let view = app.ui.solid_viewport(&cx, ids!(viewport));
                    view.set_scene(
                        &mut cx,
                        vec![SceneBody {
                            id: part,
                            mesh: std::sync::Arc::new(mesh),
                            matrix: Default::default(),
                            color: [0; 3],
                        }],
                    );
                    let actions = cx.capture_actions(|cx| {
                        cx.widget_action(
                            view.widget_uid(),
                            ViewportAction::PickSurface {
                                body: part,
                                point: [0.; 3],
                                cap: None,
                            },
                        )
                    });
                    app.handle_actions(&mut cx, &actions);
                    assert!(app.held_part_picks());
                    view.set_scene(&mut cx, vec![]);
                }
                Value::Text => {
                    app.handle_event(
                        &mut cx,
                        &Event::TextInput(TextInputEvent {
                            input: "30 0".into(),
                            ..Default::default()
                        }),
                    );
                }
                Value::Keys => {
                    for key in [
                        KeyCode::Key3,
                        KeyCode::Key0,
                        KeyCode::Space,
                        KeyCode::Key0,
                        KeyCode::ReturnKey,
                    ] {
                        assert!(app.sketch_key(&mut cx, key, false));
                    }
                }
            }
        }
        crate::dimension_edit::DRAW_HERE.set(false);
        answered(&mut cx, &mut app);
        read(&cx, &app, &path)
    };
    let expected = run(true);
    let actual = run(false);
    assert_eq!(
        actual.words,
        format!(
            "{OPEN}. Sketch 1: 21 paths, no closed outline. {}. {warning}",
            expected.words
        ),
        "{value:?}"
    );
    assert!(actual.editor.is_none());
    assert_eq!(actual.selected_rows, expected.selected_rows);
    assert_eq!(actual.steps, expected.steps);
    assert!(actual.snapshot == expected.snapshot);
}

#[test]
fn hidden_field() {
    lost(
        Value::Field,
        "The edited field is no longer displayed. Select it and enter the value again",
    );
}
#[test]
fn hidden_set_value() {
    lost(
        Value::Set,
        "The edited field changed while solving the sketch. Enter the value again",
    );
}
#[test]
fn hidden_replace_text() {
    lost(
        Value::Replace,
        "The edited field changed while solving the sketch. Enter the value again",
    );
}
#[test]
fn hidden_choice() {
    lost(Value::Choice, "The field is no longer available");
}
#[test]
fn replaced_mesh() {
    lost(
        Value::Pick,
        "The displayed part changed while solving the sketch. Pick it again",
    );
}
#[test]
fn typed_text() {
    lost(Value::Text, "The sketch key no longer applies");
}
#[test]
fn typed_keys() {
    lost(Value::Keys, "The sketch key no longer applies");
}

fn ordered(pair: [Press; 2]) -> String {
    let run = |here| {
        let place = TempPlace::new("held-whole");
        let path = place.join("whole.solid");
        let (mut cx, mut app, other, _) = background(Case::Boundary(20));
        let third = app.s.doc.add_sketch(solid_engine::Plane::Xy);
        assert_eq!((other, third), (2, 3));
        for (id, name) in [(other, "Mk. A plate"), (third, "Rev. A plate")] {
            app.s.doc.rename_row(id, name).unwrap();
        }
        app.document_changed(&mut cx);
        app.s
            .doc
            .sketch_add_path(1, [-60., -20.], &[Segment::Line { to: [-40., -10.] }], &[])
            .unwrap();
        app.document_changed(&mut cx);
        draft(&mut app, Finish, false);
        crate::dimension_edit::DRAW_HERE.set(here);
        let mut words = vec![];
        act(&mut cx, &mut app, Finish, other);
        if here {
            answered(&mut cx, &mut app);
            words.push(status(&cx, &app));
        }
        for press in pair {
            press.send(&mut cx, &mut app, other);
            if here {
                answered(&mut cx, &mut app);
                words.push(status(&cx, &app));
            } else {
                assert_eq!(status(&cx, &app), "Solving sketch");
            }
        }
        crate::dimension_edit::DRAW_HERE.set(false);
        answered(&mut cx, &mut app);
        let mut result = read(&cx, &app, &path);
        if here {
            result.words = crate::refresh::join_status(&words);
        }
        result
    };
    let expected = run(true);
    let actual = run(false);
    eprintln!("{}", expected.words);
    assert_eq!(actual.words, expected.words);
    assert_eq!(actual.selected_rows, expected.selected_rows);
    assert_eq!(actual.steps, expected.steps);
    assert!(actual.editor.is_none() && actual.snapshot == expected.snapshot);
    actual.words
}
#[test]
fn names_are_whole() {
    assert!(ordered([Tree(2), Tree(3)]).ends_with("Selected Mk. A plate. Selected Rev. A plate"));
}
#[test]
fn undo_twice() {
    let words = ordered([Undo, Undo]);
    assert_eq!(words.matches("Undo ").count(), 2);
}
#[test]
fn row_then_undo() {
    let words = ordered([Tree(1), Undo]);
    assert_eq!(words.matches("Selected Sketch 1").count(), 2);
}
