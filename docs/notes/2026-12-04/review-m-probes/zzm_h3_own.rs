//! Review M (hole3): my own parts. Each prints the built volume (exact or not), the hand figure,
//! the row's count of copies that cut, and every copy left out with its words. Throw-away.
use solid_engine::{FacePick, Mesh, MeshEngine, Plane3};
use solid_model::{Axis, CombineMode, Document, HoleKind, HoleSpec, ItemId, Metric, PatternDirection, PatternKind, Shape, ShapeKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};
fn add_box(doc: &mut Document, size: [f64; 3], at: [f64; 3]) -> ItemId {
    let id = doc.add(ShapeKind::Box); doc.set_shape(id, Shape::Box { width: size[0], height: size[1], depth: size[2] }); doc.set_position(id, at); id
}
fn report(tag: &str, doc: &Document, row: ItemId, hand: f64) {
    if let Ok(dir) = std::env::var("ZZM_SAVE") { let n: String = tag.split(' ').next().unwrap().into(); let _ = std::fs::write(format!("{dir}/{n}.solid"), doc.to_json()); }
    let mut engine = MeshEngine::new();
    match engine.build_within(&doc.tagged_solid_of(row).unwrap(), Duration::from_secs(300)) {
        Ok(m) => {
            let m: Arc<Mesh> = m;
            let left: Vec<String> = m.left_out.iter().filter(|c| c.owner == row).map(|c| format!("{:?}: {}", c.kind, c.reason)).collect();
            println!("CASE {tag}: volume {:.4}{} hand {:.4} diff {:.4} | count {:?} | left out {:?}", m.volume, if m.exact { "" } else { " (approx)" }, hand, m.volume - hand,
                m.combination.as_ref().and_then(|c| c.copies_cut), left);
        }
        Err(e) => {
            let h = doc.build_history(row, &mut engine, &|| false);
            let why = h.as_ref().and_then(|h| h.rows.get(&row)).and_then(|r| r.reason().map(str::to_owned));
            println!("CASE {tag}: FAILED {} | row says {:?} | hand {hand:.4}", e.message, why);
        }
    }
}
fn plate(doc: &mut Document) -> ItemId { add_box(doc, [100., 10., 60.], [0.; 3]) } // x -50..50, y -5..5, z -30..30: 60000
fn top(x: f64, z: f64) -> FacePick { FacePick { point: [x, 5., z], normal: [0., 1., 0.] } }
#[test]
fn zzm_h3_tunnel() {
    // T. A plate 100 x 10 x 60 (y -5..5) with a tunnel through it along X (y -1..1, z -10..10): 60000 - 100 x 2 x 20 = 56000.
    //    The seed: a Hole d 4 Blind 3 on the tunnel's floor (y -1, facing up into the tunnel), drilled down to y -4.
    //    T1: Mirror across y = 0: the copy is on the tunnel's ceiling (y 1, facing down), drilled up to y 4: 3 mm of material.
    //    T2: Linear Pattern 2 along Y by 2 (the copy over the seed's own face, on its axis).
    for case in ["T1 mirror of a floor hole to the ceiling", "T2 a floor hole patterned along its axis"] {
        let mut doc = Document::new(); let p = plate(&mut doc);
        let tunnel = add_box(&mut doc, [120., 2., 20.], [0.; 3]);
        let stock = doc.combine(CombineMode::Cut, &[p, tunnel]).unwrap();
        let Some(hole) = doc.hole(stock, 4., Some(3.), FacePick { point: [0., -1., 0.], normal: [0., 1., 0.] }) else { println!("CASE {case}: the Hole is refused"); continue };
        let mut e = MeshEngine::new();
        match e.build_within(&doc.tagged_solid_of(hole).unwrap(), Duration::from_secs(300)) {
            Ok(m) => println!("CASE {case}: seed alone {:.4} (hand {:.4})", m.volume, 56000. - PI * 4. * 3.),
            Err(err) => println!("CASE {case}: seed alone fails: {}", err.message),
        }
        let row = if case.starts_with("T1") { doc.mirror_with_mode(hole, Plane3::Xz, 0., true, false) } else { doc.pattern(hole, PatternKind::Linear { axis: Axis::Y, spacing: 2., count: 2 }) }.unwrap();
        report(case, &doc, row, 56000. - PI * 4. * 3. * 2.);
    }
    // T3. The control: the same two holes put by hand, a Hole on the floor and a Hole on the ceiling (facing down).
    let mut doc = Document::new(); let p = plate(&mut doc);
    let tunnel = add_box(&mut doc, [120., 2., 20.], [0.; 3]);
    let stock = doc.combine(CombineMode::Cut, &[p, tunnel]).unwrap();
    let floor = doc.hole(stock, 4., Some(3.), FacePick { point: [0., -1., 0.], normal: [0., 1., 0.] }).unwrap();
    match doc.hole(floor, 4., Some(3.), FacePick { point: [0., 1., 0.], normal: [0., -1., 0.] }) {
        Some(ceiling) => report("T3 control: floor hole and ceiling hole by hand", &doc, ceiling, 56000. - PI * 4. * 3. * 2.),
        None => println!("CASE T3: the ceiling Hole is refused"),
    }
    // T4. A floor hole at x = 0 and a Circular Pattern of 2 about Z (x = 0, y = 0): the copy is on the ceiling, drilled up.
    let mut doc = Document::new(); let p = plate(&mut doc);
    let tunnel = add_box(&mut doc, [120., 2., 20.], [0.; 3]);
    let stock = doc.combine(CombineMode::Cut, &[p, tunnel]).unwrap();
    let hole = doc.hole(stock, 4., Some(3.), FacePick { point: [0., -1., 0.], normal: [0., 1., 0.] }).unwrap();
    let row = doc.pattern(hole, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 2 }).unwrap();
    report("T4 floor hole turned 180 about Z onto the ceiling", &doc, row, 56000. - PI * 4. * 3. * 2.);
}
#[test]
fn zzm_h3_seat() {
    // H. A counterbored M6 Linear 4 along a plate, one copy's axis over a pilot hole d 3 through (x = 10): the seat whole on the face.
    let (spec, d) = HoleSpec::preset(HoleKind::Counterbore, Metric::named("M6").unwrap());
    let (big, deep) = match spec.shape { solid_engine::HoleShape::Counterbore { diameter, depth } => (diameter, depth), _ => panic!() };
    let r = d / 2.; let one = PI * r * r * 10. + PI * (big * big / 4. - r * r) * deep;
    for pilot in [1.5, 3.0] {
        let mut doc = Document::new(); let p = plate(&mut doc);
        let first = doc.hole(p, 2. * pilot, None, top(10., 0.)).unwrap();
        let hole = doc.hole(first, d, Some(8.), top(-30., 0.)).unwrap(); doc.set_hole_spec(hole, spec, d, None);
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 4 }).unwrap();
        report(&format!("H counterbore x4, a copy over a pilot d {}", 2. * pilot), &doc, row, 60000. - 4. * one);
    }
    // H2. The same with a plain (simple) Hole d 6.6: the control.
    let mut doc = Document::new(); let p = plate(&mut doc);
    let first = doc.hole(p, 3., None, top(10., 0.)).unwrap();
    let hole = doc.hole(first, d, None, top(-30., 0.)).unwrap();
    let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 4 }).unwrap();
    report("H2 simple d 6.6 x4, a copy over a pilot d 3", &doc, row, 60000. - 4. * PI * r * r * 10.);
}
#[test]
fn zzm_h3_own() {
    // A. A counterbored M6 on a plate's top, Linear Pattern of 4 along X, every copy wholly on the face.
    let (spec, d) = HoleSpec::preset(HoleKind::Counterbore, Metric::named("M6").unwrap());
    println!("M6 counterbore: drill {d}, {:?}", spec.shape);
    let (big, deep) = match spec.shape { solid_engine::HoleShape::Counterbore { diameter, depth } => (diameter, depth), _ => panic!() };
    for (depth, name) in [(None, "through"), (Some(8.), "blind 8")] {
        let mut doc = Document::new(); let p = plate(&mut doc);
        let hole = doc.hole(p, d, Some(8.), top(-30., 0.)).unwrap(); doc.set_hole_spec(hole, spec, d, depth);
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 4 }).unwrap();
        let r = d / 2.; let one = PI * r * r * depth.unwrap_or(10.) + PI * (big * big / 4. - r * r) * deep;
        report(&format!("A counterbore M6 {name} x4 on the face"), &doc, row, 60000. - 4. * one);
        let mut doc = Document::new(); let p = plate(&mut doc);
        let hole = doc.hole(p, d, Some(8.), top(-30., 0.)).unwrap(); doc.set_hole_spec(hole, spec, d, depth);
        let row2 = doc.pattern(hole, PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle: 360., count: 4 }).unwrap();
        report(&format!("A2 counterbore M6 {name} circular 4 on the face"), &doc, row2, 60000. - 4. * one);
    }
    // B. Same axis, different depths: an earlier Hole at x = 20 (Blind 10 or 5), the seed at x = 0 (Blind 5 or 10), Linear 2 by 20.
    for (earlier, seed) in [(8., 4.), (4., 8.)] {
        let mut doc = Document::new(); let p = plate(&mut doc);
        let first = doc.hole(p, 4., Some(earlier), top(20., 0.)).unwrap();
        let hole = doc.hole(first, 4., Some(seed), top(0., 0.)).unwrap();
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        let a = PI * 4.;
        report(&format!("B copy Blind {seed} on an earlier Blind {earlier}"), &doc, row, 60000. - a * earlier - a * seed - a * (seed - earlier).max(0.));
    }
    // C. A copy on the axis of a larger existing hole (d 6 through) and of a smaller one (d 2 through).
    for (existing, name) in [(3., "larger"), (1., "smaller")] {
        let mut doc = Document::new(); let p = plate(&mut doc);
        let first = doc.hole(p, 2. * existing, None, top(20., 0.)).unwrap();
        let hole = doc.hole(first, 4., None, top(0., 0.)).unwrap();
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        let ex = PI * existing * existing * 10.; let seed = PI * 4. * 10.;
        report(&format!("C copy d4 on a {name} existing hole"), &doc, row, 60000. - ex - seed - (seed - ex).max(0.));
    }
    // D. Copies along the drill's own axis (under the seed's own face): Linear 3 along Y by -3: each copy is
    //    on the seed's face and drills from it at the seed's depth: the seed's hole again, three times.
    {
        let mut doc = Document::new(); let p = plate(&mut doc);
        let hole = doc.hole(p, 4., Some(6.), top(0., 0.)).unwrap();
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::Y, spacing: -3., count: 3 }).unwrap();
        report("D Linear 3 along the drill's own axis", &doc, row, 60000. - PI * 4. * 6.);
        // D2. A grid: 2 along X by 20, 2 along Y by -3: two holes, four copies.
        let mut doc = Document::new(); let p = plate(&mut doc);
        let hole = doc.hole(p, 4., Some(6.), top(0., 0.)).unwrap();
        let row = doc.pattern(hole, PatternKind::LinearGrid { axis: Some(Axis::X), spacing: 20., count: 2, second: PatternDirection { axis: Axis::Y, spacing: -3., count: 2 } }).unwrap();
        report("D2 grid 2 x 2, the second along the axis", &doc, row, 60000. - 2. * PI * 4. * 6.);
    }
    // D3. Inside two earlier copies together: a Blind 6 from the top and its feature Mirror across y = 0 (a Blind 6
    //     from the bottom), then a Circular Pattern of 2 about X of the mirror... (the union of the two covers a through hole).
    {
        let mut doc = Document::new(); let p = plate(&mut doc);
        let hole = doc.hole(p, 4., Some(6.), top(0., 0.)).unwrap();
        let m = doc.mirror_with_mode(hole, Plane3::Xz, 0., true, false).unwrap();
        report("D3a Blind 6 mirrored to the bottom (through by the two)", &doc, m, 60000. - PI * 4. * 10.);
        let row = doc.pattern(m, PatternKind::Circular { axis: Axis::X, center: [0.; 3], angle: 360., count: 2 }).unwrap();
        report("D3b the mirrored pair turned 180 about X (lands on itself)", &doc, row, 60000. - PI * 4. * 10.);
    }
    // E. A flange: disc r 50 h 10 (y 0..10), a slot across it 12 wide 4 deep from the top (y 6..10), eight bolt holes
    //    d 8 Through All on a circle of 35, the seed at 45 degrees; the copies at 0 and 180 are over the slot.
    {
        let mut doc = Document::new();
        let disc = doc.add(ShapeKind::Cylinder); doc.set_shape(disc, Shape::Cylinder { radius: 50., height: 10. }); doc.set_position(disc, [0., 5., 0.]);
        let slot = add_box(&mut doc, [120., 4., 12.], [0., 8., 0.]);
        let flange = doc.combine(CombineMode::Cut, &[disc, slot]).unwrap();
        let c = 35. / 2f64.sqrt();
        let hole = doc.hole(flange, 8., None, FacePick { point: [c, 10., c], normal: [0., 1., 0.] }).unwrap();
        let row = doc.pattern(hole, PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle: 360., count: 8 }).unwrap();
        // the slot's area inside the disc: 2 int_{-6}^{6} sqrt(2500 - z^2) dz
        let f = |z: f64| (2500. - z * z).sqrt(); let n = 2000; let h = 12. / n as f64;
        let area = 2. * (0..=n).map(|i| { let z = -6. + i as f64 * h; f(z) * if i == 0 || i == n { 1. } else if i % 2 == 1 { 4. } else { 2. } }).sum::<f64>() * h / 3.;
        let hand = PI * 2500. * 10. - area * 4. - 6. * PI * 16. * 10. - 2. * PI * 16. * 6.;
        report("E flange 8 bolt holes, two over the slot", &doc, row, hand);
    }
    // F. A plate with a 5 x 3 grid of d 5 Through All: x -40 + 25 k (k 0..4; x 60 is off the plate), z -20, 0, 20;
    //    a pocket 12 x 3 x 12 under (10, 0); 11 whole holes, 1 over the pocket (7 deep), 3 off.
    {
        let mut doc = Document::new(); let p = plate(&mut doc);
        let pocket = add_box(&mut doc, [12., 3., 12.], [10., 3.5, 0.]);
        let stock = doc.combine(CombineMode::Cut, &[p, pocket]).unwrap();
        let hole = doc.hole(stock, 5., None, top(-40., -20.)).unwrap();
        let row = doc.pattern(hole, PatternKind::LinearGrid { axis: Some(Axis::X), spacing: 25., count: 5, second: PatternDirection { axis: Axis::Z, spacing: 20., count: 3 } }).unwrap();
        let a = PI * 6.25;
        report("F grid 5 x 3, one row off the edge, one copy over a pocket", &doc, row, 60000. - 432. - 11. * a * 10. - a * 7.);
    }
    // G. A tapped M6 Hole on the plate's middle, mirrored across the Right plane (x = 0) onto itself.
    {
        let (spec, d) = HoleSpec::preset(HoleKind::Tapped, Metric::named("M6").unwrap());
        let mut doc = Document::new(); let p = plate(&mut doc);
        let hole = doc.hole(p, d, Some(8.), top(0., 10.)).unwrap(); doc.set_hole_spec(hole, spec, d, Some(8.));
        let mut e = MeshEngine::new(); let seed = e.build_within(&doc.tagged_solid_of(hole).unwrap(), Duration::from_secs(300)).unwrap().volume;
        let row = doc.mirror_with_mode(hole, Plane3::Yz, 0., true, false).unwrap();
        report(&format!("G tapped M6 (drill {d}) mirrored onto itself"), &doc, row, seed);
        let mut doc = Document::new(); let p = plate(&mut doc);
        let off = doc.hole(p, d, Some(8.), top(15., 10.)).unwrap(); doc.set_hole_spec(off, spec, d, Some(8.));
        let row2 = doc.mirror_with_mode(off, Plane3::Yz, 0., true, false).unwrap();
        report("G2 control: tapped M6 at x 15 mirrored to x -15", &doc, row2, 60000. - 2. * (60000. - seed));
    }
}
