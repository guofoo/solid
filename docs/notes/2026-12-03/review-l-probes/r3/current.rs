
/// R5: what makes the input "not current" while Edges is open.
#[test]
fn r5_what_makes_the_input_not_current() {
    use solid_model::Shape;
    for case in ["other-part", "after-the-fillet", "roll-back", "upstream"] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let b = app.s.doc.add(ShapeKind::Box);
        let other = app.s.doc.add(ShapeKind::Box);
        app.s.doc.set_position(other, [100., 0., 0.]);
        let f = app.s.doc.fillet(b, 1., vec![TOP_FRONT]).unwrap();
        let e = exact_input(&mut app, b);
        app.s.doc.set_pick_names(f, vec![e.edge_name(e.edge_at(TOP_FRONT).unwrap() as usize)]);
        app.s.selection = vec![f];
        app.command(&mut cx, Command::EditEdges);
        let first = app.s.next_job().map(|j| j.bodies.iter().map(|(id, _)| *id).collect::<Vec<_>>());
        let msg = match case {
            "other-part" => { app.s.doc.set_shape(other, Shape::Box { width: 50., height: 20., depth: 30. }); String::new() }
            "after-the-fillet" => { let c = app.s.doc.chamfer(f, 0.5, vec![[20., -10., 0.]]); format!("chamfer={c:?}") }
            "roll-back" => { app.s.selection = vec![f]; app.command(&mut cx, Command::RollBack); status(&app, &cx) }
            _ => { app.s.doc.set_shape(b, Shape::Box { width: 50., height: 20., depth: 30. }); String::new() }
        };
        let second = app.s.next_job().map(|j| j.bodies.iter().map(|(id, _)| *id).collect::<Vec<_>>());
        let cur = app.s.bodies.get(&b).map(|x| x.current);
        app.refresh_scene_selection(&mut cx);
        let in_edges = app.s.edge_edit.is_some();
        let lit = app.s.picks.len();
        let said = if in_edges {
            app.command(&mut cx, Command::Part(Some(PickedPart { body: b, part: Part::Edge(e.edge_at(TOP_BACK).unwrap()), point: TOP_BACK, normal: [0., 1., 0.] }), false));
            status(&app, &cx)
        } else { "not in Edges".into() };
        println!("R5 {case}: {msg} jobs {first:?} then {second:?}; input current={cur:?}; in edges={in_edges} lit={lit}; click outside: {said}");
    }
}

/// R6: the part did not build: the words, and every exit.
#[test]
fn r6_failed_input_words_and_exits() {
    for exit in ["finish", "cancel", "escape", "undo", "plane", "take-away-lost"] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let b = app.s.doc.add(ShapeKind::Box);
        let f = app.s.doc.fillet(b, 1., vec![TOP_FRONT]).unwrap();
        let json = app.s.doc.to_json();
        app.s.accept_body(b, Err(solid_engine::BuildError::new("Box 1 failed (probe)")));
        app.s.selection = vec![f];
        app.command(&mut cx, Command::EditEdges);
        let entered = status(&app, &cx);
        match exit {
            "finish" => { app.command(&mut cx, Command::FinishEdges); }
            "cancel" => { app.command(&mut cx, Command::CancelEdges); }
            "escape" => { app.handle_event(&mut cx, &Event::KeyDown(KeyEvent { key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0. })); }
            "undo" => { app.command(&mut cx, Command::Undo); }
            "plane" => { app.command(&mut cx, Command::Plane); }
            _ => { app.command(&mut cx, Command::TakeAwayLostEdge); }
        }
        println!("R6 {exit}: entered={entered:?} after={:?} in edges={} same bytes={}", status(&app, &cx), app.s.edge_edit.is_some(), app.s.doc.to_json() == json);
    }
}
