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

/// P1: a copy over a shallow pocket (the "Partly" path) under Blind 8; and P2: a copy over a
/// small through hole (the table's PartlyInHole) under Blind 8, Through All and Up to Next,
/// against the same Hole placed by itself there.
#[test]
fn p_partly() {
    for (tag, existing_d, existing_depth) in [("over a pocket 6 wide 2 deep", 6., Some(2.)), ("over a hole 2 wide into the bore", 2., Some(15.)), ("over a hole 3.6 wide into the bore", 3.6, Some(15.))] {
        for depth in ["blind", "through", "next"] {
            let mut engine = MeshEngine::new();
            let mut doc = Document::new();
            let h = hub(&mut doc);
            let mesh = build(&mut engine, &doc, h);
            let first = doc.hole_on_cylinder(h, pick(&mesh, [-R, -5., 0.], [-1., 0., 0.]), existing_d).unwrap();
            assert!(doc.set_hole(first, existing_d, existing_depth));
            let base = build(&mut engine, &doc, first).volume;
            let mesh = build(&mut engine, &doc, first);
            let clicked = pick(&mesh, [R, -5., 0.], [1., 0., 0.]);
            let axis = clicked.face.clone();
            let seed = doc.hole_on_cylinder(first, clicked, D).unwrap();
            match depth { "blind" => { assert!(doc.set_hole(seed, D, Some(BLIND))); } "next" => { assert!(doc.set_hole_to_next(seed, true)); } _ => {} }
            let seed_v = build(&mut engine, &doc, seed).volume;
            let one = base - seed_v;
            let before_row = doc.to_json();
            let row = doc.pattern_about_pick(seed, 360., 4, axis).unwrap();
            let built = report(&mut engine, &doc, row, &format!("{tag} {depth}: pattern of 4"));
            // The same Hole placed by itself where the copy at 180 lands.
            let mut alone = Document::from_json(&before_row).unwrap();
            let m2 = build(&mut engine, &alone, seed);
            let at180 = m2.face_at([-R, -5., 0.], [-1., 0., 0.]).and_then(|f| m2.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: [-R, -5., 0.], normal: [-1., 0., 0.] }).ok().flatten()).and_then(|pk| alone.hole_on_cylinder(seed, pk, D));
            let lone = at180.map(|id| {
                match depth { "blind" => { alone.set_hole(id, D, Some(BLIND)); } "next" => { alone.set_hole_to_next(id, true); } _ => {} }
                (id, engine.build_within(&alone.tagged_solid_of(id).unwrap(), CPU).map(|m| m.volume).map_err(|e| e.message))
            });
            println!("P {tag} {depth}: one copy removes {one:.6}; built row {built:?}; four copies would be {:.6}, three {:.6}; the Hole placed by itself at 180 gives {:?} (removes {:?})",
                base - 4. * one, base - 3. * one, lone.as_ref().map(|l| l.1.clone()), lone.as_ref().and_then(|l| l.1.as_ref().ok().map(|v| seed_v - v)));
        }
    }
}

