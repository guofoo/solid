
// ---- review DX probe (removed after the run): FinishDetail rows against real documents ----
#[test]
fn probe_dx_finish_detail_rows_on_real_documents() {
    use solid_engine::{Outline, Plane};
    let budget = std::time::Duration::from_secs(120);
    let mut docs: Vec<(&str, solid_model::Document, ItemId)> = Vec::new();
    // 1. about.rs's flat Loft, Fillet 2 on the bottom +Z edge, Chamfer 1 on the side (N-465)
    {
        let mut d = solid_model::Document::new();
        let mut ids = vec![];
        for (y, r) in [(0., 8.), (40., 15.)] {
            let s = d.add_sketch_placed(Plane::Xz, [0., y, 0.], [0.; 3]).unwrap();
            d.sketch_add(s, Outline::Rect { center: [0.; 2], size: [2. * r, r] }).unwrap();
            ids.push(s);
        }
        let mut id = d.loft(&ids).unwrap();
        id = d.fillet(id, 2., vec![[0., 0., 4.]]).unwrap();
        id = d.chamfer(id, 1., vec![[11.5, 20., 5.75]]).unwrap();
        docs.push(("loft-fillet2-chamfer1", d, id));
    }
    // 2..: a 20 mm cube, Fillet R on one edge, Chamfer S over R on the tangent chain (N-511)
    for (r, s) in [(2.0, 3.0), (1.0, 1.5), (3.0, 4.0)] {
        let mut d = solid_model::Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 20., height: 20., depth: 20. });
        d.set_position(b, [10., 10., 10.]);
        let f = d.fillet(b, r, vec![[10., 0., 20.]]).unwrap();
        let c = d.chamfer(f, s, vec![[20., 10., 20.]]).unwrap();
        let name: &'static str = Box::leak(format!("cube-fillet{r}-chamfer{s}").into_boxed_str());
        docs.push((name, d, c));
    }
    // a cube with a Fillet on the three edges of one corner, large
    for r in [6.0, 9.0, 9.99] {
        let mut d = solid_model::Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 20., height: 20., depth: 20. });
        d.set_position(b, [10., 10., 10.]);
        let f = d.fillet(b, r, vec![[10., 20., 20.], [20., 20., 10.], [20., 10., 20.]]).unwrap();
        let name: &'static str = Box::leak(format!("cube-corner-fillet{r}").into_boxed_str());
        docs.push((name, d, f));
    }
    let mut rows = vec!["document\tengine answer\twin\tpanel text\tpanel rows\ttable key\ttable text\ttable rows".to_string()];
    for (name, doc, id) in docs {
        let solid = doc.tagged_solid_of(id).unwrap();
        let settled = MeshEngine::new().build_within(&solid, budget);
        let answer = match &settled {
            Ok(m) if m.exact => "exact".to_string(),
            Ok(m) => format!("about: {}", m.approximation_reason().unwrap_or("")),
            Err(e) => format!("failed: {}", e.message),
        };
        let json = doc.to_json();
        for &win_w in &WINDOW_WIDTHS {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            app.s.doc = solid_model::Document::from_json(&json).unwrap();
            app.s.set_input_rows(vec![id]);
            let _ = app.s.accept_body(id, settled.clone());
            app.refresh_panels(&mut cx);
            let mut target = UiCheckTarget::new(&mut cx);
            let body = app.ui.widget(&cx, ids!(body));
            for _ in 0..3 {
                target.draw(&mut cx, &body, dvec2(win_w, 1050.));
            }
            let text = app.ui.label(&cx, ids!(build_state)).text();
            let w = rect_of(&cx, &app, "build_state").size.x;
            let (panel_rows, _) = measure_rows(&mut cx, &app, "build_state", w, &text);
            // the table's row: the FinishDetail* row whose words differ only in figures
            let strip = |t: &str| t.chars().filter(|c| !c.is_ascii_digit() && *c != '.' && *c != '-').collect::<String>()
                .replace("fillet", "TOOL").replace("chamfer", "TOOL");
            let row = SETTLE_OUTCOMES.iter().find(|o| strip(o.text) == strip(&text));
            let (key, ttext, trows) = match row {
                Some(o) => {
                    let (n, _) = measure_rows(&mut cx, &app, "build_state", w, o.text);
                    (o.key, o.text, n.to_string())
                }
                None => ("(none)", "", "-".into()),
            };
            rows.push(format!("{name}\t{answer}\t{win_w}\t{text}\t{panel_rows}\t{key}\t{ttext}\t{trows}"));
        }
    }
    std::fs::write(
        "/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dx/item4-table.tsv",
        rows.join("\n") + "\n",
    )
    .unwrap();
}
