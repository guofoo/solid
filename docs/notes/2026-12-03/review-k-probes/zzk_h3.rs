//! Review K, hole3: the rule with my own parts.
use solid_engine::{Engine, FacePick, Mesh, MeshEngine, Plane3};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Shape, ShapeKind};
use std::f64::consts::PI;
use std::sync::Arc;
fn boxed(d: &mut Document, size: [f64; 3], at: [f64; 3]) -> ItemId { let b = d.add(ShapeKind::Box); d.set_shape(b, Shape::Box { width: size[0], height: size[1], depth: size[2] }); d.set_position(b, at); b }
fn show(label: &str, d: &Document, row: ItemId, hand: f64) {
    let mut e = MeshEngine::new();
    match e.build_within(&d.tagged_solid_of(row).unwrap(), std::time::Duration::from_secs(300)) {
        Ok(m) => {
            let left: Vec<String> = m.left_out.iter().map(|c| format!("[slot {} of {}: {:?} {}]", c.slot, c.of, c.kind, c.reason)).collect();
            println!("H3 {label}: built {:.4}{} (hand {hand:.4}, off {:.4}); left out {}: {left:?}", m.volume, if m.exact { "" } else { "~" }, m.volume - hand, left.len());
        }
        Err(err) => {
            let h = d.build_history(row, &mut e, &|| false).unwrap();
            println!("H3 {label}: FAILS: {} | row says {:?} (hand {hand:.4})", err.message, h.rows.get(&row).and_then(|r| r.reason()));
        }
    }
}
fn top(y: f64, x: f64, z: f64) -> FacePick { FacePick { point: [x, y, z], normal: [0., 1., 0.] } }
#[test]
fn zzk_h3_parts() {
    let a = PI * 4.; // r 2 holes
    // P1: two pads at the same height on one base, a gap between; seed Blind 6 on pad A, Linear 3 at 30.
    let mut d = Document::new();
    let base = boxed(&mut d, [100., 10., 40.], [0., 0., 0.]);
    let pa = boxed(&mut d, [20., 4., 40.], [-30., 7., 0.]);
    let pb = boxed(&mut d, [20., 4., 40.], [30., 7., 0.]);
    let u = d.combine(CombineMode::Union, &[base, pa, pb]).unwrap();
    let h = d.hole(u, 4., Some(6.), top(9., -30., 0.)).unwrap();
    let p = d.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 3 }).unwrap();
    show("P1 two pads, copy over the gap (4 lower) and over pad B", &d, p, 46400. - a * 6. - a * 2. - a * 6.);
    // P2: the same, but pad B is a separate part (not unioned).
    let mut d = Document::new();
    let base = boxed(&mut d, [60., 10., 40.], [-20., 0., 0.]);
    let pa = boxed(&mut d, [20., 4., 40.], [-30., 7., 0.]);
    let u = d.combine(CombineMode::Union, &[base, pa]).unwrap();
    let _other = boxed(&mut d, [20., 14., 40.], [60., 2., 0.]);
    let h = d.hole(u, 4., Some(6.), top(9., -30., 0.)).unwrap();
    let p = d.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 45., count: 3 }).unwrap();
    show("P2 copy 2 lands over another part's coplanar top (x=60)", &d, p, 24000. + 3200. - a * 6. - a * 2.);
    // P3: a boss in the pattern's way.
    let mut d = Document::new();
    let base = boxed(&mut d, [100., 10., 40.], [0., 0., 0.]);
    let boss = boxed(&mut d, [20., 10., 20.], [30., 10., 0.]);
    let u = d.combine(CombineMode::Union, &[base, boss]).unwrap();
    let h = d.hole(u, 4., Some(6.), top(5., -30., 0.)).unwrap();
    let p = d.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 3 }).unwrap();
    show("P3 copy 3 under a boss", &d, p, 44000. - 2. * a * 6.);
    // P5: a Blind 6 mirrored to the far side of a plate (plane through the middle).
    let mut d = Document::new();
    let base = boxed(&mut d, [100., 10., 40.], [0., 0., 0.]);
    let h = d.hole(base, 4., Some(6.), top(5., 20., 0.)).unwrap();
    let m = d.mirror_with_mode(h, Plane3::Xz, 0., true, false).unwrap();
    show("P5 Blind 6 mirrored to the bottom (overlap 2 in the middle)", &d, m, 40000. - a * 6. - a * 6. + a * 2.);
    // P6: Up to Next over a cross bore r3 along x at y=0 in a plate 20 thick.
    let mut d = Document::new();
    let base = boxed(&mut d, [100., 20., 40.], [0., 0., 0.]);
    let bore = d.add(ShapeKind::Cylinder); d.set_shape(bore, Shape::Cylinder { radius: 3., height: 120. }); d.set_position(bore, [0.; 3]); d.set_rotation(bore, [0., 0., 90.]);
    let c = d.combine(CombineMode::Cut, &[base, bore]).unwrap();
    let h = d.hole(c, 4., None, top(10., -30., 0.)).unwrap();
    d.set_hole_to_next(h, true);
    let p = d.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 3 }).unwrap();
    // A drill r2 from y=10 down to the bore's surface: the cylinder r2 between y = sqrt(9 - z^2) and 10, integrated.
    let n = 2000; let mut v = 0.;
    for i in 0..n { for j in 0..n { let x = -2. + 4. * (i as f64 + 0.5) / n as f64; let z = -2. + 4. * (j as f64 + 0.5) / n as f64; if x * x + z * z <= 4. { v += 10. - (9. - z * z).sqrt(); } } }
    let one = v * 16. / (n * n) as f64;
    show("P6 Up to Next over a cross bore, 3 copies", &d, p, 40000. - PI * 9. * 100. - 3. * one);
    // Steps: the seed's face at y=5 for x<0; a step lower by s for x>0. Seed Blind 6 at x=-20, copy at x=+20.
    for s in [0.0005, 0.001, 0.002, 0.5] {
        let mut d = Document::new();
        let hi = boxed(&mut d, [50., 10., 40.], [-25., 0., 0.]);
        let lo = boxed(&mut d, [50., 10. - s, 40.], [25., -s / 2., 0.]);
        let u = d.combine(CombineMode::Union, &[hi, lo]).unwrap();
        let h = d.hole(u, 4., Some(6.), top(5., -20., 0.)).unwrap();
        let p = d.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 40., count: 2 }).unwrap();
        show(&format!("step {s} lower, rule: from the seed's level, {} deep", 6. - s), &d, p, 20000. + 50. * (10. - s) * 40. - a * 6. - a * (6. - s));
    }

    // P7: a counterbored M6 (6.6, seat 11 x 6.8) Blind 15, patterned across a slot 8 wide, 5 deep.
    let mut d = Document::new();
    let base = boxed(&mut d, [100., 20., 40.], [0., 0., 0.]);
    let slot = boxed(&mut d, [8., 5., 60.], [0., 7.5, 0.]);
    let c = d.combine(CombineMode::Cut, &[base, slot]).unwrap();
    let h = d.hole(c, 6.6, Some(15.), top(10., -20., 0.)).unwrap();
    let spec = solid_model::HoleSpec { size: None, tapped: false, shape: solid_model::HoleShape::Counterbore { diameter: 11., depth: 6.8 } };
    println!("H3 counterbore set: {}", d.set_hole_spec(h, spec, 6.6, Some(15.)));
    let p = d.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
    let cb = PI * 5.5 * 5.5 * 6.8 + PI * 3.3 * 3.3 * (15. - 6.8);
    show("P7 counterbore across a slot: copy 2 straddles it (if left out, two cut)", &d, p, 80000. - 1600. - 2. * cb);
    // P8: a seed on a pocket's floor; copies over the top (higher) and over a second pocket's floor (coplanar).
    let mut d = Document::new();
    let base = boxed(&mut d, [100., 20., 40.], [0., 0., 0.]);
    let k1 = boxed(&mut d, [16., 5., 16.], [-30., 7.5, 0.]);
    let k2 = boxed(&mut d, [16., 5., 16.], [30., 7.5, 0.]);
    let c = d.combine(CombineMode::Cut, &[base, k1, k2]).unwrap();
    let h = d.hole(c, 4., Some(6.), top(5., -30., 0.)).unwrap();
    let p = d.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 3 }).unwrap();
    show("P8 seed on pocket A's floor; copy 2 under the top (higher); copy 3 on pocket B's floor", &d, p, 80000. - 2. * 1280. - 2. * a * 6.);
}