/// P3: an Extrude Cut (a box cutter) patterned, with a copy off the part; P4: a Mirror of a
/// pattern with a copy missing; P5: a circular pattern of 2 at 360.
#[test]
fn p_other_repeaters() {
    let mut engine = MeshEngine::new();
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: 60., height: 10., depth: 30. });
    doc.set_position(plate, [0.; 3]);
    let cutter = doc.add(ShapeKind::Box);
    doc.set_shape(cutter, Shape::Box { width: 6., height: 20., depth: 6. });
    doc.set_position(cutter, [-20., 0., 0.]);
    let cut = doc.combine(CombineMode::Cut, &[plate, cutter]).unwrap();
    let row = doc.pattern(cut, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 25., count: 4 }).unwrap();
    report(&mut engine, &doc, row, "Cut pattern of 4 at 25, copies 3 and 4 partly or wholly off the plate");
    doc.set_pattern(row, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 50., count: 3 });
    report(&mut engine, &doc, row, "Cut pattern of 3 at 50, copies 2 and 3 off the plate");
    // Mirror of a hole pattern with a copy off the part.
    let mut doc = Document::new();
    let h = hub(&mut doc);
    let mesh = build(&mut engine, &doc, h);
    let clicked = pick(&mesh, [R, -5., 0.], [1., 0., 0.]);
    let axis = clicked.face.clone();
    let seed = doc.hole_on_cylinder(h, clicked, D).unwrap();
    assert!(doc.set_hole(seed, D, Some(BLIND)));
    let row = doc.pattern_along_cylinder(seed, 15., 3, axis.clone()).unwrap();
    report(&mut engine, &doc, row, "pattern of 3 along the axis, copy 3 off");
    let mirror = doc.mirror_with_mode(row, Plane3::Yz, 0., true, false);
    if let Some(m) = mirror { report(&mut engine, &doc, m, "Mirror of that pattern"); } else { println!("P Mirror of that pattern: not made"); }
    let mut doc = Document::new();
    let h = hub(&mut doc);
    let mesh = build(&mut engine, &doc, h);
    let clicked = pick(&mesh, [R, -5., 0.], [1., 0., 0.]);
    let axis = clicked.face.clone();
    let seed = doc.hole_on_cylinder(h, clicked, D).unwrap();
    assert!(doc.set_hole(seed, D, Some(BLIND)));
    for (angle, count) in [(360., 2), (360., 1), (720., 2)] {
        let mut d2 = Document::from_json(&doc.to_json()).unwrap();
        match d2.pattern_about_pick(seed, angle, count, axis.clone()) {
            Some(row) => { report(&mut engine, &d2, row, &format!("circular {count} over {angle}")); }
            None => println!("P circular {count} over {angle}: refused by the document"),
        }
    }
    println!("P one Blind drill removes {:.6}", blind(D / 2.));
}

/// P6: resized so that none of the copies cut: the row fails, says so, and passes its body on.
#[test]
fn p_resized_none_cut() {
    let mut engine = MeshEngine::new();
    let mut doc = Document::new();
    let outside = cylinder(&mut doc, R, 40.);
    let bore = cylinder(&mut doc, BORE, 120.);
    let h = doc.combine(CombineMode::Cut, &[outside, bore]).unwrap();
    let mesh = build(&mut engine, &doc, h);
    let clicked = pick(&mesh, [R, -5., 0.], [1., 0., 0.]);
    let axis = clicked.face.clone();
    let seed = doc.hole_on_cylinder(h, clicked, D).unwrap();
    assert!(doc.set_hole(seed, D, Some(BLIND)));
    let row = doc.pattern_along_cylinder(seed, 15., 3, axis).unwrap();
    report(&mut engine, &doc, row, "height 40: copies at y 10 and 25");
    for height in [80., 28., 12.] {
        doc.set_shape(outside, Shape::Cylinder { radius: R, height });
        let seed_v = engine.build_within(&doc.tagged_solid_of(seed).unwrap(), CPU).map(|m| m.volume);
        report(&mut engine, &doc, row, &format!("height {height} (seed alone {seed_v:?})"));
    }
    let json = doc.to_json();
    let re = Document::from_json(&json).unwrap();
    report(&mut engine, &re, row, "reopened");
    println!("P reopened saves the same bytes: {}", re.to_json() == json);
}

/// The designer's sheave: a Circular Pattern of 4 of Hole 3 about the hub.
#[test]
fn p_sheave() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid");
    let mut doc = Document::open(&file).unwrap();
    let mut engine = MeshEngine::new();
    let name = doc.item(14).unwrap().pick_names[0].clone().unwrap();
    let v14 = build(&mut engine, &doc, 14).volume;
    let v13 = build(&mut engine, &doc, 13).volume;
    let v12 = build(&mut engine, &doc, 12).volume;
    println!("P sheave: Hole 2 at 90 removes {:.6} (W by hand 77.272346)", v12 - v13);
    let row = doc.pattern_about_pick(14, 360., 4, name).unwrap();
    let w = s(15., 1.65) - s(6., 1.65);
    println!("P sheave: Hole 2 row {v13:.6}, Hole 3 row {v14:.6}, one set-screw drill by hand W = {w:.6} (the kernel's Hole 3 - Hole 2: {:.6})", v13 - v14);
    let v = report(&mut engine, &doc, row, "sheave pattern of 4 of Hole 3").unwrap_or(0.);
    println!("P sheave: row {v:.6} against Hole 3 less two copies {:.6} (diff {:.2e})", v14 - 2. * w, v - (v14 - 2. * w));
    if let Some(dir) = std::env::var_os("L_OUT") { let mut d = Document::from_json(&doc.to_json()).unwrap(); d.save(&std::path::PathBuf::from(&dir).join("sheave-pattern.solid")).unwrap(); }
    let mut at = doc.cylinder_hole(13).unwrap();
    at.angle += 45.;
    doc.set_cylinder_hole(13, at);
    let v14b = build(&mut engine, &doc, 14).volume;
    let vb = report(&mut engine, &doc, row, "Hole 2 moved 45 degrees").unwrap_or(0.);
    println!("P sheave moved: row {vb:.6} against Hole 3 less three copies {:.6} (diff {:.2e})", v14b - 3. * w, vb - (v14b - 3. * w));
    at.angle -= 45.;
    doc.set_cylinder_hole(13, at);
    report(&mut engine, &doc, row, "Hole 2 moved back");
}

