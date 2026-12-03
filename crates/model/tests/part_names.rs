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

#[test]
fn a_cut_with_an_older_tool_keeps_the_later_stocks_heading_and_the_other_parts_name() {
    let mut doc = Document::new();
    let tool = doc.add(ShapeKind::Cylinder);
    let plate = doc.add(ShapeKind::Box);
    let other = doc.add(ShapeKind::Sphere);
    let cut = doc.combine(solid_model::CombineMode::Cut, &[plate, tool]).unwrap();
    assert_eq!(doc.part_name(cut).as_deref(), Some("Part 2"));
    assert_eq!(doc.part_name(other).as_deref(), Some("Part 3"));
    let pin = doc.add(ShapeKind::Cylinder);
    let names = doc.part_names();
    assert_eq!(names.values().collect::<std::collections::HashSet<_>>().len(), 3);
    assert_eq!(Document::from_json(&doc.to_json()).unwrap().part_names(), names);
    assert!(doc.undo());
    assert!(doc.item(pin).is_none());
    assert!(doc.undo());
    assert_eq!(doc.part_name(tool).as_deref(), Some("Part 1"));
}

#[test]
fn deleting_a_sibling_keeps_the_survivors_heading_and_an_equivalent_default_needs_no_file_field() {
    let mut doc = Document::new();
    let left = doc.add(ShapeKind::Box);
    let right = doc.add(ShapeKind::Sphere);
    doc.remove(&[left]);
    assert_eq!(doc.part_name(right).as_deref(), Some("Part 2"));
    assert_eq!(
        Document::from_json(&doc.to_json()).unwrap().part_name(right),
        doc.part_name(right)
    );
    assert!(doc.rename_part(right, "Part 1"));
    assert!(!doc.to_json().contains("part_name"));
}

#[test]
fn duplicating_a_named_part_gives_its_copy_an_independent_heading() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let round = doc.fillet(stock, 1., vec![]).unwrap();
    doc.rename_part(round, "Mount");
    let copy = doc.duplicate(&[round])[0];
    assert_eq!(doc.part_name(copy).as_deref(), Some("Mount copy"));
    doc.rename_part(copy, "Cover");
    assert_eq!(doc.part_name(round).as_deref(), Some("Mount"));
}

#[test]
fn an_older_files_body_order_assigns_its_headings_even_when_the_ids_are_unordered() {
    let mut doc = Document::new();
    let first = doc.add(ShapeKind::Cylinder);
    let second = doc.add(ShapeKind::Box);
    let file = doc.to_json().replace(&format!("\"id\": {first},"), "\"id\": 99,");
    let opened = Document::from_json(&file).unwrap();
    assert_eq!(opened.part_headings(), vec![(99, "Part 1".into()), (second, "Part 2".into())]);
}

#[test]
fn only_a_part_named_by_a_person_has_a_name_of_its_own() {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    let pin = doc.add(ShapeKind::Cylinder);
    assert_eq!(doc.part_own_name(plate), None);
    assert!(doc.rename_part(plate, "Mount"));
    let round = doc.fillet(plate, 1., vec![]).unwrap();
    assert_eq!(doc.part_own_name(round).as_deref(), Some("Mount"));
    assert_eq!(doc.part_own_name(pin), None);
    // A name typed equal to the default heading is the default again.
    assert!(doc.rename_part(round, "Part 1"));
    assert_eq!(doc.part_own_name(round), None);
    // Only a part's root answers.
    assert!(doc.rename_part(round, "Mount"));
    assert_eq!(doc.part_own_name(plate), None);
}
