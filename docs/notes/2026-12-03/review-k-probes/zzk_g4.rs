//! Review K, digits4: bodies not in the table; the table's truths by the exact kernel.
use solid_engine::*;
use std::f64::consts::PI;
#[path = "common/facet_cases.rs"]
mod facet_cases;

fn cyl(r: f64, h: f64) -> Solid { Solid::Cylinder { radius: r, top_radius: r, height: h } }
fn at(s: Solid, p: [f64; 3], r: [f64; 3]) -> Solid { Solid::Placed { solid: Box::new(s), position: p, rotation: r } }
fn b(mode: BoolMode, a: Solid, t: Vec<Solid>) -> Solid { Solid::Boolean { mode, a: Box::new(a), tools: t } }
fn cell(what: &str, solid: &Solid, truth: f64) {
    let mesh = match MeshEngine::mesh_only().build(solid) { Ok(m) => m, Err(e) => { println!("G4 {what}: refused {}", e.message); return } };
    let v = mesh.shown_volume(0.);
    let written = v.shown();
    let step = shown_step(v.error);
    let off = (v.value - truth).abs();
    let bears = off.min((mesh.volume - truth).abs()).max(1e-9);
    let coarser = (step / shown_step(bears)).log10().round();
    let a = mesh.shown_area(0.);
    let verdict = if off > v.error { "OUTSIDE BOUND" } else if (written - truth).abs() > step { "UNTRUE DIGIT" } else if coarser > 2. { "TOO COARSE" } else { "ok" };
    println!("G4 {what}: truth {truth:.4}; triangles {:.4}; value {:.4} +- {:.4}; written about {written} (step {step}); margin {:.3}; {coarser} places coarser; area {:.3} +- {:.3} -> {}; {verdict}",
        mesh.volume, v.value, v.error, 1. - off / v.error, a.value, a.error, a.shown());
}
fn rounded(x: f64, y: f64, z: f64, r: f64) -> f64 { facet_cases::rounded(x, y, z, r) }
fn edge(r: f64, l: f64) -> f64 { facet_cases::edge(r, l) }

#[test]
fn zzk_g4_new_bodies() {
    let half_space = |rot: [f64; 3], n: [f64; 3]| at(Solid::Box { size: [400.; 3] }, n.map(|v| v * 200.), rot);
    let s30 = 30f64.to_radians();
    cell("1 a cylinder r10 h40 cut at 30 degrees through its centre", &b(BoolMode::Difference, cyl(10., 40.), vec![half_space([0., 0., 30.], [-s30.sin(), s30.cos(), 0.])]), PI * 100. * 40. / 2.);
    cell("2 a cone r10 h20 with a hole r2 down its axis", &b(BoolMode::Difference, Solid::Cylinder { radius: 10., top_radius: 0., height: 20. }, vec![cyl(2., 60.)]), PI * 100. * 20. / 3. - (PI * 4. * 16. + PI * 4. * 4. / 3.));
    cell("3 a torus 20/5 cut by a tilted plane through its centre", &b(BoolMode::Difference, Solid::Torus { radius: 20., tube: 5. }, vec![at(Solid::Box { size: [400.; 3] }, { let n = [s30.sin() * 0.5f64.sqrt(), s30.cos(), s30.sin() * 0.5f64.sqrt()]; let l = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt(); n.map(|v| v / l * 200.) }, [0.; 3])]), PI * PI * 20. * 25.);
    cell("4 two cylinders r5 l40 crossing square (union)", &b(BoolMode::Union, cyl(5., 40.), vec![at(cyl(5., 40.), [0.; 3], [0., 0., 90.])]), 2. * PI * 25. * 40. - 16. / 3. * 125.);
    cell("5 a ball r10 less the octant x,y,z > 0", &b(BoolMode::Difference, Solid::Sphere { radius: 10. }, vec![at(Solid::Box { size: [20.; 3] }, [10.; 3], [0.; 3])]), 7. / 8. * 4. / 3. * PI * 1000.);
    let block = Solid::Box { size: [60., 40., 50.] };
    let f20 = Solid::Fillet { solid: Box::new(block), radius: 20., edges: vec![[0., 20., 25.]] };
    cell("6 a box 60x40x50, one edge filleted 20 and one 0.05", &Solid::Fillet { solid: Box::new(f20), radius: 0.05, edges: vec![[0., -20., -25.]] }, 120000. - edge(20., 60.) - edge(0.05, 60.));
    cell("7 a rod r0.5 l200 turned 30/40/50", &at(cyl(0.5, 200.), [1., 2., 3.], [30., 40., 50.]), PI * 0.25 * 200.);
    cell("8 a ball r10 shelled 0.3", &Solid::Shell { solid: Box::new(Solid::Sphere { radius: 10. }), thickness: 0.3, open: vec![] }, 4. / 3. * PI * (1000. - 9.7f64.powi(3)));
    cell("8b a box 40x20x30 every edge filleted 5, shelled 0.3", &Solid::Shell { solid: Box::new(Solid::Fillet { solid: Box::new(Solid::Box { size: [40., 20., 30.] }), radius: 5., edges: vec![] }), thickness: 0.3, open: vec![] }, rounded(40., 20., 30., 5.) - rounded(39.4, 19.4, 29.4, 4.7));
    cell("9 a lens: balls r10, centres 12 apart", &b(BoolMode::Intersection, at(Solid::Sphere { radius: 10. }, [-6., 0., 0.], [0.; 3]), vec![at(Solid::Sphere { radius: 10. }, [6., 0., 0.], [0.; 3])]), 2. * PI * 16. * 26. / 3.);
    let fb = at(Solid::Fillet { solid: Box::new(Solid::Box { size: [40., 20., 30.] }), radius: 2., edges: vec![] }, [40., 0., 0.], [0.; 3]);
    cell("10 a box with every edge filleted 2, mirrored (two)", &Solid::Mirror { solid: Box::new(fb), plane: Plane3::Yz, offset: 0., keep: true }, 2. * rounded(40., 20., 30., 2.));
    // The tightest cell of the table and its neighbours: every edge filleted 2, ten times.
    for (dk, dr) in [(1.0, 1.0), (1.01, 1.0), (0.99, 1.0), (1.0, 1.01), (1.0, 0.99), (1.01, 1.01), (0.99, 0.99), (1.01, 0.99), (0.99, 1.01), (1.005, 1.0), (1.0, 1.005)] {
        let (x, y, z, r) = (400. * dk, 200. * dk, 300. * dk, 20. * dr);
        cell(&format!("tight: every edge filleted, size x{:.3}, r {r:.2}", 10. * dk), &Solid::Fillet { solid: Box::new(Solid::Box { size: [x, y, z] }), radius: r, edges: vec![] }, rounded(x, y, z, r));
    }
}

