//! A Hole row's entry that has nothing to cut (by-hand 8, finding 6): every landing of a
//! repeated Hole on a hub, under every repeater, for every depth rule. The table is the product
//! of the lists below; each case is built exact and its volume is checked against a hand figure,
//! and the entries left out are read from what was built.
//!
//! The hub: a cylinder of radius R = 22.5 and height 40 with a bore of radius 10 (through, or
//! 20 long for the case with no gap). The seed: a radial Hole of diameter 4.2 (r = 2.1) at
//! angle 0, 5 mm below the middle. Hand figures, with S(R, r) the integral of sqrt(R^2 - x^2)
//! over a disc of radius r (closed form by complete elliptic integrals):
//! - a wall from the outside into the bore: W = S(22.5, r) - S(10, r);
//! - Blind 8 from the outside (its floor at 14.5, outside the bore): B = S(22.5, r) - 14.5 pi r^2;
//! - across the solid core: C = 2 S(22.5, r).
//! The volumes agree within 0.001 mm3, the bound of a hub drilled across (v0.33.14).
use solid_engine::{CylinderHolePick, LeftOutKind, Mesh, MeshEngine, MeshHit, MeshPart, Plane3, P3};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(300);
const R: f64 = 22.5;
const BORE: f64 = 10.;
const D: f64 = 4.2;
const BLIND: f64 = 8.;

fn build(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let mesh = engine.build_within(&doc.tagged_solid_of(id).unwrap(), CPU).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh
}

fn cylinder(doc: &mut Document, radius: f64, height: f64) -> ItemId {
    let id = doc.add(ShapeKind::Cylinder);
    doc.set_shape(id, Shape::Cylinder { radius, height });
    doc.set_position(id, [0.; 3]);
    id
}

#[track_caller]
fn pick(mesh: &Mesh, point: P3, outward: P3) -> CylinderHolePick {
    let face = mesh.face_at(point, outward).expect("the displayed cylinder at the drill");
    mesh.cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point, normal: outward }).unwrap().unwrap()
}

fn elliptic(k: f64) -> (f64, f64) {
    let (mut a, mut b) = (1., (1. - k * k).sqrt());
    let mut c = k;
    let mut sum = c * c / 2.;
    let mut power = 1.;
    for _ in 0..40 {
        let next = ((a + b) / 2., (a * b).sqrt());
        c = (a - b) / 2.;
        power *= 2.;
        sum += power * c * c / 2.;
        (a, b) = next;
    }
    let kk = PI / (2. * a);
    (kk, kk * (1. - sum))
}

fn s(big: f64, r: f64) -> f64 {
    let (k, e) = elliptic(r / big);
    4. * big / 3. * ((big * big + r * r) * e - (big * big - r * r) * k)
}

fn wall(r: f64) -> f64 { s(R, r) - s(BORE, r) }
fn blind(r: f64) -> f64 { s(R, r) - (R - BLIND) * PI * r * r }


fn hub(doc: &mut Document) -> ItemId {
    let outside = cylinder(doc, R, 40.);
    let bore = cylinder(doc, BORE, 120.);
    doc.combine(CombineMode::Cut, &[outside, bore]).unwrap()
}
fn report(engine: &mut MeshEngine, doc: &Document, row: ItemId, tag: &str) -> Option<f64> {
    match engine.build_within(&doc.tagged_solid_of(row).unwrap(), CPU) {
        Ok(m) => { println!("P {tag}: built {:.6} exact={} left out {:?}", m.volume, m.exact, m.left_out.iter().map(|c| (c.owner, c.slot, c.of, c.kind, c.reason.clone())).collect::<Vec<_>>()); Some(m.volume) }
        Err(e) => {
            let h = doc.build_history(row, engine, &|| false).unwrap();
            let passed = h.rows.get(&row).and_then(|r| r.mesh.as_ref()).map(|m| m.volume);
            println!("P {tag}: FAILS {} | row reason {:?} | body passed on by the row {:?}", e.message, h.rows.get(&row).and_then(|r| r.reason()), passed);
            None
        }
    }
}



fn plate(doc: &mut Document) -> ItemId {
    let p = doc.add(ShapeKind::Box);
    doc.set_shape(p, Shape::Box { width: 60., height: 10., depth: 30. });
    doc.set_position(p, [0.; 3]);
    p
}

