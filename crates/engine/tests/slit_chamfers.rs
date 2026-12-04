//! By-hand session 8 on v0.34: a chamfer of 1 on both rims of a bore of 20, each rim cut by a
//! slit of 2, read 42,349.614 for 42,349.601; with the bore at 24, 51,127.782 for .749. The
//! body is right (every point of the chamfer's triangles lies on its cone to 1e-14 mm, and an
//! independent reader of its STEP file gives the closed form to 1e-8), but the kernel's volume
//! of a cone trimmed by the slit's plane misses by up to 0.005 mm3: where the plane cuts the
//! cone (a hyperbola, which the facade calls a circle of radius 3,000 to 5,800 over 1.4 mm) the
//! edge is fitted. The bound now counts such an edge, and the digits follow.
//!
//! The closed form, for a chamfer of leg c on a rim of radius r in a flat face, cut by a slit of
//! width w from the bore outward: the ring the chamfer takes away is a triangle of legs c turned
//! about the bore's axis, pi c^2 (r + c/3) by Pappus, less what of it the slit already took:
//! the integral over the ring, of depth (r + c - rho), within |x| < w/2 on the slit's side,
//! 2 int_r^{r+c} (r + c - rho) rho asin(w / (2 rho)) drho. Worked twice, in polar and in
//! Cartesian coordinates, to agree to 1e-12.
use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

/// A build waits for its answer up to the gate's hang seconds (decision N-078), never a
/// deadline of its own.
fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}


fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64, n: usize) -> f64 {
    let h = (b - a) / n as f64;
    let mut s = f(a) + f(b);
    for i in 1..n {
        s += if i % 2 == 1 { 4. } else { 2. } * f(a + i as f64 * h);
    }
    s * h / 3.
}

/// What of one rim's chamfer ring the slit already took, by the two routes.
fn in_slit(r: f64, c: f64, w: f64) -> f64 {
    let polar = simpson(|p| (r + c - p) * p * 2. * (w / (2. * p)).min(1.).asin(), r, r + c, 20000);
    let cartesian = simpson(|x| {
        let (y0, y1) = ((r * r - x * x).sqrt(), ((r + c).powi(2) - x * x).sqrt());
        simpson(|y| r + c - x.hypot(y), y0, y1, 400)
    }, -w / 2., w / 2., 400);
    assert!((polar - cartesian).abs() < 1e-9, "{polar} {cartesian}");
    polar
}

#[test]
fn a_chamfer_on_a_rim_cut_by_a_slit_is_within_its_bound_of_the_closed_form() {
    // The clamp's block: 50 wide, 36 high, 30 deep; the bore's axis 14 above its bottom.
    let (t, height, width) = (30., 36., 50.);
    let yc = -height / 2. + 14.;
    for (r, c, w) in [(10., 1., 2.), (12., 1., 2.), (5., 1., 2.), (10., 0.5, 2.), (10., 2., 2.), (10., 1., 4.), (10., 1., 1.)] {
        let block = Solid::Box { size: [width, height, t] };
        let bore = Solid::Placed { solid: Box::new(Solid::Cylinder { radius: r, top_radius: r, height: 2. * t }), position: [0., yc, 0.], rotation: [90., 0., 0.] };
        let slit = Solid::Placed { solid: Box::new(Solid::Box { size: [w, height / 2. - yc, 2. * t] }), position: [0., (yc + height / 2.) / 2., 0.], rotation: [0.; 3] };
        let body = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(block), tools: vec![bore, slit] };
        let chamfered = Solid::Chamfer { solid: Box::new(body), size: c, edges: vec![[0., yc - r, t / 2.], [0., yc - r, -t / 2.]] };
        // The block less the bore, less the slit above the bore's middle (a rectangle less the
        // circular segment the bore already took), less the two chamfers.
        let a = w / 2.;
        let slit_area = w * (height / 2. - yc) - (a * (r * r - a * a).sqrt() + r * r * (a / r).asin());
        let truth = width * height * t - PI * r * r * t - slit_area * t - 2. * (PI * c * c * (r + c / 3.) - in_slit(r, c, w));
        let mesh = MeshEngine::new().build_within(&chamfered, hang()).unwrap();
        assert!(mesh.exact, "r {r} c {c} w {w}: {:?}", mesh.approximation_reason());
        let error = mesh.volume_error().unwrap();
        let written = rounded_within(mesh.volume, error);
        eprintln!("r {r} c {c} w {w}: {:.6} for {truth:.6}, off {:.2e} of a bound {error:.2e}; written {written} (step {})", mesh.volume, mesh.volume - truth, shown_step(error));
        assert!((mesh.volume - truth).abs() <= error, "r {r} c {c} w {w}: off {:.3e} beyond {error:.3e}", mesh.volume - truth);
        assert!((written - truth).abs() <= shown_step(error), "r {r} c {c} w {w}");
    }
}
