
/// Twenty clicks in a face sketch: on the part's edge, on a drawn line, on their crossings.
#[test]
fn r_twenty_clicks_in_a_face_sketch() {
    let (mut cx, mut app, id) = face_sketch();
    let line = app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([-19., -20.]), b: At([19., 20.]) }).unwrap();
    press(&mut cx, &mut app, ids!(sketch_point));
    let mut pts = vec![];
    for n in 0..20 {
        let (raw, grid): (P2, P2) = match n % 3 {
            0 => ([-18.3 + 1.9 * n as f64, -14.9], [(-18.3 + 1.9 * n as f64).round(), -15.]),
            1 => { let x = -15. + 1.5 * n as f64; ([x + 0.1, x * 20. / 19. - 0.1], [x.round(), (x * 20. / 19.).round()]) }
            _ => ([-4.25 + 0.1, -15.1], [-4., -15.]),
        };
        let before: Vec<u32> = app.s.doc.sketch_geometry(id).unwrap().points.iter().map(|(k, _)| *k).collect();
        app.sketch_hover_at(&mut cx, raw, grid, Snap::Grid, 1.);
        let named = app.s.editor.as_ref().unwrap().on_curve.clone().map(|o| (o.at, o.ties.len()));
        viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: grid, raw, reach: 1., snap: Snap::Grid, additive: false, double: false });
        let g = app.s.doc.sketch_geometry(id).unwrap();
        let sk = crate::features::sketch(&app.s.doc, id).unwrap();
        let p = g.points.iter().filter(|(k, _)| !before.contains(k) && !sk.is_part_point(*k)).map(|(k, p)| (*k, *p)).last();
        if let Some((k, _)) = p { pts.push(k); }
        let s = solid_engine::solve_sketch(&g, None).unwrap();
        println!("TWENTY {n} named={named:?} saved={p:?} state={:?} dof={} redundant={:?} part_curves={}", s.state, s.freedom, s.redundant, sk.part_curves.len());
    }
    let _ = line;
    let mut ok = 0;
    for pair in pts.windows(2) {
        let g = app.s.doc.sketch_geometry(id).unwrap();
        let at = |k: u32| g.points.iter().find(|(q, _)| *q == k).unwrap().1;
        let (a, b) = (at(pair[0]), at(pair[1]));
        let dist = (a[0] - b[0]).hypot(a[1] - b[1]);
        if dist < 1e-6 { continue; }
        let r = app.s.doc.sketch_constrain(id, Constraint::Distance(pair[0], pair[1], dist));
        if r.is_ok() { ok += 1 } else { println!("TWENTY dim {:?} refused: {r:?}", pair); }
    }
    let g = app.s.doc.sketch_geometry(id).unwrap();
    println!("TWENTY dims accepted={ok} final={:?}", solid_engine::solve_sketch(&g, None).map(|s| (s.state, s.freedom, s.redundant)));
}
