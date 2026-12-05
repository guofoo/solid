use solid_model::Document;
use solid_engine::Segment;
use std::path::PathBuf;
#[test]fn save_cap_with_trim_targets(){
    let d=PathBuf::from(std::env::var("REVIEW_OUT").unwrap());
    let mut doc=Document::open(&d.join("inputs/crates/model/tests/fixtures/by-hand-5/cap.solid")).unwrap();
    let s=doc.sketches().next().unwrap().id;
    doc.sketch_add_path(s,[300.,300.],&[Segment::Line{to:[320.,300.]}],&[]).unwrap();
    doc.sketch_add_path(s,[310.,290.],&[Segment::Line{to:[310.,315.]}],&[]).unwrap();
    doc.save(&d.join("cap-driving-trim.solid")).unwrap();
}

