//! Deep follow-up on Step 1 & Step 2 findings: F2_BOOL exact, Loft3 fractional, Sweep L-bend & tilted, Rib.
use solid_engine::{
    rounded_within, shown_step, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Segment,
};
use solid_model::{
    CombineMode, Document, ItemId, Shape, ShapeKind,
};
use std::time::Duration;

fn make_box(d: &mut Document, size: [f64; 3], at: [f64; 3]) -> ItemId {
    let b = d.add(ShapeKind::Box);
    d.set_shape(b, Shape::Box { width: size[0], height: size[1], depth: size[2] });
    d.set_position(b, at);
    b
}

fn make_shell2(d: &mut Document) -> ItemId {
    let b = make_box(d, [200., 240., 120.], [0.; 3]);
    let faces = vec![
        FacePick { point: [20., 120., 20.], normal: [0., 1., 0.] },
        FacePick { point: [20., -120., 20.], normal: [0., -1., 0.] },
    ];
    d.shell_faces(b, 0.05, faces).unwrap()
}

fn hand_shell2() -> [f64; 5] {
    let (w, h, d, t) = (200., 240., 120., 0.05);
    let s = 2. * t * (w + d) - 4. * t * t;
    let v = h * s;
    let a = 2. * s + h * (4. * w + 4. * d - 8. * t);
    [v, a, 0., 0., 0.]
}

fn report(label: &str, m: &Mesh, truth: [f64; 5], miss: f64) {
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
            bad.push(format!("{} written {written} vs {} step {step} ({:.1}x, raw={val:.9}, err={err:.3e})", names[j], truth[j], diff / step));
        }
    }
    if bad.is_empty() {
        println!("OK   {label} exact={} V={:.6} (step {} err {:.3e}) A={:.3} (step {}) C=({:.4},{:.4},{:.4}) (step {})", m.exact, v.value, shown_step(v.error), v.error, a.value, shown_step(a.error), c[0], c[1], c[2], shown_step(e));
    } else {
        println!("BAD  {label} exact={}: {}", m.exact, bad.join(" | "));
    }
}

fn run_doc(label: &str, d: &Document, id: ItemId, truth: [f64; 5]) {
    let saved = Document::from_json(&d.to_json()).unwrap();
    let solid = saved.tagged_solid_of(id).unwrap();
    let miss = saved.sketch_miss(id);
    for (route, engine) in [("new", MeshEngine::new as fn() -> MeshEngine), ("mesh", MeshEngine::mesh_only)] {
        match engine().build_within(&solid, Duration::from_secs(120)) {
            Ok(m) => report(&format!("{label} [{route}]"), &m, truth, miss),
            Err(e) => println!("REF  {label} [{route}]: {}", e.message),
        }
    }
}