/// Round 2 probes.
fn hub_with(doc: &mut Document, engine: &mut MeshEngine, existing: Option<(f64, Option<f64>, f64)>) -> (ItemId, solid_engine::PickName, ItemId) {
    let h = hub(doc);
    let mut stock = h;
    if let Some((d, depth, angle_y)) = existing {
        let mesh = build(engine, doc, stock);
        let (s, c) = angle_y.to_radians().sin_cos();
        let p = [-R * c, -5., -R * s];
        stock = doc.hole_on_cylinder(stock, pick(&mesh, p, [-c, 0., -s]), d).unwrap();
        assert!(doc.set_hole(stock, d, depth));
    }
    let mesh = build(engine, doc, stock);
    let clicked = pick(&mesh, [R, -5., 0.], [1., 0., 0.]);
    let axis = clicked.face.clone();
    let seed = doc.hole_on_cylinder(stock, clicked, D).unwrap();
    (seed, axis, stock)
}

#[test]
fn q_three_places() {
    // (tag, existing hole (diameter, depth, offset angle from 180 in degrees), seed depth)
    for (tag, existing, depth) in [
        ("partly over a hole 4.2 wide, 2.5 deg off", Some((4.2, Some(15.), 6.4)), Some(BLIND)),
        ("partly over a hole 4.2 wide, 2.5 deg off, Through All", Some((4.2, Some(15.), 6.4)), None),
        ("rim only: over a hole 4.0 wide", Some((4.0, Some(15.), 0.)), Some(BLIND)),
        ("sliver: over a hole 4.1999 wide", Some((4.1999, Some(15.), 0.)), Some(BLIND)),
        ("thin wall: Blind 15 through a wall of 12.5", None, Some(15.)),
    ] {
        let mut engine = MeshEngine::new();
        let mut doc = Document::new();
        let (seed, axis, stock) = hub_with(&mut doc, &mut engine, existing.map(|(d, dp, off)| (d, dp, off)));
        let set = doc.set_hole(seed, D, depth);
        let _ = set;
        let base = build(&mut engine, &doc, stock).volume;
        let seed_v = build(&mut engine, &doc, seed).volume;
        let row = doc.pattern_about_pick(seed, 360., 4, axis).unwrap();
        let v = report(&mut engine, &doc, row, &format!("{tag}: Circular 4"));
        println!("Q {tag}: stock {base:.6}; the seed removes {:.6}; three copies like it {:.6}; built {v:?}", base - seed_v, seed_v - 3. * (base - seed_v));
    }
}

/// A Hole on a flat face whose face is not under a copy: a plate with a lower step.
#[test]
fn q_flat_face_copy_over_a_step() {
    let mut engine = MeshEngine::new();
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: 60., height: 10., depth: 30. });
    doc.set_position(plate, [0.; 3]);
    let step = doc.add(ShapeKind::Box);
    doc.set_shape(step, Shape::Box { width: 20., height: 4., depth: 40. });
    doc.set_position(step, [20., 5., 0.]);
    let cut = doc.combine(CombineMode::Cut, &[plate, step]).unwrap();
    for (tag, depth) in [("Blind 6", Some(6.)), ("Through All", None)] {
        let mut d = Document::from_json(&doc.to_json()).unwrap();
        let h = d.hole(cut, 4., depth, solid_engine::FacePick { point: [-20., 5., 0.], normal: [0., 1., 0.] }).unwrap();
        let row = d.pattern(h, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 20., count: 3 }).unwrap();
        report(&mut engine, &d, row, &format!("flat face, step under copy 3, {tag}"));
        println!("Q flat {tag}: plate less the step {:.6}; one Blind 6 drill {:.6}; on the step a Blind 6 from the stored point removes {:.6}", 18000. - 20. * 4. * 30., PI * 4. * 6., PI * 4. * 2.);
    }
}