#[test]
fn zzk_g4_table_truths_by_the_exact_kernel() {
    for (what, solid, truth) in facet_cases::at_size(1.) {
        match MeshEngine::new().build_within(&solid, std::time::Duration::from_secs(120)) {
            Ok(m) if m.exact => println!("G4T {what}: closed form {truth:.4}; exact kernel {:.4}; differ {:.2e}", m.volume, (m.volume - truth).abs() / truth),
            Ok(m) => println!("G4T {what}: closed form {truth:.4}; no exact body ({:?})", m.approximation_reason()),
            Err(e) => println!("G4T {what}: closed form {truth:.4}; refused {}", e.message),
        }
    }
}

#[test]
fn zzk_g4_hollow_balls() {
    for t in [0.3, 1., 2., 5.] {
        let shell = Solid::Shell { solid: Box::new(Solid::Sphere { radius: 10. }), thickness: t, open: vec![] };
        let truth = 4. / 3. * PI * (1000. - (10f64 - t).powi(3));
        cell(&format!("a ball r10 shelled {t}"), &shell, truth);
        match MeshEngine::new().build_within(&shell, std::time::Duration::from_secs(120)) {
            Ok(m) => println!("G4H   exact kernel: exact {} volume {:.4}", m.exact, m.volume),
            Err(e) => println!("G4H   exact kernel refused {}", e.message),
        }
        let hollow = b(BoolMode::Difference, Solid::Sphere { radius: 10. }, vec![Solid::Sphere { radius: 10. - t }]);
        cell(&format!("a ball r10 less a ball r{}", 10. - t), &hollow, truth);
    }
    cell("a box 40x20x30 shelled 0.3", &Solid::Shell { solid: Box::new(Solid::Box { size: [40., 20., 30.] }), thickness: 0.3, open: vec![] }, 24000. - 39.4 * 19.4 * 29.4);
    cell("a cylinder r10 h20 shelled 0.3", &Solid::Shell { solid: Box::new(cyl(10., 20.)), thickness: 0.3, open: vec![] }, PI * (100. * 20. - 9.7 * 9.7 * 19.4));
    cell("a cylinder r10 h20 shelled 2", &Solid::Shell { solid: Box::new(cyl(10., 20.)), thickness: 2., open: vec![] }, PI * (100. * 20. - 64. * 16.));
}

#[test]
fn zzk_g4_half_hollow_ball() {
    for t in [0.3, 1.] {
        let half = b(BoolMode::Difference, Solid::Shell { solid: Box::new(Solid::Sphere { radius: 10. }), thickness: t, open: vec![] }, vec![at(Solid::Box { size: [40.; 3] }, [0., 20., 0.], [0.; 3])]);
        let truth = 2. / 3. * PI * (1000. - (10f64 - t).powi(3));
        match MeshEngine::new().build_within(&half, std::time::Duration::from_secs(120)) {
            Ok(m) => { let v = m.shown_volume(0.); println!("G4X half hollow ball {t} (as the app builds it): exact {} reason {:?}; value {:.4} +- {:.4}; written {}; truth {truth:.4}; {}", m.exact, m.approximation_reason(), v.value, v.error, v.shown(), if (v.value - truth).abs() > v.error { "OUTSIDE BOUND" } else { "inside" }) }
            Err(e) => println!("G4X refused {}", e.message),
        }
    }
}
