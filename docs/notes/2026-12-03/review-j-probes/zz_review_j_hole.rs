//! Review J throw-away probes: a Hole on a round face. Each volume is checked against two forms:
//! the elliptic closed form (half_steinmetz) and a direct Simpson quadrature (chord_integral).
use solid_engine::{CylinderHolePick, FacePick, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Segment, P3};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(120);
fn build(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let mesh = engine.build_within(&doc.tagged_solid_of(id).unwrap(), CPU).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh
}
fn try_build(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    engine.build_within(&doc.tagged_solid_of(id).unwrap(), CPU).map_err(|e| e.message.to_string())
}
fn pick(mesh: &Mesh, point: P3, outward: P3) -> CylinderHolePick {
    let face = mesh.face_at(point, outward).expect("the displayed cylinder at the drill");
    mesh.cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point, normal: outward }).unwrap().unwrap()
}
fn elliptic(k: f64) -> (f64, f64) {
    let (mut a, mut b) = (1., (1. - k * k).sqrt());
    let mut c;
    let mut sum = k * k / 2.;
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
/// Closed form of the integral of sqrt(R^2 - y^2) over a disc of radius r centred on the axis.
fn half_steinmetz(big: f64, r: f64) -> f64 {
    let (k, e) = elliptic(r / big);
    4. * big / 3. * ((big * big + r * r) * e - (big * big - r * r) * k)
}
/// The same integral by Simpson's rule, written independently: int_{-r}^{r} sqrt(R^2-y^2) * 2 sqrt(r^2-y^2) dy,
/// substituted y = r sin t to remove the end singularity.
fn chord_integral(big: f64, r: f64) -> f64 {
    let n = 20000;
    let h = PI / n as f64;
    let f = |t: f64| {
        let y = r * t.sin();
        (big * big - y * y).sqrt() * 2. * r * t.cos() * r * t.cos()
    };
    let mut s = f(-PI / 2.) + f(PI / 2.);
    for i in 1..n {
        let t = -PI / 2. + i as f64 * h;
        s += if i % 2 == 1 { 4. } else { 2. } * f(t);
    }
    s * h / 3.
}
fn hs(big: f64, r: f64) -> f64 {
    let a = half_steinmetz(big, r);
    let b = chord_integral(big, r);
    assert!((a - b).abs() < 1e-7, "two forms disagree: {a} {b}");
    a
}
fn report(name: &str, got: f64, want: f64) -> bool {
    let ok = (got - want).abs() < 0.0005;
    println!("PROBE {name}: got {got:.6} want {want:.6} diff {:.6} {}", got - want, if ok { "OK" } else { "WRONG" });
    ok
}

fn extruded_circle(doc: &mut Document, r: f64, h: f64) -> ItemId {
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: r }).unwrap();
    doc.extrude(s, h).unwrap()
}
fn extruded_d(doc: &mut Document, r: f64, h: f64) -> ItemId {
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, Outline::Path { start: [0., -r], segments: vec![Segment::Arc { through: [r, 0.], to: [0., r] }] }).unwrap();
    doc.extrude(s, h).unwrap()
}

