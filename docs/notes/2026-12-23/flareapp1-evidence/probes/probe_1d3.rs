use solid_engine::MeshEngine;
use solid_model::{CombineMode, Document, Shape, ShapeKind};
use std::time::Duration;

const FINAL: Duration = Duration::from_secs(120);

fn build_tilted_top_doc() -> (Document, u64, [f64; 3], [f64; 3]) {
    let mut doc = Document::new();
    let b1 = doc.add(ShapeKind::Box);
    doc.set_shape(b1, Shape::Box { width: 40., height: 20., depth: 40. });
    doc.set_position(b1, [0., 0., 0.]);
    let f1 = doc.fillet(b1, 8.0, vec![[20., 0., 20.]]).unwrap();
    let b2 = doc.add(ShapeKind::Box);
    doc.set_shape(b2, Shape::Box { width: 100., height: 20., depth: 100. });
    doc.set_position(b2, [0., 15., 0.]);
    doc.set_rotation(b2, [15., 0., 0.]);
    let cut = doc.combine(CombineMode::Cut, &[f1, b2]).unwrap();
    let r15 = 15f64.to_radians();
    let y_front = 15. - 10. / r15.cos() - 20. * r15.tan();
    let pick = [0., y_front, 20.];
    let seed = [-20., -10., 0.]; // bottom-left straight edge (40 mm, 1 edge, apart from top!)
    (doc, cut, pick, seed)
}

#[test]
fn probe_1d3_tagged() {
    let (doc, body, pick, seed) = build_tilted_top_doc();
    let stock_s = doc.tagged_solid_of(body).unwrap();
    let stock_m = MeshEngine::new().build_within(&stock_s, FINAL).unwrap();
    let pe = stock_m.edge_at(pick).unwrap();
    let prun = stock_m.tangent_run(&[pe as usize]);
    let prun_len: f64 = prun.iter().map(|&e| stock_m.edge_info[e].length).sum();
    let se = stock_m.edge_at(seed).unwrap();
    let srun = stock_m.tangent_run(&[se as usize]);
    let srun_len: f64 = srun.iter().map(|&e| stock_m.edge_info[e].length).sum();
    println!(
        "tilted_top stock exact={} V={:.3} | pick_len={:.3} pre_run=({} edges, {:.3} mm) | seed_len={:.3} seed_run=({} edges, {:.3} mm)",
        stock_m.exact, stock_m.volume, stock_m.edge_info[pe as usize].length, prun.len(), prun_len,
        stock_m.edge_info[se as usize].length, srun.len(), srun_len
    );
    for (name, pts, round, size) in [
        ("Fillet2 pick", vec![pick], true, 2.0),
        ("Chamfer1 pick", vec![pick], false, 1.0),
        ("Fillet2 seed+pick", vec![seed, pick], true, 2.0),
        ("Chamfer1 seed+pick", vec![seed, pick], false, 1.0),
        ("Fillet2 seed", vec![seed], true, 2.0),
        ("Chamfer1 seed", vec![seed], false, 1.0),
    ] {
        let mut d = Document::from_json(&doc.to_json()).unwrap();
        let fid = if round { d.fillet(body, size, pts).unwrap() } else { d.chamfer(body, size, pts).unwrap() };
        let s = d.tagged_solid_of(fid).unwrap();
        match MeshEngine::new().build_within(&s, FINAL) {
            Ok(m) => {
                let sv = m.shown_volume(0.);
                println!(
                    "  {name:20} | OK | exact={} | runs={:?} | V={:.3} (±{:.3}) | reason={:?}",
                    m.exact, m.finish_runs, sv.value, sv.error, m.approximation_reason()
                );
            }
            Err(e) => {
                println!("  {name:20} | ERR | {:?}", e.message);
            }
        }
    }
}
