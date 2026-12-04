
/// R4: Edges on the exact body; an upstream edit starts a rebuild (the old exact body stays
/// drawn, not current, as next_job keeps it); clicks in that moment.
#[test]
fn r4_clicks_on_the_old_exact_body_while_the_part_rebuilds() {
    use solid_model::Shape;
    let (mut cx, mut app) = widget_tree_without_a_window();
    let b = app.s.doc.add(ShapeKind::Box);
    let f = app.s.doc.fillet(b, 1., vec![TOP_FRONT]).unwrap();
    let e = exact_input(&mut app, b);
    app.s.doc.set_pick_names(f, vec![e.edge_name(e.edge_at(TOP_FRONT).unwrap() as usize)]);
    app.s.selection = vec![f];
    app.command(&mut cx, Command::EditEdges);
    println!("R4 enter: {} lit={}", status(&app, &cx), app.s.picks.len());
    // The upstream edit: the box grows; the rebuild starts as next_job does.
    app.s.doc.set_shape(b, Shape::Box { width: 40., height: 30., depth: 30. });
    app.s.bodies.get_mut(&b).unwrap().current = false;
    app.s.picks.retain(|p| p.body != b);
    app.refresh_scene_selection(&mut cx);
    println!("R4 rebuilding: {} lit={}", status(&app, &cx), app.s.picks.len());
    let s1 = click(&mut app, &mut cx, b, TOP_BACK);
    println!("R4 click outside the set on the old body: {s1}");
    let s2 = click(&mut app, &mut cx, b, TOP_FRONT);
    println!("R4 click the member on the old body: {s2}");
    let s3 = click(&mut app, &mut cx, b, [0., -10., -15.]);
    println!("R4 click another (back/bottom, which moves to y=-15 in the new box): {s3}");
    app.s.accept_body(b, Ok(MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap()));
    app.refresh_scene_selection(&mut cx);
    println!("R4 exact arrives: {} | {}", status(&app, &cx), count(&app, &cx));
    app.command(&mut cx, Command::FinishEdges);
    answered(&mut app, &mut cx);
    let v = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).map(|m| m.volume);
    println!("R4 finish: {} | saved {} | v={v:?} (hand, three edges 40+40+40 of the 40x30x30 box: {})", status(&app, &cx), l_desc(&app.s.doc, f), 36000. - 120. * (1. - std::f64::consts::PI / 4.));
}
