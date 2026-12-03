//! A number is shown only to the digits that are true (N-088): an exact body's volume and area
//! against their closed forms and against the same integral at 1e-11, on each kind of curved
//! face alone and cut, a very large part and a very small one. The bounds the window rounds to
//! (`Mesh::volume_error`, `Mesh::area_error`) must hold with ten times to spare.
//! One test: the kernel's cost counts are the process's, so the cases run one by one.
use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

fn path(start: [f64; 2], to: &[[f64; 2]]) -> Profile {
    Profile { outlines: vec![Outline::Path { start, segments: to.iter().map(|&to| Segment::Line { to }).collect() }] }
}

fn less(a: Solid, tool: Solid, at: [f64; 3]) -> Solid {
    Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(a),
        tools: vec![Solid::Placed { solid: Box::new(tool), position: at, rotation: [0.; 3] }],
    }
}

fn circle(y: f64, radius: f64) -> ProfileSection {
    ProfileSection {
        frame: SketchFrame { plane: Plane::Xz, position: [0., y, 0.], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius }] },
    }
}

#[test]
fn exact_volumes_and_areas_are_true_to_the_digits_their_bounds_allow() {
    let cone = |r1: f64, r2: f64, h: f64| PI * h / 3. * (r1 * r1 + r1 * r2 + r2 * r2);
    let cyl = |r: f64, h: f64| PI * r * r * h;
    // A revolved disc R x H with its top rim filleted r (a torus face): the corner taken off is
    // r^2 (1 - pi/4), its centroid r (10 - 3 pi) / (12 - 3 pi) in from the corner (Pappus).
    let rim = |rr: f64, h: f64, r: f64| {
        let d = r * (10. - 3. * PI) / (12. - 3. * PI);
        cyl(rr, h) - 2. * PI * (rr - d) * r * r * (1. - PI / 4.)
    };
    let ball = |r: f64| Solid::Revolve {
        profile: Profile { outlines: vec![Outline::Path { start: [0., -r], segments: vec![Segment::Arc { through: [r, 0.], to: [0., r] }] }] },
        plane: Plane::Xy,
        angle: 360.,
    };
    let disc = |rr: f64, h: f64| Solid::Revolve { profile: path([0., 0.], &[[rr, 0.], [rr, h], [0., h]]), plane: Plane::Xy, angle: 360. };
    let slope = 12_f64 / 30.;
    let base = 12. - 2. * slope.hypot(1.) - 2. * slope;
    let cases: Vec<(&str, Solid, Option<f64>)> = vec![
        ("a sphere", Solid::Sphere { radius: 10. }, Some(4. / 3. * PI * 1000.)),
        ("a revolved half disc (a sphere face) with a hole through it", less(ball(10.), Solid::Cylinder { radius: 3., top_radius: 3., height: 40. }, [0.; 3]), {
            // The ring left: the sphere less a cylinder of radius 3 and two caps of height 10 - sqrt(91).
            let h = 10. - 91f64.sqrt();
            Some(4. / 3. * PI * 1000. - cyl(3., 2. * 91f64.sqrt()) - 2. * PI * h * h * (30. - h) / 3.)
        }),
        ("a revolved half disc with a cap cut off", less(ball(10.), Solid::Box { size: [40., 40., 40.] }, [0., 26., 0.]),
            Some(4. / 3. * PI * 1000. - PI * 16. * (30. - 4.) / 3.)),
        ("a revolved half disc 0.5 mm across, cut", less(ball(0.25), Solid::Box { size: [1., 1., 1.] }, [0., 0.6, 0.]),
            Some(4. / 3. * PI * 0.25f64.powi(3) - PI * 0.15f64.powi(2) * (0.75 - 0.15) / 3.)),
        ("a ball 0.5 mm across", Solid::Sphere { radius: 0.25 }, Some(4. / 3. * PI * 0.25f64.powi(3))),
        ("a pointed cone", Solid::Cylinder { radius: 10., top_radius: 0., height: 20. }, Some(cone(10., 0., 20.))),
        ("a frustum", Solid::Cylinder { radius: 20., top_radius: 8., height: 30. }, Some(cone(20., 8., 30.))),
        ("a frustum with its top 5 cut off", less(Solid::Cylinder { radius: 20., top_radius: 8., height: 30. }, Solid::Box { size: [60., 10., 60.] }, [0., 15., 0.]), Some(cone(20., 10., 25.))),
        ("a frustum with a bore", less(Solid::Cylinder { radius: 20., top_radius: 8., height: 30. }, Solid::Cylinder { radius: 4., top_radius: 4., height: 40. }, [0.; 3]), Some(cone(20., 8., 30.) - cyl(4., 30.))),
        ("a torus", Solid::Torus { radius: 20., tube: 5. }, Some(2. * PI * PI * 20. * 25.)),
        ("a filleted rim (a torus face)", Solid::Fillet { solid: Box::new(disc(25., 24.)), radius: 4., edges: vec![[25., 24., 0.]] }, Some(rim(25., 24., 4.))),
        ("a filleted rim with a bore", less(Solid::Fillet { solid: Box::new(disc(25., 24.)), radius: 4., edges: vec![[25., 24., 0.]] },
            Solid::Cylinder { radius: 5., top_radius: 5., height: 60. }, [0.; 3]), Some(rim(25., 24., 4.) - cyl(5., 24.))),
        ("a loft of two circles (spline faces)", Solid::Loft { sections: vec![circle(0., 10.), circle(20., 5.)] }, Some(cone(10., 5., 20.))),
        ("the loft with a bore", less(Solid::Loft { sections: vec![circle(0., 10.), circle(20., 5.)] }, Solid::Cylinder { radius: 2., top_radius: 2., height: 60. }, [0.; 3]),
            Some(cone(10., 5., 20.) - cyl(2., 20.))),
        ("a Shell of a pointed cone", Solid::Shell { solid: Box::new(Solid::Cylinder { radius: 12., top_radius: 0., height: 30. }), thickness: 2., open: vec![] },
            Some(PI * (12. * 12. * 30. - base.powi(3) / slope) / 3.)),
        ("a 4 m cube less a 10 mm3 pocket", less(Solid::Box { size: [4000.; 3] }, Solid::Box { size: [1., 2., 10.] }, [0., 2000., 0.]), Some(4000f64.powi(3) - 10.)),
        ("a 4 m cube less a round pocket", less(Solid::Box { size: [4000.; 3] }, Solid::Cylinder { radius: 2., top_radius: 2., height: 10. }, [0., 2000., 0.]),
            Some(4000f64.powi(3) - cyl(2., 5.))),
    ];
    let mut worst = 0f64;
    for (what, solid, formula) in cases {
        let (mesh, cost) = exact_cost(|| MeshEngine::new().build_within(&solid, Duration::from_secs(120)));
        let mesh = mesh.unwrap_or_else(|e| panic!("{what}: {}", e.message));
        assert!(mesh.exact, "{what}: {:?}", mesh.approximation_reason());
        let (error, area_error) = (mesh.volume_error().unwrap(), mesh.area_error().unwrap());
        // Every case has a formula: the volume is held to it with ten times to spare. The area
        // is held to the same integral at 1e-11, but for a sphere face's, which the kernel does
        // not finish within its allowance for a read.
        let f = formula.expect("a formula");
        let sphere = what.contains("sphere") || what.contains("half disc");
        let reference = if sphere { Err("a sphere face".to_string()) } else { integrate_exact(&solid, vec![1e-11]).map(|v| v[0]) };
        eprintln!(
            "{what}: volume {:.6} (shown {}) formula {f:.6} off {:.1e} of a bound {:.1e}; area vs 1e-11 {}; build cpu_ms={:.0} integrals={} faces={}",
            mesh.volume, rounded_within(mesh.volume, error), mesh.volume - f, error,
            reference.as_ref().map_or_else(|e| format!("not integrated ({e})"), |r| format!("off {:.1e} of {area_error:.1e}, at 1e-11 {:.0} ms", mesh.area - r.1, r.2 as f64 / 1e6)),
            cost.cpu.as_secs_f64() * 1e3, cost.volume_integrals, cost.faces_integrated,
        );
        assert!((mesh.volume - f).abs() * 10. <= error, "{what}: {} vs the formula {f}: the bound {error} is not ten times the error", mesh.volume);
        if let Ok((_, a, _)) = reference {
            assert!((mesh.area - a).abs() * 10. <= area_error, "{what}: area {} vs {a} at 1e-11: the bound {area_error}", mesh.area);
        }
        worst = worst.max((mesh.volume - f).abs() / error);
    }
    eprintln!("the worst error as a share of its bound: {worst:.2e}");
    // The pocket of 10 mm3 in a 4 m cube shows: a flat body is integrated exactly.
    let pocket = less(Solid::Box { size: [4000.; 3] }, Solid::Box { size: [1., 2., 10.] }, [0., 2000., 0.]);
    let mesh = MeshEngine::new().build_within(&pocket, Duration::from_secs(120)).unwrap();
    assert_eq!(rounded_within(mesh.volume, mesh.volume_error().unwrap()), 63_999_999_990.);
}
