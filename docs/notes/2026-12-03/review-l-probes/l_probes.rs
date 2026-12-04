
// ---- review L probes (throw-away) ----
fn l_preview(doc: &solid_model::Document, id: ItemId) -> Arc<Mesh> {
    MeshEngine::mesh_only().build(&doc.tagged_solid_of(id).unwrap()).unwrap()
}
fn l_names(m: &Mesh, pts: &[[f64; 3]]) -> Vec<Option<solid_engine::PickName>> {
    pts.iter().map(|&p| m.edge_name(m.edge_at(p).unwrap() as usize)).collect()
}
fn l_desc(doc: &solid_model::Document, f: ItemId) -> String {
    let s = doc.finish_edges(f).unwrap();
    format!("points={:?} names={:?}", s.points, s.names.iter().map(|n| n.as_ref().map(|n| n.description.clone())).collect::<Vec<_>>())
}

/// L1: while checking (preview after widening), the person clicks the real front/right edge,
/// which the preview does not light. Then the exact body arrives, then Finish.
#[test]
fn l1_add_during_checking_the_edge_the_set_already_holds() {
    use solid_model::Shape;
    const FR: [f64; 3] = [20., 0., 15.];
    const BB: [f64; 3] = [0., -10., -15.];
    for commit in ["window", "meshonly"] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let b = app.s.doc.add(ShapeKind::Box);
        let named = MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap();
        let names = l_names(&named, &[FR, BB]);
        let f = app.s.doc.fillet(b, 1., vec![FR, BB]).unwrap();
        app.s.doc.set_pick_names(f, names.clone());
        app.s.doc.set_shape(b, Shape::Box { width: 60., height: 20., depth: 30. });
        let hand = 60. * 20. * 30. - 80. * (1. - PI / 4.);
        println!("L1 {commit} before v={} hand={hand}", volume(&app.s.doc, f));
        app.s.accept_body(b, Ok(l_preview(&app.s.doc, b)));
        app.s.selection = vec![f];
        app.command(&mut cx, Command::EditEdges);
        println!("L1 {commit} enter: {} | {} | lit={}", status(&app, &cx), count(&app, &cx), app.s.picks.len());
        let s = click(&mut app, &mut cx, b, [30., 0., 15.]);
        println!("L1 {commit} click real FR on preview: {s} | {}", count(&app, &cx));
        app.s.accept_body(b, Ok(MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap()));
        app.refresh_scene_selection(&mut cx);
        println!("L1 {commit} exact arrives: {} | {} | lit={}", status(&app, &cx), count(&app, &cx), app.s.picks.len());
        if commit == "meshonly" {
            app.s.modifier_worker = Some(solid_engine::TaskWorker::new(Box::new(MeshEngine::mesh_only()), Box::new(|| {})).unwrap());
        }
        app.command(&mut cx, Command::FinishEdges);
        answered(&mut app, &mut cx);
        println!("L1 {commit} finish: {} | saved {}", status(&app, &cx), l_desc(&app.s.doc, f));
        let built = MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).map(|m| m.volume);
        println!("L1 {commit} build after: {built:?} hand={hand}");
        let re = reopened(&app.s.doc);
        println!("L1 {commit} reopened build: {:?}", MeshEngine::new().build(&re.tagged_solid_of(f).unwrap()).map(|m| m.volume));
    }
}

