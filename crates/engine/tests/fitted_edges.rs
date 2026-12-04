//! Review J, finding 6: the kernel keeps the edge where two cylinders cross as a curve fitted
//! to the true intersection, and the body it integrates is that curve's body. The smallest
//! case: a cylinder of radius 10 by 40 (axis Y) drilled through square to its axis by a
//! cylinder of radius 2, with nothing of Solid's own between (no Hole, no pattern). Its volume,
//! integrated as finely as the kernel will, misses the closed form by an amount that depends
//! on the world axis the drill runs along. This records today's miss per axis, so that a
//! repair of the kernel shows here as an improvement, and holds each within the bound the
//! window writes to (`Mesh::volume_error`, which counts the fitted edges). Today the miss goes
//! as the square of the drill's share along Z: 2.9e-4 along Z, 1.45e-4 at 45 degrees (7.2e-5
//! for one wall), 4e-8 along X.
use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

/// A build waits for its answer up to the gate's hang seconds (decision N-078), never a
/// deadline of its own.
fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}


/// K(k) and E(k), the complete elliptic integrals of modulus k, by the arithmetic-geometric mean.
fn elliptic(k: f64) -> (f64, f64) {
    let (mut a, mut b) = (1., (1. - k * k).sqrt());
    let (mut sum, mut power) = (k * k / 2., 1.);
    for _ in 0..40 {
        let c = (a - b) / 2.;
        (a, b) = ((a + b) / 2., (a * b).sqrt());
        power *= 2.;
        sum += power * c * c / 2.;
    }
    let kk = PI / (2. * a);
    (kk, kk * (1. - sum))
}

/// The drill of radius r from the axis plane of a cylinder of radius R out to its wall, square
/// to its axis: half the intersection of two perpendicular cylinders (the Steinmetz solid of
/// unequal radii), 4R/3 ((R^2 + r^2) E(r/R) - (R^2 - r^2) K(r/R)).
fn half_steinmetz(big: f64, r: f64) -> f64 {
    let (k, e) = elliptic(r / big);
    4. * big / 3. * ((big * big + r * r) * e - (big * big - r * r) * k)
}

#[test]
fn a_cylinder_drilled_across_misses_its_closed_form_by_the_axis_of_the_drill_and_within_its_bound() {
    // pi R^2 h less two half Steinmetz solids: 12,316.306202263.
    let truth = PI * 100. * 40. - 2. * half_steinmetz(10., 2.);
    // (the drill's axis, its turn, today's miss in mm3 measured on 2026-12-03)
    for (axis, rotation, today) in [("X", [0., 0., 90.], 2.2e-7), ("Z", [90., 0., 0.], 2.9e-4), ("45 degrees between X and Z", [90., 45., 0.], 1.45e-4)] {
        let drill = Solid::Placed { solid: Box::new(Solid::Cylinder { radius: 2., top_radius: 2., height: 40. }), position: [0., -10., 0.], rotation };
        let solid = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(Solid::Cylinder { radius: 10., top_radius: 10., height: 40. }), tools: vec![drill] };
        let mesh = MeshEngine::new().build_within(&solid, hang()).unwrap();
        assert!(mesh.exact, "{axis}: {:?}", mesh.approximation_reason());
        let fine = integrate_exact(&solid, vec![1e-11]).unwrap()[0].0;
        let error = mesh.volume_error().unwrap();
        eprintln!("drill along {axis}: {:.9} at 1e-9, {fine:.9} at 1e-11, closed form {truth:.9}: off {:.2e} (today {today:.1e}), bound {error:.2e}, written {}",
            mesh.volume, mesh.volume - truth, rounded_within(mesh.volume, error));
        // Integrating more finely converges to the same body: the miss is the body's, not the sum's.
        assert!((fine - mesh.volume).abs() < 1e-6, "{axis}: {fine} at 1e-11 against {} at 1e-9", mesh.volume);
        // No worse than today; a kernel that keeps the true curve shows here as smaller.
        assert!((mesh.volume - truth).abs() <= 1.1 * today, "{axis}: off {:.3e}, today {today:.1e}", mesh.volume - truth);
        assert!((mesh.volume - truth).abs() <= error, "{axis}: off {:.3e} beyond the bound {error:.3e}", mesh.volume - truth);
    }
}
