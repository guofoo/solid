//! Review J, second pass: bodies with close refinement samples, on whichever build this is copied into
//! (v0.33.5 for the facade before 7c6f2e6c, v0.34 after). Only APIs both builds have.
use solid_engine::{MeshEngine, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, Shape, ShapeKind};
use std::f64::consts::PI;
use std::time::Duration;
fn run(label: &str, doc: &Document, id: u64, want: f64) {
    let mut e = MeshEngine::new();
    match e.build_within(&doc.tagged_solid_of(id).unwrap(), Duration::from_secs(120)) {
        Ok(m) => println!("FACADE {label}: volume {:.6} exact {} want {want:.6} diff {:.2e} reason {:?}", m.volume, m.exact, m.volume - want, m.approximation_reason()),
        Err(x) => println!("FACADE {label}: ERR {}", x.message),
    }
}
fn ob(doc: &mut Document, half: f64, rr: f64, h: f64) -> u64 {
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, Outline::Path { start: [-half, -rr], segments: vec![
        Segment::Line { to: [half, -rr] }, Segment::Arc { through: [half + rr, 0.], to: [half, rr] },
        Segment::Line { to: [-half, rr] }, Segment::Arc { through: [-half - rr, 0.], to: [-half, -rr] }] }).unwrap();
    doc.extrude(s, h).unwrap()
}
fn tool(doc: &mut Document, r: f64, len: f64, at: [f64; 3], rot: [f64; 3]) -> u64 {
    let t = doc.add(ShapeKind::Cylinder);
    doc.set_shape(t, Shape::Cylinder { radius: r, height: len });
    doc.set_rotation(t, rot);
    doc.set_position(t, at);
    t
}
#[test]
fn review_j2_facade_compare() {
    for (half, rr, h) in [(100., 0.5, 1.), (10., 3., 10.), (3., 0.2, 50.), (200., 0.05, 0.5)] {
        let mut doc = Document::new();
        let b = ob(&mut doc, half, rr, h);
        let want = (4. * half * rr + PI * rr * rr) * h;
        run(&format!("obround half {half} r {rr} h {h}"), &doc, b, want);
        // A cut by a cylinder primitive across the round end, along X, of radius rr/2, at mid-height.
        let mut doc = Document::new();
        let b = ob(&mut doc, half, rr, h);
        if rr < h {
            let t = tool(&mut doc, rr / 2., 4. * (half + rr), [0., 0., h / 2.], [0., 0., 90.]);
            let c = doc.combine(CombineMode::Cut, &[b, t]).unwrap();
            run(&format!("  cut along X by r {}", rr / 2.), &doc, c, f64::NAN);
        }
    }
    // Cylinder r 1000 h 40 cut by a 0.25 tool along X through its middle.
    let mut doc = Document::new();
    let c = tool(&mut doc, 1000., 40., [0.; 3], [0.; 3]);
    run("cylinder r 1000", &doc, c, PI * 1e6 * 40.);
    let t = tool(&mut doc, 0.25, 3000., [0.; 3], [0., 0., 90.]);
    let k = doc.combine(CombineMode::Cut, &[c, t]).unwrap();
    run("  cut by a 0.25 tool along X", &doc, k, f64::NAN);
    // A 0.01 fillet.
    let mut doc = Document::new();
    let b = doc.add(ShapeKind::Box);
    doc.set_shape(b, Shape::Box { width: 40., height: 20., depth: 30. });
    doc.set_position(b, [0.; 3]);
    let f = doc.fillet(b, 0.01, vec![[20., 10., 0.]]).unwrap();
    run("fillet 0.01", &doc, f, 24000. - (1. - PI / 4.) * 1e-4 * 30.);
    // A cone near its apex, and cut across near the apex.
    let mut doc = Document::new();
    let c = doc.add(ShapeKind::Cone);
    doc.set_shape(c, Shape::Cone { radius: 10., top_radius: 0.05, height: 20. });
    doc.set_position(c, [0.; 3]);
    run("cone 10 to 0.05", &doc, c, PI * 20. / 3. * (100. + 0.5 + 0.0025));
    let t = tool(&mut doc, 0.02, 100., [0., 9.5, 0.], [0., 0., 90.]);
    let k = doc.combine(CombineMode::Cut, &[c, t]).unwrap();
    run("  cut by a 0.02 tool near the apex", &doc, k, f64::NAN);
}
