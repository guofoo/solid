
// ---- review L ties3 probes (throw-away) ----
fn l_face_sketch() -> (Cx, App, ItemId) {
    let (mut cx, mut app, id) = new_sketch();
    let stock = app.s.doc.add(solid_model::ShapeKind::Box);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let face = mesh.face_info.iter().position(|f| f.normal == Some([0., 1., 0.])).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    app.s.doc.attach_sketch(id, stock, name.clone(), grid, plane, (frame.position, frame.rotation)).unwrap();
    app.s.part_sketches.insert(id, crate::part_sketch::Support::on_face(&mesh, &name, frame).unwrap());
    (cx, app, id)
}
fn l_saved(app: &App, id: ItemId, before: &[u32]) -> String {
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let new: Vec<_> = g.points.iter().filter(|(k, _)| !before.contains(k)).cloned().collect();
    let sk = crate::features::sketch(&app.s.doc, id).unwrap();
    let cons: Vec<String> = g.constraints.iter().filter(|(_, c)| new.iter().any(|(p, _)| format!("{c:?}").contains(&format!("({p},")) || format!("{c:?}").contains(&format!(", {p})")))).map(|(_, c)| format!("{c:?}")).collect();
    format!("new points {:?}; constraints {:?}; part_curves {}", new, cons, sk.part_curves.len())
}
fn l_hover_click(cx: &mut Cx, app: &mut App, id: ItemId, pointer: P2, snap: Snap, point: P2, reach: f64) -> (String, String) {
    viewport(cx, app, ViewportAction::SketchHover { point, snap, reach });
    let hovered = status(cx, app);
    let lit = app.s.editor.as_ref().unwrap().on_curve.as_ref().map(|o| format!("{:?}", o.at));
    let before: Vec<u32> = app.s.doc.sketch_geometry(id).unwrap().points.iter().map(|(k, _)| *k).collect();
    viewport(cx, app, ViewportAction::SketchClick { point, raw: pointer, reach, snap, additive: false, double: false });
    (format!("{hovered} [on_curve.at={lit:?}]"), format!("{} | status after: {}", l_saved(app, id, &before), status(cx, app)))
}

/// T1/T2: a sketch line beside (0.5 mm) or on (collinear with) a projected edge of the part.
#[test]
fn t1_projected_edge_beside_or_under_a_sketch_line() {
    for case in ["beside", "collinear", "crossing"] {
        let (mut cx, mut app, id) = l_face_sketch();
        let edges: Vec<_> = app.s.part_sketches[&id].edges.iter().filter_map(|e| e.curve.and_then(|c| c.ends())).collect();
        println!("T1 {case} projected edges {:?}", edges);
        let [a, b] = edges[0];
        // A unit direction and an inward normal (towards the face centre).
        let d = [b[0] - a[0], b[1] - a[1]]; let len = d[0].hypot(d[1]); let d = [d[0] / len, d[1] / len];
        let mid = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
        let mut n = [-d[1], d[0]]; if n[0] * -mid[0] + n[1] * -mid[1] < 0. { n = [-n[0], -n[1]]; }
        let off = match case { "beside" => 0.5, "collinear" => 0.0, _ => 0.0 };
        let p = |t: f64, o: f64| [mid[0] + t * d[0] + o * n[0], mid[1] + t * d[1] + o * n[1]];
        let line = if case == "crossing" {
            // a drawn line across the projected edge, crossing it at mid + 0.3 d (beside a grid point?)
            let c = p(0.3, 0.);
            app.s.doc.sketch_add_curve(id, solid_model::LooseCurve::Line { a: solid_model::SketchPoint::At([c[0] - 5. * n[0], c[1] - 5. * n[1]]), b: solid_model::SketchPoint::At([c[0] + 5. * n[0], c[1] + 5. * n[1]]) }).unwrap()
        } else {
            app.s.doc.sketch_add_curve(id, solid_model::LooseCurve::Line { a: solid_model::SketchPoint::At(p(-6., off)), b: solid_model::SketchPoint::At(p(6., off)) }).unwrap()
        };
        press(&mut cx, &mut app, ids!(sketch_point));
        let pointer = if case == "crossing" { p(0.3, 0.) } else { p(0.13, off) };
        let grid = pointer.map(f64::round);
        let (h, c) = l_hover_click(&mut cx, &mut app, id, pointer, Snap::Grid, grid, 1.0);
        println!("T1 {case} line={line} pointer={pointer:?} grid={grid:?}\nT1 {case} HOVER: {h}\nT1 {case} SAVED: {c}");
    }
}

/// T3: kind first. A line end (a point) 0.9 mm away inside reach 1, against a second line dead
/// under the pointer; and a crossing 0.95 away against a curve dead on.
#[test]
fn t3_kind_before_distance() {
    use solid_model::{LooseCurve::Line, SketchPoint::At};
    for case in ["end-vs-curve", "crossing-vs-curve", "origin-vs-curve"] {
        let (mut cx, mut app, id) = new_sketch();
        let pointer: P2;
        match case {
            "end-vs-curve" => {
                app.s.doc.sketch_add_curve(id, Line { a: At([2., 20.]), b: At([30., 20.]) }).unwrap();
                app.s.doc.sketch_add_curve(id, Line { a: At([12.9, 21.]), b: At([12.9, 40.]) }).unwrap(); // its end (12.9, 21) is 0.9 above-right
                pointer = [12.3, 20.3];
            }
            "crossing-vs-curve" => {
                app.s.doc.sketch_add_curve(id, Line { a: At([2., 20.]), b: At([30., 20.]) }).unwrap();
                app.s.doc.sketch_add_curve(id, Line { a: At([13.2, 10.]), b: At([13.2, 30.]) }).unwrap();
                pointer = [12.3, 20.0];
            }
            _ => {
                app.s.doc.sketch_add_curve(id, Line { a: At([-10., 0.7]), b: At([10., 0.7]) }).unwrap();
                pointer = [0.3, 0.7];
            }
        }
        press(&mut cx, &mut app, ids!(sketch_point));
        let (h, c) = l_hover_click(&mut cx, &mut app, id, pointer, Snap::Grid, pointer.map(f64::round), 1.0);
        println!("T3 {case} pointer={pointer:?}\nT3 {case} HOVER: {h}\nT3 {case} SAVED: {c}");
    }
}
