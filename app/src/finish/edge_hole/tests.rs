use solid_engine::Engine;
use super::*;

#[test]
fn edge_placement_while_rolled_back_draws_the_hole_and_resolves_edges_on_its_input() {
    // F11: while its edges are picked the hole is drawn where it is now, not its input alone.
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let at = FacePick {point:[0.,10.,0.],normal:[0.,1.,0.]};
    let hole = app.s.doc.hole(stock,4.,Some(3.),at).unwrap();
    let above = app.s.doc.shell(hole,1.,None).unwrap();
    let other = app.s.doc.add(ShapeKind::Sphere);
    app.s.set_input_rows(vec![above]);
    app.s.roll_back();
    assert_eq!(app.s.rollback_body(),Some(hole));
    app.s.set_input_rows(vec![hole]);
    app.s.props_item=Some(hole);
    app.s.edge_hole=Some(EdgeHole { id:hole,revision:app.s.doc.revision(), first:None, ready:false });
    let visible: Vec<_> = app.s.displayed_items().iter().map(|i|i.id).collect();
    assert!(visible.contains(&hole) && visible.contains(&other) && !visible.contains(&stock),"{visible:?}");
    let input = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    app.s.hole_inputs.insert(stock, input);
    app.announce_edge_input(&mut cx);
    assert_eq!(app.ui.label(&cx,ids!(status)).text(),"Pick the first straight edge for the hole: any edge of the part parallel to its face");
    app.s.edge_hole=None;
    assert!(app.s.displayed_items().iter().any(|i|i.id==hole));
}

#[test]
fn a_failed_input_ends_two_edge_placement_with_its_build_reason() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let at = FacePick {point:[0.,10.,0.],normal:[0.,1.,0.]};
    let hole = app.s.doc.hole(stock,4.,None,at).unwrap();
    app.s.set_input_rows(vec![hole]);
    app.s.edge_hole=Some(EdgeHole {id:hole,revision:app.s.doc.revision(),first:None,ready:false});
    app.s.failures.insert(stock,solid_engine::BuildError::new("The supporting face is gone."));
    app.s.root_builds.finish(stock);
    app.announce_edge_input(&mut cx);
    assert!(app.s.edge_hole.is_none());
    assert!(app.ui.label(&cx,ids!(status)).text().contains("supporting face is gone"));
}

#[test]
fn the_two_edge_hole_can_start_over_after_losing_its_worker() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let hole = app.s.doc.hole(stock, 4., None, FacePick {
        point: [0., 10., 0.], normal: [0., 1., 0.],
    }).unwrap();
    app.s.set_input_rows(vec![hole]);
    app.s.props_item = Some(hole);
    app.s.accept_body(stock, Ok(mesh.clone()));
    app.toggle_edge_hole(&mut cx);
    app.announce_edge_input(&mut cx);
    let [first, second] = [[20., 10., 0.], [0., 10., -15.]].map(|point| PickedPart {
        body: stock, part: Part::Edge(mesh.edge_at(point).unwrap()), point, normal: [0.; 3],
    });

    let viewport = app.ui.solid_viewport(&cx, ids!(viewport));
    let (release, held) = std::sync::mpsc::channel();
    viewport.prepare_replacement(move || {
        held.recv().unwrap();
        panic!("test: geometry worker loses the queued edge placement");
    });
    app.pick_edge_hole(&mut cx, first);
    app.pick_edge_hole(&mut cx, second);
    app.take_built(&mut cx);
    assert!(app.ui.label(&cx, ids!(status)).text().ends_with(". Checking the two hole edges"));
    let (send, fence) = std::sync::mpsc::channel::<()>();
    viewport.prepare_replacement(move || { let _ = send.send(()); });
    release.send(()).unwrap();
    assert_eq!(fence.recv_timeout(crate::worker_failures::GATE_WAIT),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected));
    app.take_built(&mut cx);
    assert!(app.ui.label(&cx, ids!(status)).text().contains("worker stopped"));
    assert!(app.s.edge_hole.as_ref().unwrap().first.is_none());
    assert!(app.s.inputs().parts().is_empty());

    app.pick_edge_hole(&mut cx, first);
    assert_eq!(app.s.edge_hole.as_ref().unwrap().first.as_ref().map(|f| f.0), Some(first));
    // A normal solver error also returns to the first pick.
    for (last, succeeds) in [(first, false), (second, true)] {
        app.pick_edge_hole(&mut cx, last);
        let limit = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.edge_reply.is_some() {
            assert!(std::time::Instant::now() < limit);
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        if !succeeds {
            assert!(app.ui.label(&cx, ids!(status)).text().ends_with("Pick the first edge again."));
            app.pick_edge_hole(&mut cx, first);
        }
    }
    assert!(app.s.edge_hole.is_none());
    assert_eq!(app.s.doc.hole_edge_distances(hole), Some([20., 15.]));
}
