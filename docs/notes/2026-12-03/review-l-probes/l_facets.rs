//! Review L, digits4: bodies built from triangles: is the truth inside what the window writes?
use solid_engine::*;
use std::f64::consts::PI;

#[test]
fn l_facets() {
    let rounded = |x: f64, y: f64, z: f64, r: f64| { let (a, b, c) = (x - 2. * r, y - 2. * r, z - 2. * r); a * b * c + 2. * r * (a * b + b * c + a * c) + PI * r * r * (a + b + c) + 4. / 3. * PI * r.powi(3) };
    let cases: Vec<(&str, Solid, f64)> = vec![
        ("cone r10 h20", Solid::Cylinder { radius: 10., top_radius: 0., height: 20. }, PI * 100. * 20. / 3.),
        ("frustum 10/4 h20", Solid::Cylinder { radius: 10., top_radius: 4., height: 20. }, PI * 20. / 3. * (100. + 40. + 16.)),
        ("cone r1 h50", Solid::Cylinder { radius: 1., top_radius: 0., height: 50. }, PI * 50. / 3.),
        ("ball r10", Solid::Sphere { radius: 10. }, 4. / 3. * PI * 1000.),
        ("ball r0.7", Solid::Sphere { radius: 0.7 }, 4. / 3. * PI * 0.343),
        ("ball r500", Solid::Sphere { radius: 500. }, 4. / 3. * PI * 1.25e8),
        ("torus 20/5", Solid::Torus { radius: 20., tube: 5. }, 2. * PI * PI * 20. * 25.),
        ("torus 10/9", Solid::Torus { radius: 10., tube: 9. }, 2. * PI * PI * 10. * 81.),
        ("torus 50/1", Solid::Torus { radius: 50., tube: 1. }, 2. * PI * PI * 50.),
        ("filleted block r2", Solid::Fillet { solid: Box::new(Solid::Box { size: [40., 20., 30.] }), radius: 2., edges: vec![] }, rounded(40., 20., 30., 2.)),
        ("filleted block r5", Solid::Fillet { solid: Box::new(Solid::Box { size: [40., 20., 30.] }), radius: 5., edges: vec![] }, rounded(40., 20., 30., 5.)),
        ("ball turned", Solid::Placed { solid: Box::new(Solid::Sphere { radius: 10. }), position: [3., 4., 5.], rotation: [20., 30., 40.] }, 4. / 3. * PI * 1000.),
        ("two balls mirrored", Solid::Mirror { solid: Box::new(Solid::Placed { solid: Box::new(Solid::Sphere { radius: 10. }), position: [15., 0., 0.], rotation: [0.; 3] }), plane: Plane3::Yz, offset: 0., keep: true }, 8. / 3. * PI * 1000.),
    ];
    for (what, solid, truth) in cases {
        match MeshEngine::mesh_only().build(&solid) {
            Ok(m) => {
                let v = m.shown_volume(0.);
                let inside = (v.value - truth).abs() <= v.error;
                let shown_ok = (v.shown() - truth).abs() <= v.error.max(1e-9) * 2.;
                println!("FACET {what}: value {:.4} +- {:.4}, written {}, truth {:.4}; truth inside the bound: {inside}; |written - truth| = {:.4}", v.value, v.error, v.shown(), truth, (v.shown() - truth).abs());
                let _ = shown_ok;
                println!("RAW {what}: mesh volume {:.4} exact={} reason={:?}", m.volume, m.exact, m.approximation_reason());
            }
            Err(e) => println!("FACET {what}: error {}", e.message),
        }
    }
}