#[test]
fn review_j_hole_bodies() {
    let (big, d) = (10., 4.);
    let r = d / 2.;
    let mut all = true;
    // H1 extruded circle, Through All.
    {
        let mut doc = Document::new();
        let c = extruded_circle(&mut doc, big, 40.);
        let mut e = MeshEngine::new();
        let stock = build(&mut e, &doc, c);
        report("H1 extruded circle stock", stock.volume, PI * big * big * 40.);
        let p = pick(&stock, [big, 0., 20.], [1., 0., 0.]);
        println!("H1 pick from_end {} angle {} zero {} end '{}' span {}", p.location.from_end, p.location.angle, p.guide.zero_direction, p.guide.end, p.guide.span);
        let h = doc.hole_on_cylinder(c, p.clone(), d).unwrap();
        let v = build(&mut e, &doc, h).volume;
        all &= report("H1 extruded circle through all", stock.volume - v, 2. * hs(big, r));
        // Blind 3 from the tangent plane at the drill centre.
        assert!(doc.set_hole(h, d, Some(3.)));
        let v = build(&mut e, &doc, h).volume;
        all &= report("H1 blind 3", stock.volume - v, PI * r * r * (3. - big) + hs(big, r));
        assert!(doc.set_hole(h, d, None));
        // Angles.
        for a in [0., 90., 359.999, 720., -90.] {
            let mut loc = doc.cylinder_hole(h).unwrap();
            loc.angle = a;
            let changed = doc.set_cylinder_hole(h, loc);
            let m = build(&mut e, &doc, h);
            let g = doc.cylinder_hole_guide(h, &stock).unwrap();
            let stored = doc.cylinder_hole(h).unwrap();
            println!("H1 angle {a}: changed {changed} stored {:?} drill point {:?} removed {:.6}", stored, g.rays[1][1], stock.volume - m.volume);
        }
        // From end: 0, beyond the span, negative.
        for f in [0., 2., 39.999, 40., 40.0000005, 50., -1.] {
            let mut loc = doc.cylinder_hole(h).unwrap();
            loc.from_end = f;
            loc.angle = 0.;
            let changed = doc.set_cylinder_hole(h, loc);
            let res = try_build(&mut e, &doc, h).map(|m| stock.volume - m.volume);
            println!("H1 from_end {f}: set {changed} stored {:?} -> {:?}", doc.cylinder_hole(h), res);
        }
    }
    // H2 extruded D (the facade's surface of extrusion now a cylinder).
    {
        let mut doc = Document::new();
        let c = extruded_d(&mut doc, big, 40.);
        let mut e = MeshEngine::new();
        let stock = build(&mut e, &doc, c);
        report("H2 D stock", stock.volume, PI * big * big * 20.);
        let p = pick(&stock, [big, 0., 20.], [1., 0., 0.]);
        println!("H2 pick {:?} zero {} end '{}'", p.location, p.guide.zero_direction, p.guide.end);
        let h = doc.hole_on_cylinder(c, p, d).unwrap();
        let v = build(&mut e, &doc, h).volume;
        all &= report("H2 D through all", stock.volume - v, hs(big, r));
        doc.set_hole_to_next(h, true);
        println!("H2 up to next: {:?}", try_build(&mut e, &doc, h).map(|m| stock.volume - m.volume));
        doc.set_hole_to_next(h, false);
        // Angle 80: the drill centre still on the half cylinder; 100: off the arc (the D's back).
        for a in [80., 100., 180.] {
            let mut loc = doc.cylinder_hole(h).unwrap();
            loc.angle = a;
            doc.set_cylinder_hole(h, loc);
            let res = try_build(&mut e, &doc, h).map(|m| stock.volume - m.volume);
            println!("H2 angle {a}: {res:?}");
        }
    }
    // H3 revolved rectangle about Y.
    {
        let mut doc = Document::new();
        let s = doc.add_sketch(Plane::Xy);
        doc.try_sketch_add(s, Outline::Rect { center: [big / 2., 20.], size: [big, 40.] }).unwrap();
        let c = doc.revolve(s, 360.).unwrap();
        let mut e = MeshEngine::new();
        let stock = build(&mut e, &doc, c);
        report("H3 revolve stock", stock.volume, PI * big * big * 40.);
        let p = pick(&stock, [big, 20., 0.], [1., 0., 0.]);
        println!("H3 pick {:?} zero {} end '{}'", p.location, p.guide.zero_direction, p.guide.end);
        let h = doc.hole_on_cylinder(c, p, d).unwrap();
        let v = build(&mut e, &doc, h).volume;
        all &= report("H3 revolve through all", stock.volume - v, 2. * hs(big, r));
        // Placement moved and turned, then the profile resized: the hole's two numbers hold.
        let before = doc.cylinder_hole(h).unwrap();
        doc.set_position(c, [5., 6., 7.]);
        doc.set_rotation(c, [30., 0., 45.]);
        let moved = build(&mut e, &doc, h);
        all &= report("H3 moved/turned through all", PI * big * big * 40. - moved.volume, 2. * hs(big, r));
        let g = doc.cylinder_hole_guide(h, &build(&mut e, &doc, c)).unwrap();
        let m = solid_engine::placement_matrix([5., 6., 7.], [30., 0., 45.]);
        let local = [big, before.from_end, 0.];
        let world: Vec<f64> = (0..3).map(|i| m[i][0] * local[0] + m[i][1] * local[1] + m[i][2] * local[2] + m[i][3]).collect();
        println!("H3 moved: location {:?} drill point {:?} expected at angle 0? local {:?} -> {:?}", doc.cylinder_hole(h), g.rays[1][1], local, world);
    }
    // H4 Circular pattern of 3 and 6 about the cylinder's own axis on a hub.
    for n in [3u32, 6] {
        let mut doc = Document::new();
        let outer = doc.add(ShapeKind::Cylinder);
        doc.set_shape(outer, Shape::Cylinder { radius: 22.5, height: 40. });
        doc.set_position(outer, [0.; 3]);
        let inner = doc.add(ShapeKind::Cylinder);
        doc.set_shape(inner, Shape::Cylinder { radius: 10., height: 120. });
        doc.set_position(inner, [0.; 3]);
        let hub = doc.combine(CombineMode::Cut, &[outer, inner]).unwrap();
        let mut e = MeshEngine::new();
        let stock = build(&mut e, &doc, hub);
        let p = pick(&stock, [22.5, -5., 0.], [1., 0., 0.]);
        let face = p.face.clone();
        let h = doc.hole_on_cylinder(hub, p, 4.2).unwrap();
        doc.set_hole_to_next(h, true);
        let pat = doc.pattern_about_pick(h, 360., n, face).unwrap();
        let v = build(&mut e, &doc, pat).volume;
        let wall = hs(22.5, 2.1) - hs(10., 2.1);
        all &= report(&format!("H4 circular pattern of {n}"), stock.volume - v, n as f64 * wall);
    }
    // H5 Up to Next whose first wall is an obround slot's round end (an extruded arc, now a cylinder).
    {
        let mut doc = Document::new();
        let plate = doc.add(ShapeKind::Box);
        doc.set_shape(plate, Shape::Box { width: 60., height: 20., depth: 10. });
        doc.set_position(plate, [0., 0., 4.]);
        let s = doc.add_sketch(Plane::Xy);
        doc.try_sketch_add(s, Outline::Path { start: [-10., -3.], segments: vec![
            Segment::Line { to: [10., -3.] },
            Segment::Arc { through: [13., 0.], to: [10., 3.] },
            Segment::Line { to: [-10., 3.] },
            Segment::Arc { through: [-13., 0.], to: [-10., -3.] },
        ] }).unwrap();
        let slot = doc.extrude(s, 20.).unwrap();
        let cut = doc.combine(CombineMode::Cut, &[plate, slot]).unwrap();
        let mut e = MeshEngine::new();
        let stock = build(&mut e, &doc, cut);
        let slot_v = (20. * 6. + PI * 9.) * 9.;
        report("H5 slotted plate", stock.volume, 60. * 20. * 10. - slot_v);
        // Name what the round end is called.
        let end_face = stock.face_at([13., 0., 4.5], [-1., 0., 0.]);
        println!("H5 round end face {:?} described {:?} pick {:?}", end_face, end_face.and_then(|f| stock.face_description(f as usize)),
            end_face.map(|f| stock.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: [13., 0., 4.5], normal: [-1., 0., 0.] }).map(|o| o.map(|p| p.location))));
        let h = doc.hole(cut, 2., None, FacePick { point: [30., 0., 4.5], normal: [1., 0., 0.] }).unwrap();
        doc.set_hole_to_next(h, true);
        match try_build(&mut e, &doc, h) {
            Ok(m) => { all &= report("H5 up to next into slot end", stock.volume - m.volume, 20. * PI - hs(3., 1.)); }
            Err(err) => { println!("PROBE H5 up to next: ERR {err}"); all = false; }
        }
        // A drill on the convex outside of a boss's round end.
        let mut doc2 = Document::new();
        let s2 = doc2.add_sketch(Plane::Xy);
        doc2.try_sketch_add(s2, Outline::Path { start: [-10., -3.], segments: vec![
            Segment::Line { to: [10., -3.] },
            Segment::Arc { through: [13., 0.], to: [10., 3.] },
            Segment::Line { to: [-10., 3.] },
            Segment::Arc { through: [-13., 0.], to: [-10., -3.] },
        ] }).unwrap();
        let boss = doc2.extrude(s2, 10.).unwrap();
        let st2 = build(&mut e, &doc2, boss);
        let p = pick(&st2, [13., 0., 5.], [1., 0., 0.]);
        println!("H5b obround end pick {:?} zero {} end '{}' face '{}'", p.location, p.guide.zero_direction, p.guide.end, p.face.description);
        let h2 = doc2.hole_on_cylinder(boss, p, 2.).unwrap();
        match try_build(&mut e, &doc2, h2) {
            Ok(m) => { all &= report("H5b obround end through all", st2.volume - m.volume, PI * 1. * 20. + 2. * (hs(3., 1.) - PI * 1. * 0.)  - 2. * PI * 0. ); }
            Err(err) => println!("PROBE H5b: ERR {err}"),
        }
    }
    println!("ALL {all}");
}

