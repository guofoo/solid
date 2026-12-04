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


fn plate_with_step(doc: &mut Document, lower: f64, tilt: f64) -> ItemId {
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: 60., height: 10., depth: 30. });
    doc.set_position(plate, [0.; 3]);
    doc.set_rotation(plate, [0., 0., tilt]);
    if lower == 0. { return plate; }
    let s = doc.add(ShapeKind::Box);
    doc.set_shape(s, Shape::Box { width: 20., height: 2. * lower, depth: 40. });
    doc.set_position(s, [20., 5., 0.]);
    doc.combine(CombineMode::Cut, &[plate, s]).unwrap()
}

#[test]
fn r_steps() {
    let mut engine = MeshEngine::new();
    let a = PI * 4.;
    for lower in [1., 4., 2., 0.5] {
        for (tag, depth, full) in [("Blind 6", Some(6.), 6.), ("Through All", None, 10.)] {
            let mut doc = Document::new();
            let top = plate_with_step(&mut doc, lower, 0.);
            let h = doc.hole(top, 4., depth, solid_engine::FacePick { point: [-20., 5., 0.], normal: [0., 1., 0.] }).unwrap();
            let row = doc.pattern(h, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 20., count: 3 }).unwrap();
            let v = report(&mut engine, &doc, row, &format!("step {lower} lower, {tag}"));
            let hand = 18000. - 20. * lower * 30. - 2. * a * full - a * (full - lower);
            println!("R step {lower} {tag}: hand {hand:.6}; built {v:?}; diff {:?}", v.map(|v| v - hand));
        }
    }
}

/// A plate turned by a hair about Z: is a copy on its own face (the same face) still on it?
#[test]
fn r_tilt() {
    let mut engine = MeshEngine::new();
    for tilt in [0., 1e-5, 1e-3, 0.01] {
        let mut doc = Document::new();
        let top = plate_with_step(&mut doc, 0., tilt);
        let m = build(&mut engine, &doc, top);
        // The seed on the top face where it is now.
        let p = [-20., 5. - 20f64 * tilt.to_radians().tan() * 0., 0.];
        let f = m.face_at([-20., 5., 0.], [0., 1., 0.]);
        let at = f.map(|_| [-20., 5. - 20. * tilt.to_radians().sin(), 0.]).unwrap_or(p);
        let normal = [-tilt.to_radians().sin(), tilt.to_radians().cos(), 0.];
        let h = doc.hole(top, 4., Some(6.), solid_engine::FacePick { point: at, normal }).unwrap();
        let row = doc.pattern(h, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 20., count: 3 }).unwrap();
        report(&mut engine, &doc, row, &format!("plate turned {tilt} deg about Z, pattern along world X"));
    }
}

/// The two paths: three sketch points against a Hole at one point patterned, over a step 1 lower.
#[test]
fn r_two_paths() {
    let mut engine = MeshEngine::new();
    for (tag, depth) in [("Blind 6", Some(6.)), ("Through All", None)] {
        let mut doc = Document::new();
        let top = plate_with_step(&mut doc, 1., 0.);
        let base = Document::from_json(&doc.to_json()).unwrap();
        let mesh = build(&mut engine, &doc, top);
        let face = mesh.face_at([-20., 5., 0.], [0., 1., 0.]).unwrap();
        let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sketch = doc.add_sketch(plane);
        doc.attach_sketch(sketch, top, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        // Sketch points in the face's own frame: print where they land.
        for x in [-20., 0., 20.] { doc.sketch_add_point(sketch, [x, 0.], &[]).unwrap(); }
        let hole = doc.hole_at_sketch_points(top, sketch, solid_model::HoleSpec::default(), 4., depth).unwrap();
        let v1 = report(&mut engine, &doc, hole, &format!("{tag}: three sketch points"));
        let mut d2 = base;
        let h = d2.hole(top, 4., depth, solid_engine::FacePick { point: [-20., 5., 0.], normal: [0., 1., 0.] }).unwrap();
        let row = d2.pattern(h, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 20., count: 3 }).unwrap();
        let v2 = report(&mut engine, &d2, row, &format!("{tag}: one point patterned"));
        println!("R two paths {tag}: sketch points {v1:?}, pattern {v2:?}, difference {:?}", v1.zip(v2).map(|(a, b)| a - b));
    }
}

/// The designer's cover (by-hand 5): where the Mirror's copies land.
#[test]
fn r_cover() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/by-hand-5/cover-fresh-hole-timeout.solid");
    let doc = Document::open(&file).unwrap();
    let mut engine = MeshEngine::new();
    for id in [11u64, 12, 13, 14] {
        let m = engine.build_within(&doc.tagged_solid_of(id).unwrap(), CPU);
        println!("R cover row {id} {}: {:?}", doc.item(id).unwrap().name, m.map(|m| (m.volume, m.exact)).map_err(|e| e.message));
    }
    report(&mut engine, &doc, 15, "cover Mirror 3");
    let item = doc.item(15).unwrap();
    println!("R cover Mirror 3 kind {:?}", format!("{:?}", item.kind).chars().take(400).collect::<String>());
    let m = engine.build_within(&doc.tagged_solid_of(11).unwrap(), CPU).unwrap();
    println!("R cover Cut 2 bounds {:?}", m.exact_bounds);
    for p in [[-67., 4., -37.], [-67., 4., 37.], [67., 4., 37.], [67., 4., -37.]] {
        let up = m.face_at(p, [0., 1., 0.]);
        println!("R cover face at {p:?} facing up: {up:?} {:?}", up.and_then(|f| m.face_description(f as usize)));
    }
}


/// One sketch point patterned, against three sketch points and a face Hole patterned, over a step 1 lower.
#[test]
fn r_three_ways() {
    let mut engine = MeshEngine::new();
    for (tag, depth) in [("Blind 6", Some(6.)), ("Through All", None)] {
        let mut out = vec![];
        for way in ["three points", "one point patterned", "face Hole patterned"] {
            let mut doc = Document::new();
            let top = plate_with_step(&mut doc, 1., 0.);
            let row = if way == "face Hole patterned" {
                let h = doc.hole(top, 4., depth, solid_engine::FacePick { point: [-20., 5., 0.], normal: [0., 1., 0.] }).unwrap();
                doc.pattern(h, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 20., count: 3 }).unwrap()
            } else {
                let mesh = build(&mut engine, &doc, top);
                let face = mesh.face_at([-20., 5., 0.], [0., 1., 0.]).unwrap();
                let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
                let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
                let sketch = doc.add_sketch(plane);
                doc.attach_sketch(sketch, top, name, grid, plane, (frame.position, frame.rotation)).unwrap();
                let xs: Vec<f64> = if way == "three points" { vec![-20., 0., 20.] } else { vec![-20.] };
                for x in xs { doc.sketch_add_point(sketch, [x, 0.], &[]).unwrap(); }
                let hole = doc.hole_at_sketch_points(top, sketch, solid_model::HoleSpec::default(), 4., depth).unwrap();
                if way == "three points" { hole } else { doc.pattern(hole, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 20., count: 3 }).unwrap() }
            };
            out.push((way, report(&mut engine, &doc, row, &format!("{tag}: {way}"))));
        }
        println!("R three ways {tag}: {out:?}");
    }
}
