
// ---- review L ties3 second round probes (throw-away) ----
fn r_case(cx: &mut Cx, app: &mut App, id: ItemId, pointer: P2, reach: f64, tag: &str) {
    let before: Vec<u32> = app.s.doc.sketch_geometry(id).unwrap().points.iter().map(|(k, _)| *k).collect();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| placed_case(cx, app, id, pointer, reach)));
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let sk = crate::features::sketch(&app.s.doc, id).unwrap();
    let new: Vec<_> = g.points.iter().filter(|(k, _)| !before.contains(k) && !sk.is_datum_point(*k)).map(|(k, p)| (*k, *p, sk.is_part_point(*k))).collect();
    let cons: Vec<String> = g.constraints.iter().filter(|(_, c)| new.iter().any(|(p, _, part)| !part && format!("{c:?}").contains(&format!("{p}")))).map(|(_, c)| format!("{c:?}")).collect();
    match r {
        Ok(said) => println!("RULE {tag} reach={reach} pointer={pointer:?}: AGREE; said={said:?}\n   saved new={new:?} cons={cons:?}"),
        Err(e) => println!("RULE {tag} reach={reach} pointer={pointer:?}: DISAGREE {:?}\n   saved new={new:?} cons={cons:?}", e.downcast_ref::<String>()),
    }
}

#[test]
fn r_finding3_and_the_rule() {
    // Finding 3's four cases.
    let cases: Vec<(&str, Vec<[P2; 2]>, P2)> = vec![
        ("end-vs-curve", vec![[[2., 20.], [30., 20.]], [[12.9, 21.], [12.9, 40.]]], [12.3, 20.3]),
        ("crossing-vs-curve", vec![[[2., 20.], [30., 20.]], [[13.2, 10.], [13.2, 30.]]], [12.3, 20.]),
        ("origin-vs-curve", vec![[[-10., 0.7], [10., 0.7]]], [0.3, 0.7]),
        ("crossing-off-trimmed", vec![[[0., 20.], [19.5, 20.]], [[20., 0.], [20., 40.]]], [20.1, 20.2]),
        // The rule: a line's own far end along the line, near but not at it.
        ("own-end-0.7-along", vec![[[0., 5.], [10., 5.]]], [9.3, 5.05]),
        ("own-end-0.95-along", vec![[[0., 5.], [10., 5.]]], [9.05, 5.0]),
        // Two curves nearly as near, a point on the farther.
        ("point-on-farther", vec![[[0., 5.], [20., 5.]], [[0., 5.61], [5., 5.61]]], [5.3, 5.3]),
    ];
    for (tag, lines, pointer) in cases {
        for reach in [2.0, 1.0, 0.2] {
            let (mut cx, mut app, id) = new_sketch();
            for [a, b] in &lines { app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At(*a), b: At(*b) }).unwrap(); }
            press(&mut cx, &mut app, ids!(sketch_point));
            r_case(&mut cx, &mut app, id, pointer, reach, tag);
        }
    }
}

#[test]
fn r_part_cases() {
    for case in ["corner-with-line-through", "collinear-longer", "collinear-shorter", "crossing-edge-line", "edge-alone", "corner-next-to-sketch-point"] {
        for reach in [2.0, 1.0, 0.2] {
            let (mut cx, mut app, id) = face_sketch();
            let edges: Vec<[P2; 2]> = app.s.part_sketches[&id].edges.iter().filter_map(|e| e.curve?.ends()).collect();
            // The first straight edge, its corner a, direction d.
            let [a, b] = edges[0];
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
            let n = [-d[1], d[0]];
            let p = |t: f64, o: f64| [a[0] + t * d[0] + o * n[0], a[1] + t * d[1] + o * n[1]];
            let pointer = match case {
                "corner-with-line-through" => { app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At(p(-5., -5.)), b: At(p(5., 5.)) }).unwrap(); p(0.3, 0.3) }
                "collinear-longer" => { app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At(p(-5., 0.)), b: At(p(l + 5., 0.)) }).unwrap(); p(l / 2. + 0.37, 0.1) }
                "collinear-shorter" => { app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At(p(3., 0.)), b: At(p(9., 0.)) }).unwrap(); p(6.37, 0.1) }
                "crossing-edge-line" => { app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At(p(6.4, -5.)), b: At(p(6.4, 5.)) }).unwrap(); p(6.1, 0.2) }
                "edge-alone" => p(6.37, 0.1),
                _ => { app.s.doc.sketch_add_point(id, p(0.5, 0.5), &[]).unwrap(); p(0.3, 0.3) }
            };
            press(&mut cx, &mut app, ids!(sketch_point));
            r_case(&mut cx, &mut app, id, pointer, reach, case);
        }
    }
}

/// Alt (Free) over a part edge and a crossing.
#[test]
fn r_alt() {
    let (mut cx, mut app, id) = face_sketch();
    let [a, _] = app.s.part_sketches[&id].edges.iter().filter_map(|e| e.curve?.ends()).next().unwrap();
    app.sketch_hover_at(&mut cx, a, a, Snap::Free, 1.);
    let said = status(&cx, &app);
    viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: a, raw: a, reach: 1., snap: Snap::Free, additive: false, double: false });
    let g = app.s.doc.sketch_geometry(id).unwrap();
    println!("RULE alt on a part corner: said={said:?} saved={:?} constraints={}", g.points.last(), g.constraints.len());
}

/// Chain corners: a Line chain whose corners land on a crossing, on a part edge, on a part corner beside a sketch point.
#[test]
fn r_chain_corners() {
    let (mut cx, mut app, id) = face_sketch();
    let edges: Vec<[P2; 2]> = app.s.part_sketches[&id].edges.iter().filter_map(|e| e.curve?.ends()).collect();
    let [a, b] = edges[0];
    println!("CHAIN edge0 {a:?} {b:?}");
    let l1 = app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([-10., 2.3]), b: At([10., 2.3]) }).unwrap();
    let l2 = app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([3.4, -10.]), b: At([3.4, 10.]) }).unwrap();
    let sp = app.s.doc.sketch_add_point(id, [a[0] + 0.5 * (b[0] - a[0]).signum(), a[1] + 0.4], &[]).unwrap();
    press(&mut cx, &mut app, ids!(sketch_line));
    let mut said = vec![];
    for (raw, grid) in [([3.5, 2.2], [3., 2.]), ([a[0] * 0.5 + b[0] * 0.5 + 0.1, a[1] * 0.5 + b[1] * 0.5 + 0.2], [(a[0] * 0.5 + b[0] * 0.5).round(), (a[1] * 0.5 + b[1] * 0.5).round()]), ([a[0] + 0.2, a[1] + 0.1], [a[0].round(), a[1].round()])] {
        app.sketch_hover_at(&mut cx, raw, grid, Snap::Grid, 1.);
        let named = app.s.editor.as_ref().unwrap().on_curve.clone();
        said.push((status(&cx, &app), named.map(|o| (o.at, o.ties))));
        viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: grid, raw, reach: 1., snap: Snap::Grid, additive: false, double: false });
    }
    press(&mut cx, &mut app, ids!(finish_sketch));
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let sk = crate::features::sketch(&app.s.doc, id).unwrap();
    for s in &said { println!("CHAIN named {:?}", s.1); }
    println!("CHAIN l1={l1} l2={l2} sp={sp}; points={:?}", g.points.iter().map(|(k, p)| (*k, *p, sk.is_part_point(*k))).collect::<Vec<_>>());
    println!("CHAIN constraints={:?}", g.constraints.iter().map(|(_, c)| format!("{c:?}")).collect::<Vec<_>>());
}
