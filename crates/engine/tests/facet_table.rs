//! Review L: a body built from triangles is written "about" only to digits its bound vouches
//! for, and the bound is measured to hold the truth. A box with every edge filleted read
//! "about 25000" for 23,701.69: the estimate of what the facets fall short of the round faces
//! took the flat faces beside the fillets for round ones (their corner normals are shared with
//! the fillet's) and added 855 that are not there. The table: round bodies and the mixed ones,
//! each against its closed form; every figure written true to its last digit, and none more
//! than two places coarser than the error it bears.
use solid_engine::*;
use std::f64::consts::PI;

fn cylinder(r: f64, h: f64, at: [f64; 3]) -> Solid {
    Solid::Placed { solid: Box::new(Solid::Cylinder { radius: r, top_radius: r, height: h }), position: at, rotation: [0.; 3] }
}

fn less(a: Solid, tools: Vec<Solid>) -> Solid {
    Solid::Boolean { mode: BoolMode::Difference, a: Box::new(a), tools }
}

#[test]
fn every_body_of_triangles_is_written_to_digits_its_bound_holds() {
    let (x, y, z) = (40., 20., 30.);
    let block = || Solid::Box { size: [x, y, z] };
    // A block with every edge rounded r: the core, the slabs on the faces, the quarter
    // cylinders along the edges and the eighth balls at the corners.
    let rounded = |r: f64| { let (a, b, c) = (x - 2. * r, y - 2. * r, z - 2. * r); a * b * c + 2. * r * (a * b + b * c + a * c) + PI * r * r * (a + b + c) + 4. / 3. * PI * r.powi(3) };
    // A fillet of r along an edge of length l takes (1 - pi/4) r^2 l.
    let edge = |r: f64, l: f64| (1. - PI / 4.) * r * r * l;
    let along_x = |ys: &[f64], zs: &[f64]| ys.iter().flat_map(|&y| zs.iter().map(move |&z| [0., y, z])).collect::<Vec<_>>();
    let mut cases: Vec<(String, Solid, f64)> = vec![
        ("a ball".into(), Solid::Sphere { radius: 10. }, 4. / 3. * PI * 1000.),
        ("a cone".into(), Solid::Cylinder { radius: 10., top_radius: 0., height: 20. }, PI * 2000. / 3.),
        ("a torus".into(), Solid::Torus { radius: 20., tube: 5. }, 2. * PI * PI * 20. * 25.),
        ("a cylinder".into(), cylinder(10., 20., [0.; 3]), PI * 2000.),
        ("a frustum".into(), Solid::Cylinder { radius: 10., top_radius: 4., height: 20. }, PI * 20. / 3. * (100. + 40. + 16.)),
        ("a block with a round boss".into(), Solid::Boolean { mode: BoolMode::Union, a: Box::new(block()), tools: vec![cylinder(5., 20., [0., 20., 0.])] }, x * y * z + PI * 25. * 20.),
        ("a plate with four holes".into(), less(Solid::Box { size: [100., 10., 50.] }, vec![cylinder(3.3, 30., [12., 0., 15.]), cylinder(3.3, 30., [-12., 0., 15.]), cylinder(3.3, 30., [12., 0., -15.]), cylinder(3.3, 30., [-12., 0., -15.])]), 50000. - 4. * PI * 3.3 * 3.3 * 10.),
        ("a shelled box".into(), Solid::Shell { solid: Box::new(block()), thickness: 2., open: vec![] }, x * y * z - 36. * 16. * 26.),
    ];
    for r in [2., 5.] {
        cases.push((format!("a box with one edge filleted {r}"), Solid::Fillet { solid: Box::new(block()), radius: r, edges: along_x(&[10.], &[15.]) }, x * y * z - edge(r, x)));
        cases.push((format!("a box with four edges filleted {r}"), Solid::Fillet { solid: Box::new(block()), radius: r, edges: along_x(&[10., -10.], &[15., -15.]) }, x * y * z - 4. * edge(r, x)));
        cases.push((format!("a box with every edge filleted {r}"), Solid::Fillet { solid: Box::new(block()), radius: r, edges: vec![] }, rounded(r)));
    }
    let mut failed = Vec::new();
    for (what, solid, truth) in cases {
        let mesh = match MeshEngine::mesh_only().build(&solid) {
            Ok(mesh) => mesh,
            Err(e) => { failed.push(format!("{what}: {}", e.message)); continue; }
        };
        let volume = mesh.shown_volume(0.);
        let written = volume.shown();
        let step = shown_step(volume.error);
        println!("FACETS {what}: truth {truth:.3}; the triangles {:.3}; estimate {:.3} +- {:.3}; written about {written}", mesh.volume, volume.value, volume.error);
        if (volume.value - truth).abs() > volume.error { failed.push(format!("{what}: {:.3} +- {:.3} does not hold {truth:.3}", volume.value, volume.error)); }
        if (written - truth).abs() > step { failed.push(format!("{what}: writes {written} for {truth:.3}")); }
        // No coarser than two places past the error the estimate actually bears.
        let off = (volume.value - truth).abs().max(1e-9);
        if step > (100. * shown_step(off)).max(1e-3) { failed.push(format!("{what}: written to {step} where it is off by {off:.3}")); }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
