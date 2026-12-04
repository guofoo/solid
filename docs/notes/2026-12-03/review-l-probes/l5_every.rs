
/// L5: a Fillet on every edge of a box made a list while Edges is checking (preview), then
/// the exact body, Finish: are the 11 kept edges saved with names, and does a resize build?
#[test]
fn l5_every_made_a_list_while_checking() {
    use solid_model::Shape;
    for exact_first in [false, true] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let b = app.s.doc.add(ShapeKind::Box);
        let f = app.s.doc.fillet(b, 1., vec![]).unwrap();
        let drawn = if exact_first { MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap() } else { l_preview(&app.s.doc, b) };
        app.s.accept_body(b, Ok(drawn));
        app.s.selection = vec![f];
        app.command(&mut cx, Command::EditEdges);
        println!("L5 exact_first={exact_first} enter: {} | lit={}", status(&app, &cx), app.s.picks.len());
        let s = click(&mut app, &mut cx, b, TOP_FRONT);
        println!("L5 exact_first={exact_first} click: {s}");
        app.s.accept_body(b, Ok(MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap()));
        app.refresh_scene_selection(&mut cx);
        println!("L5 exact_first={exact_first} exact: {} | {}", status(&app, &cx), count(&app, &cx));
        app.command(&mut cx, Command::FinishEdges);
        answered(&mut app, &mut cx);
        let st = app.s.doc.finish_edges(f).unwrap();
        println!("L5 exact_first={exact_first} finish: {} | n={} named={}", status(&app, &cx), st.points.len(), st.names.iter().filter(|n| n.is_some()).count());
        app.s.doc.set_shape(b, Shape::Box { width: 50., height: 26., depth: 34. });
        println!("L5 exact_first={exact_first} resized build: {:?}", MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).map(|m| (m.volume, m.exact)));
    }
}