fn obround(doc: &mut Document, half: f64, rr: f64, h: f64) -> ItemId {
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, Outline::Path { start: [-half, -rr], segments: vec![
        Segment::Line { to: [half, -rr] },
        Segment::Arc { through: [half + rr, 0.], to: [half, rr] },
        Segment::Line { to: [-half, rr] },
        Segment::Arc { through: [-half - rr, 0.], to: [-half, -rr] },
    ] }).unwrap();
    doc.extrude(s, h).unwrap()
}

#[test]
fn review_j_obround_end() {
    let mut e = MeshEngine::new();
    // The same drill three ways: radial Hole, a flat-face Hole pick at the same point, and a cylinder cut.
    for (half, rr) in [(10., 3.), (0.0, 3.), (5., 3.), (10., 5.)] {
        let mut doc = Document::new();
        let boss = if half == 0. {
            let s = doc.add_sketch(Plane::Xy);
            doc.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: rr }).unwrap();
            doc.extrude(s, 10.).unwrap()
        } else { obround(&mut doc, half, rr, 10.) };
        let st = build(&mut e, &doc, boss);
        let want = 2. * half * PI + 2. * hs(rr, 1.);
        let p = pick(&st, [half + rr, 0., 5.], [1., 0., 0.]);
        let h = doc.hole_on_cylinder(boss, p, 2.).unwrap();
        let radial = try_build(&mut e, &doc, h).map(|m| st.volume - m.volume);
        println!("OB half {half} rr {rr}: stock {:.6} want removed {want:.6} radial {radial:?}", st.volume);
        // Blind 3 from the tangent plane: entirely inside the round end, so a closed form with one hs.
        doc.set_hole(h, 2., Some(3.));
        let blind = try_build(&mut e, &doc, h).map(|m| st.volume - m.volume);
        println!("OB half {half} rr {rr}: blind 3 removed {blind:?} want {:.6}", PI * (3. - rr) + hs(rr, 1.));
        for depth in [10., 20., 23., 25., 25.9, 26., 30.] {
            doc.set_hole(h, 2., Some(depth));
            let v = try_build(&mut e, &doc, h).map(|m| st.volume - m.volume);
            // Closed form: material from x = half+rr-depth up to the near round end.
            let x0 = half + rr - depth;
            let want = if x0 >= -half { hs(rr, 1.) + PI * (depth - rr) } else { f64::NAN };
            println!("OB half {half} rr {rr}: blind {depth} removed {v:?} want {want:.6}");
        }
        // A cut by a cylinder primitive along X at z=5.
        let mut doc2 = Document::new();
        let boss2 = if half == 0. {
            let s = doc2.add_sketch(Plane::Xy);
            doc2.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: rr }).unwrap();
            doc2.extrude(s, 10.).unwrap()
        } else { obround(&mut doc2, half, rr, 10.) };
        let tool = doc2.add(ShapeKind::Cylinder);
        doc2.set_shape(tool, Shape::Cylinder { radius: 1., height: 100. });
        doc2.set_rotation(tool, [0., 0., 90.]);
        doc2.set_position(tool, [0., 0., 5.]);
        let cut = doc2.combine(CombineMode::Cut, &[boss2, tool]).unwrap();
        let m = engine_try(&mut e, &doc2, cut);
        println!("OB half {half} rr {rr}: cylinder cut removed {:?}", m.map(|(v, ex)| (st.volume - v, ex)));
    }
}
fn engine_try(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Result<(f64, bool), String> {
    engine.build_within(&doc.tagged_solid_of(id).unwrap(), CPU).map(|m| (m.volume, m.exact)).map_err(|e| e.message.to_string())
}

#[test]
fn review_j_obround_blind20_three_ways() {
    let mut e = MeshEngine::new();
    let want = hs(3., 1.) + 17. * PI;
    // a) radial Hole, blind 20.
    let mut doc = Document::new();
    let boss = obround(&mut doc, 10., 3., 10.);
    let st = build(&mut e, &doc, boss);
    let p = pick(&st, [13., 0., 5.], [1., 0., 0.]);
    let h = doc.hole_on_cylinder(boss, p, 2.).unwrap();
    doc.set_hole(h, 2., Some(20.));
    println!("B20 radial: {:?} want {want:.6}", engine_try(&mut e, &doc, h).map(|(v, x)| (st.volume - v, x)));
    println!("B20 radial reason: {:?}", e.build_within(&doc.tagged_solid_of(h).unwrap(), CPU).map(|m| m.approximation_reason().map(|s| s.to_string())));
    // b) the generic Hole at the same point and normal.
    let mut doc = Document::new();
    let boss = obround(&mut doc, 10., 3., 10.);
    let h = doc.hole(boss, 2., Some(20.), FacePick { point: [13., 0., 5.], normal: [1., 0., 0.] }).unwrap();
    println!("B20 generic face pick: {:?}", engine_try(&mut e, &doc, h).map(|(v, x)| (st.volume - v, x)));
    // c) a cylinder primitive of length 20 from x=-7 to 13, cut.
    let mut doc = Document::new();
    let boss = obround(&mut doc, 10., 3., 10.);
    let tool = doc.add(ShapeKind::Cylinder);
    doc.set_shape(tool, Shape::Cylinder { radius: 1., height: 20. });
    doc.set_rotation(tool, [0., 0., 90.]);
    doc.set_position(tool, [3., 0., 5.]);
    let cut = doc.combine(CombineMode::Cut, &[boss, tool]).unwrap();
    println!("B20 primitive cut: {:?}", engine_try(&mut e, &doc, cut).map(|(v, x)| (st.volume - v, x)));
    // d) the same obround made as a box plus two cylinders (no extruded arcs).
    let mut doc = Document::new();
    let bx = doc.add(ShapeKind::Box);
    doc.set_shape(bx, Shape::Box { width: 20., height: 6., depth: 10. });
    doc.set_position(bx, [0., 0., 5.]);
    let c1 = doc.add(ShapeKind::Cylinder);
    doc.set_shape(c1, Shape::Cylinder { radius: 3., height: 10. });
    doc.set_rotation(c1, [90., 0., 0.]);
    doc.set_position(c1, [10., 0., 5.]);
    let c2 = doc.add(ShapeKind::Cylinder);
    doc.set_shape(c2, Shape::Cylinder { radius: 3., height: 10. });
    doc.set_rotation(c2, [90., 0., 0.]);
    doc.set_position(c2, [-10., 0., 5.]);
    let u = doc.combine(CombineMode::Union, &[bx, c1, c2]).unwrap();
    let su = build(&mut e, &doc, u);
    println!("B20 union stock {:.6} (obround {:.6})", su.volume, st.volume);
    match su.face_at([13., 0., 5.], [1., 0., 0.]).map(|f| su.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: [13., 0., 5.], normal: [1., 0., 0.] })) {
        Some(Ok(Some(p))) => {
            let h = doc.hole_on_cylinder(u, p, 2.).unwrap();
            doc.set_hole(h, 2., Some(20.));
            println!("B20 union radial: {:?}", engine_try(&mut e, &doc, h).map(|(v, x)| (su.volume - v, x)));
            doc.set_hole(h, 2., None);
            println!("B20 union radial through: {:?} want {:.6}", engine_try(&mut e, &doc, h).map(|(v, x)| (su.volume - v, x)), 20. * PI + 2. * hs(3., 1.));
        }
        other => println!("B20 union pick: {:?}", other.map(|r| r.map(|o| o.map(|p| p.location)))),
    }
}

