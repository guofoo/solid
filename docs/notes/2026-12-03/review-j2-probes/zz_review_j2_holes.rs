//! Review J, second pass: holes meeting holes, From end datums, and the facade's change.
//! Closed forms: hs(R, r) = integral of sqrt(R^2 - y^2) over a disc of radius r (elliptic form and
//! Simpson, asserted to agree); for R = r it is 8 r^3 / 3 (checked against Simpson).
use solid_engine::{CylinderHolePick, FacePick, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Segment, P3};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(120);
fn try_build(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    engine.build_within(&doc.tagged_solid_of(id).unwrap(), CPU).map_err(|e| e.message.to_string())
}
fn pick(mesh: &Mesh, point: P3, outward: P3) -> Result<CylinderHolePick, String> {
    let face = mesh.face_at(point, outward).ok_or("no face at the drill")?;
    mesh.cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point, normal: outward }).map_err(|e| e.message.to_string())?.ok_or("not a cylinder".to_string())
}
fn elliptic(k: f64) -> (f64, f64) {
    let (mut a, mut b) = (1., (1. - k * k).sqrt());
    let mut sum = k * k / 2.;
    let mut power = 1.;
    for _ in 0..40 {
        let next = ((a + b) / 2., (a * b).sqrt());
        let c = (a - b) / 2.;
        power *= 2.;
        sum += power * c * c / 2.;
        (a, b) = next;
    }
    let kk = PI / (2. * a);
    (kk, kk * (1. - sum))
}
fn simpson(big: f64, r: f64) -> f64 {
    let n = 20000;
    let h = PI / n as f64;
    let f = |t: f64| { let y = r * t.sin(); (big * big - y * y).max(0.).sqrt() * 2. * r * t.cos() * r * t.cos() };
    let mut s = f(-PI / 2.) + f(PI / 2.);
    for i in 1..n { let t = -PI / 2. + i as f64 * h; s += if i % 2 == 1 { 4. } else { 2. } * f(t); }
    s * h / 3.
}
fn hs(big: f64, r: f64) -> f64 {
    let b = simpson(big, r);
    let a = if (big - r).abs() < 1e-12 { 8. * r.powi(3) / 3. } else { let (k, e) = elliptic(r / big); 4. * big / 3. * ((big * big + r * r) * e - (big * big - r * r) * k) };
    assert!((a - b).abs() < 1e-6, "two forms disagree: {a} {b}");
    a
}
fn cyl(doc: &mut Document, r: f64, h: f64, at: [f64; 3]) -> ItemId {
    let id = doc.add(ShapeKind::Cylinder);
    doc.set_shape(id, Shape::Cylinder { radius: r, height: h });
    doc.set_position(id, at);
    id
}
fn show(label: &str, got: Result<Arc<Mesh>, String>, want: Option<f64>) {
    match got {
        Ok(m) => println!("HOLES {label}: volume {:.6} exact {} want {} diff {}", m.volume, m.exact,
            want.map_or("-".into(), |w| format!("{w:.6}")), want.map_or("-".into(), |w| format!("{:.2e}", m.volume - w))),
        Err(e) => println!("HOLES {label}: ERR {e}"),
    }
}
/// A radial hole on `last` with a pick at `at`, then its angle and from-end set; Up to Next or not.
fn radial(doc: &mut Document, e: &mut MeshEngine, last: ItemId, at: P3, out: P3, d: f64, angle: f64, from_end: f64, depth: Option<f64>, to_next: bool) -> Result<ItemId, String> {
    let m = try_build(e, doc, last)?;
    let p = pick(&m, at, out)?;
    let h = doc.hole_on_cylinder(last, p, d).ok_or("not made")?;
    let mut loc = doc.cylinder_hole(h).unwrap();
    loc.angle = angle;
    loc.from_end = from_end;
    doc.set_cylinder_hole(h, loc);
    doc.set_hole(h, d, depth);
    if to_next { doc.set_hole_to_next(h, true); }
    Ok(h)
}

