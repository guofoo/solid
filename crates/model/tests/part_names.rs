use solid_model::{Document, ShapeKind};

#[test]
fn a_part_keeps_its_name_when_wrapped_unwrapped_saved_and_undone() {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    let pin = doc.add(ShapeKind::Cylinder);
    assert_eq!(doc.part_name(plate).as_deref(), Some("Part 1"));
    assert_eq!(doc.part_name(pin).as_deref(), Some("Part 2"));
    assert!(doc.rename_part(plate, "Mount"));
    let round = doc.fillet(plate, 1., vec![]).unwrap();
    assert_eq!(doc.part_name(round).as_deref(), Some("Mount"));
    assert_eq!(doc.part_name(pin).as_deref(), Some("Part 2"));
    let reopened = Document::from_json(&doc.to_json()).unwrap();
    assert_eq!(reopened.part_name(round).as_deref(), Some("Mount"));
    assert!(doc.undo());
    assert_eq!(doc.part_name(plate).as_deref(), Some("Mount"));
    assert!(doc.rename_part(plate, "Part 1"));
    assert!(!doc.to_json().contains("part_name"));
    assert!(doc.undo());
    assert_eq!(doc.part_name(plate).as_deref(), Some("Mount"));
}