#[test]
fn review_j_write_files() {
    let out = std::env::var("REVIEWJ_OUT_DIR").unwrap();
    let mut e = MeshEngine::new();
    // A hub with a radial M5-size simple hole Up to Next into its bore, and an extruded-circle cylinder with a through hole.
    let mut doc = Document::new();
    let c = extruded_circle(&mut doc, 10., 40.);
    let stock = build(&mut e, &doc, c);
    let p = pick(&stock, [10., 0., 20.], [1., 0., 0.]);
    let h = doc.hole_on_cylinder(c, p, 4.).unwrap();
    let v = build(&mut e, &doc, h).volume;
    println!("FILES h1 volume {v:.6} want {:.6}", PI * 4000. - 2. * hs(10., 2.));
    doc.save(std::path::Path::new(&format!("{out}/h1.solid"))).unwrap();
    let mut doc = Document::new();
    let outer = doc.add(ShapeKind::Cylinder);
    doc.set_shape(outer, Shape::Cylinder { radius: 22.5, height: 40. });
    doc.set_position(outer, [0.; 3]);
    let inner = doc.add(ShapeKind::Cylinder);
    doc.set_shape(inner, Shape::Cylinder { radius: 10., height: 120. });
    doc.set_position(inner, [0.; 3]);
    let hub = doc.combine(CombineMode::Cut, &[outer, inner]).unwrap();
    let stock = build(&mut e, &doc, hub);
    let p = pick(&stock, [22.5, -5., 0.], [1., 0., 0.]);
    let h = doc.hole_on_cylinder(hub, p, 4.2).unwrap();
    doc.set_hole_to_next(h, true);
    let v = build(&mut e, &doc, h).volume;
    println!("FILES hub volume {v:.6} want {:.6}", stock.volume - (hs(22.5, 2.1) - hs(10., 2.1)));
    doc.save(std::path::Path::new(&format!("{out}/hub.solid"))).unwrap();
}

