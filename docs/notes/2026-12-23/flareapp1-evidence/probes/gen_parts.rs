use solid_engine::{MeshEngine, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, Shape, ShapeKind};
use std::time::Duration;

const FINAL: Duration = Duration::from_secs(120);

#[test]
fn generate_and_verify_parts() {
    // 1. triangle-fillet.solid: 4-point trapezoid extruded 3 mm + Fillet 1 radius 2 mm
    let mut d = Document::new();
    let sk = d.add_sketch(Plane::Xy);
    d.sketch_add(
        sk,
        Outline::Path {
            start: [-0.25, 0.],
            segments: vec![
                Segment::Line { to: [0.25, 0.] },
                Segment::Line { to: [10.25, 10.] },
                Segment::Line { to: [-10.25, 10.] },
                Segment::Line { to: [-0.25, 0.] },
            ],
        },
    )
    .unwrap();
    let ext = d.extrude(sk, 3.0).unwrap();
    let fil = d.fillet(ext, 2.0, vec![[0., 0., 3.]]).unwrap();
    let s = d.tagged_solid_of(fil).unwrap();
    let m = MeshEngine::new().build_within(&s, FINAL).unwrap();
    let flat = m.face_info.iter().filter(|f| f.normal.is_some()).count();
    let curved = m.face_info.iter().filter(|f| f.normal.is_none()).count();
    println!(
        "triangle-fillet: id={fil} name={:?} exact={} flat_faces={flat} curved_faces={curved} V={:.3} reason={:?}",
        d.item(fil).unwrap().name,
        m.exact,
        m.volume,
        m.approximation_reason()
    );
    assert!(!m.exact && flat > 0 && curved > 0);
    std::fs::write("../../app/src/refresh/tests/bar_answers/triangle-fillet.solid", d.to_json()).unwrap();

    // 2. Check tilted.solid at y=14.0 (clean full cut across top of Box 40x20x40 + Fillet R8)
    for y_pos in [14.0, 14.5, 15.0] {
        let mut td = Document::new();
        let b1 = td.add(ShapeKind::Box);
        td.set_shape(b1, Shape::Box { width: 40., height: 20., depth: 40. });
        td.set_position(b1, [0., 0., 0.]);
        let f1 = td.fillet(b1, 8.0, vec![[20., 0., 20.]]).unwrap();
        let b2 = td.add(ShapeKind::Box);
        td.set_shape(b2, Shape::Box { width: 100., height: 20., depth: 100. });
        td.set_position(b2, [0., y_pos, 0.]);
        td.set_rotation(b2, [15., 0., 0.]);
        let cut = td.combine(CombineMode::Cut, &[f1, b2]).unwrap();
        let r15 = 15f64.to_radians();
        let y_front = y_pos - 10. / r15.cos() - 20. * r15.tan();
        let pick = [0., y_front, 20.];
        let seed = [-20., -10., 0.];
        let sm = MeshEngine::new().build_within(&td.tagged_solid_of(cut).unwrap(), FINAL).unwrap();
        let pe = sm.edge_at(pick).unwrap();
        let run = sm.tangent_run(&[pe as usize]);
        let run_len: f64 = run.iter().map(|&e| sm.edge_info[e].length).sum();
        let lens: Vec<f64> = run.iter().map(|&e| sm.edge_info[e].length).collect();
        let mut df = Document::from_json(&td.to_json()).unwrap();
        let f2 = df.fillet(cut, 2.0, vec![pick]).unwrap();
        let fm = MeshEngine::new().build_within(&df.tagged_solid_of(f2).unwrap(), FINAL);
        let mut dc = Document::from_json(&td.to_json()).unwrap();
        let c1 = dc.chamfer(cut, 1.0, vec![pick]).unwrap();
        let cm = MeshEngine::new().build_within(&dc.tagged_solid_of(c1).unwrap(), FINAL);
        let mut dfe = Document::from_json(&td.to_json()).unwrap();
        let f2e = dfe.fillet(cut, 2.0, vec![]).unwrap();
        let fme = MeshEngine::new().build_within(&dfe.tagged_solid_of(f2e).unwrap(), FINAL);
        let mut dce = Document::from_json(&td.to_json()).unwrap();
        let c1e = dce.chamfer(cut, 1.0, vec![]).unwrap();
        let cme = MeshEngine::new().build_within(&dce.tagged_solid_of(c1e).unwrap(), FINAL);
        println!(
            "tilted y={y_pos}: y_front={y_front:.6} stock_exact={} run=({} edges, {run_len:.6} mm, lens={lens:?})",
            sm.exact, run.len()
        );
        println!("  F2: {:?}", fm.as_ref().map(|m| (m.exact, m.finish_runs.iter().find(|r| r.owner == f2).cloned(), m.approximation_reason().map(str::to_owned))));
        println!("  C1: {:?}", cm.as_ref().map(|m| (m.exact, m.finish_runs.iter().find(|r| r.owner == c1).cloned(), m.approximation_reason().map(str::to_owned))));
        println!("  F2_every: {:?} | C1_every: {:?}", fme.as_ref().map(|m| m.exact).map_err(|e| e.message.clone()), cme.as_ref().map(|m| m.exact).map_err(|e| e.message.clone()));
        let _ = seed;
        if y_pos == 14.0 && fm.as_ref().is_ok_and(|m| !m.exact && m.finish_runs.iter().all(|r| r.owner != f2)) {
            std::fs::write("../../app/src/finish/reach_parts/tilted.solid", td.to_json()).unwrap();
            println!("  WROTE tilted.solid for y={y_pos}");
        }
    }
}
