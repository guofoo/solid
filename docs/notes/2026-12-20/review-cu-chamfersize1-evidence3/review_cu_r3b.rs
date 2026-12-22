//! Review CU, third read, probe b (scratch; copied into crates/model/tests for one run, then removed).
use solid_engine::{Mesh, MeshEngine, Outline, Plane, Solid};
use solid_model::{Document, ItemId};
use std::{io::Write, sync::Arc, time::Duration};

fn budget() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}
fn line(name: &str, r: &Result<Arc<Mesh>, solid_engine::BuildError>) {
    match r {
        Ok(m) => {
            let s = m.shown_volume(0.);
            println!("ROW {name} | exact={} V={:.9} shown={:.6}+-{:.6} reason={:?}", m.exact, m.volume, s.value, s.error, m.approximation_reason());
        }
        Err(e) => println!("ROW {name} | FAILED {}", e.message),
    }
    std::io::stdout().flush().unwrap();
}

/// The rows of chamfer_size.rs fillet_tangent_chain_chamfer_under_at_and_over_radius_through_engine.
#[test]
fn review_cu_r3b_box() {
    let cube = || Solid::Placed { solid: Box::new(Solid::Box { size: [20.0; 3] }), position: [10.0; 3], rotation: [0.0; 3] };
    let mut eng = MeshEngine::new();
    for (r, sizes) in [(1.0, vec![0.5, 1.0, 1.5]), (2.0, vec![1.0, 2.0, 3.0]), (3.0, vec![1.0, 2.0, 3.0, 4.0]), (5.0, vec![2.0, 3.0, 5.0, 6.0])] {
        let fil = Solid::Fillet { solid: Box::new(cube()), radius: r, edges: vec![[10.0, 0.0, 20.0]] };
        for s in sizes {
            let ch = Solid::Chamfer { solid: Box::new(fil.clone()), size: s, edges: vec![[20.0, 10.0, 20.0]] };
            line(&format!("box R={r} S={s}"), &eng.build_within(&ch, budget()));
        }
    }
}

const A: f64 = 7. / 40.;
const B: f64 = 3.5 / 40.;

#[test]
fn review_cu_r3b_fit() {
    let mut d = Document::new();
    let mut ids = vec![];
    for (y, w, dd) in [(0., 16., 8.), (40., 30., 15.)] {
        let id = d.add_sketch_placed(Plane::Xz, [0., y, 0.], [0.; 3]).unwrap();
        d.sketch_add(id, Outline::Rect { center: [0.; 2], size: [w, dd] }).unwrap();
        ids.push(id);
    }
    let l: ItemId = d.loft(&ids).unwrap();
    let f = d.fillet(l, 2., vec![[0., 0., 4.]]).unwrap();
    let stock = MeshEngine::new().build_within(&d.tagged_solid_of(f).unwrap(), budget()).unwrap();
    let zc = 4. + 2. * B - 2. * B.hypot(1.);
    let phi = 42.5f64.to_radians();
    let arcp = { let y = 2. - 2. * phi.cos(); [8. + A * y, y, zc + 2. * phi.sin()] };
    let mids: Vec<[f64; 3]> = [[11.5, 20., 5.75], arcp, [8., 0., -1.]].iter().map(|p| stock.edge(stock.edge_at(*p).unwrap()).unwrap().middle).collect();
    for s in [1.85, 1.9, 1.95, 1.99] {
        for (name, picks) in [("all-three", mids.clone()), ("arc", vec![mids[1]]), ("side-point", vec![[11.5, 20., 5.75]])] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let c = dd.chamfer(f, s, picks).unwrap();
            line(&format!("fit {name} S={s}"), &MeshEngine::new().build_within(&dd.tagged_solid_of(c).unwrap(), budget()));
        }
    }
}