#[test]
fn review_j_pattern_bound() {
    let mut e = MeshEngine::new();
    for (n, to_next) in [(1u32, true), (2, true), (3, true), (6, true), (3, false), (6, false)] {
        let mut doc = Document::new();
        let outer = doc.add(ShapeKind::Cylinder);
        doc.set_shape(outer, Shape::Cylinder { radius: 22.5, height: 40. });
        doc.set_position(outer, [0.; 3]);
        let inner = doc.add(ShapeKind::Cylinder);
        doc.set_shape(inner, Shape::Cylinder { radius: 10., height: 120. });
        doc.set_position(inner, [0.; 3]);
        let hub = doc.combine(CombineMode::Cut, &[outer, inner]).unwrap();
        let stock = build(&mut e, &doc, hub);
        let p = pick(&stock, [22.5, -5., 0.], [1., 0., 0.]);
        let face = p.face.clone();
        let h = doc.hole_on_cylinder(hub, p, 4.2).unwrap();
        doc.set_hole_to_next(h, to_next);
        let last = if n > 1 { doc.pattern_about_pick(h, 360., n, face).unwrap() } else { h };
        let m = build(&mut e, &doc, last);
        let wall = hs(22.5, 2.1) - hs(10., 2.1);
        // Through All: each drill crosses both walls; with 6 at 60 degrees the opposite drills coincide.
        let per = if to_next { wall } else { 2. * wall };
        let holes = if to_next { n as f64 } else if n % 2 == 0 { n as f64 / 2. } else { n as f64 };
        let want = stock.volume - holes * per;
        println!("BOUND n={n} to_next={to_next}: volume {:.6} want {:.6} diff {:.2e} bound {:.2e} {}", m.volume, want, m.volume - want, m.volume_error().unwrap(), if (m.volume - want).abs() > m.volume_error().unwrap() { "OUTSIDE BOUND" } else { "within" });
    }
}

#[test]
fn review_j_three_separate() {
    let mut e = MeshEngine::new();
    for angles in [vec![0., 180.], vec![0., 175.], vec![0., 170.], vec![0., 160.], vec![0., 150.], vec![0., 135.]] {
        let mut doc = Document::new();
        let outer = doc.add(ShapeKind::Cylinder);
        doc.set_shape(outer, Shape::Cylinder { radius: 22.5, height: 40. });
        doc.set_position(outer, [0.; 3]);
        let inner = doc.add(ShapeKind::Cylinder);
        doc.set_shape(inner, Shape::Cylinder { radius: 10., height: 120. });
        doc.set_position(inner, [0.; 3]);
        let hub = doc.combine(CombineMode::Cut, &[outer, inner]).unwrap();
        let stock = build(&mut e, &doc, hub);
        let mut last = hub;
        for (k, a) in angles.iter().enumerate() {
            let m = build(&mut e, &doc, last);
            let p = pick(&m, [22.5, 10. + 0. * k as f64, 0.], [1., 0., 0.]);
            let h = doc.hole_on_cylinder(last, p, 4.2).unwrap();
            let mut loc = doc.cylinder_hole(h).unwrap();
            loc.angle = *a;
            loc.from_end = 15.;
            doc.set_cylinder_hole(h, loc);
            doc.set_hole_to_next(h, true);
            last = h;
        }
        let m = match try_build(&mut e, &doc, last) { Ok(_) => build(&mut e, &doc, last), Err(err) => { println!("SEPARATE {angles:?}: ERR {err}"); continue } };
        let wall = hs(22.5, 2.1) - hs(10., 2.1);
        let want = stock.volume - angles.len() as f64 * wall;
        println!("SEPARATE {angles:?}: volume {:.6} want {:.6} diff {:.2e} bound {:.2e}", m.volume, want, m.volume - want, m.volume_error().unwrap());
    }
}

#[test]
fn review_j_scaled_hub() {
    let mut e = MeshEngine::new();
    for k in [1., 10.] {
        let mut doc = Document::new();
        let outer = doc.add(ShapeKind::Cylinder);
        doc.set_shape(outer, Shape::Cylinder { radius: 22.5 * k, height: 40. * k });
        doc.set_position(outer, [0.; 3]);
        let inner = doc.add(ShapeKind::Cylinder);
        doc.set_shape(inner, Shape::Cylinder { radius: 10. * k, height: 120. * k });
        doc.set_position(inner, [0.; 3]);
        let hub = doc.combine(CombineMode::Cut, &[outer, inner]).unwrap();
        let stock = build(&mut e, &doc, hub);
        let p = pick(&stock, [22.5 * k, -5. * k, 0.], [1., 0., 0.]);
        let face = p.face.clone();
        let h = doc.hole_on_cylinder(hub, p, 4.2 * k).unwrap();
        doc.set_hole_to_next(h, true);
        let last = doc.pattern_about_pick(h, 360., 3, face).unwrap();
        let m = build(&mut e, &doc, last);
        let wall = hs(22.5 * k, 2.1 * k) - hs(10. * k, 2.1 * k);
        let want = stock.volume - 3. * wall;
        println!("SCALED x{k}: volume {:.6} want {:.6} diff {:.2e} bound {:.2e}; window writes {:.3} for true {:.3}", m.volume, want, m.volume - want, m.volume_error().unwrap(),
            solid_engine::rounded_within(m.volume, m.volume_error().unwrap()), want);
    }
}

