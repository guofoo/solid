
#[test]
fn audit_failed_chamfer() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let p = std::path::PathBuf::from(std::env::var("R").unwrap()).join("parts/chamfer-mirror-failed.solid");
    app.s.doc = solid_model::Document::open(&p).unwrap();
    let f = app.s.doc.items().iter().find(|i|i.name=="Chamfer 1").unwrap().id;
    let input = app.s.doc.finish_edges(f).unwrap().input;
    exact_input(&mut app, input);
    let error = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).err().unwrap();
    app.s.accept_body(f, Err(error));
    assert!(app.s.failure_text(f).unwrap().contains("30 mm"));
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    let s = status(&app, &cx);
    assert!(s.contains("the edge is 65 mm now") && !s.contains("bevelled"),"{s}");
}
