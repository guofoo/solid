
/// R1: while Edges refuses (preview), each exit; is anything saved?
#[test]
fn r1_exits_while_refusing() {
    use solid_model::Shape;
    const FR: [f64; 3] = [20., 0., 15.];
    const BB: [f64; 3] = [0., -10., -15.];
    for exit in ["finish", "cancel", "escape", "undo", "other-command"] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let b = app.s.doc.add(ShapeKind::Box);
        let named = MeshEngine::new().build(&app.s.doc.tagged_solid_of(b).unwrap()).unwrap();
        let names = l_names(&named, &[FR, BB]);
        let f = app.s.doc.fillet(b, 1., vec![FR, BB]).unwrap();
        app.s.doc.set_pick_names(f, names);
        app.s.doc.set_shape(b, Shape::Box { width: 60., height: 20., depth: 30. });
        let json = app.s.doc.to_json();
        app.s.accept_body(b, Ok(l_preview(&app.s.doc, b)));
        app.s.selection = vec![f];
        app.command(&mut cx, Command::EditEdges);
        let refused = click(&mut app, &mut cx, b, BB);
        match exit {
            "finish" => { app.command(&mut cx, Command::FinishEdges); answered(&mut app, &mut cx); }
            "cancel" => app.command(&mut cx, Command::CancelEdges),
            "escape" => app.handle_event(&mut cx, &Event::KeyDown(KeyEvent { key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0. })),
            "undo" => app.command(&mut cx, Command::Undo),
            _ => { app.command(&mut cx, Command::Plane); }
        }
        let same = app.s.doc.to_json() == json;
        println!("R1 {exit}: refused={refused:?}; status after={:?}; in edges={}; doc same bytes={same}; v={:?}", status(&app, &cx), app.s.edge_edit.is_some(),
            if same { None } else { Some(l_desc(&app.s.doc, f)) });
    }
}

/// R2: the input's build fails with an error: what Edges says, and leaving.
#[test]
fn r2_input_build_fails() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let b = app.s.doc.add(ShapeKind::Box);
    let f = app.s.doc.fillet(b, 1., vec![TOP_FRONT]).unwrap();
    let json = app.s.doc.to_json();
    app.s.accept_body(b, Err(solid_engine::BuildError::new("the box failed (probe)")));
    app.s.selection = vec![f];
    app.command(&mut cx, Command::EditEdges);
    println!("R2 enter: {:?} | count {:?} | in edges={}", status(&app, &cx), count(&app, &cx), app.s.edge_edit.is_some());
    let s = app.s.edge_edit_click(None);
    println!("R2 click on nothing: {s:?}");
    app.command(&mut cx, Command::FinishEdges);
    println!("R2 finish: {:?} in edges={}", status(&app, &cx), app.s.edge_edit.is_some());
    app.command(&mut cx, Command::CancelEdges);
    println!("R2 cancel: {:?} in edges={} same bytes={}", status(&app, &cx), app.s.edge_edit.is_some(), app.s.doc.to_json() == json);
}

/// R3: two different edges with alike names: a Mirror's copy. Fillet one notch edge, add its mirror.
#[test]
fn r3_alike_names_of_different_edges() {
    use solid_model::{CombineMode, Shape};
    let (mut cx, mut app) = widget_tree_without_a_window();
    let d = &mut app.s.doc;
    let plate = d.add(ShapeKind::Box);
    d.set_shape(plate, Shape::Box { width: 60., height: 10., depth: 30. });
    d.set_position(plate, [0.; 3]);
    let cutter = d.add(ShapeKind::Box);
    d.set_shape(cutter, Shape::Box { width: 8., height: 6., depth: 6. });
    d.set_position(cutter, [15., 5., 15.]);
    let cut = d.combine(CombineMode::Cut, &[plate, cutter]).unwrap();
    let mirror = d.mirror_with_mode(cut, solid_engine::Plane3::Yz, 0., true, false).unwrap();
    let m = MeshEngine::new().build(&d.tagged_solid_of(mirror).unwrap()).unwrap();
    let a = [11., 2., 13.5];
    let b2 = [-11., 2., 13.5];
    let na = m.edge_at(a).and_then(|e| m.edge_name(e as usize));
    let nb = m.edge_at(b2).and_then(|e| m.edge_name(e as usize));
    println!("R3 names a={:?} b={:?} same_edge_name={}", na.as_ref().map(|n| (&n.description, &n.faces)), nb.as_ref().map(|n| (&n.description, &n.faces)), solid_engine::same_edge_name(na.as_ref(), nb.as_ref()));
    let f = d.chamfer(mirror, 0.5, vec![a]).unwrap();
    d.set_pick_names(f, vec![na]);
    let v0 = volume(&app.s.doc, f);
    app.s.accept_body(mirror, Ok(m.clone()));
    app.s.selection = vec![f];
    app.command(&mut cx, Command::EditEdges);
    let s = click(&mut app, &mut cx, mirror, b2);
    app.command(&mut cx, Command::FinishEdges);
    answered(&mut app, &mut cx);
    println!("R3 click mirror's copy: {s}\nR3 saved {} v {v0} -> {}", l_desc(&app.s.doc, f), volume(&app.s.doc, f));
}