#[test]
fn review_j_diagonal_axis() {
    let mut e = MeshEngine::new();
    let r2 = 0.5_f64.sqrt();
    let at = |s: f64, t: f64| [s * r2 + t * r2, -s * r2 + t * r2];
    let mut doc = Document::new();
    let sk = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sk, Outline::Path { start: at(2., 1.), segments: vec![
        Segment::Line { to: at(12., 1.) }, Segment::Line { to: at(12., 6.) }, Segment::Line { to: at(2., 6.) }] }).unwrap();
    doc.sketch_add_path(sk, at(-5., 0.), &[Segment::Line { to: at(20., 0.) }], &[]).unwrap();
    let g = doc.sketch_geometry(sk).unwrap();
    let axis = g.curves.last().unwrap().0;
    let rev = doc.revolve_about(sk, axis, 360.).unwrap();
    let stock = build(&mut e, &doc, rev);
    println!("DIAG stock {:.6} want {:.6}", stock.volume, PI * (36. - 1.) * 10.);
    let p2 = at(5., 6.);
    let p = pick(&stock, [p2[0], p2[1], 0.], [r2, r2, 0.]);
    println!("DIAG pick {:?} end '{}' span {}", p.location, p.guide.end, p.guide.span);
    let h = doc.hole_on_cylinder(rev, p, 2.).unwrap();
    let ids: Vec<_> = g.points.iter().filter(|(_, q)| (q[0] - at(12., 1.)[0]).abs() < 1e-9 && (q[1] - at(12., 1.)[1]).abs() < 1e-9 || (q[0] - at(12., 6.)[0]).abs() < 1e-9 && (q[1] - at(12., 6.)[1]).abs() < 1e-9).map(|r| r.0).collect();
    for step in [12.5, 13., 13.7, 14.3, 15., 16.1, 17.] {
        let a = at(step, 1.); let b = at(step, 6.);
        let ga = doc.sketch_geometry(sk).unwrap();
        for &id in &ids {
            let cur = ga.points.iter().find(|r| r.0 == id).unwrap().1;
            let to = if (cur[0] * r2 + cur[1] * r2 - 1.).abs() < 1e-6 { a } else { b };
            doc.sketch_move_point(sk, id, to).unwrap();
        }
        let m = build(&mut e, &doc, rev);
        let guide = doc.cylinder_hole_guide(h, &m);
        let mh = try_build(&mut e, &doc, h).map(|x| m.volume - x.volume);
        println!("DIAG far end s={step}: drill point {:?} (want {:?}) end {:?} removed {:?}", guide.as_ref().map(|g| g.rays[1][1].map(|v| (v * 1e6).round() / 1e6)), [p2[0], p2[1], 0.], guide.as_ref().map(|g| g.end.clone()), mh);
    }
}

#[test]
fn review_j_moved_turned_resized() {
    let mut e = MeshEngine::new();
    // A cylinder (axis Y, centred) turned and moved, a hole 10 from its lower end, then resized; then Other end and resized again.
    let mut doc = Document::new();
    let c = doc.add(ShapeKind::Cylinder);
    doc.set_shape(c, Shape::Cylinder { radius: 10., height: 40. });
    doc.set_position(c, [0.; 3]);
    let stock = build(&mut e, &doc, c);
    let p = pick(&stock, [10., -10., 0.], [1., 0., 0.]);
    println!("MTR pick {:?} end '{}'", p.location, p.guide.end);
    let h = doc.hole_on_cylinder(c, p, 4.).unwrap();
    doc.set_hole(h, 4., Some(5.));
    doc.set_rotation(c, [16., 27., -32.]);
    doc.set_position(c, [15., -10., 25.]);
    let blind = PI * 4. * (5. - 10.) + hs(10., 2.);
    let report_at = |doc: &Document, e: &mut MeshEngine, label: &str, height: f64, from_low: f64| {
        let st = build(e, doc, c);
        let m = build(e, doc, h);
        let g = doc.cylinder_hole_guide(h, &st).unwrap();
        // Expected drill point in the cylinder's own frame: x = 10 (angle as picked), y = -height/2 + from_low.
        let mm = solid_engine::placement_matrix([15., -10., 25.], [16., 27., -32.]);
        let local = [10., -height / 2. + from_low, 0.];
        let world: Vec<f64> = (0..3).map(|i| mm[i][0] * local[0] + mm[i][1] * local[1] + mm[i][2] * local[2] + mm[i][3]).collect();
        // The guide may be in the part's own frame (the mesh of a root is local): compare with both.
        println!("MTR {label}: stock {:.6} want {:.6} bound {:.2e}; part {:.6} want {:.6} diff {:.2e} bound {:.2e}", st.volume, PI * 100. * height, st.volume_error().unwrap(), m.volume, PI * 100. * height - blind, m.volume - (PI * 100. * height - blind), m.volume_error().unwrap());
        println!("MTR {label}: removed {:.6} want {:.6}; drill point {:?}; local want {:?}; world want {:?}; location {:?}", st.volume - m.volume, blind,
            g.rays[1][1].map(|v| (v * 1e6).round() / 1e6), local, world.iter().map(|v| (v * 1e6).round() / 1e6).collect::<Vec<_>>(), doc.cylinder_hole(h));
    };
    report_at(&doc, &mut e, "moved+turned", 40., 10.);
    doc.set_shape(c, Shape::Cylinder { radius: 10., height: 60. });
    report_at(&doc, &mut e, "then resized to 60 (want 10 from the lower end)", 60., 10.);
    let st = build(&mut e, &doc, c);
    let guide = doc.cylinder_hole_guide(h, &st).unwrap();
    doc.use_other_cylinder_end(h, &guide);
    report_at(&doc, &mut e, "Other end (same place)", 60., 10.);
    doc.set_shape(c, Shape::Cylinder { radius: 10., height: 50. });
    println!("MTR resized to 50 after Other end (50 from the top is the bottom edge): {:?}", try_build(&mut e, &doc, h).err());
}

