use super::*;

#[test]
fn the_measure_line_is_exact() {
    use solid_engine::Engine;
    let mut s = State::default();
    let id=s.doc.add(ShapeKind::Cylinder);
    for (r,line) in [(22.5,"45 x 40 x 45 mm, volume 63617.251 mm3"),(15.,"30 x 40 x 30 mm, volume 28274.334 mm3")] {
        s.doc.set_shape(id, Shape::Cylinder{radius:r,height:40.});
        s.accept_body(id,MeshEngine::new().build(&s.doc.solid_of(id).unwrap()));
        assert_eq!(s.measure(s.doc.item(id).unwrap()), line);
    }
}

#[test]
fn the_title_names_the_file_and_marks_unsaved_changes() {
    assert_eq!(title_of(&None, false), "Untitled - Solid");
    assert_eq!(title_of(&Some(PathBuf::from("/tmp/bracket.solid")), true), "bracket.solid * - Solid");
}
