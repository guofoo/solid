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
