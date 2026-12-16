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

/// Expected lead of the receipt for each numeric control reached below.
/// A new control has to say what it reports. The Hole point count is a
/// read-only summary, even though it occupies a numeric text input.
fn receipt(item: &solid_model::Item, field: Field) -> (&'static str, &'static str) {
    use solid_model::Kind;
    match field {
        Field::Position(i) => (["Position X", "Position Y", "Position Z"][i], " mm"),
        Field::Rotation(i) => (["Rotation X", "Rotation Y", "Rotation Z"][i], " degrees"),
        Field::Density => ("Density", " g/cm³"),
        Field::Size(i) => match (&item.kind, i) {
            (Kind::Shape(shape), _) => (shape.params()[i].0, " mm"),
            (Kind::Extrude { .. }, 0) => ("Depth", " mm"),
            (Kind::Extrude { .. }, 1) => ("Draft", " degrees"),
            (Kind::Plane(_), 1) => ("Plane distance", " mm"),
            (Kind::Combine { .. }, 1) => ("Blind depth", " mm"),
            (Kind::Mirror { .. }, 1) => ("Offset", " mm"),
            (Kind::Hole { .. }, 0) => ("Diameter", " mm"),
            (Kind::Hole { .. }, 2) => ("Points", ""),
            (Kind::Fillet { .. }, 0) => ("Radius", " mm"),
            (Kind::Chamfer { .. }, 0) => ("Size", " mm"),
            (Kind::Pattern { .. }, 1) => ("Spacing", " mm"),
            (Kind::Pattern { .. }, 2) => ("Count", ""),
            (Kind::Revolve { .. }, 0) => ("Angle", " degrees"),
            (Kind::Shell { .. } | Kind::Rib { .. }, 0) => ("Thickness", " mm"),
            _ => panic!("map {} parameter {i} to its receipt", item.name),
        },
        _ => panic!("map the numeric field of {} to its receipt", item.name),
    }
}

fn commit(app: &mut App, cx: &mut Cx, key: LiveId, text: &str) -> Vec<String> {
    let input = app.ui.text_input(cx, &[key]);
    input.set_key_focus(cx);
    app.type_into_field(&input, cx, text);
    assert_eq!(input.text(), text);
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
    let mut edits = 0;
    let (mut fields, mut wrong) = (0, Vec::new());
    for part in [BRACKET, TWOFAIL, FLANGE, SHAFT, ENCLOSURE, shapes.as_str()] {
        let (mut cx, mut app) = super::orders::opened_as_saved(part);
        let cx = &mut cx;
        round(&mut app, cx);
        let rows: Vec<ItemId> = app.s.doc.items().iter().map(|i| i.id).collect();
        for id in rows {
            let Some(item) = app.s.doc.item(id) else { continue };
            let kind = match item.shape() {
                Some(shape) => format!("shape {:?}", std::mem::discriminant(shape)),
                None => format!("{:?}", std::mem::discriminant(&item.kind)),
            };
            if !kinds.insert(kind) { continue; }
            let name = item.name.clone();
            super::bar_answers::click(&mut app, cx, id, false, false, 1);
            app.refresh_panels(cx);
            assert_eq!(app.s.properties_row(), Some((id, false)));
            let numeric: Vec<(LiveId, Field)> = app.s.shown_fields.iter()
                .filter(|(_, field, shown)| !matches!(field, Field::Name | Field::PartName | Field::ExtrusionEnd) && shown.parse::<f64>().is_ok())
                .map(|(key, field, _)| (*key, *field)).collect();
            for (key, field) in numeric {
                let shown = |app: &App, cx: &Cx| app.ui.text_input(cx, &[key]).text();
                let old: f64 = shown(&app, cx).parse().unwrap();
                fields += 1;
                let (label, unit) = receipt(app.s.doc.item(id).unwrap(), field);
                // Include a valid edit for a whole count and for a 360° revolve.
                let mut inputs = vec![(old + 0.01234567).to_string(), "-1".into()];
                if label == "Angle" { inputs.insert(0, "359.12345678".into()); }
                if label == "Count" { inputs.insert(0, "4".into()); }
                for typed in inputs {
                    let previous = shown(&app, cx);
                    let said = commit(&mut app, cx, key, &typed);
                    let now = shown(&app, cx);
                    let panel = &app.s.shown_fields.iter().find(|(_, f, _)| *f == field).unwrap().2;
                    let caption = app.s.tree_rows().into_iter().find(|r| r.id == id && !r.heading).unwrap().name;
                    let value: f64 = typed.parse().unwrap();
                    let expected = format!("{value:.6}");
                    let expected = expected.trim_end_matches('0').trim_end_matches('.');
                    let refused = match label {
                        "Points" => true,
                        "Count" => typed != "4",
                        "Angle" => !(0. < value && value <= 360.),
                        "Position X" | "Position Y" | "Position Z" | "Rotation X" | "Rotation Y" |
                        "Rotation Z" | "Offset" | "Spacing" | "Plane distance" | "Draft" => false,
                        _ => value < 0.,
                    };
                    let want = if refused { previous.as_str() } else { expected };
                    let lead = format!("{label} {want}{unit}");
                    let lead = if !refused && label == "Radius" && matches!(app.s.doc.item(id).unwrap().shape(), Some(Shape::Cone { top_radius: 0., .. })) {
                        format!("{lead} (pointed)")
                    } else { lead };
                    let right_words = if label == "Points" {
                        said.iter().any(|s| s.starts_with("The holes are at the points of the sketch. Press Edit points to move them."))
                    } else if refused {
                        let reason = match label {
                            "Angle" => "Angle must be greater than zero and at most 360 degrees".into(),
                            "Count" => "Count must be a whole number from 2 to 200".into(),
                            "Density" => "Density must be greater than zero".into(),
                            "Depth" | "Blind depth" if app.s.doc.item(id).unwrap().shape().is_none() =>
                                "Depth must be positive. Use Reverse Direction to change sides".into(),
                            _ if app.s.doc.item(id).unwrap().shape().is_some() =>
                                format!("{label} cannot be \"{typed}\"; it stays {want}"),
                            _ => "Feature sizes must be greater than zero".into(),
                        };
                        said.iter().any(|s| s == &reason || s.starts_with(&format!("{reason}. ")))
                    } else {
                        said.iter().any(|s| s == &lead || s.starts_with(&format!("{lead}. ")))
                    };
                    // These captions give the name and state, never a length.
                    // Only the pattern repeats a field, the requested count.
                    let right_row = if label == "Count" {
                        caption.ends_with(&format!(" of {want} cut)"))
                    } else {
                        caption == name || caption.starts_with(&format!("{name} ("))
                    };
                    edits += 1;
                    if now != want || panel != want || !right_words || !right_row {
                        wrong.push(format!("{name} {key:?} after {typed}: expected {want} ({label}), field {now}, Properties {panel}, row {caption}, said {said:?}"));
                    }
                }
            }
        }
    }
    eprintln!("[field-numbers] {fields} fields of {} row kinds, {edits} edits, {} wrong", kinds.len(), wrong.len());
    assert!(fields >= 128 && kinds.len() >= 16, "only {fields} number fields reached");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

pub(super) mod intent;