#[test]
fn review_j2_holes_meeting() {
    let mut e = MeshEngine::new();
    assert!((simpson(2., 2.) - 64. / 3.).abs() < 1e-6);
    let (big, r) = (10., 2.);
    let v0 = PI * big * big * 40.;
    // A shaft r 10 x 40 (axis Y, y -20..20). The pick is made away from the holes, then the angle set.
    // The zero direction is local -Z, so angle 0 is the -Z side; 90 and 270 are the X sides; 180 is +Z.
    let wall = hs(big, r) - 8. * r.powi(3) / 3.;
    for (label, plan) in [
        ("H1 through at 90 (X), H2 Up to Next at 0 (-Z)", vec![(90., None, false), (0., None, true)]),
        ("H1 through at 90, H2 UTN at 0, H3 UTN at 180 (meets H2's axis)", vec![(90., None, false), (0., None, true), (180., None, true)]),
        ("H1 through at 90, H2 through at 0, H3 UTN at 45", vec![(90., None, false), (0., None, false), (45., None, true)]),
    ] {
        let mut doc = Document::new();
        let s = cyl(&mut doc, big, 40., [0.; 3]);
        let mut last = s;
        let mut fail = None;
        for (k, (angle, depth, to_next)) in plan.iter().enumerate() {
            match radial(&mut doc, &mut e, last, [big, 15., 0.], [1., 0., 0.], 2. * r, *angle, 20., *depth, *to_next) {
                Ok(h) => { last = h; }
                Err(err) => { fail = Some(format!("hole {} not made: {err}", k + 1)); break; }
            }
        }
        if let Some(f) = fail { println!("HOLES {label}: {f}"); continue; }
        let want = match plan.len() {
            2 => Some(v0 - 2. * hs(big, r) - wall),
            3 if plan[2].0 == 180. => Some(v0 - 2. * hs(big, r) - 2. * wall),
            _ => None,
        };
        show(label, try_build(&mut e, &doc, last), want);
        // Each hole's own result, to see where each one stops.
        for id in doc.items().iter().filter(|i| matches!(i.kind, solid_model::Kind::Hole { .. })).map(|i| i.id).collect::<Vec<_>>() {
            if let Ok(m) = try_build(&mut e, &doc, id) { println!("HOLES    {} : {:.6} exact {}", doc.item(id).unwrap().name, m.volume, m.exact); }
        }
    }
    // A second hole crossing the first at 90 degrees but 3 mm higher: the drills overlap by a quarter diameter.
    {
        let mut doc = Document::new();
        let s = cyl(&mut doc, big, 40., [0.; 3]);
        let h1 = radial(&mut doc, &mut e, s, [big, 15., 0.], [1., 0., 0.], 4., 90., 20., None, false).unwrap();
        let h2 = radial(&mut doc, &mut e, h1, [big, 15., 0.], [1., 0., 0.], 4., 0., 23., None, true);
        match h2 { Ok(h2) => show("H2 UTN 3 mm above a through H1 (overlap of 1 mm)", try_build(&mut e, &doc, h2), None), Err(x) => println!("HOLES offset: {x}") }
    }
    // Up to Next when the next void is a blind hole's bottom, coaxial: H1 blind 15 from +X (bottom at x = -5), H2 from -X UTN.
    {
        let mut doc = Document::new();
        let s = cyl(&mut doc, big, 40., [0.; 3]);
        let h1 = radial(&mut doc, &mut e, s, [big, 15., 0.], [1., 0., 0.], 4., 90., 20., Some(15.), false).unwrap();
        let blind1 = PI * 4. * (15. - big) + hs(big, r);
        show("H1 blind 15", try_build(&mut e, &doc, h1), Some(v0 - blind1));
        let h2 = radial(&mut doc, &mut e, h1, [big, 15., 0.], [1., 0., 0.], 4., 270., 20., None, true).unwrap();
        // H2 removes from the -X surface to the bottom of H1 at x = -5: hs(10,2) - 5 * 4 pi.
        show("H2 UTN coaxial into H1's blind bottom", try_build(&mut e, &doc, h2), Some(v0 - blind1 - (hs(big, r) - 5. * 4. * PI)));
        // The same, H2 offset 3 mm (overlap of a part of the bottom).
        let mut doc = Document::new();
        let s = cyl(&mut doc, big, 40., [0.; 3]);
        let h1 = radial(&mut doc, &mut e, s, [big, 15., 0.], [1., 0., 0.], 4., 90., 20., Some(15.), false).unwrap();
        let h2 = radial(&mut doc, &mut e, h1, [big, 15., 0.], [1., 0., 0.], 4., 270., 23., None, true);
        match h2 { Ok(h2) => show("H2 UTN 3 mm off H1's blind bottom", try_build(&mut e, &doc, h2), None), Err(x) => println!("HOLES offset blind: {x}") }
    }
    // A hole into a keyway: hub R 22.5, bore 10, keyway x in [8, 12.5], |z| <= 2.5, all along Y. Drill 4.2 from +X.
    {
        let mut doc = Document::new();
        let o = cyl(&mut doc, 22.5, 40., [0.; 3]);
        let i = cyl(&mut doc, 10., 120., [0.; 3]);
        let k = doc.add(ShapeKind::Box);
        doc.set_shape(k, Shape::Box { width: 4.5, height: 120., depth: 5. });
        doc.set_position(k, [10.25, 0., 0.]);
        let hub = doc.combine(CombineMode::Cut, &[o, i, k]).unwrap();
        let stock = try_build(&mut e, &doc, hub).unwrap();
        let h = radial(&mut doc, &mut e, hub, [-22.5, 15., 0.], [-1., 0., 0.], 4.2, 270., 20., None, true).unwrap();
        let removed = hs(22.5, 2.1) - 12.5 * PI * 2.1 * 2.1;
        let m = try_build(&mut e, &doc, h);
        println!("HOLES keyway: location {:?}", doc.cylinder_hole(h));
        show("UTN into the keyway's floor", m.clone(), Some(stock.volume - removed));
        // And from the far side, through the bore, into the keyway: Up to Next stops at the bore.
        doc.undo();
        let mut doc = Document::new(); let o = cyl(&mut doc, 22.5, 40., [0.; 3]); let i = cyl(&mut doc, 10., 120., [0.; 3]); let k = doc.add(ShapeKind::Box); doc.set_shape(k, Shape::Box { width: 4.5, height: 120., depth: 5. }); doc.set_position(k, [10.25, 0., 0.]); let hub = doc.combine(CombineMode::Cut, &[o, i, k]).unwrap();
        let h2 = radial(&mut doc, &mut e, hub, [-22.5, 15., 0.], [-1., 0., 0.], 4.2, 90., 20., None, true).unwrap();
        show("UTN from the far side (stops at the bore)", try_build(&mut e, &doc, h2), Some(stock.volume - (hs(22.5, 2.1) - hs(10., 2.1))));
    }
}

