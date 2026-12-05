use super::*;

pub(super) fn list_labels(app: &App, key: LiveId) -> Vec<String> {
    let Some(id) = app.s.props_item else { return Vec::new() };
    let Some((_, field, shown)) = app.s.shown_fields.iter().find(|(k, _, _)| *k == key) else { return Vec::new() };
    let Some(kind) = field_choices::field_kind(&app.s.doc, id) else { return Vec::new() };
    let Some(choices) = field_choices::Choices::for_field(kind, *field) else { return Vec::new() };
    // Every End, depth rule, kind and Measure as; of a longer list (screw sizes, axes, planes),
    // the first two that differ from what is shown.
    use field_choices::Choices;
    let whole = matches!(choices, Choices::End(_) | Choices::HoleDepth | Choices::HoleKind | Choices::AxisMeasure);
    choices.labels(&app.s.doc, shown).into_iter().take(if whole { 5 } else { 3 }).collect()
}

/// Change the control as its widget does, leaving the focus in the typed row. Answers the
/// value the control took, or None when the document refused it.
pub(super) fn change(app: &mut App, cx: &mut Cx, id: ItemId, control: Control) -> Option<String> {
    let before = app.s.doc.to_json();
    match control {
        Control::List(key, n) => {
            let label = list_labels(app, key).get(n)?.clone();
            app.choose_field_value(cx, id, key, label.clone());
            if app.s.end_face_target() == Some(id) {
                let stock = app.s.doc.extrusion_settings(id).unwrap().stock;
                let hit = app.s.bodies.iter().find_map(|(&body, built)| built.mesh.face_info.iter().enumerate().find_map(|(i, face)| {
                    let normal = face.normal?;
                    let name = built.mesh.face_name(i)?;
                    name.faces.iter().any(|f| std::iter::successors(Some(f.item), |&id| app.s.doc.parent_of(id)).any(|id| id == stock)).then_some(PickedPart {
                        body, part: solid_viewport::Part::Face(i as u32), point: face.middle, normal,
                    })
                })).expect("the stock's named flat face");
                app.accept_pointer_part(cx, hit, false);
            }
            (app.s.doc.to_json() != before).then_some(label)
        }
        Control::Toggle(key) => {
            let check = app.ui.check_box(cx, &[key]);
            let value = !check.active(cx);
            let actions = cx.capture_actions(|cx| cx.widget_action(check.widget_uid(), CheckBoxAction::Change(value)));
            app.handle_actions(cx, &actions);
            (app.s.doc.to_json() != before).then(|| value.to_string())
        }
        Control::OtherEnd => {
            let button = app.ui.button(cx, ids!(cylinder_other_end));
            let actions = cx.capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
            app.handle_actions(cx, &actions);
            round(app, cx);
            (app.s.doc.to_json() != before).then(|| "the other end".to_owned())
        }
    }
}