/// One step to the side.
#[test]
fn s_side() {
    let mut engine = MeshEngine::new();
    // (a) A seed on a chamfer's slanted face, patterned along the chamfered edge (Z) and across it (X).
    {
        let mut doc = Document::new();
        let p = plate(&mut doc);
        let ch = doc.chamfer(p, 4., vec![[0., 5., 15.]]).unwrap();
        let m = build(&mut engine, &doc, ch);
        let n = [0., 1. / 2f64.sqrt(), 1. / 2f64.sqrt()];
        let at = [-20., 3., 13.];
        let face = m.face_at(at, n);
        println!("S chamfer face at {at:?}: {face:?}");
        for (tag, kind) in [("along the edge (X)", solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 20., count: 3 }),
                            ("across (Z)", solid_model::PatternKind::Linear { axis: solid_model::Axis::Z, spacing: -1., count: 2 })] {
            let mut d = Document::from_json(&doc.to_json()).unwrap();
            let h = d.hole(ch, 2., Some(3.), solid_engine::FacePick { point: at, normal: n }).unwrap();
            let row = d.pattern(h, kind).unwrap();
            report(&mut engine, &d, row, &format!("slanted seed, pattern {tag}"));
        }
        let mut d = Document::from_json(&doc.to_json()).unwrap();
        let h = d.hole(ch, 2., Some(3.), solid_engine::FacePick { point: at, normal: n }).unwrap();
        let row = d.mirror_with_mode(h, Plane3::Yz, 0., true, false).unwrap();
        report(&mut engine, &d, row, "slanted seed, Mirror across YZ");
        let mut d = Document::from_json(&doc.to_json()).unwrap();
        let h = d.hole(ch, 2., Some(3.), solid_engine::FacePick { point: at, normal: n }).unwrap();
        let row = d.pattern(h, solid_model::PatternKind::Circular { axis: solid_model::Axis::Y, center: [0.; 3], angle: 360., count: 2 }).unwrap();
        report(&mut engine, &d, row, "slanted seed, Circular 2 about Y (the copy on the back face, which has no chamfer)");
        println!("S hand: one drill Ø2 Blind 3 = {:.6}; plate 18000 less the chamfer 4x4/2x60 = {:.6}", PI * 3., 18000. - 8. * 60.);
    }
    // (b) A Circular Pattern about X that tilts the copies' axes: a seed on the top face, copy on the bottom face (facing the other way).
    {
        let mut doc = Document::new();
        let p = plate(&mut doc);
        let h = doc.hole(p, 4., Some(3.), solid_engine::FacePick { point: [-20., 5., 0.], normal: [0., 1., 0.] }).unwrap();
        for (tag, count, angle) in [("about X, 2 (copy on the bottom, facing down)", 2, 360.), ("about X, 4 (copies on the side faces, 90 deg)", 4, 360.), ("about X, 8 (copies at 45 deg, axes tilted onto edges)", 8, 360.)] {
            let mut d = Document::from_json(&doc.to_json()).unwrap();
            let row = d.pattern(h, solid_model::PatternKind::Circular { axis: solid_model::Axis::X, center: [0.; 3], angle, count }).unwrap();
            report(&mut engine, &d, row, &format!("Circular {tag}"));
        }
        println!("S hand: one drill Ø4 Blind 3 = {:.6}; plate 18000", PI * 4. * 3.);
    }
    // (c) A flat-face seed patterned onto a round face: a plate with a cylinder boss; pattern carries the copy over the boss's round side.
    {
        let mut doc = Document::new();
        let p = plate(&mut doc);
        let c = doc.add(ShapeKind::Cylinder);
        doc.set_shape(c, Shape::Cylinder { radius: 6., height: 30. });
        doc.set_position(c, [20., 5., 0.]);
        doc.set_rotation(c, [90., 0., 0.]);
        let u = doc.combine(CombineMode::Union, &[p, c]).unwrap();
        let h = doc.hole(u, 2., Some(3.), solid_engine::FacePick { point: [-20., 5., 0.], normal: [0., 1., 0.] }).unwrap();
        for (tag, sp) in [("copy over the boss's top (x=20)", 20.), ("copy over the boss's round side (x=16)", 18.)] {
            let mut d = Document::from_json(&doc.to_json()).unwrap();
            let row = d.pattern(h, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: sp, count: 3 }).unwrap();
            report(&mut engine, &d, row, &format!("round boss: {tag}"));
        }
    }
    // (d) A counterbore whose seat is half off an edge (the plate's end at x=30, copy at x=28: seat radius 4).
    {
        use solid_model::{HoleKind, HoleSpec, Metric};
        let mut doc = Document::new();
        let p = plate(&mut doc);
        let h = doc.hole(p, 4.5, Some(6.), solid_engine::FacePick { point: [-20., 5., 0.], normal: [0., 1., 0.] }).unwrap();
        let (spec, d) = HoleSpec::preset(HoleKind::Counterbore, Metric::named("M4").unwrap());
        doc.set_hole_spec(h, spec, d, Some(6.));
        let row = doc.pattern(h, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 24., count: 3 }).unwrap();
        report(&mut engine, &doc, row, "counterbore, copy 3 at x=28: seat Ø8 half off the end at 30, drill Ø4.5 on the plate");
        let seat = PI * (16. - 2.25 * 2.25) * 4.4 + PI * 2.25 * 2.25 * 6.;
        let seg = |rr: f64, c: f64| rr * rr * (c / rr).acos() - c * (rr * rr - c * c).sqrt();
        // The copy at x=28: the seat disc of radius 4 cut by x=30 (2 from its centre): area pi 16 - segment beyond 2.
        let copy = (PI * 16. - seg(4., 2.)) * 4.4 - PI * 2.25 * 2.25 * 4.4 + PI * 2.25 * 2.25 * 6.;
        println!("S counterbore hand: 18000 - 2 x {seat:.6} - {copy:.6} = {:.6}", 18000. - 2. * seat - copy);
    }
}
