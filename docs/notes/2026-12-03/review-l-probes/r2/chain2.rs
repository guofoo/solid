
/// A chain with two corners on one part edge: is the edge converted twice, and what does the solver say?
#[test]
fn r_chain_two_corners_on_one_edge() {
    for closed in [false, true] {
        let (mut cx, mut app, id) = face_sketch();
        press(&mut cx, &mut app, ids!(sketch_line));
        let corners: Vec<(P2, P2)> = vec![([-5.1, -14.9], [-5., -15.]), ([5.1, -14.9], [5., -15.]), ([0.1, 5.1], [0., 5.])];
        let mut named = vec![];
        for (raw, grid) in &corners {
            app.sketch_hover_at(&mut cx, *raw, *grid, Snap::Grid, 1.);
            named.push(app.s.editor.as_ref().unwrap().on_curve.clone().map(|o| (o.at, o.ties)));
            viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: *grid, raw: *raw, reach: 1., snap: Snap::Grid, additive: false, double: false });
        }
        if closed {
            // close on the first corner: the view's point snap on a chain corner
            let snaps = app.s.editor.as_ref().unwrap().snap_points(&app.s.doc);
            let i = snaps.iter().position(|q| (q[0] + 5.).abs() < 1e-9 && (q[1] + 15.).abs() < 1e-9).unwrap();
            viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: [-5., -15.], raw: [-5.1, -14.9], reach: 1., snap: Snap::Point(i), additive: false, double: false });
        }
        press(&mut cx, &mut app, ids!(finish_sketch));
        let g = app.s.doc.sketch_geometry(id).unwrap();
        let sk = crate::features::sketch(&app.s.doc, id).unwrap();
        let solved = solid_engine::solve_sketch(&g, None).map(|s| (s.state, s.freedom, s.redundant));
        println!("CHAIN2 closed={closed} named={named:?}\n  part curves={} points={:?}\n  constraints={:?}\n  solve={solved:?} status={}", sk.part_curves.len(),
            g.points.iter().map(|(k, p)| (*k, *p, sk.is_part_point(*k))).collect::<Vec<_>>(), g.constraints.iter().map(|(_, c)| format!("{c:?}")).collect::<Vec<_>>(), status(&cx, &app));
    }
}
