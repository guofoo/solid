//! Step 3 probe: Revolve, Hole, Blend, and ShellTurn as the ONLY step reaching far.
use solid_engine::{
    rounded_within, shown_step, FacePick, Mesh, MeshEngine, Outline, Plane, Segment,
};
use solid_model::{Document, ItemId, LooseCurve, Shape, ShapeKind, SketchPoint::At};
use std::f64::consts::PI;
use std::time::Duration;

fn check(label: &str, d: &Document, id: ItemId, truth: [f64; 5]) {
    let saved = Document::from_json(&d.to_json()).unwrap();
    let solid = saved.tagged_solid_of(id).unwrap();
    let miss = saved.sketch_miss(id);
    for (route, engine) in [
        ("new", MeshEngine::new as fn() -> MeshEngine),
        ("mesh", MeshEngine::mesh_only),
    ] {
        match engine().build_within(&solid, Duration::from_secs(120)) {
            Ok(m) => {
                let v = m.shown_volume(miss);
                let a = m.shown_area(miss);
                let (c, e) = m.shown_centre(miss);
                let names = ["V", "A", "Cx", "Cy", "Cz"];
                let vals = [(v.value, v.error), (a.value, a.error), (c[0], e), (c[1], e), (c[2], e)];
                let mut bad = vec![];
                for (j, (val, err)) in vals.into_iter().enumerate() {
                    let step = shown_step(err);
                    let written = format!("{:.3}", rounded_within(val, err)).parse::<f64>().unwrap();
                    let diff = (written - truth[j]).abs();
                    if !(diff <= step + 1e-9) {
                        bad.push(format!("{} written {written} vs {} step {step} ({:.1}x, raw={val:.6}, err={err:.3e})", names[j], truth[j], diff / step));
                    }
                }
                if bad.is_empty() {
                    println!("OK   {label} [{route}] exact={} V_raw={:.6} V_err={:.3e} V_step={} A_err={:.3e} C_err={:.3e}", m.exact, v.value, v.error, shown_step(v.error), a.error, e);
                } else {
                    println!("BAD  {label} [{route}] exact={}: {}", m.exact, bad.join(" | "));
                }
            }
            Err(e) => println!("REF  {label} [{route}]: {}", e.message),
        }
    }
}

