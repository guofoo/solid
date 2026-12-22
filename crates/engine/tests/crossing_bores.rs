//! Review I, third pass, findings 5 and 13: the bound on an exact volume was too small for
//! two equal bores crossing square and far too large for a flat plate. A table, against closed
//! forms: bores through a block, equal and unequal, centred and offset, at three scales; and
//! flat stock from 1 mm to 35 m. Each volume within its bound, and the bound no more than two
//! places coarser than the error it holds (or three decimals when it holds them).
use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64, n: usize) -> f64 {
    let h = (b - a) / n as f64;
    let mut s = f(a) + f(b);
    for i in 1..n {
        s += if i % 2 == 1 { 4. } else { 2. } * f(a + i as f64 * h);
    }
    s * h / 3.
}

/// The volume common to a cylinder of radius r1 along x (its axis y = z = 0) and one of radius
/// r2 along y (its axis x = 0, z = d), with r2 + |d| <= r1: over the second's disc, the first's
/// chord, 2 sqrt(r1^2 - z^2), by z = d + r2 sin t. Equal and centred, 16 r^3 / 3 (Steinmetz).
fn common(r1: f64, r2: f64, d: f64) -> f64 {
    let v = simpson(|t| {
        let z = d + r2 * t.sin();
        4. * r2 * r2 * t.cos() * t.cos() * (r1 * r1 - z * z).max(0.).sqrt()
    }, -PI / 2., PI / 2., 40000);
    if r1 == r2 && d == 0. {
        assert!((v - 16. * r1.powi(3) / 3.).abs() < 1e-9 * v, "{v}");
    }
    v
}

fn build(solid: &Solid) -> std::sync::Arc<Mesh> {
    let mesh = MeshEngine::new()
        .build_within(solid, Duration::from_secs(120)).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh
}

/// The volume is within its bound, and the bound is no more than two places coarser than the
/// error it holds (never coarser than the hundredth of a part in a million).
fn holds(what: &str, mesh: &Mesh, truth: f64) {
    let error = mesh.volume_error().unwrap();
    let off = (mesh.volume - truth).abs();
    let step = shown_step(error);
    eprintln!("{what}: off {off:.2e} of a bound {error:.2e}, written to {step} ({})", rounded_within(mesh.volume, error));
    assert!(off <= error, "{what}: off {off:.3e} beyond {error:.3e}");
    assert!((rounded_within(mesh.volume, error) - truth).abs() <= step, "{what}");
    assert!(step <= (100. * shown_step(off)).max(1e-3), "{what}: written to {step} where it is off by {off:.2e}");
}

#[test]
fn bores_crossing_square_are_within_their_bound() {
    for (r1, r2, d, k) in [(16., 16., 0., 1.), (8., 8., 0., 1.), (4., 4., 0., 1.), (2., 2., 0., 1.), (9., 9., 0., 1.), (4., 4., 0., 0.25), (16., 16., 0., 4.),
        (16., 12., 0., 1.), (16., 8., 0., 1.), (16., 15., 0., 1.), (16., 8., 4., 1.), (16., 12., 2., 1.)] {
        // The reviewer's block, 160 x 80 x 120, times k; bores along its 160 and its 80.
        let (lx, ly, lz) = (160. * k, 80. * k, 120. * k);
        let (r1, r2, d) = (r1 * k, r2 * k, d * k);
        let along_x = Solid::Placed { solid: Box::new(Solid::Cylinder { radius: r1, top_radius: r1, height: 2. * lx }), position: [0.; 3], rotation: [0., 0., 90.] };
        let along_y = Solid::Placed { solid: Box::new(Solid::Cylinder { radius: r2, top_radius: r2, height: 2. * ly }), position: [0., 0., d], rotation: [0.; 3] };
        let solid = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(Solid::Box { size: [lx, ly, lz] }), tools: vec![along_x, along_y] };
        let truth = lx * ly * lz - PI * r1 * r1 * lx - PI * r2 * r2 * ly + common(r1, r2, d);
        holds(&format!("bores {r1} and {r2}, {d} apart, block x{k}"), &build(&solid), truth);
    }
    // Review I: 1,364,825.880697 (the window wrote .883), and the 40 x 20 x 30 block with two
    // bores of 18 (it wrote 12,619.859 for 12,619.860).
    let reviewer = [(160., 80., 120., 16., 1_364_825.880697), (40., 20., 30., 9., 24000. - 60. * PI * 81. + 16. * 729. / 3.)];
    for (lx, ly, lz, r, truth) in reviewer {
        let along_x = Solid::Placed { solid: Box::new(Solid::Cylinder { radius: r, top_radius: r, height: 2. * lx }), position: [0.; 3], rotation: [0., 0., 90.] };
        let along_y = Solid::Placed { solid: Box::new(Solid::Cylinder { radius: r, top_radius: r, height: 2. * ly }), position: [0.; 3], rotation: [0.; 3] };
        let solid = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(Solid::Box { size: [lx, ly, lz] }), tools: vec![along_x, along_y] };
        holds(&format!("the reviewer's {lx} x {ly} x {lz}, bores of {}", 2. * r), &build(&solid), truth);
    }
}

#[test]
fn flat_stock_is_written_to_the_step_at_its_reach() {
    for size in [[39.1234, 12.0023, 2.4321], [8765.4321, 0.3211, 7532.1854], [23456.7891, 0.3211, 14567.8912], [34567.8987, 0.3211, 30432.1689], [35000.0003, 0.3211, 30000.0007], [0.3211, 34567.8987, 30432.1689]] {
        let mesh = build(&Solid::Box { size });
        let truth = size[0] * size[1] * size[2];
        holds(&format!("a plate {size:?}"), &mesh, truth);
        // A centred plate's reach is half the longest side. Even when its
        // product is nearly exact, the broad faces charge for that reach.
        let [x, y, z] = size;
        let area = 2. * (x * y + y * z + x * z);
        let step = shown_step(4. * f64::EPSILON * (x.max(y).max(z) / 2.) * area);
        assert_eq!(shown_step(mesh.volume_error().unwrap()), step, "{size:?}");
    }
}
