//! `Document::take_sketch_edit` (N-156, review Z finding 2): an edit made on a copy is taken only
//! by the document the copy was cut from, as that document stood when it was cut. A stale copy
//! (the document changed since, by an edit, Undo or Redo) or another document's copy is refused
//! and changes nothing; the copy of the document as it stands is taken, and leaves the same file
//! as the edit made on the document itself.
use solid_engine::{Outline, Plane, Segment};
use solid_model::{Document, DrawRelation, ItemId, LooseCurve, SketchPoint::At};

fn bytes(doc: &Document) -> String {
    doc.save_snapshot().into_document().to_json()
}

/// A document with two sketches, the second holding a rectangle.
fn two_sketches() -> (Document, ItemId, ItemId) {
    let mut doc = Document::new();
    let a = doc.add_sketch(Plane::Xy);
    let b = doc.add_sketch(Plane::Xz);
    doc.sketch_add(b, Outline::Rect { center: [0., 0.], size: [4., 2.] }).unwrap();
    (doc, a, b)
}

/// The edit: a closed triangle in sketch `a`, its first side horizontal.
fn triangle(doc: &mut Document, a: ItemId) {
    doc.sketch_add_path(a, [0., 0.], &[Segment::Line { to: [10., 0.] }, Segment::Line { to: [10., 10.] }, Segment::Line { to: [0., 0.] }], &[DrawRelation::Horizontal(0)]).unwrap();
}

#[test]
fn the_copy_of_the_document_as_it_stands_is_taken_and_leaves_the_same_file() {
    let (mut doc, a, _) = two_sketches();
    let mut made_here = doc.build_snapshot();
    triangle(&mut made_here, a);
    let mut copy = doc.build_snapshot();
    triangle(&mut copy, a);
    // The edit made on a copy of the document itself, by the document's own commit.
    let mut direct = doc.build_snapshot();
    direct.edit_on_part(a, None, |d| { triangle(d, a); Ok(()) }).unwrap();
    assert!(doc.take_sketch_edit(a, copy));
    assert_eq!(bytes(&doc), bytes(&direct));
    assert_eq!(bytes(&doc), bytes(&made_here));
    assert_eq!(doc.sketch_geometry(a).unwrap().curves.len(), 3);
    assert!(doc.undo());
    assert_eq!(doc.sketch_geometry(a).unwrap().curves.len(), 0);
}

#[test]
fn a_stale_copy_is_refused_and_changes_nothing() {
    let (mut doc, a, b) = two_sketches();
    let mut copy = doc.build_snapshot();
    triangle(&mut copy, a);
    // Meanwhile on the document: a line in the same sketch, and a rectangle in the other.
    doc.sketch_add_curve(a, LooseCurve::Line { a: At([50., 50.]), b: At([60., 50.]) }).unwrap();
    doc.sketch_add(b, Outline::Rect { center: [20., 0.], size: [4., 2.] }).unwrap();
    let before = bytes(&doc);
    assert!(!doc.take_sketch_edit(a, copy));
    assert_eq!(bytes(&doc), before);
    assert_eq!(doc.sketch_geometry(a).unwrap().curves.len(), 1, "the line made meanwhile is kept");
    // The other sketch's ids were not rolled back: its next edit is made.
    doc.try_sketch_add(b, Outline::Rect { center: [90., 0.], size: [4., 2.] }).unwrap();
    doc.sketch_add_curve(b, LooseCurve::Line { a: At([70., 70.]), b: At([75., 70.]) }).unwrap();
}

#[test]
fn a_copy_cut_before_an_undo_and_its_redo_is_refused() {
    let (mut doc, a, _) = two_sketches();
    let mut copy = doc.build_snapshot();
    triangle(&mut copy, a);
    assert!(doc.undo());
    assert!(doc.redo());
    let before = bytes(&doc);
    assert!(!doc.take_sketch_edit(a, copy));
    assert_eq!(bytes(&doc), before);
}

#[test]
fn another_documents_copy_is_refused_and_changes_nothing() {
    let (mut doc, a, _) = two_sketches();
    let (other, oa, _) = two_sketches();
    assert_eq!(oa, a, "the same item id in both documents");
    let mut copy = other.build_snapshot();
    triangle(&mut copy, oa);
    let before = (bytes(&doc), doc.undo_description());
    assert!(!doc.take_sketch_edit(a, copy));
    assert_eq!((bytes(&doc), doc.undo_description()), before);
    // A copy that is the document itself, not cut from anything, is refused too.
    let mut fresh = Document::new();
    let f = fresh.add_sketch(Plane::Xy);
    triangle(&mut fresh, f);
    assert!(!doc.take_sketch_edit(a, fresh));
    assert_eq!(bytes(&doc), before.0);
}