#[test]
fn review_j2_from_end_datums() {
    let mut e = MeshEngine::new();
    // A stepped shaft: r 10 for y 0..40 on a flange r 20 for y -10..0.
    for variant in ["step", "step+fillet 2", "step+chamfer at the top", "dome on top", "slanted top"] {
        let mut doc = Document::new();
        let a = cyl(&mut doc, 10., 40., [0., 20., 0.]);
        let b = cyl(&mut doc, 20., 10., [0., -5., 0.]);
        let mut body = doc.combine(CombineMode::Union, &[a, b]).unwrap();
        match variant {
            "step+fillet 2" => { body = doc.fillet(body, 2., vec![[10., 0., 0.]]).unwrap(); }
            "step+chamfer at the top" => { body = doc.chamfer(body, 2., vec![[10., 40., 0.]]).unwrap(); }
            "dome on top" => {
                let ball = doc.add(ShapeKind::Sphere);
                doc.set_shape(ball, Shape::Sphere { radius: 10. });
                doc.set_position(ball, [0., 40., 0.]);
                body = doc.combine(CombineMode::Union, &[body, ball]).unwrap();
            }
            "slanted top" => {
                let slab = doc.add(ShapeKind::Box);
                doc.set_shape(slab, Shape::Box { width: 100., height: 50., depth: 100. });
                doc.set_rotation(slab, [0., 0., 20.]);
                let t = 20f64.to_radians();
                doc.set_position(slab, [-25. * t.sin(), 40. + 25. * t.cos(), 0.]);
                body = doc.combine(CombineMode::Cut, &[body, slab]).unwrap();
            }
            _ => {}
        }
        let m = match try_build(&mut e, &doc, body) { Ok(m) => m, Err(x) => { println!("DATUM {variant}: stock ERR {x}"); continue } };
        match pick(&m, [10., 15., 0.], [1., 0., 0.]) {
            Ok(p) => {
                println!("DATUM {variant}: pick at y 15: From end {} named '{}' exact_end {} (from the shoulder y 0 it is 15)", p.location.from_end, p.guide.end, p.location.exact_end);
                let h = doc.hole_on_cylinder(body, p.clone(), 2.).unwrap();
                let st = try_build(&mut e, &doc, body).unwrap();
                let mut g = doc.cylinder_hole_guide(h, &st).unwrap();
                doc.use_other_cylinder_end(h, &g);
                g = doc.cylinder_hole_guide(h, &st).unwrap();
                let loc = doc.cylinder_hole(h).unwrap();
                println!("DATUM {variant}:   Other end: From end {} named '{}' (drill y {:.6}; the top is at 40, a 2 mm chamfer leaves the wall at 38, a dome or slant ends higher)", loc.from_end, g.end, g.rays[1][1][1]);
                let text = doc.to_json();
                println!("DATUM {variant}:   file version {:?}", text.split("\"version\":").nth(1).map(|s| s.chars().take(4).collect::<String>()));
            }
            Err(x) => println!("DATUM {variant}: pick ERR {x}"),
        }
    }
}