#[test]
fn deep_all() {
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/out";
    // 1. F2_BOOL exact at 2e9 and 2.5e9 (save doc for 2.5e9)
    for p in [1e9_f64, 2e9, 2.5e9] {
        let er_sz = (20. + 8e-9 * p).max(20.);
        let mut d = Document::new();
        let cube = make_box(&mut d, [0.2; 3], [p; 3]);
        let sh = make_shell2(&mut d);
        let u = d.combine(CombineMode::Union, &[cube, sh]).unwrap();
        let er = make_box(&mut d, [er_sz; 3], [p; 3]);
        let res = d.combine(CombineMode::Cut, &[u, er]).unwrap();
        if p == 2.5e9 {
            let _ = std::fs::write(format!("{out_dir}/f2_bool_exact_2.5e9.solid.unchecked"), d.to_json());
        }
        run_doc(&format!("F2_EXACT p={p:e}"), &d, res, hand_shell2());
    }

    // 2. Sweep L-bend (2 segments -> exact=false on BOTH new and mesh!)
    // Outer 200x200, inner 199.9x199.9 (wall 0.05), leg1=500, leg2=500
    let s_area = 200. * 200. - 199.9 * 199.9;
    let thin_v = s_area * 1000.;
    let thin_a = 2. * s_area + (4. * 200. + 4. * 199.9) * 1000.;
    let l = 500.;
    let vx = |a: f64| 2. * a * a * (l * l - a * a);
    let vz = |a: f64| 2. * a * a * (l - a) * (l - a) + 8. * a * a * a * l + 4. * a * a * (l - a) * l;
    let cx = (vx(100.) - vx(99.95)) / thin_v;
    let cz = (vz(100.) - vz(99.95)) / thin_v;
    for p in [0., 1e8, 3.35e8, 1e9, 1e10, 4.5848969577067345e10] {
        let mut d = Document::new();
        let prof = d.add_sketch(Plane::Xy);
        d.try_sketch_add(prof, Outline::Rect { center: [0., 0.], size: [200., 200.] }).unwrap();
        d.try_sketch_add(prof, Outline::Rect { center: [0., 0.], size: [199.9, 199.9] }).unwrap();
        d.set_position(prof, [0., 0., 0.]);
        let path = d.add_sketch(Plane::Xz);
        d.sketch_add_path(path, [0., 0.], &[Segment::Line { to: [0., -500.] }, Segment::Line { to: [500., -500.] }], &[]).unwrap();
        d.set_position(path, [p, p, 0.]);
        match d.sweep(prof, path) {
            Ok(sw) => {
                if p == 1e10 {
                    let _ = std::fs::write(format!("{out_dir}/sweep_thin_lbend_1e10.solid.unchecked"), d.to_json());
                }
                run_doc(&format!("SWEEP_THIN_LBEND p={p:e}"), &d, sw, [thin_v, thin_a, cx, 0., cz]);
            }
            Err(e) => println!("REF  SWEEP_THIN_LBEND p={p:e}: {e}"),
        }
    }

    // 3. Solid 20.05 x 20.05 L-bend Sweep
    let w = 20.05_f64;
    let l2 = 100.;
    let v2 = w * w * 2. * l2;
    let a2 = 2. * w * w + 4. * w * 2. * l2;
    let a_h = w / 2.;
    let cx2 = (2. * a_h * a_h * (l2 * l2 - a_h * a_h)) / v2;
    let cz2 = (2. * a_h * a_h * (l2 - a_h) * (l2 - a_h) + 8. * a_h * a_h * a_h * l2 + 4. * a_h * a_h * (l2 - a_h) * l2) / v2;
    for p in [0., 1e8, 1e9, 1e10, 4.5848969577067345e10] {
        let mut d = Document::new();
        let prof = d.add_sketch(Plane::Xy);
        d.try_sketch_add(prof, Outline::Rect { center: [0., 0.], size: [w, w] }).unwrap();
        d.set_position(prof, [0., 0., 0.]);
        let path = d.add_sketch(Plane::Xz);
        d.sketch_add_path(path, [0., 0.], &[Segment::Line { to: [0., -l2] }, Segment::Line { to: [l2, -l2] }], &[]).unwrap();
        d.set_position(path, [p, p, 0.]);
        match d.sweep(prof, path) {
            Ok(sw) => run_doc(&format!("SWEEP_SOLID_LBEND p={p:e}"), &d, sw, [v2, a2, cx2, 0., cz2]),
            Err(e) => println!("REF  SWEEP_SOLID_LBEND p={p:e}: {e}"),
        }
    }

    // 4. 3-section Loft with FRACTIONAL size (200.05 x 240.05) and clean Z clearance!
    let (lw, lh, lz) = (200.05_f64, 240.05_f64, 200.);
    let ltruth = [lw * lh * lz, 2. * (lw * lh + lh * lz + lw * lz), 0., 0., 0.];
    for p in [1e8_f64, 3.35e8, 1e9, 1e10, 4.5848969577067345e10] {
        let mut d = Document::new();
        let s0 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s0, Outline::Rect { center: [0., 0.], size: [lw, lh] }).unwrap();
        d.set_position(s0, [-p, -p, -1000.]);
        let s1 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s1, Outline::Rect { center: [0., 0.], size: [lw, lh] }).unwrap();
        d.set_position(s1, [0., 0., -500.]);
        let s2 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s2, Outline::Rect { center: [0., 0.], size: [lw, lh] }).unwrap();
        d.set_position(s2, [0., 0., 500.]);
        let loft = d.loft(&[s0, s1, s2]).unwrap();
        let keep = make_box(&mut d, [400. + 8e-9 * p, 400. + 8e-9 * p, lz], [0., 0., 0.]);
        let res = d.combine(CombineMode::Intersect, &[loft, keep]).unwrap();
        if p == 1e10 {
            let _ = std::fs::write(format!("{out_dir}/loft3_frac_1e10.solid.unchecked"), d.to_json());
        }
        run_doc(&format!("LOFT3_FRAC p={p:e}"), &d, res, ltruth);
    }

    // 5. Rib with sketch_add_path
    for p in [0., 1e8, 1e10] {
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sk, Outline::Path {
            start: [0., 0.],
            segments: vec![
                Segment::Line { to: [60., 0.] },
                Segment::Line { to: [60., 10.] },
                Segment::Line { to: [10., 10.] },
                Segment::Line { to: [10., 60.] },
                Segment::Line { to: [0., 60.] },
            ],
        }).unwrap();
        let ex = d.extrude(sk, 40.).unwrap();
        d.set_extrude(ex, 40., true);
        d.set_position(ex, [p, 0., 0.]);
        let rsk = d.add_sketch(Plane::Xy);
        d.sketch_add_path(rsk, [10., 50.], &[Segment::Line { to: [50., 10.] }], &[]).unwrap();
        d.set_position(rsk, [p, 0., 0.]);
        let rev = d.revision();
        match d.rib_candidate_for_selection(&[ex, rsk], 10.) {
            Ok((kind, _)) => {
                let rib = d.commit_built_section(rev, &kind).unwrap();
                let target = if p == 0. { rib } else { d.mirror_with_mode(rib, Plane3::Yz, p / 2., false, true).unwrap() };
                let cx0 = (44000. * (20500. / 1100.) + 8000. * (70. / 3.)) / 52000.;
                let cx = if p == 0. { cx0 } else { -cx0 };
                let a = 11800. + 1600. + 400. * 2_f64.sqrt() - 800.;
                run_doc(&format!("RIB_MIRRORBACK p={p:e}"), &d, target, [52000., a, cx, cx0, 0.]);
            }
            Err(e) => println!("REF  RIB p={p:e}: {e}"),
        }
    }

    // 6. Tilted exact Sweep doc saved at 5.5e12
    {
        let p = 5.5e12_f64;
        let mut d = Document::new();
        let prof = d.add_sketch(Plane::Xy);
        d.try_sketch_add(prof, Outline::Rect { center: [0., 0.], size: [200., 240.] }).unwrap();
        d.set_position(prof, [0., 0., 0.]);
        d.set_rotation(prof, [0., 45., 0.]);
        let path = d.add_sketch(Plane::Xz);
        let s = 120. / 2_f64.sqrt();
        d.sketch_add_path(path, [0., 0.], &[Segment::Line { to: [s, -s] }], &[]).unwrap();
        d.set_position(path, [p, 0., -p]);
        let sw = d.sweep(prof, path).unwrap();
        let _ = std::fs::write(format!("{out_dir}/sweep_tilted_5.5e12.solid.unchecked"), d.to_json());
        let tc = 60. / 2_f64.sqrt();
        run_doc("SWEEP_TILTED_SAVED 5.5e12", &d, sw, [5760000., 201600., tc, 0., tc]);
    }
}