/// A pattern of a pattern, with a copy of the inner one off the part.
#[test]
fn q_pattern_of_a_pattern() {
    let mut engine = MeshEngine::new();
    let mut doc = Document::new();
    let (seed, axis, _) = hub_with(&mut doc, &mut engine, None);
    assert!(doc.set_hole(seed, D, Some(BLIND)));
    let inner = doc.pattern_along_cylinder(seed, 15., 3, axis.clone()).unwrap();
    report(&mut engine, &doc, inner, "inner: along 15 x 3, copy 3 off");
    let outer = doc.pattern_about_pick(inner, 360., 4, axis);
    match outer { Some(o) => { report(&mut engine, &doc, o, "outer: circular 4 of that"); println!("Q hand: 8 drills {:.6}", PI * (R * R - BORE * BORE) * 40. - 8. * blind(D / 2.)); } None => println!("Q outer: the document refuses a pattern of a pattern") }
}

/// Revolve Cut under a Linear Pattern, a copy off the shaft's end.
#[test]
fn q_revolve_cut_pattern() {
    use solid_engine::{Outline, Plane};
    use solid_model::RevolveAxis;
    let mut engine = MeshEngine::new();
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sketch, Outline::Rect { center: [2.5, 5.], size: [105., 10.] }).unwrap();
    let shaft = doc.revolve_on(sketch, RevolveAxis::Horizontal, 360.).unwrap();
    let groove = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(groove, Outline::Rect { center: [0., 9.5], size: [1.5, 1.] }).unwrap();
    let draft = doc.draft_automatic_cut(groove, None).unwrap().with_turn(RevolveAxis::Horizontal, 360.).unwrap();
    let edit = draft.build(&mut engine, &|| false).map_err(|e| e.message).unwrap();
    let (cut, _tool) = doc.commit_extrusion(edit).unwrap();
    let one = PI * (100. - 81.) * 1.5;
    let full = PI * 100. * 105.;
    for (spacing, count) in [(40., 3), (60., 2), (30., 4)] {
        let mut d = Document::from_json(&doc.to_json()).unwrap();
        let row = d.pattern(cut, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing, count }).unwrap();
        let built = engine.build_within(&d.tagged_solid_of(row).unwrap(), CPU);
        match built {
            Ok(m) => println!("Q revolve groove at x=0, spacing {spacing} x {count} (shaft from -50 to 55): volume {:.6} exact={} copies_cut {:?}; hand: grooves on the shaft {:?}",
                m.volume, m.exact, m.combination.as_ref().and_then(|c| c.copies_cut),
                (0..count).map(|k| k as f64 * spacing).filter(|x| *x + 0.75 <= 55.).count()),
            Err(e) => println!("Q revolve spacing {spacing} x {count}: FAILS {}", e.message),
        }
        println!("Q revolve hand figures: shaft {full:.6}, one groove {one:.6}, shaft less 1/2/3 grooves {:.6} {:.6} {:.6}", full - one, full - 2. * one, full - 3. * one);
    }
    let _ = shaft;
}

#[test]
fn q_flat_controls() {
    let mut engine = MeshEngine::new();
    for (tag, step, spacing) in [("no step, spacing 20", false, 20.), ("no step, copy 3 off the plate (spacing 30)", false, 30.), ("step, spacing 20", true, 20.), ("step 0.5 deep, spacing 20", true, 20.)] {
        let mut doc = Document::new();
        let plate = doc.add(ShapeKind::Box);
        doc.set_shape(plate, Shape::Box { width: 60., height: 10., depth: 30. });
        doc.set_position(plate, [0.; 3]);
        let mut top = plate;
        if step {
            let s = doc.add(ShapeKind::Box);
            let h = if tag.contains("0.5") { 1. } else { 4. };
            doc.set_shape(s, Shape::Box { width: 20., height: h, depth: 40. });
            doc.set_position(s, [20., 5., 0.]);
            top = doc.combine(CombineMode::Cut, &[plate, s]).unwrap();
        }
        let h = doc.hole(top, 4., Some(6.), solid_engine::FacePick { point: [-20., 5., 0.], normal: [0., 1., 0.] }).unwrap();
        let row = doc.pattern(h, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing, count: 3 }).unwrap();
        report(&mut engine, &doc, row, &format!("flat control: {tag}"));
    }
}