#[test]
fn review_j2_v38_seat() {
    // A slanted lower end (the first pass's case): a version 38 file keeps the seat it had.
    let mut e = MeshEngine::new();
    let mut doc = Document::new();
    let c = cyl(&mut doc, 100., 600., [0.; 3]);
    let slab = doc.add(ShapeKind::Box);
    doc.set_shape(slab, Shape::Box { width: 2000., height: 1000., depth: 2000. });
    let rot = [11., 0., 23.];
    let m = solid_engine::placement_matrix([0.; 3], rot);
    let n = [m[0][1], m[1][1], m[2][1]];
    doc.set_rotation(slab, rot);
    doc.set_position(slab, [-500. * n[0], -200. - 500. * n[1], -500. * n[2]]);
    let cut = doc.combine(CombineMode::Cut, &[c, slab]).unwrap();
    let st = try_build(&mut e, &doc, cut).unwrap();
    let p = pick(&st, [0., 0., 100.], [0., 0., 1.]).unwrap();
    println!("SEAT pick: {:?} '{}'", p.location, p.guide.end);
    let h = doc.hole_on_cylinder(cut, p, 4.).unwrap();
    let text = doc.to_json();
    let v = text.split("\"version\":").nth(1).map(|s| s.chars().take(4).collect::<String>());
    println!("SEAT new file version {v:?}; cylinder entry {:?}", text.find("\"cylinder\": {\"from_end").map(|i| &text[i..i + 110]));
    // The same hole as a v38 file would hold it: the old from_end (247.407616) and no exact flag.
    let i = text.find("\"cylinder\": {\"from_end").unwrap();
    let j = i + text[i..].find('}').unwrap() + 1;
    let old = format!("{}\"cylinder\": {{\"from_end\": 247.407616, \"angle\": {}, \"upper\": false}}{}", &text[..i], doc.cylinder_hole(h).unwrap().angle, &text[j..]);
    let old = old.replacen(&format!("\"version\":{}", v.clone().unwrap()), "\"version\": 38,", 1);
    match Document::from_json(&old) {
        Ok(d) => {
            let st = try_build(&mut e, &d, cut).unwrap();
            let g = d.cylinder_hole_guide(h, &st).unwrap();
            println!("SEAT v38 opened: location {:?} drill point {:?} (the v38 seat was at y = 0) same bytes {}", d.cylinder_hole(h), g.rays[1][1], d.to_json() == old);
        }
        Err(x) => println!("SEAT v38 open: {x}"),
    }
}

