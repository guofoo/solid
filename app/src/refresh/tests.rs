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
    assert_eq!(title_of(&Some(PathBuf::from("/parts/bracket.solid")), true), "bracket.solid * - Solid");
}

#[test]
fn a_fit_pressed_before_the_first_part_is_shown_fits_the_part_when_it_arrives() {
    // N-088, finding N12 of the fifth by-hand session: on opening a file the view is empty
    // for some seconds, and Fit then fitted the planes alone.
    use solid_engine::Engine;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let part = app.s.doc.add(ShapeKind::Box);
    assert!(app.s.first_body_pending());
    assert!(app.command(&mut cx, Command::Fit));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), crate::state::FIT_WHEN_SHOWN);
    assert!(app.s.fit_when_shown);
    // Shown: the kept Fit is done, once.
    let recipe = app.s.doc.tagged_solid_of(part).unwrap();
    app.s.accept_body(part, MeshEngine::new().build(&recipe));
    app.show_scene(&mut cx);
    assert!(!app.s.first_body_pending() && !app.s.fit_when_shown);
    // With the part shown, Fit fits at once; with no part at all (planes only), too.
    assert!(app.command(&mut cx, Command::Fit));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Fit to view");
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    assert!(!app.s.first_body_pending());
    assert!(app.command(&mut cx, Command::Fit));
    assert!(!app.s.fit_when_shown);
    // A hidden part is not waited for.
    let hidden = app.s.doc.add(ShapeKind::Box);
    app.s.doc.set_visible(hidden, false);
    assert!(!app.s.first_body_pending());
}
