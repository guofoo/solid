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
fn zzm_h3_r2() {
    let a4 = PI * 4.;
    // S. A copy a hair off the seed's axis: Linear 2 along X by 1e-6, 1e-3, 0.1 (d 4 Through, 10 thick).
    for spacing in [1e-6, 1e-3, 0.1] {
        let mut doc = Document::new(); let p = plate(&mut doc);
        let hole = doc.hole(p, 4., None, top(0., 0.)).unwrap();
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing, count: 2 }).unwrap();
        // two discs r 2 at distance s: union area = 2 pi r^2 - lens; lens = 2 r^2 acos(s/2r) - (s/2) sqrt(4r^2 - s^2)
        let r: f64 = 2.; let lens = 2. * r * r * (spacing / (2. * r)).acos() - spacing / 2. * (4. * r * r - spacing * spacing).sqrt();
        report(&format!("S sliver: Linear 2 by {spacing} (the copy shaves {:.6} mm3)", (2. * PI * r * r - lens - PI * r * r) * 10.), &doc, row, 60000. - (2. * PI * r * r - lens) * 10.);
    }
    // X. Another row's hole: Hole A d 6 Through at x 40 (its own row), then the seed d 4 at x 0, Linear 3 by 20:
    //    copy 3 lands wholly in Hole A, no earlier copy near. Through All and Up to Next and Blind 6.
    for (depth, name) in [(None, "Through All"), (Some(6.), "Blind 6")] {
        let mut doc = Document::new(); let p = plate(&mut doc);
        let a = doc.hole(p, 6., None, top(40., 0.)).unwrap();
        let hole = doc.hole(a, 4., depth, top(0., 0.)).unwrap();
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
        let d = depth.unwrap_or(10.);
        report(&format!("X copy 3 in another row's hole, {name}"), &doc, row, 60000. - 9. * PI * 10. - 2. * a4 * d);
        // X2: Hole A made smaller (d 3): copy 3 cuts the annulus again.
        doc.set_hole_spec(a, HoleSpec::default(), 3., None);
        report(&format!("X2 the same with Hole A made d 3, {name}"), &doc, row, 60000. - 2.25 * PI * 10. - 2. * a4 * d - (a4 - 2.25 * PI) * d.min(10.));
    }
    // O1. Order: a hole through the plate's width along X (from the +x side, Through All), Circular 4 about Y:
    //     copy at 180 is the seed's line, copies at 90 and 270 one line along Z: 2 of 4 cut.
    {
        let mut doc = Document::new(); let p = add_box(&mut doc, [60., 10., 60.], [0.; 3]);
        let hole = doc.hole(p, 4., None, FacePick { point: [30., 0., 0.], normal: [1., 0., 0.] }).unwrap();
        let row = doc.pattern(hole, PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle: 360., count: 4 }).unwrap();
        report("O1 Circular 4 of a hole across the plate (2 lines)", &doc, row, 36000. - 2. * a4 * 60. + 16. * 8. / 3.);
        // O1b: the plate made 60 x 10 x 40: the lines are still two
        doc.set_shape(p, Shape::Box { width: 60., height: 10., depth: 40. });
        report("O1b the same, the plate 60 x 10 x 40", &doc, row, 24000. - a4 * 60. - a4 * 40. + 16. * 8. / 3.);
    }
    // O2. A grid 3 along X by 10, then 2 along X by 10 (the second row the first shifted by one): 4 places of 6.
    {
        let mut doc = Document::new(); let p = plate(&mut doc);
        let hole = doc.hole(p, 4., None, top(-20., 0.)).unwrap();
        match doc.pattern(hole, PatternKind::LinearGrid { axis: Some(Axis::X), spacing: 10., count: 3, second: PatternDirection { axis: Axis::X, spacing: 10., count: 2 } }) {
            Some(row) => report("O2 grid 3 by 2, the second row on the first shifted by one", &doc, row, 60000. - 4. * a4 * 10.),
            None => println!("CASE O2: a grid with both directions along X is refused by the document"),
        }
        let row2 = doc.pattern(hole, PatternKind::LinearGrid { axis: Some(Axis::X), spacing: 10., count: 3, second: PatternDirection { axis: Axis::X, spacing: 5., count: 2 } });
        if let Some(r2) = row2 { report("O2b second direction by 5 (no coincidence)", &doc, r2, 0.) }
    }
    // O3. A Mirror of a pattern: x -20, 0, 20 mirrored across x = 0 lands on itself.
    {
        let mut doc = Document::new(); let p = plate(&mut doc);
        let hole = doc.hole(p, 4., None, top(-20., 0.)).unwrap();
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
        let m = doc.mirror_with_mode(row, Plane3::Yz, 0., true, false).unwrap();
        report("O3 Mirror across x 0 of a pattern at -20, 0, 20", &doc, m, 60000. - 3. * a4 * 10.);
        let mut doc = Document::new(); let p = plate(&mut doc);
        let hole = doc.hole(p, 4., None, top(-25., 0.)).unwrap();
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
        let m = doc.mirror_with_mode(row, Plane3::Yz, 0., true, false).unwrap();
        report("O3b Mirror across x 0 of a pattern at -25, -5, 15 (lands on 25, 5, -15)", &doc, m, 60000. - 6. * a4 * 10.);
    }
}

#[test]
fn zzm_h3_big_sliver() {
    // A hole d 100 Through a block 300 x 200 x 300, Linear 2 along X by 1e-6: the copy shaves 2 r s L = 100 x 1e-6 x 200 = 0.02 mm3.
    for spacing in [1e-6, 2e-6] {
        let mut doc = Document::new(); let p = add_box(&mut doc, [300., 200., 300.], [0.; 3]);
        let hole = doc.hole(p, 100., None, FacePick { point: [0., 100., 0.], normal: [0., 1., 0.] }).unwrap();
        let row = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing, count: 2 }).unwrap();
        let r: f64 = 50.; let lens = 2. * r * r * (spacing / (2. * r)).acos() - spacing / 2. * (4. * r * r - spacing * spacing).sqrt();
        report(&format!("BIG sliver: d 100 by {spacing} (the copy shaves {:.6} mm3)", (PI * r * r - lens) * 200.), &doc, row, 18_000_000. - (2. * PI * r * r - lens) * 200.);
    }
}