/// L2: a stored point that, on the preview, lies on another edge than its name's. A notch cut
/// into a plate; Chamfer its left/bottom edge and a far edge; the notch moved 8 to the left so
/// that the stale point of the left/bottom edge lies on the notch's right/bottom edge.
#[test]
fn l2_a_click_during_checking_on_the_edge_lit_at_a_stale_point() {
    use solid_model::{CombineMode, Shape};
    for action in ["click-lit", "none"] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let d = &mut app.s.doc;
        let a = d.add(ShapeKind::Box);
        d.set_shape(a, Shape::Box { width: 60., height: 10., depth: 30. });
        d.set_position(a, [0.; 3]);
        let c = d.add(ShapeKind::Box);
        d.set_shape(c, Shape::Box { width: 8., height: 6., depth: 6. });
        d.set_position(c, [0., 5., 15.]);
        let cut = d.combine(CombineMode::Cut, &[a, c]).unwrap();
        let old = MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap();
        let left_bottom = [-4., 2., 13.5];
        let far = [0., -5., -15.];
        let pts = vec![left_bottom, far];
        let ns = l_names(&old, &pts);
        println!("L2 names {:?}", ns.iter().map(|n| n.as_ref().map(|n| n.description.clone())).collect::<Vec<_>>());
        let ch = d.chamfer(cut, 0.5, pts.clone()).unwrap();
        d.set_pick_names(ch, ns.clone());
        let v0 = volume(d, ch);
        d.set_position(c, [-8., 5., 15.]);
        let v1 = MeshEngine::new().build(&d.tagged_solid_of(ch).unwrap()).map(|m| m.volume);
        println!("L2 {action} v before move={v0} after move build={v1:?}");
        let prev = l_preview(&app.s.doc, cut);
        let exact = MeshEngine::new().build(&app.s.doc.tagged_solid_of(cut).unwrap()).unwrap();
        println!("L2 preview stored_edges={:?}", prev.stored_edges(&pts, &ns, ([0.; 3], [0.; 3])));
        println!("L2 exact stored_edges={:?}", exact.stored_edges(&pts, &ns, ([0.; 3], [0.; 3])));
        println!("L2 edge at stale point on exact: {:?} name {:?}", exact.edge_at(left_bottom), exact.edge_at(left_bottom).and_then(|e| exact.edge_name(e as usize)).map(|n| n.description));
        app.s.accept_body(cut, Ok(prev));
        app.s.selection = vec![ch];
        app.command(&mut cx, Command::EditEdges);
        println!("L2 {action} enter: {} | {} | lit={}", status(&app, &cx), count(&app, &cx), app.s.picks.len());
        if action == "click-lit" {
            let s = click(&mut app, &mut cx, cut, left_bottom);
            println!("L2 {action} click edge lit at stale point: {s}");
        }
        app.s.accept_body(cut, Ok(exact.clone()));
        app.refresh_scene_selection(&mut cx);
        println!("L2 {action} exact: {} | {} | lit={}", status(&app, &cx), count(&app, &cx), app.s.picks.len());
        app.command(&mut cx, Command::FinishEdges);
        answered(&mut app, &mut cx);
        println!("L2 {action} finish: {} | saved {}", status(&app, &cx), l_desc(&app.s.doc, ch));
        println!("L2 {action} build after: {:?}", MeshEngine::new().build(&app.s.doc.tagged_solid_of(ch).unwrap()).map(|m| m.volume));
    }
}

/// L3: Undo and Redo of an Edges edit made with a mesh-only commit, and a new Fillet made with
/// a mesh-only answer: are the names kept?
#[test]
fn l3_undo_redo_and_a_new_fillet_keep_names() {
    use solid_model::Shape;
    const FR: [f64; 3] = [20., 0., 15.];
    const BB: [f64; 3] = [0., -10., -15.];
    let (mut cx, mut app) = widget_tree_without_a_window();
    let b = app.s.doc.add(ShapeKind::Box);
    let named = exact_input(&mut app, b);
    let names = l_names(&named, &[FR, BB]);
    let f = app.s.doc.fillet(b, 1., vec![FR, BB]).unwrap();
    app.s.doc.set_pick_names(f, names.clone());
    let j0 = app.s.doc.to_json();
    app.s.modifier_worker = Some(solid_engine::TaskWorker::new(Box::new(MeshEngine::mesh_only()), Box::new(|| {})).unwrap());
    app.s.selection = vec![f];
    app.command(&mut cx, Command::EditEdges);
    click(&mut app, &mut cx, b, FR);
    app.command(&mut cx, Command::FinishEdges);
    answered(&mut app, &mut cx);
    println!("L3 after edit: {}", l_desc(&app.s.doc, f));
    let j1 = app.s.doc.to_json();
    app.command(&mut cx, Command::Undo);
    println!("L3 undo same bytes as before={} : {}", app.s.doc.to_json() == j0, l_desc(&app.s.doc, f));
    app.command(&mut cx, Command::Redo);
    println!("L3 redo same bytes as after={} : {}", app.s.doc.to_json() == j1, l_desc(&app.s.doc, f));
    app.s.doc.set_shape(b, Shape::Box { width: 40., height: 28., depth: 38. });
    let hand = 40. * 28. * 38. - 40. * (1. - PI / 4.);
    println!("L3 resized: {:?} hand={hand}", MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()).map(|m| m.volume));
}
