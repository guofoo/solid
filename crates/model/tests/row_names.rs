//! Two rows cannot have one name (N-090, finding 8 of the sixth by-hand session).
use solid_engine::FacePick;
use solid_model::{Document, ShapeKind};

fn top() -> FacePick {
    FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }
}

#[test]
fn a_rename_to_another_rows_name_is_refused_in_words_and_changes_nothing() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let hole = doc.hole(stock, 3., None, top()).unwrap();
    let second = doc.hole(hole, 3., None, FacePick { point: [5., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    assert_eq!(doc.item(second).unwrap().name, "Hole 2");
    let revision = doc.revision();
    for taken in ["Hole 1", " Hole 1 ", "Box 1"] {
        let reason = doc.rename_row(second, taken).unwrap_err();
        assert_eq!(reason, format!("Another row is named {}. Each row needs a name of its own. Kept Hole 2", taken.trim()));
    }
    assert_eq!(doc.rename_row(second, "  ").unwrap_err(), "Name cannot be empty. Kept Hole 2");
    assert_eq!(doc.revision(), revision);
    assert_eq!(doc.item(second).unwrap().name, "Hole 2");
    // Its own name, another name, and a name freed by that rename are all fine.
    doc.rename_row(second, "Hole 2").unwrap();
    doc.rename_row(second, "Oil hole").unwrap();
    doc.rename_row(hole, "Hole 2").unwrap();
    assert_eq!(doc.item(hole).unwrap().name, "Hole 2");
    assert!(doc.repeated_names().is_empty());
}

#[test]
fn a_new_feature_never_takes_a_name_that_is_in_use() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let fillet = doc.fillet(stock, 1., vec![]).unwrap();
    // A fillet renamed to the name the next Hole would have had.
    doc.rename_row(fillet, "Hole 1").unwrap();
    let hole = doc.hole(fillet, 3., None, top()).unwrap();
    assert_eq!(doc.item(hole).unwrap().name, "Hole 2");
    doc.rename_row(hole, "Hole 9").unwrap();
    let next = doc.hole(hole, 3., None, FacePick { point: [5., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    assert_eq!(doc.item(next).unwrap().name, "Hole 10");
    let other = doc.add(ShapeKind::Box);
    assert_eq!(doc.item(other).unwrap().name, "Box 2");
    assert!(doc.repeated_names().is_empty(), "{:?}", doc.repeated_names());
}

#[test]
fn an_older_file_with_two_rows_of_one_name_opens_and_names_them() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let hole = doc.hole(stock, 3., None, top()).unwrap();
    let second = doc.hole(hole, 3., None, FacePick { point: [5., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    let sketch = doc.add_sketch_placed(solid_engine::Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    // As a file written before the refusal could hold them.
    doc.rename(second, "Hole 1");
    doc.rename(sketch, "Box 1");
    let text = doc.to_json();
    let opened = Document::from_json(&text).unwrap();
    assert_eq!(opened.repeated_names(), ["Hole 1", "Box 1"]);
    assert!(!opened.is_modified(), "opening says so, and changes nothing");
    assert_eq!(opened.to_json(), text);
}

#[test]
fn every_name_goes_through_one_check_duplicates_headings_and_parts() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    // Duplicate twice, and a Duplicate of a Duplicate.
    let first = doc.duplicate(&[stock])[0];
    let second = doc.duplicate(&[stock])[0];
    let copy_of_copy = doc.duplicate(&[first])[0];
    let name = |doc: &Document, id| doc.item(id).unwrap().name.clone();
    assert_eq!(name(&doc, first), "Box 1 copy");
    assert_eq!(name(&doc, second), "Box 1 copy 2");
    assert_eq!(name(&doc, copy_of_copy), "Box 1 copy copy");
    // A feature cannot take a part's heading, nor a heading a feature's name.
    let heading = doc.part_name(stock).unwrap();
    assert_eq!(heading, "Part 1");
    assert!(doc.rename_row(stock, "Part 1").unwrap_err().starts_with("Another row is named Part 1."));
    assert!(doc.rename_part_row(stock, "Box 1 copy").unwrap_err().starts_with("Another row is named Box 1 copy."));
    assert!(doc.rename_part_row(stock, "Part 2").unwrap_err().starts_with("Another row is named Part 2."));
    doc.rename_part_row(stock, "Base").unwrap();
    assert_eq!(doc.part_name(stock).as_deref(), Some("Base"));
    doc.rename_part_row(stock, " Base ").unwrap();
    // A named part's Duplicate: its heading is a copy's too, through the same check.
    let copy = doc.duplicate(&[stock])[0];
    assert_eq!(doc.part_name(copy).as_deref(), Some("Base copy"));
    let again = doc.duplicate(&[stock])[0];
    assert_eq!(doc.part_name(again).as_deref(), Some("Base copy 2"));
    assert!(doc.repeated_names().is_empty(), "{:?}", doc.repeated_names());
}

#[test]
fn a_default_heading_skips_a_name_a_row_has_and_ends_and_case_are_decided() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let fillet = doc.fillet(stock, 1., vec![]).unwrap();
    doc.rename_row(fillet, "Part 2").unwrap();
    let other = doc.add(ShapeKind::Cylinder);
    assert_eq!(doc.part_name(other).as_deref(), Some("Part 3"), "Part 2 is a row already");
    // Spaces at the ends are taken off; case is kept, so "box 1" is a name of its own.
    assert!(doc.rename_row(fillet, "  Box 1 ").is_err());
    doc.rename_row(fillet, "box 1").unwrap();
    assert!(doc.repeated_names().is_empty());
}

#[test]
fn an_older_file_whose_heading_and_feature_read_the_same_opens_and_names_them() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let fillet = doc.fillet(stock, 1., vec![]).unwrap();
    // As an older file could hold them: the part called Bracket, and its fillet too.
    doc.rename_part(fillet, "Bracket");
    doc.rename(fillet, "Bracket");
    let text = doc.to_json();
    let opened = Document::from_json(&text).unwrap();
    assert_eq!(opened.repeated_names(), ["Bracket"]);
    assert!(!opened.is_modified());
}

/// Every place a row's name or a part's heading comes into being or back into view, from the
/// list in review I3's finding 12: each goes through `name_in_use`.
#[test]
fn every_place_a_name_is_made_or_comes_back_keeps_names_apart() {
    use solid_model::CombineMode;
    let unique = |doc: &Document, place: &str| assert!(doc.repeated_names().is_empty(), "{place}: {:?}", doc.repeated_names());
    // A part's default heading, after the first part's heading was named "Part 2"; and
    // after Undo, Redo and reopen.
    let mut doc = Document::new();
    let first = doc.add(ShapeKind::Box);
    doc.rename_part_row(first, "Part 2").unwrap();
    let second = doc.add(ShapeKind::Cylinder);
    assert_eq!(doc.part_name(second).as_deref(), Some("Part 3"));
    unique(&doc, "a default heading");
    assert!(doc.undo() && doc.redo());
    unique(&doc, "Undo and Redo of a new part");
    unique(&Document::from_json(&doc.to_json()).unwrap(), "reopened");
    // A row made by a command, beside a heading named as that row would be.
    doc.rename_part_row(second, "Box 2").unwrap();
    let third = doc.add(ShapeKind::Box);
    assert_eq!(doc.item(third).unwrap().name, "Box 3");
    unique(&doc, "a new row's name");
    // An operand shown again when its Boolean is removed: the one that comes back is numbered.
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Cylinder);
    doc.rename_part_row(b, "Peg").unwrap();
    let both = doc.combine(CombineMode::Intersect, &[a, b]).unwrap();
    doc.rename_part_row(both, "Peg").unwrap_or_else(|e| panic!("{e}"));
    unique(&doc, "the Boolean");
    doc.delete_features(&[both]).unwrap();
    unique(&doc, "the Boolean removed");
    let notes = doc.take_name_notes();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].starts_with("Peg came back beside another Peg, so it is Peg 2 now"), "{notes:?}");
    assert!(doc.take_name_notes().is_empty(), "said once");
    assert!(doc.undo());
    unique(&doc, "Undo of the removal");
    assert!(doc.redo());
    unique(&doc, "Redo of the removal");
    unique(&Document::from_json(&doc.to_json()).unwrap(), "reopened after the removal");
}
