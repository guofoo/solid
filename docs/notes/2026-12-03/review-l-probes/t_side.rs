
/// T1b: the hover's own decision with the raw pointer, as sketch_hover_action makes it.
#[test]
fn t1b_hover_decision_with_raw_pointer() {
    for (case, off) in [("beside", 0.5), ("collinear", 0.0)] {
        let (mut cx, mut app, id) = l_face_sketch();
        app.s.doc.sketch_add_curve(id, solid_model::LooseCurve::Line { a: solid_model::SketchPoint::At([-6., -15. + off]), b: solid_model::SketchPoint::At([6., -15. + off]) }).unwrap();
        press(&mut cx, &mut app, ids!(sketch_point));
        let raw = [-0.13, -15. + off];
        let grid = raw.map(f64::round);
        let target = app.s.part_sketches[&id].snap(raw, 1.0).map(|s| s.at);
        let on = app.s.on_curve_at(raw, grid, 1.0, Snap::Grid).map(|o| (o.at, crate::sketch_tools::on_curve::words(&app.s.doc, id, &o)));
        println!("T1b {case}: hover's part target (wins in hover) = {target:?}; document's answer (wins in click) = {on:?}");
    }
}

/// T4: side cases through placed_case (hover-equivalent vs saved).
#[test]
fn t4_side_cases() {
    use solid_model::{LooseCurve, SketchPoint::At};
    let cases: Vec<(&str, P2, f64)> = vec![
        ("three-lines-one-point", [10.2, 10.1], 1.0),
        ("line-arc", [5.1, 8.6], 1.0),
        ("two-circles-near", [10.0, 0.3], 1.0),
        ("tangent", [0.05, 10.2], 1.0),
        ("crossing-off-trimmed", [20.1, 20.2], 1.0),
        ("axes-and-line-at-origin", [0.2, 0.3], 1.0),
        ("reach-covers-many", [10.2, 10.1], 8.0),
        ("reach-covers-none", [10.2, 10.1], 0.01),
    ];
    for (case, pointer, reach) in cases {
        let (mut cx, mut app, id) = new_sketch();
        let d = &mut app.s.doc;
        match case {
            "three-lines-one-point" | "reach-covers-many" | "reach-covers-none" => {
                d.sketch_add_curve(id, LooseCurve::Line { a: At([0., 10.]), b: At([20., 10.]) }).unwrap();
                d.sketch_add_curve(id, LooseCurve::Line { a: At([10., 0.]), b: At([10., 20.]) }).unwrap();
                d.sketch_add_curve(id, LooseCurve::Line { a: At([0., 0.]), b: At([20., 20.]) }).unwrap();
            }
            "line-arc" => {
                d.sketch_add_curve(id, LooseCurve::Circle { center: At([0., 0.]), radius: 10. }).unwrap();
                d.sketch_add_curve(id, LooseCurve::Line { a: At([-20., 8.66]), b: At([20., 8.66]) }).unwrap();
            }
            "two-circles-near" => {
                d.sketch_add_curve(id, LooseCurve::Circle { center: At([0., 0.]), radius: 10. }).unwrap();
                d.sketch_add_curve(id, LooseCurve::Circle { center: At([19.9, 0.]), radius: 10. }).unwrap();
            }
            "tangent" => {
                d.sketch_add_curve(id, LooseCurve::Circle { center: At([0., 0.]), radius: 10. }).unwrap();
                d.sketch_add_curve(id, LooseCurve::Line { a: At([-20., 10.]), b: At([20., 10.]) }).unwrap();
            }
            "crossing-off-trimmed" => {
                // Two segments whose lines cross at (20, 20), beyond the end of one of them.
                d.sketch_add_curve(id, LooseCurve::Line { a: At([0., 20.]), b: At([19.5, 20.]) }).unwrap();
                d.sketch_add_curve(id, LooseCurve::Line { a: At([20., 0.]), b: At([20., 40.]) }).unwrap();
            }
            _ => {
                d.sketch_add_curve(id, LooseCurve::Line { a: At([-10., -10.]), b: At([10., 10.]) }).unwrap();
            }
        }
        let before = app.s.doc.sketch_state(id).map(|s| s.freedom);
        press(&mut cx, &mut app, ids!(sketch_point));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| placed_case(&mut cx, &mut app, id, pointer, reach)));
        let g = app.s.doc.sketch_geometry(id).unwrap();
        let last = g.points.last().cloned();
        println!("T4 {case} reach={reach} pointer={pointer:?} -> {:?} saved={last:?} dof {before:?}->{:?}", r.as_ref().map_err(|e| e.downcast_ref::<String>().cloned()), app.s.doc.sketch_state(id).map(|s| s.freedom));
    }
}

