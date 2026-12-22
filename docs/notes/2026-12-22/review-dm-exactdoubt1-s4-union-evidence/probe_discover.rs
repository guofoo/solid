use solid_engine::{Mesh, MeshEngine, Outline, Plane, P3, Solid};
use solid_model::{Document, ItemId, Plane3};
use std::time::Duration;

const AS_BEFORE: &str = "The exact kernel cannot keep this Chamfer at its size along both faces, so it is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.";
const R: f64 = 2.5;
const W0: f64 = 20.;
const D0: f64 = 10.;
const W1: f64 = 36.;
const D1: f64 = 18.;
const X1: f64 = 4.;
const H: f64 = 40.;

fn make_stock(d: &mut Document, p: f64) -> ItemId {
    let a = d.add_sketch_placed(Plane::Xz, [p, 0., 0.], [0.; 3]).unwrap();
    d.sketch_add(a, Outline::Rect { center: [0.; 2], size: [W0, D0] }).unwrap();
    let b = d.add_sketch_placed(Plane::Xz, [p + X1, H, 0.], [0.; 3]).unwrap();
    d.sketch_add(b, Outline::Rect { center: [0.; 2], size: [W1, D1] }).unwrap();
    let loft = d.loft(&[a, b]).unwrap();
    d.fillet(loft, R, vec![[p, 0., D0 / 2.]]).unwrap()
}

fn bottom_pick(p: f64) -> P3 {
    let x0 = W0 / 2.;
    let z0 = D0 / 2.;
    let bz = (D1 / 2. - z0) / H;
    let zc = z0 + bz * R - R * (1. + bz * bz).sqrt();
    [p + x0, 0., 0.5 * (zc - z0)]
}

fn link_of(m: &Mesh) -> &'static str {
    match (m.exact, m.approximation_reason()) {
        (true, _) => "Exact",
        (false, Some(AS_BEFORE)) => "Link3_AsBefore",
        (false, _) if !m.finish_runs.is_empty() => "Link2_AtSize",
        (false, _) => "Link4_Plain",
    }
}

fn main() {
    let budget = Duration::from_secs(120);
    // Test stock exactness at home, 1e6, 1e7, and out-and-back
    for &p in &[0., 1e6, 1e7] {
        let mut d = Document::new();
        let st = make_stock(&mut d, p);
        let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(st).unwrap();
        let m = MeshEngine::new().build_within(&solid, budget).unwrap();
        println!("STOCK p={p:e} exact={} V={:.9} err={:.9e} A={:.6}", m.exact, m.volume, m.shown_volume(0.).error, m.area);
        if p > 0. {
            let back_p = Solid::Placed { solid: Box::new(solid.clone()), position: [-p, 0., 0.], rotation: [0.; 3] };
            let mp = MeshEngine::new().build_within(&back_p, budget).unwrap();
            println!("STOCK_PLACE p={p:e} exact={} V={:.9} err={:.9e}", mp.exact, mp.volume, mp.shown_volume(0.).error);
            let mut dm = Document::new();
            let stm = make_stock(&mut dm, p);
            let mir = dm.mirror_with_mode(stm, Plane3::Yz, p / 2., false, true).unwrap();
            let sm = Document::from_json(&dm.to_json()).unwrap().tagged_solid_of(mir).unwrap();
            let mm = MeshEngine::new().build_within(&sm, budget).unwrap();
            println!("STOCK_MIRROR p={p:e} exact={} V={:.9} err={:.9e}", mm.exact, mm.volume, mm.shown_volume(0.).error);
        }
    }
    // Test chamfer sizes for Link 2, Link 3, Link 4 (Plain)
    for &size in &[1.6, 2.45, 2.47, 2.48, 2.49, 2.6, 2.8] {
        for &p in &[0., 1e6, 1e7] {
            let mut d = Document::new();
            let st = make_stock(&mut d, p);
            let ch = d.chamfer(st, size, vec![bottom_pick(p)]).unwrap();
            let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(ch).unwrap();
            match MeshEngine::new().build_within(&solid, budget) {
                Ok(m) => println!("CHAMFER size={size} p={p:e} link={} V={:.6} err={:.6} reason={:?}", link_of(&m), m.shown_volume(0.).value, m.shown_volume(0.).error, m.approximation_reason()),
                Err(e) => println!("CHAMFER size={size} p={p:e} ERR={}", e.message),
            }
        }
    }
}
