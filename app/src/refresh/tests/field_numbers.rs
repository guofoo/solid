//! Review AS, ruling 6: a sentence about a field's value says the number as the field shows it,
//! accepted or refused ("Radius cannot be "-1"; it stays 12.346" beside a field reading
//! 12.34567). The cells are generated from the panel's own list of number fields
//! (`shown_fields`) for one row of every kind in the sessions' parts and one shape of every kind
//! (`ShapeKind::ALL`), each committed through the field with Return: first a value the field
//! shows with more than three decimals, then "-1".
use super::*;

const TWOFAIL: &str = include_str!("../../../../docs/notes/2026-12-11/by-hand-13-parts/s4-twofail.solid.unchecked");
const FLANGE: &str = include_str!("../../../../docs/notes/2026-12-11/by-hand-13-parts/b-flange.solid.unchecked");
const SHAFT: &str = include_str!("../../../../docs/notes/2026-12-06/by-hand-11/parts/shaft.solid");
const ENCLOSURE: &str = include_str!("../../../../docs/notes/2026-12-06/by-hand-11/parts/enc.solid");

fn shapes() -> String {
    let mut doc = Document::new();
    for kind in solid_model::ShapeKind::ALL { doc.add(kind); }
    doc.to_json()
}

/// The numbers a status says, as words: "12.346" of "it stays 12.346." and of "(12.346, 0)".
fn numbers(text: &str) -> Vec<String> {
    text.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | '"' | '°'))
        .map(|w| w.trim_end_matches(['.', ':', '?', '!']).to_owned())
        .filter(|w| w.parse::<f64>().is_ok()).collect()
}

fn commit(app: &mut App, cx: &mut Cx, key: LiveId, text: &str) -> Vec<String> {
    let input = app.ui.text_input(cx, &[key]);
    input.set_key_focus(cx);
    input.set_text(cx, text);
    crate::tests::status::written();
    let uid = input.widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(uid, TextInputAction::Returned(text.into(), Default::default())));
    app.handle_actions(cx, &actions);
    round(app, cx);
    app.refresh_panels(cx);
    crate::tests::status::written()
}

#[test]
fn every_number_field_says_its_value_as_it_shows_it_accepted_or_refused() {
    let shapes = shapes();
    let mut kinds = std::collections::HashSet::new();
    let (mut fields, mut wrong) = (0, Vec::new());
    for part in [BRACKET, TWOFAIL, FLANGE, SHAFT, ENCLOSURE, shapes.as_str()] {
        let (mut cx, mut app) = super::orders::opened_as_saved(part);
        let cx = &mut cx;
        round(&mut app, cx);
        let rows: Vec<ItemId> = app.s.doc.items().iter().map(|i| i.id).collect();
        for id in rows {
            let Some(item) = app.s.doc.item(id) else { continue };
            let kind = match item.shape() {
                Some(shape) => format!("{:?}", std::mem::discriminant(shape)),
                None => format!("{:?}", std::mem::discriminant(&item.kind)),
            };
            if !kinds.insert(kind) { continue; }
            let name = item.name.clone();
            app.pick(cx, Some(id), false);
            app.refresh_panels(cx);
            let numeric: Vec<(LiveId, Field)> = app.s.shown_fields.iter()
                .filter(|(_, field, shown)| !matches!(field, Field::Name | Field::PartName | Field::ExtrusionEnd) && shown.parse::<f64>().is_ok())
                .map(|(key, field, _)| (*key, *field)).collect();
            for (key, field) in numeric {
                let shown = |app: &App, cx: &Cx| app.ui.text_input(cx, &[key]).text();
                let old: f64 = shown(&app, cx).parse().unwrap();
                fields += 1;
                for typed in [crate::fields::field_number(old + 0.01234567), "-1".to_owned()] {
                    let said = commit(&mut app, cx, key, &typed);
                    let now = shown(&app, cx);
                    let Ok(value) = now.parse::<f64>() else { continue };
                    let three = crate::fields::show_number(value);
                    for status in &said {
                        let words = numbers(status);
                        // The field's number said in three decimals where the field shows more.
                        if three != now && words.contains(&three) { wrong.push(format!("{name} {key:?} after {typed:?}: field {now}, said {status:?}")); }
                        if status.contains("it stays") && !words.contains(&now) { wrong.push(format!("{name} {key:?} after {typed:?}: field {now}, said {status:?}")); }
                    }
                }
            }
        }
    }
    eprintln!("[field-numbers] {fields} fields of {} row kinds", kinds.len());
    assert!(fields >= 20, "only {fields} number fields reached");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
