use super::*;

#[test]
fn numbers_show_without_trailing_zeros() {
    assert_eq!(show_number(40.0), "40");
    assert_eq!(show_number(12.5), "12.5");
    assert_eq!(show_number(0.125), "0.125");
    assert_eq!(show_number(-0.0001), "0");
    assert_eq!(show_number(1.0004), "1");
    assert_eq!(show_number(-3.25), "-3.25");
}

#[test]
fn leaving_a_rounded_field_alone_preserves_the_typed_precision_and_history() {
    let mut doc = Document::new();
    let id = doc.add(ShapeKind::Cylinder);
    commit_field(&mut doc, id, Field::Size(0), "15", "12.34567").unwrap();
    let stored = doc.item(id).unwrap().shape().unwrap().params()[0].1;
    let revision = doc.revision();
    assert_eq!(stored, 12.34567);
    let shown = show_number(stored);
    assert!(commit_field(&mut doc, id, Field::Size(0), &shown, &shown).is_none());
    let mut reopened = Document::from_json(&doc.to_json()).unwrap();
    assert!(commit_field(&mut reopened, id, Field::Size(0), &shown, &shown).is_none());
    assert!(!reopened.is_modified());
    assert!(!reopened.can_undo());
    assert_eq!(doc.revision(), revision);
    assert!(doc.undo());
    assert_eq!(doc.item(id).unwrap().shape().unwrap().params()[0].1, 15.0);
}

#[test]
fn property_edits_report_the_name_or_value_and_its_units() {
    let mut doc = Document::new();
    let id = doc.add(ShapeKind::Cylinder);
    for (field, text, message) in [
        (Field::Name, "Pin", "Renamed to Pin"),
        (Field::Size(0), "22,5", "Radius 22.5 mm"),
        (Field::Position(1), "-3", "Position Y -3 mm"),
        (Field::Rotation(2), "90", "Rotation Z 90 degrees"),
    ] {
        assert_eq!(apply_field(&mut doc, id, field, text), message);
    }
}

#[test]
fn return_commits_and_escape_restores_the_field_before_focus_goes_to_the_view() {
    let mut doc = Document::new();
    let id = doc.add(ShapeKind::Cylinder);
    let submit = FieldExit::Return("22.54321".into());
    assert!(submit.focuses_view());
    submit.finish(&mut doc, id, Field::Size(0), "15");
    assert_eq!(doc.item(id).unwrap().shape().unwrap().params()[0].1, 22.54321);
    let revision = doc.revision();
    let shown = show_number(22.54321);
    assert!(FieldExit::Escape.focuses_view());
    assert_eq!(FieldExit::Escape.finish(&mut doc, id, Field::Size(0), &shown).as_deref(), Some("Edit cancelled"));
    let blur = FieldExit::Blur(shown.clone());
    assert!(!blur.focuses_view());
    assert!(blur.finish(&mut doc, id, Field::Size(0), &shown).is_none());
    assert_eq!(doc.revision(), revision);
}
