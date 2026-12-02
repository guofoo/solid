//! Plates of holes and pockets build exact, and what they cost in counts (N-081, N-078).
//! One test: the kernel's cost counts are the process's, so the cases run one by one.
use solid_engine::{exact_cost, BoolMode, MeshEngine, NodeTag, Outline, Plane, Profile, Solid};
use std::f64::consts::PI;
use std::time::Duration;

const LAST: Duration = Duration::from_secs(120);

fn tag(item: u64, label: &str, solid: Solid) -> Solid {
    solid.tagged(NodeTag::new(item, label))
}

/// A plate `size` (x, thickness, z) centred on the origin, less `outlines` on its middle
/// plane extruded `depth` both ways (through when deeper than the plate), named as a part.
fn plate_less(size: [f64; 3], outlines: Vec<Outline>, depth: f64, at_y: f64) -> Solid {
    let plate = tag(1, "Plate", Solid::Box { size });
    let tool = Solid::Extrude { profile: Profile { outlines }, plane: Plane::Xz, height: depth, both: true };
    let tool = tag(2, "Extrude 2", Solid::Placed { solid: Box::new(tool), position: [0., at_y, 0.], rotation: [0.; 3] });
    tag(3, "Cut 1", Solid::Boolean { mode: BoolMode::Difference, a: Box::new(plate), tools: vec![tool] })
}

fn grid(columns: usize, rows: usize, pitch: f64, outline: impl Fn([f64; 2]) -> Outline) -> Vec<Outline> {
    let mut out = Vec::new();
    for i in 0..columns {
        for j in 0..rows {
            let x = (i as f64 - (columns - 1) as f64 / 2.) * pitch;
            let y = (j as f64 - (rows - 1) as f64 / 2.) * pitch;
            out.push(outline([x, y]));
        }
    }
    out
}

fn circle(radius: f64) -> impl Fn([f64; 2]) -> Outline {
    move |center| Outline::Circle { center, radius }
}

fn near(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!((actual - expected).abs() <= tolerance, "{what}: {actual} vs {expected} within {tolerance}");
}

#[test]
fn plates_of_holes_and_pockets_are_exact_and_integrate_each_body_a_bounded_number_of_times() {
    let hole = |d: f64, t: f64| PI * d * d / 4. * t;
    // (what, recipe, volume, most faces integrated): the bound is about 1.5 times what the
    // balanced union measured (474, 2540, 1276, 476); a chain of unions integrated 1084
    // faces for the 24 holes, and the hundred were refused as more than 32 tools.
    let cases: Vec<(&str, Solid, f64, u64)> = vec![
        ("24 round holes through a plate", plate_less([180., 6., 90.], grid(6, 4, 22., circle(2.5)), 20., 0.),
            180. * 6. * 90. - 24. * hole(5., 6.), 700),
        ("a hundred holes in a plate", plate_less([220., 6., 220.], grid(10, 10, 20., circle(3.)), 20., 0.),
            220. * 6. * 220. - 100. * hole(6., 6.), 3800),
        ("a 5 x 5 grid of square pockets 4 deep", plate_less([120., 10., 120.],
            grid(5, 5, 20., |center| Outline::Rect { center, size: [10., 10.] }), 8., 5.),
            120. * 10. * 120. - 25. * 100. * 4., 1900),
        ("the grid with one hole breaking the edge of the plate", plate_less([180., 6., 90.], {
            let mut holes = grid(6, 4, 22., circle(2.5));
            holes[0] = Outline::Circle { center: [90., 0.], radius: 2.5 };
            holes
        }, 20., 0.), 180. * 6. * 90. - 23. * hole(5., 6.) - hole(5., 6.) / 2., 700),
    ];
    for (what, solid, volume, faces) in cases {
        let (mesh, cost) = exact_cost(|| MeshEngine::new().build_within(&solid, LAST));
        let mesh = mesh.unwrap_or_else(|e| panic!("{what}: {}", e.message));
        eprintln!("{what}: exact={} volume={:.4} cpu_ms={:.0} booleans={} integrals={} faces={}",
            mesh.exact, mesh.volume, cost.cpu.as_secs_f64() * 1e3, cost.booleans, cost.volume_integrals, cost.faces_integrated);
        assert!(mesh.exact, "{what}: {:?}", mesh.approximation_reason());
        near(mesh.volume, volume, 1e-6 * volume, what);
        assert!(cost.faces_integrated <= faces, "{what}: {} faces integrated", cost.faces_integrated);
    }
    // Holes that touch each other are not taken apart by the exact path: the body stays
    // approximate and says why, as it did before. (Its approximate volume is not the two
    // holes': a known problem of the triangle engine, outside this test.)
    let touching = plate_less([60., 6., 40.], vec![circle(5.)([-5., 0.]), circle(5.)([5., 0.])], 20., 0.);
    let mesh = MeshEngine::new().build_within(&touching, LAST).unwrap();
    assert!(!mesh.exact);
    assert_eq!(mesh.approximation_reason(), Some("the sketch outlines touch or cross"));
}