#[test]
fn review_j2_facade() {
    let mut e = MeshEngine::new();
    let obround = |doc: &mut Document, half: f64, rr: f64, h: f64| {
        let s = doc.add_sketch(Plane::Xy);
        doc.try_sketch_add(s, Outline::Path { start: [-half, -rr], segments: vec![
            Segment::Line { to: [half, -rr] }, Segment::Arc { through: [half + rr, 0.], to: [half, rr] },
            Segment::Line { to: [-half, rr] }, Segment::Arc { through: [-half - rr, 0.], to: [-half, -rr] }] }).unwrap();
        doc.extrude(s, h).unwrap()
    };
    // A long thin obround: straight part 200, ends of radius 0.5, height 1.
    for (half, rr, h) in [(100., 0.5, 1.), (10., 3., 10.), (50., 3., 10.), (3., 0.2, 50.)] {
        let mut doc = Document::new();
        let b = obround(&mut doc, half, rr, h);
        let want = (4. * half * rr + PI * rr * rr) * h;
        show(&format!("obround half {half} r {rr} h {h}"), try_build(&mut e, &doc, b), Some(want));
        // A radial through drill at the round end (diameter rr, so it fits), when it fits in the height.
        let d = rr;
        if d < h {
            let p = try_build(&mut e, &doc, b).ok().and_then(|m| pick(&m, [half + rr, 0., h / 2.], [1., 0., 0.]).ok());
            if let Some(p) = p {
                let hole = doc.hole_on_cylinder(b, p, d).unwrap();
                show(&format!("   its round end drilled through, d {d}"), try_build(&mut e, &doc, hole), Some(want - (2. * half * PI * (d / 2.).powi(2) + 2. * hs(rr, d / 2.))));
            }
        }
    }
    // A 0.01 mm fillet on a box edge: volume (1 - pi/4) r^2 L removed.
    {
        let mut doc = Document::new();
        let b = doc.add(ShapeKind::Box);
        doc.set_shape(b, Shape::Box { width: 40., height: 20., depth: 30. });
        doc.set_position(b, [0.; 3]);
        let f = doc.fillet(b, 0.01, vec![[20., 10., 0.]]).unwrap();
        show("fillet 0.01 on a 30 edge", try_build(&mut e, &doc, f), Some(24000. - (1. - PI / 4.) * 1e-4 * 30.));
    }
    // A cylinder of radius 1000 with a 0.5 mm radial hole through it.
    {
        let mut doc = Document::new();
        let c = cyl(&mut doc, 1000., 40., [0.; 3]);
        let st = try_build(&mut e, &doc, c).unwrap();
        show("cylinder r 1000 h 40", Ok(st.clone()), Some(PI * 1e6 * 40.));
        if let Ok(p) = pick(&st, [1000., 0., 0.], [1., 0., 0.]) {
            let h = doc.hole_on_cylinder(c, p, 0.5).unwrap();
            show("   a 0.5 radial hole through it", try_build(&mut e, &doc, h), Some(PI * 1e6 * 40. - 2. * hs(1000., 0.25)));
            doc.set_hole(h, 0.5, Some(3.));
            show("   blind 3", try_build(&mut e, &doc, h), Some(PI * 1e6 * 40. - (PI * 0.0625 * (3. - 1000.) + hs(1000., 0.25))));
        }
    }
    // A cone near its apex: radius 10 to 0.05 over 20; a radial through hole of 0.04 near the small end.
    {
        let mut doc = Document::new();
        let c = doc.add(ShapeKind::Cone);
        doc.set_shape(c, Shape::Cone { radius: 10., top_radius: 0.05, height: 20. });
        doc.set_position(c, [0.; 3]);
        let h = 20.;
        let want = PI * h / 3. * (100. + 10. * 0.05 + 0.0025);
        show("cone 10 to 0.05 over 20", try_build(&mut e, &doc, c), Some(want));
    }
}

#[test]
fn review_j2_big_cylinder_hole() {
    let mut e = MeshEngine::new();
    for (big, d, depth) in [(1000., 0.5, None), (1000., 0.5, Some(3.)), (1000., 0.5, Some(1500.)), (1000., 2., None), (1000., 20., None), (300., 0.5, None), (100., 0.5, None), (100., 4., None)] {
        let mut doc = Document::new();
        let c = cyl(&mut doc, big, 40., [0.; 3]);
        let st = try_build(&mut e, &doc, c).unwrap();
        let p = pick(&st, [big, 0., 0.], [1., 0., 0.]).unwrap();
        let h = doc.hole_on_cylinder(c, p, d).unwrap();
        doc.set_hole(h, d, depth);
        let r = d / 2.;
        let removed = match depth { None => 2. * hs(big, r), Some(t) if t <= big => PI * r * r * (t - big) + hs(big, r), Some(t) => PI * r * r * (t - big) + hs(big, r) };
        let want = PI * big * big * 40. - removed;
        match try_build(&mut e, &doc, h) {
            Ok(m) => {
                let shown = m.shown_volume(0.);
                println!("BIG r {big} d {d} depth {depth:?}: volume {:.6} exact {} reason {:?}; shown {:.6} +- {:.6}; true {want:.6}; shown error {:.3e} {}", m.volume, m.exact, m.approximation_reason(), shown.value, shown.error, shown.value - want,
                    if (shown.value - want).abs() > shown.error { "OUTSIDE ITS BOUND" } else { "within its bound" });
            }
            Err(x) => println!("BIG r {big} d {d}: ERR {x}"),
        }
    }
}