/// T5: Alt click on a crossing; a chain corner closing on a crossing; a drag onto a crossing.
#[test]
fn t5_alt_chain_drag() {
    use solid_model::{LooseCurve, SketchPoint::At};
    // Alt (Free) exactly on the window crossing.
    let (mut cx, mut app, id) = new_sketch();
    app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([2., 20.]), b: At([30., 20.]) }).unwrap();
    app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([10.4, 10.]), b: At([10.4, 28.]) }).unwrap();
    press(&mut cx, &mut app, ids!(sketch_point));
    let named = app.s.on_curve_at([10.4, 20.], [10.4, 20.], 1., Snap::Free);
    viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: [10.4, 20.], raw: [10.4, 20.], reach: 1., snap: Snap::Free, additive: false, double: false });
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let p = g.points.last().unwrap();
    println!("T5 alt: named={:?} saved={:?} ties={:?} status={}", named.map(|o| o.at), p, ties_of(&app, id, p.0), status(&cx, &app));

    // Line tool chain: start at (0,0)... corners at grid, the last corner on the first corner (a chain corner).
    let (mut cx, mut app, id) = new_sketch();
    app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([-5., 5.]), b: At([25., 5.]) }).unwrap();
    app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([10.4, -5.]), b: At([10.4, 25.]) }).unwrap();
    press(&mut cx, &mut app, ids!(sketch_line));
    // first corner on the crossing (10.4, 5), via the grid snap at (10, 5)
    viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: [10., 5.], raw: [10.4, 5.], reach: 1., snap: Snap::Grid, additive: false, double: false });
    let s1 = status(&cx, &app);
    viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: [20., 15.], raw: [20.1, 15.1], reach: 1., snap: Snap::Grid, additive: false, double: false });
    viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: [0., 15.], raw: [0.1, 15.1], reach: 1., snap: Snap::Grid, additive: false, double: false });
    // close on the chain's first corner: the view's point snap with an index past the document's points
    let n_doc = crate::features::sketch(&app.s.doc, id).unwrap().points.iter().filter(|(k, _)| !crate::features::sketch(&app.s.doc, id).unwrap().is_datum_point(*k)).count();
    let snaps = app.s.editor.as_ref().unwrap().snap_points(&app.s.doc);
    let idx = snaps.iter().position(|q| (q[0] - 10.4).abs() < 1e-9 && (q[1] - 5.).abs() < 1e-9);
    println!("T5 chain: first corner status={s1}; doc points={n_doc}; snap points={snaps:?}; index of first corner={idx:?}");
    if let Some(i) = idx {
        let named = app.s.on_curve_at([10.5, 5.1], [10.4, 5.], 1., Snap::Point(i)).map(|o| (o.at, o.ties));
        viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: [10.4, 5.], raw: [10.5, 5.1], reach: 1., snap: Snap::Point(i), additive: false, double: false });
        let g = app.s.doc.sketch_geometry(id).unwrap();
        println!("T5 chain close: named={named:?}; status={}; points={:?}; constraints={:?}", status(&cx, &app), g.points, g.constraints.iter().map(|(_, c)| format!("{c:?}")).collect::<Vec<_>>());
    }

    // Drag a free point onto the crossing.
    let (mut cx, mut app, id) = new_sketch();
    let h = app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([2., 20.]), b: At([30., 20.]) }).unwrap();
    app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([10., 12.]), b: At([10., 29.]) }).unwrap();
    let v = app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([10.4, 10.]), b: At([10.4, 28.]) }).unwrap();
    let pt = app.s.doc.sketch_add_point(id, [40., 40.], &[]).unwrap();
    let idx = crate::features::sketch(&app.s.doc, id).unwrap().points.iter().filter(|(k, _)| !crate::features::sketch(&app.s.doc, id).unwrap().is_datum_point(*k)).position(|(k, _)| *k == pt).unwrap();
    app.s.editor.as_mut().unwrap().drawing.choose(crate::SketchTool::Pick);
    viewport(&mut cx, &mut app, ViewportAction::SketchDragBegin { index: idx });
    viewport(&mut cx, &mut app, ViewportAction::SketchDrag { point: [10., 20.], snap: Snap::Grid, reach: 1. });
    let during = status(&cx, &app);
    let lit = app.s.editor.as_ref().unwrap().on_curve.as_ref().map(|o| (o.at, o.ties.clone()));
    viewport(&mut cx, &mut app, ViewportAction::SketchDragEnd);
    let g = app.s.doc.sketch_geometry(id).unwrap();
    println!("T5 drag (pointer = grid (10,20) since a windowless test has no raw pointer): during={during} lit={lit:?} saved={:?} ties={:?} h={h} v={v}", g.points.iter().find(|(k, _)| *k == pt), ties_of(&app, id, pt));
}
