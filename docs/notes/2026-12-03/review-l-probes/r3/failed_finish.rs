
/// R7: the input is a finish that failed but passes its body on.
#[test]
fn r7_input_is_a_failed_finish_passing_its_body_on() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let b = app.s.doc.add(ShapeKind::Box);
    let bad = app.s.doc.fillet(b, 1., vec![[0., 0., 0.]]).unwrap();
    let c = app.s.doc.chamfer(bad, 1., vec![TOP_FRONT]).unwrap();
    let built = MeshEngine::new().build(&app.s.doc.tagged_solid_of(bad).unwrap());
    println!("R7 the failed Fillet builds alone: {:?}", built.as_ref().map(|m| m.volume).map_err(|e| e.message.clone()));
    let root = app.s.doc.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    let h = app.s.doc.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
    for (id, r) in &h.rows { println!("R7 row {id}: failure={:?} mesh={}", r.failure.as_ref().map(|e| e.message.clone()), r.mesh.is_some()); }
    if let Some(m) = h.rows.get(&bad).and_then(|r| r.mesh.clone()) { app.s.accept_body(bad, Ok(m)); }
    if let Some(r) = h.rows.get(&bad) { if let Some(err) = r.failure.clone() { app.s.record_failure(bad, err); } }
    app.s.selection = vec![c];
    app.command(&mut cx, Command::EditEdges);
    println!("R7 Edges on Chamfer 1: {:?} | failure_text(input)={:?} | lit={}", status(&app, &cx), app.s.failure_text(bad), app.s.picks.len());
}
