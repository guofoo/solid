use solid_engine::{MeshEngine, Outline, Plane, Segment};
use solid_model::Document;
use std::f64::consts::FRAC_PI_2;
use std::time::Duration;

const FINAL: Duration = Duration::from_secs(120);

#[test]
fn generate_flared_arc() {
    let mut d = Document::new();
    let sk = d.add_sketch(Plane::Xy);
    d.sketch_add(
        sk,
        Outline::Path {
            start: [-0.2, 0.],
            segments: vec![
                Segment::Line { to: [0.2, 0.] },
                Segment::Arc {
                    through: [0.2 + 5. * (0.5f64).sqrt(), 5. - 5. * (0.5f64).sqrt()],
                    to: [5.2, 5.],
                },
                Segment::Line { to: [5.2, 20.] },
                Segment::Line { to: [-10.2, 20.] },
                Segment::Line { to: [-10.2, 10.] },
                Segment::Line { to: [-0.2, 0.] },
            ],
        },
    )
    .unwrap();
    let ext = d.extrude(sk, 10.0).unwrap();
    let pick = [0., 0., 10.];
    let seed = [-2.5, 20., 10.]; // back top edge: 15.4 mm, apart from front+right run

    let sm = MeshEngine::new().build_within(&d.tagged_solid_of(ext).unwrap(), FINAL).unwrap();
    let pe = sm.edge_at(pick).unwrap();
    let prun = sm.tangent_run(&[pe as usize]);
    let prun_len: f64 = prun.iter().map(|&e| sm.edge_info[e].length).sum();
    let se = sm.edge_at(seed).unwrap();
    let srun = sm.tangent_run(&[se as usize]);
    let srun_len: f64 = srun.iter().map(|&e| sm.edge_info[e].length).sum();
    let hand_run = 0.4 + 5.0 * FRAC_PI_2 + 15.0;
    println!(
        "flared-arc: id={ext} exact={} pick_len={:.6} pre_run=({} edges, {prun_len:.6} mm, hand={hand_run:.6}) | seed_len={:.6} seed_run=({} edges, {srun_len:.6} mm)",
        sm.exact, sm.edge_info[pe as usize].length, prun.len(), sm.edge_info[se as usize].length, srun.len()
    );

    for (label, pts, round, size) in [
        ("F2 pick", vec![pick], true, 2.0),
        ("F2 seed+pick", vec![seed, pick], true, 2.0),
        ("F2 seed", vec![seed], true, 2.0),
        ("F2 every", vec![], true, 2.0),
        ("C1 pick", vec![pick], false, 1.0),
        ("C1 seed+pick", vec![seed, pick], false, 1.0),
        ("C1 seed", vec![seed], false, 1.0),
        ("C1 every", vec![], false, 1.0),
    ] {
        let mut dc = Document::from_json(&d.to_json()).unwrap();
        let fid = if round {
            dc.fillet(ext, size, pts).unwrap()
        } else {
            dc.chamfer(ext, size, pts).unwrap()
        };
        match MeshEngine::new().build_within(&dc.tagged_solid_of(fid).unwrap(), FINAL) {
            Ok(m) => {
                let own = m.finish_runs.iter().find(|r| r.owner == fid);
                println!("  {label:14} | OK  | exact={} | own_run={own:?} | V={:.3} | reason={:?}", m.exact, m.volume, m.approximation_reason());
            }
            Err(e) => println!("  {label:14} | ERR | {:?}", e.message),
        }
    }
    std::fs::write("../../app/src/finish/reach_parts/flared-arc.solid", d.to_json()).unwrap();
    println!("WROTE app/src/finish/reach_parts/flared-arc.solid");
}
