//! N-415. A real TextInput edits its selection, submits or loses focus.
//! Save goes through the file worker. In particular a Returned action alone
//! cannot tell retyping the shown number from leaving a selection untouched.
use super::*;

mod operations;
use crate::tests::temp_place::TempPlace;
use makepad_widgets::ui_checks::UiCheckTarget;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Leave {
    Return,
    Tab,
    Click,
    Escape,
}

fn deliver(app: &mut App, cx: &mut Cx, widget: &WidgetRef, event: Event) {
    let actions = cx.capture_actions(|cx| match event {
        Event::TextInput(_) => app.handle_event(cx, &event),
        _ => widget.handle_event(cx, &event, &mut Scope::empty()),
    });
    app.handle_actions(cx, &actions);
}

fn focus(app: &mut App, cx: &mut Cx, widget: &WidgetRef, target: &WidgetRef) {
    let prev = cx.keyboard.key_focus();
    target.set_key_focus(cx);
    cx.action(());
    cx.handle_actions();
    let focus = cx.keyboard.key_focus();
    deliver(
        app,
        cx,
        widget,
        Event::KeyFocus(KeyFocusEvent { prev, focus }),
    );
}

pub(crate) fn type_and_leave(
    app: &mut App,
    cx: &mut Cx,
    key: LiveId,
    texts: &[&str],
    leave: Leave,
) {
    let widget = app.ui.widget(cx, &[key]);
    let mut target = UiCheckTarget::new(cx);
    target.draw(cx, &widget, dvec2(170., 32.));
    focus(app, cx, &widget, &widget);
    let input = app.ui.text_input(cx, &[key]);
    assert!(cx.has_key_focus(input.area()));
    if texts.is_empty() && matches!(leave, Leave::Return) {
        input.borrow_mut().unwrap().select_all(cx);
    }
    for &text in texts {
        input.borrow_mut().unwrap().select_all(cx);
        deliver(
            app,
            cx,
            &widget,
            Event::TextInput(TextInputEvent {
                input: text.into(),
                ..Default::default()
            }),
        );
        assert_eq!(input.text(), text);
    }
    if !matches!(leave, Leave::Click) {
        let key_code = match leave {
            Leave::Return => KeyCode::ReturnKey,
            Leave::Escape => KeyCode::Escape,
            Leave::Tab => KeyCode::Tab,
            Leave::Click => unreachable!(),
        };
        deliver(
            app,
            cx,
            &widget,
            Event::KeyDown(KeyEvent {
                key_code,
                ..Default::default()
            }),
        );
    }
    // The focus manager sends the previous owner its loss of focus, also
    // after a Return or Escape. A click transfers directly to the view.
    let next = if matches!(leave, Leave::Tab) {
        ids!(name)
    } else {
        ids!(viewport)
    };
    let other = app.ui.widget(cx, next);
    focus(app, cx, &widget, &other);
}

#[test]
fn what_was_typed_is_what_save_holds() {
    use Leave::*;
    let place = TempPlace::new("field-intent");
    let mut kinds = std::collections::HashSet::new();
    let (mut fields, mut seeds, mut cells) = (0, 0, 0);
    let mut wrong = Vec::new();
    let shapes = shapes();
    for part in [BRACKET, TWOFAIL, FLANGE, SHAFT, ENCLOSURE, shapes.as_str()] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let cx = &mut cx;
        let doc = Document::from_json(part).unwrap();
        for item in doc.items() {
            let id = item.id;
            let kind = match item.shape() {
                Some(shape) => format!("shape {:?}", std::mem::discriminant(shape)),
                None => format!("{:?}", std::mem::discriminant(&item.kind)),
            };
            if !kinds.insert(kind) {
                continue;
            }
            app.s.doc = Document::from_json(part).unwrap();
            app.document_changed(cx);
            super::super::bar_answers::click(&mut app, cx, id, false, false, 1);
            app.refresh_panels(cx);
            for (key, field, display) in app.s.shown_fields.clone() {
                if matches!(field, Field::Name | Field::PartName | Field::ExtrusionEnd)
                    || display.parse::<f64>().is_err()
                {
                    continue;
                }
                fields += 1;
                let (label, unit) = receipt(item, field);
                // An integer and a read-only summary have no fractional seed.
                let values: &[(&str, &str)] = match label {
                    "Points" | "Count" => &[(&display, &display)],
                    _ => &[("2.123456789", "2.123457"), ("0.0000009", "0")],
                };
                for &(stored, shown) in values {
                    let mut seed = Document::from_json(part).unwrap();
                    if matches!(item.shape(), Some(Shape::Torus { .. })) && label == "Radius" {
                        seed.set_shape(
                            id,
                            Shape::Torus {
                                radius: 20.,
                                tube: 0.0000001,
                            },
                        );
                    }
                    if stored != shown {
                        let note = crate::fields::apply_field(&mut seed, id, field, stored);
                        if !seed.to_json().contains(stored) && !seed.to_json().contains("9e-7") {
                            assert_eq!(shown, "0", "{} {label}: {note}", item.name);
                            eprintln!("no subfloor seed for {} {label}: {note}", item.name);
                            continue;
                        }
                    }
                    seeds += 1;
                    let before = seed.save_snapshot().into_document().to_json();
                    let mut corrected = Document::from_json(&before).unwrap();
                    let answer = crate::fields::apply_field(&mut corrected, id, field, shown);
                    let after = corrected.save_snapshot().into_document().to_json();
                    let expected = if label == "Points" {
                        "The holes are at the points of the sketch".to_owned()
                    } else if before == after && stored != shown {
                        assert_eq!(shown, "0", "{} {label}: {answer}", item.name);
                        answer
                    } else {
                        format!("{label} {shown}{unit}")
                    };
                    for (leave, texts, edit) in [
                        (Return, vec!["11", shown], true),
                        (Return, vec![shown], true),
                        (Tab, vec!["11", shown], true),
                        (Tab, vec![shown], true),
                        (Click, vec!["11", shown], true),
                        (Click, vec![shown], true),
                        (Tab, vec![], false),
                        (Return, vec![], false),
                        (Escape, vec!["11"], false),
                    ] {
                        cells += 1;
                        let path = place.join(format!("edit-{cells}.solid"));
                        app.s.disk_version = None;
                        app.s.open_document = None;
                        app.s.path = Some(path.clone());
                        app.s.doc = Document::from_json(&before).unwrap();
                        app.document_changed(cx);
                        app.refresh_panels(cx);
                        assert_eq!(
                            app.ui.text_input(cx, &[key]).text(),
                            shown,
                            "{} {label}",
                            item.name
                        );
                        crate::tests::status::written();
                        type_and_leave(&mut app, cx, key, &texts, leave);
                        let said = crate::tests::status::written();
                        assert!(app.command(cx, Command::Save));
                        crate::tests::wait_for_file(cx, &mut app);
                        let bytes = std::fs::read(&path).unwrap();
                        let right = bytes == if edit { &after } else { &before }.as_bytes();
                        if !right || edit && !said.iter().any(|s| s.starts_with(&expected)) {
                            wrong.push(format!("{} {label} {stored} {texts:?} {leave:?}: file correct={right}, wanted {expected}, got {said:?}", item.name));
                        }
                    }
                }
            }
        }
    }
    eprintln!(
        "field intent: {fields} controls, {seeds} seeds, {cells} exits, {} faults",
        wrong.len()
    );
    assert!(fields >= 128 && seeds >= fields);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
