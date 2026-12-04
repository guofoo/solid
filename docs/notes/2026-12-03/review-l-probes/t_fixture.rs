
#[test]
fn t9_write_face_line_fixture() {
    let Some(dir) = std::env::var_os("LT_FIXTURES") else { return };
    let (_cx, mut app, id) = l_face_sketch();
    app.s.doc.sketch_add_curve(id, solid_model::LooseCurve::Line { a: solid_model::SketchPoint::At([-6., -14.5]), b: solid_model::SketchPoint::At([6., -14.5]) }).unwrap();
    app.s.doc.save(&std::path::PathBuf::from(dir).join("face-line.solid")).unwrap();
}
