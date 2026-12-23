use solid_engine::MeshEngine;
use solid_model::{CombineMode, Document, Shape, ShapeKind};
use std::time::Duration;

const FINAL: Duration = Duration::from_secs(120);

#[test]
fn probe_stack_edges_and_clear_foot() {
    // 1. Check all edges of Union 1 in stack.solid.unchecked
    let stack_json = include_str!("../../../docs/notes/2026-12-14/review-bj-evidence/stack.solid.unchecked");
    let doc = Document::from_json(stack_json).unwrap();
    let stock_s = doc.tagged_solid_of(3).unwrap();
    let stock_m = MeshEngine::new().build_within(&stock_s, FINAL).unwrap();
    println!("=== Union 1 edges in stack.solid.unchecked ({} edges) ===", stock_m.edge_info.len());
    for (i, ei) in stock_m.edge_info.iter().enumerate() {
        let run = stock_m.tangent_run(&[i]);
        let run_len: f64 = run.iter().map(|&e| stock_m.edge_info[e].length).sum();
        let desc = stock_m.edge_description(i).unwrap_or("?");
        let mut results = Vec::new();
        for (tool, size, round) in [("C1", 1.0, false), ("F2", 2.0, true)] {
            let mut d = Document::from_json(stack_json).unwrap();
            let fid = if round { d.fillet(3, size, vec![ei.middle]).unwrap() } else { d.chamfer(3, size, vec![ei.middle]).unwrap() };
            let s = d.tagged_solid_of(fid).unwrap();
            match MeshEngine::new().build_within(&s, FINAL) {
                Ok(m) => results.push(format!("{tool}=OK(exact={},runs={})", m.exact, m.finish_runs.len())),
                Err(e) => results.push(format!("{tool}=ERR({})", &e.message[..e.message.len().min(40)])),
            }
        }
        println!(
            "  edge[{i:2}] mid=({:6.2},{:6.2},{:6.2}) len={:6.3} run=({} edges, {:6.3} mm) desc={desc:?} | {}",
            ei.middle[0], ei.middle[1], ei.middle[2], ei.length, run.len(), run_len, results.join(" | ")
        );
    }

    // 2. Check clear-foot part (Cylinder at (0, 10, 5), 5 mm clear of front edge z=20)
    println!("\n=== Clear-foot part (Cylinder at (0, 10, 5)) ===");
    let mut clear_doc = Document::new();
    let b = clear_doc.add(ShapeKind::Box);
    clear_doc.set_shape(b, Shape::Box { width: 60., height: 10., depth: 40. });
    clear_doc.set_position(b, [0., 0., 0.]);
    let c = clear_doc.add(ShapeKind::Cylinder);
    clear_doc.set_shape(c, Shape::Cylinder { radius: 10., height: 10. });
    clear_doc.set_position(c, [0., 10., 5.]);
    let u = clear_doc.combine(CombineMode::Union, &[b, c]).unwrap();

    let stock_v = 24000.0 + 1000.0 * std::f64::consts::PI;
    let stock_a = 6800.0 + 200.0 * std::f64::consts::PI;
    let f_hand_v = stock_v - (1.0 - std::f64::consts::FRAC_PI_4) * 4.0 * 60.0;
    let f_hand_a = stock_a + 62.0 * std::f64::consts::PI - 248.0;
    let c_hand_v = stock_v - 30.0;
    let c_hand_a = stock_a + 60.0 * 2f64.sqrt() - 121.0;

    for (name, round, size, hv, ha) in [
        ("Fillet2", true, 2.0, f_hand_v, f_hand_a),
        ("Chamfer1", false, 1.0, c_hand_v, c_hand_a),
    ] {
        let mut d = Document::from_json(&clear_doc.to_json()).unwrap();
        let fid = if round { d.fillet(u, size, vec![[-15., 5., 20.]]).unwrap() } else { d.chamfer(u, size, vec![[-15., 5., 20.]]).unwrap() };
        let s = d.tagged_solid_of(fid).unwrap();
        for (mode, mut eng) in [("normal", MeshEngine::new()), ("mesh_only", MeshEngine::mesh_only())] {
            let m = eng.build_within(&s, FINAL).unwrap();
            let sv = m.shown_volume(0.);
            let sa = m.shown_area(0.);
            let iv = (sv.value - hv).abs() <= sv.error + 1e-9;
            let ia = (sa.value - ha).abs() <= sa.error + 1e-9;
            println!(
                "  clear_{name}_{mode:9} | exact={} | V={:.6}±{:.6} (hand={hv:.6}, in={iv}) | A={:.6}±{:.6} (hand={ha:.6}, in={ia})",
                m.exact, sv.value, sv.error, sa.value, sa.error
            );
        }
    }
}
