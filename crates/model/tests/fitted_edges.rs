//! Review J, finding 6 (N-088): radial holes in a hub, the reviewer's family and its
//! neighbours. Where two cylinders cross, the kernel keeps a fitted curve and the exact volume
//! misses its closed form by up to a few 1e-4 mm3 (`crates/engine/tests/fitted_edges.rs`). The
//! bound the window writes to counts those fitted edges, so the true error, against the closed
//! form, is under it: two holes at 30, 45, 60, 90 and 120 degrees; 2, 3, 6 and 12 holes round
//! the hub; the hub at half, one and ten times its size; the part turned three ways.
use solid_engine::{CylinderHolePick, Mesh, MeshEngine, MeshHit, MeshPart, P3};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};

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

/// A drill of radius r from the axis plane of a cylinder of radius R out to its wall, square
/// to its axis: 4R/3 ((R^2 + r^2) E(r/R) - (R^2 - r^2) K(r/R)), half the Steinmetz solid.
fn half_steinmetz(big: f64, r: f64) -> f64 {
    let (k, e) = elliptic(r / big);
    4. * big / 3. * ((big * big + r * r) * e - (big * big - r * r) * k)
}

fn build(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let mesh = engine.build_within(&doc.tagged_solid_of(id).unwrap(), hang()).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh
}

fn pick(mesh: &Mesh, point: P3, outward: P3) -> CylinderHolePick {
    let face = mesh.face_at(point, outward).expect("the hub's outside at the drill");
    mesh.cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point, normal: outward }).unwrap().unwrap()
}

/// A hub (radius 22.5 by 40 with a bore of 10, times `k`) and its exact volume.
fn hub(doc: &mut Document, k: f64) -> (ItemId, f64) {
    let outer = doc.add(ShapeKind::Cylinder);
    doc.set_shape(outer, Shape::Cylinder { radius: 22.5 * k, height: 40. * k });
    doc.set_position(outer, [0.; 3]);
    let inner = doc.add(ShapeKind::Cylinder);
    doc.set_shape(inner, Shape::Cylinder { radius: 10. * k, height: 120. * k });
    doc.set_position(inner, [0.; 3]);
    (doc.combine(CombineMode::Cut, &[outer, inner]).unwrap(), PI * (22.5f64.powi(2) - 100.) * 40. * k.powi(3))
}

enum Holes {
    /// Up to Next holes of 4.2 at these angles, each its own Hole on the last.
    At(Vec<f64>),
    /// One Up to Next hole of 4.2 and a Circular Pattern of this many round the hub.
    Round(u32),
}

#[test]
fn radial_holes_in_a_hub_are_within_the_bound_the_window_writes_to() {
    let mut engine = MeshEngine::new();
    let mut cases: Vec<(String, f64, [f64; 3], Holes)> = Vec::new();
    for angle in [30., 45., 60., 90., 120.] {
        cases.push((format!("two holes {angle} degrees apart"), 1., [0.; 3], Holes::At(vec![0., angle])));
    }
    for n in [2, 3, 6, 12] {
        cases.push((format!("{n} holes round"), 1., [0.; 3], Holes::Round(n)));
    }
    for k in [0.5, 10.] {
        cases.push((format!("3 holes round, the hub {k} times"), k, [0.; 3], Holes::Round(3)));
    }
    for turn in [[16., 27., -32.], [90., 0., 0.], [0., 45., 30.]] {
        cases.push((format!("3 holes round, the part turned {turn:?}"), 1., turn, Holes::Round(3)));
    }
    let mut lost = Vec::new();
    for (what, k, turn, holes) in cases {
        let mut doc = Document::new();
        let (part, stock) = hub(&mut doc, k);
        let input = build(&mut engine, &doc, part);
        // Each Up to Next hole removes the drill from the outside in to the bore.
        let wall = half_steinmetz(22.5 * k, 2.1 * k) - half_steinmetz(10. * k, 2.1 * k);
        let (last, count) = match holes {
            Holes::At(angles) => {
                let mut last = part;
                for a in &angles {
                    let m = build(&mut engine, &doc, last);
                    let p = pick(&m, [22.5 * k, 5. * k, 0.], [1., 0., 0.]);
                    let h = doc.hole_on_cylinder(last, p, 4.2 * k).unwrap();
                    let mut at = doc.cylinder_hole(h).unwrap();
                    at.angle = *a;
                    at.from_end = 15. * k;
                    doc.set_cylinder_hole(h, at);
                    doc.set_hole_to_next(h, true);
                    last = h;
                }
                (last, angles.len())
            }
            Holes::Round(n) => {
                let p = pick(&input, [22.5 * k, -5. * k, 0.], [1., 0., 0.]);
                let face = p.face.clone();
                let h = doc.hole_on_cylinder(part, p, 4.2 * k).unwrap();
                doc.set_hole_to_next(h, true);
                (doc.pattern_about_pick(h, 360., n, face).unwrap(), n as usize)
            }
        };
        doc.set_rotation(part, turn);
        let mesh = build(&mut engine, &doc, last);
        let truth = stock - count as f64 * wall;
        let error = mesh.volume_error().unwrap();
        let shown = solid_engine::shown_step(error);
        eprintln!("{what}: {:.6} for {truth:.6}, off {:.2e} of a bound {error:.2e}: written to {shown}", mesh.volume, mesh.volume - truth);
        assert!((mesh.volume - truth).abs() <= error, "{what}: off {:.3e} beyond the bound {error:.3e}", mesh.volume - truth);
        // The digits written agree with the closed form to the step they are written to.
        assert!((solid_engine::rounded_within(mesh.volume, error) - truth).abs() <= shown, "{what}");
        if shown > 1e-3 { lost.push(format!("{what} ({shown})")); }
    }
    eprintln!("written with fewer than three decimals: {}", lost.join("; "));
}