#[test]
fn step3_four_counts_alone() {
    // 1. REVOLVE: axis at x = 9.9e7 (vertical) and tilted 37 deg at (9.9e7, 0) — ZERO Placed/Mirror/Pattern/Combine!
    {
        let p = 9.9e7_f64;
        let (r, big, h) = (20., 50., 60.);
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [p + (r + big) / 2., 0.], size: [big - r, h] }).unwrap();
        let axis = d.sketch_add_curve(s, LooseCurve::Line { a: At([p, -h]), b: At([p, h]) }).unwrap();
        let ring = d.revolve_about(s, axis, 360.).unwrap();
        let v = PI * (big * big - r * r) * h;
        let a = 2. * PI * (big + r) * h + 2. * PI * (big * big - r * r);
        check("S3_REV_9.9e7_vert", &d, ring, [v, a, p, 0., 0.]);
    }
    {
        // Tilted 37 deg axis through (9.9e7, 0), rect 20..50 from axis, height 60
        let p = 9.9e7_f64;
        let ang = 37_f64.to_radians();
        let (sa, ca) = ang.sin_cos();
        // axis dir u_ax = (sa, ca), perp outward = (ca, -sa)
        let pt = |rad: f64, ax: f64| [p + rad * ca + ax * sa, -rad * sa + ax * ca];
        let (r, big, h) = (20., 50., 60.);
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let p0 = pt(r, -h / 2.);
        let p1 = pt(big, -h / 2.);
        let p2 = pt(big, h / 2.);
        let p3 = pt(r, h / 2.);
        d.try_sketch_add(s, Outline::Path {
            start: p0,
            segments: vec![Segment::Line { to: p1 }, Segment::Line { to: p2 }, Segment::Line { to: p3 }],
        }).unwrap();
        let axis = d.sketch_add_curve(s, LooseCurve::Line { a: At(pt(0., -h)), b: At(pt(0., h)) }).unwrap();
        let ring = d.revolve_about(s, axis, 360.).unwrap();
        let v = PI * (big * big - r * r) * h;
        let a = 2. * PI * (big + r) * h + 2. * PI * (big * big - r * r);
        check("S3_REV_9.9e7_tilt37", &d, ring, [v, a, p, 0., 0.]);
    }
    {
        // Very thin wide washer about x = 4.9e7, r=1..5e7, h=0.05
        let p = 4.9e7_f64;
        let (r, big, h) = (1., 5e7, 0.05);
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [p + (r + big) / 2., 0.], size: [big - r, h] }).unwrap();
        let axis = d.sketch_add_curve(s, LooseCurve::Line { a: At([p, -10.]), b: At([p, 10.]) }).unwrap();
        let ring = d.revolve_about(s, axis, 360.).unwrap();
        let v = PI * (big * big - r * r) * h;
        let a = 2. * PI * (big + r) * h + 2. * PI * (big * big - r * r);
        check("S3_REV_washer", &d, ring, [v, a, p, 0., 0.]);
    }

    // 2. HOLE: stock spans origin [-p, +p] (so boolean_in_stock_frame sees origin=[0,0,0] and does NOT shift!),
    //    hole drilled at x = p - 50! ZERO Placed/Mirror/Pattern/Combine!
    for p in [1e8_f64, 1e10] {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 2. * p, height: 40., depth: 40. });
        d.set_position(b, [0.; 3]);
        let r = 10.;
        let hx = p - 50.;
        let hole = d.hole(b, 2. * r, None, FacePick { point: [hx, 20., 0.], normal: [0., 1., 0.] }).unwrap();
        let vb = 2. * p * 40. * 40.;
        let vh = PI * r * r * 40.;
        let v = vb - vh;
        let a = 2. * (2. * p * 40. + 40. * 40. + 2. * p * 40.) - 2. * PI * r * r + 2. * PI * r * 40.;
        let cx = -vh * hx / v;
        check(&format!("S3_HOLE_span_{p:e}"), &d, hole, [v, a, cx, 0., 0.]);
    }

    // 3. BLEND:
    // (a) rounded_box: Extrude rect sketched at [9.9e7, 0] (NO Placed!), Fillet all 12 edges r=0.05 and r=10
    for r in [0.05_f64, 10.] {
        let p = 9.9e7_f64;
        let (w, h, dep) = (200., 240., 120.);
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [p, 0.], size: [w, h] }).unwrap();
        let ex = d.extrude(s, dep).unwrap();
        d.set_extrude(ex, dep, true);
        let fil = d.fillet(ex, r, vec![]).unwrap();
        // Rounded box volume: (w-2r)(h-2r)(d-2r) + 2r*((w-2r)(h-2r)+(h-2r)(d-2r)+(w-2r)(d-2r)) + pi*r^2*((w-2r)+(h-2r)+(d-2r)) + 4/3*pi*r^3
        let (iw, ih, id_) = (w - 2. * r, h - 2. * r, dep - 2. * r);
        let v = iw * ih * id_ + 2. * r * (iw * ih + ih * id_ + iw * id_) + PI * r * r * (iw + ih + id_) + (4. / 3.) * PI * r * r * r;
        let a = 2. * (iw * ih + ih * id_ + iw * id_) + 2. * PI * r * (iw + ih + id_) + 4. * PI * r * r;
        check(&format!("S3_BLEND_rbox_r{r}"), &d, fil, [v, a, p, 0., 0.]);
    }
    // (b) blend stock-frame: Extrude rect sketched at [9.9e7, 0] (NO Placed!), Chamfer 1 edge size=0.05 and size=1.0
    for sz in [0.05_f64, 1.0] {
        let p = 9.9e7_f64;
        let (w, h, dep) = (200., 240., 120.);
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [p, 0.], size: [w, h] }).unwrap();
        let ex = d.extrude(s, dep).unwrap();
        d.set_extrude(ex, dep, true);
        let ch = d.chamfer(ex, sz, vec![[p + w / 2., h / 2., 0.]]).unwrap();
        let dv = 0.5 * sz * sz * dep;
        let v = w * h * dep - dv;
        let a = 2. * (w * h + h * dep + w * dep) - 2. * sz * dep + 2_f64.sqrt() * sz * dep - sz * sz;
        let cx = (w * h * dep * p - dv * (p + w / 2. - sz / 3.)) / v;
        let cy = (-dv * (h / 2. - sz / 3.)) / v;
        check(&format!("S3_BLEND_chamf_s{sz}"), &d, ch, [v, a, cx, cy, 0.]);
    }

    // 4. SHELLTURN: Circle sketched at [9.9e7, 0] on Plane::Yz (cylinder along X, NO Placed!),
    //    extruded 90 mm, shelled 1 mm open at -X (normal [-1,0,0] != Y -> open_shell turns!)
    {
        let p = 9.9e7_f64;
        let (radius, h, t) = (30., 90., 1.);
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Yz);
        // Plane::Yz: u = (0,0,-1) or (0,0,1), v = (0,1,0), n = (1,0,0)
        d.try_sketch_add(s, Outline::Circle { center: [0., p], radius }).unwrap();
        let ex = d.extrude(s, h).unwrap();
        d.set_extrude(ex, h, true);
        let open = FacePick { point: [-h / 2., p, 0.], normal: [-1., 0., 0.] };
        let sh = d.shell_faces(ex, t, vec![open]).unwrap();
        let (whole, cav) = (PI * radius * radius * h, PI * (radius - t).powi(2) * (h - t));
        let v = whole - cav;
        let ri = radius - t;
        let a = 2. * PI * radius * h + PI * radius * radius + PI * (radius * radius - ri * ri) + 2. * PI * ri * (h - t) + PI * ri * ri;
        let cx = t / 2. * cav / v;
        check("S3_SHELLTURN_9.9e7", &d, sh, [v, a, cx, p, 0.]);
    }
}