#[test]
fn review_j_single_blind_bound() {
    let mut e = MeshEngine::new();
    for (rot, depth) in [([0., 0., 0.], Some(5.)), ([0., 0., 0.], None), ([16., 27., -32.], Some(5.)), ([16., 27., -32.], None), ([0., 0., 90.], Some(5.))] {
        let mut doc = Document::new();
        let c = doc.add(ShapeKind::Cylinder);
        doc.set_shape(c, Shape::Cylinder { radius: 10., height: 40. });
        doc.set_position(c, [0.; 3]);
        let stock = build(&mut e, &doc, c);
        let p = pick(&stock, [10., -10., 0.], [1., 0., 0.]);
        let h = doc.hole_on_cylinder(c, p, 4.).unwrap();
        doc.set_hole(h, 4., depth);
        doc.set_rotation(c, rot);
        let m = build(&mut e, &doc, h);
        let removed = match depth { Some(t) => PI * 4. * (t - 10.) + hs(10., 2.), None => 2. * hs(10., 2.) };
        let want = PI * 100. * 40. - removed;
        println!("SINGLE rot {rot:?} depth {depth:?}: {:.6} want {:.6} diff {:.2e} bound {:.2e}", m.volume, want, m.volume - want, m.volume_error().unwrap());
    }
}

#[test]
fn review_j_slanted_end_datum() {
    let mut e = MeshEngine::new();
    for tilt in [30., 17.3] {
        let mut doc = Document::new();
        let c = doc.add(ShapeKind::Cylinder);
        doc.set_shape(c, Shape::Cylinder { radius: 10., height: 60. });
        doc.set_position(c, [0.; 3]);
        // A slab under a slanted plane through (0,-20,0), turned about Z, removes the bottom: the lower end is an ellipse.
        let slab = doc.add(ShapeKind::Box);
        doc.set_shape(slab, Shape::Box { width: 200., height: 100., depth: 200. });
        let t = (tilt as f64).to_radians();
        // The box's top face centre at (0,-20,0) after turning: centre = (0,-20,0) - 50 * n, n = (-sin t, cos t, 0).
        doc.set_rotation(slab, [0., 0., tilt]);
        doc.set_position(slab, [50. * -t.sin() * -1., -20. - 50. * t.cos(), 0.]);
        let cut = doc.combine(CombineMode::Cut, &[c, slab]).unwrap();
        let st = build(&mut e, &doc, cut);
        // The lowest point of the end ellipse is at x = -10 (the plane rises with x): y = -20 + tan(t) * x.
        let lowest = -20. - 10. * t.tan();
        let p = pick(&st, [0., 0., 10.], [0., 0., 1.]);
        let g = p.guide.clone();
        let drill_y = g.rays[1][1][1];
        println!("SLANT tilt {tilt}: from_end {} end '{}' drill y {drill_y:.6}; exact lowest point {lowest:.6}; datum implied {:.6} (error {:.2e})", p.location.from_end, g.end, drill_y - p.location.from_end, drill_y - p.location.from_end - lowest);
    }
}

#[test]
fn review_j_slanted_end_datum_oblique() {
    let mut e = MeshEngine::new();
    for rot in [[0., 7., 30.], [11., 0., 23.], [3., 41., 13.]] {
        let mut doc = Document::new();
        let c = doc.add(ShapeKind::Cylinder);
        doc.set_shape(c, Shape::Cylinder { radius: 10., height: 60. });
        doc.set_position(c, [0.; 3]);
        let slab = doc.add(ShapeKind::Box);
        doc.set_shape(slab, Shape::Box { width: 200., height: 100., depth: 200. });
        let m = solid_engine::placement_matrix([0.; 3], rot);
        let n = [m[0][1], m[1][1], m[2][1]];
        doc.set_rotation(slab, rot);
        doc.set_position(slab, [-50. * n[0], -20. - 50. * n[1], -50. * n[2]]);
        let cut = doc.combine(CombineMode::Cut, &[c, slab]).unwrap();
        let st = build(&mut e, &doc, cut);
        let lowest = -20. - 10. * (n[0] * n[0] + n[2] * n[2]).sqrt() / n[1];
        let p = pick(&st, [0., 0., 10.], [0., 0., 1.]);
        let drill_y = p.guide.rays[1][1][1];
        println!("SLANT2 rot {rot:?}: from_end {} drill y {drill_y:.6}; exact lowest {lowest:.6}; datum implied {:.6} error {:.2e}", p.location.from_end, drill_y - p.location.from_end, drill_y - p.location.from_end - lowest);
        // Resize the cylinder: does the datum (and so the hole) move by tessellation?
        let h = doc.hole_on_cylinder(cut, p.clone(), 2.).unwrap();
        for height in [61., 62.5, 64.] {
            doc.set_shape(c, Shape::Cylinder { radius: 10., height });
            let st2 = build(&mut e, &doc, cut);
            let g = doc.cylinder_hole_guide(h, &st2).unwrap();
            // The bottom end is unchanged by the resize? No: a centred cylinder grows both ways; the slant plane stays, so the lower end is the same.
            println!("SLANT2   height {height}: drill y {:.9} (was {drill_y:.9})", g.rays[1][1][1]);
        }
    }
}

#[test]
fn review_j_slanted_end_datum_big() {
    let mut e = MeshEngine::new();
    let rot = [11., 0., 23.];
    for r in [10., 100.] {
        let mut doc = Document::new();
        let c = doc.add(ShapeKind::Cylinder);
        doc.set_shape(c, Shape::Cylinder { radius: r, height: 6. * r });
        doc.set_position(c, [0.; 3]);
        let slab = doc.add(ShapeKind::Box);
        doc.set_shape(slab, Shape::Box { width: 20. * r, height: 10. * r, depth: 20. * r });
        let m = solid_engine::placement_matrix([0.; 3], rot);
        let n = [m[0][1], m[1][1], m[2][1]];
        doc.set_rotation(slab, rot);
        doc.set_position(slab, [-5. * r * n[0], -2. * r - 5. * r * n[1], -5. * r * n[2]]);
        let cut = doc.combine(CombineMode::Cut, &[c, slab]).unwrap();
        let st = build(&mut e, &doc, cut);
        let lowest = -2. * r - r * (n[0] * n[0] + n[2] * n[2]).sqrt() / n[1];
        let p = pick(&st, [0., 0., r], [0., 0., 1.]);
        println!("SLANTBIG r {r}: From end shown {:.3} (stored {}) ; true distance from the end {:.6} -> {:.3}", p.location.from_end, p.location.from_end, -lowest, -lowest);
    }
}

#[test]
fn review_j_write_opposite() {
    let dir = std::env::var("REVIEWJ_OUT_DIR").unwrap();
    let mut e = MeshEngine::new();
    let mut doc = Document::new();
    let outer = doc.add(ShapeKind::Cylinder);
    doc.set_shape(outer, Shape::Cylinder { radius: 22.5, height: 40. });
    doc.set_position(outer, [0.; 3]);
    let inner = doc.add(ShapeKind::Cylinder);
    doc.set_shape(inner, Shape::Cylinder { radius: 10., height: 120. });
    doc.set_position(inner, [0.; 3]);
    let hub = doc.combine(CombineMode::Cut, &[outer, inner]).unwrap();
    let mut last = hub;
    for a in [0., 180.] {
        let m = build(&mut e, &doc, last);
        let p = pick(&m, [22.5, 10., 0.], [1., 0., 0.]);
        let h = doc.hole_on_cylinder(last, p, 4.2).unwrap();
        let mut loc = doc.cylinder_hole(h).unwrap();
        loc.angle = a;
        loc.from_end = 15.;
        doc.set_cylinder_hole(h, loc);
        doc.set_hole_to_next(h, true);
        last = h;
    }
    doc.save(std::path::Path::new(&format!("{dir}/opposite.solid"))).unwrap();
}

#[test]
fn review_j_counterbore_and_mirror_points() {
    use solid_model::{HoleKind, HoleSpec, Metric, SketchPatternMember};
    let mut e = MeshEngine::new();
    // A counterbore on a cylinder: refused in words?
    let mut doc = Document::new();
    let c = extruded_circle(&mut doc, 10., 40.);
    let stock = build(&mut e, &doc, c);
    let p = pick(&stock, [10., 0., 20.], [1., 0., 0.]);
    let h = doc.hole_on_cylinder(c, p, 4.).unwrap();
    for kind in [HoleKind::Counterbore, HoleKind::Countersink, HoleKind::Tapped] {
        let (spec, d) = HoleSpec::preset(kind, Metric::named("M5").unwrap());
        let set = doc.set_hole_spec(h, spec, d, None);
        println!("SPEC {kind:?}: set {set} -> {:?}", try_build(&mut e, &doc, h).map(|m| format!("{:.6}", stock.volume - m.volume)));
    }
    // Sketch Mirror of points: each copy is a Hole position and follows its original.
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: 60., height: 10., depth: 40. });
    doc.set_position(plate, [0., 0., 0.]);
    let s = doc.add_sketch(Plane::Xy);
    doc.sketch_add_path(s, [0., -30.], &[Segment::Line { to: [0., 30.] }], &[]).unwrap();
    let pt = doc.sketch_add_point(s, [12., 3.], &[]).unwrap();
    let axis = doc.sketch_geometry(s).unwrap().curves[0].0;
    doc.sketch_mirror_members(s, &[SketchPatternMember::Point(pt)], axis).unwrap();
    let g = doc.sketch_geometry(s).unwrap();
    println!("MIRRORPTS points {:?}", g.points);
    doc.sketch_move_point(s, pt, [15., 4.]).unwrap();
    let g = doc.sketch_geometry(s).unwrap();
    println!("MIRRORPTS after moving the original to (15,4): {:?}", g.points);
    let r = doc.hole_at_sketch_points(plate, s, HoleSpec::default(), 2., None);
    match r {
        Ok(h) => { let m = build(&mut e, &doc, h); println!("MIRRORPTS holes: volume {:.6} want {:.6}", m.volume, 24000. - 2. * PI * 10.); }
        Err(err) => println!("MIRRORPTS holes: ERR {err}"),
    }
}
