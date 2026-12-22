//! Review DJ probes: Step 1 (Replay) and Step 2 (The class, one step aside).
use solid_engine::{
    rounded_within, shown_step, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Segment, Solid,
};
use solid_model::{
    Axis, CombineMode, Document, ItemId, PatternKind, Shape, ShapeKind, SketchPoint::At,
};
use std::time::Duration;

fn hand_shell2() -> [f64; 5] {
    let (w, h, d, t) = (200., 240., 120., 0.05);
    let s = 2. * t * (w + d) - 4. * t * t;
    let v = h * s;
    let a = 2. * s + h * (4. * w + 4. * d - 8. * t);
    [v, a, 0., 0., 0.]
}

fn check_body(label: &str, m: &Mesh, truth: [f64; 5], miss: f64) -> Vec<String> {
    let v = m.shown_volume(miss);
    let a = m.shown_area(miss);
    let (c, e) = m.shown_centre(miss);
    let mut bad = vec![];
    let names = ["V", "A", "Cx", "Cy", "Cz"];
    let vals = [(v.value, v.error), (a.value, a.error), (c[0], e), (c[1], e), (c[2], e)];
    for (j, (val, err)) in vals.into_iter().enumerate() {
        let step = shown_step(err);
        let written = format!("{:.3}", rounded_within(val, err)).parse::<f64>().unwrap();
        let diff = (written - truth[j]).abs();
        let apart = f64::from_bits(val.abs().to_bits() + 1) - val.abs();
        if !(diff <= step + 1e-9) {
            bad.push(format!(
                "BAD {label} (exact={}): {} written {written} vs truth {} step {step} ({:.1} steps off, raw={val}, err={err:.3e})",
                m.exact, names[j], truth[j], diff / step
            ));
        }
        if j >= 2 && step < apart {
            bad.push(format!(
                "BAD_ULP {label} (exact={}): {} step {step} < ulp {apart} (raw={val})",
                m.exact, names[j]
            ));
        }
    }
    bad
}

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

fn run_doc(label: &str, d: &Document, id: ItemId, truth: [f64; 5]) {
    let saved = Document::from_json(&d.to_json()).unwrap();
    let solid = saved.tagged_solid_of(id).unwrap();
    let miss = saved.sketch_miss(id);
    for (route, engine) in [
        ("new", MeshEngine::new as fn() -> MeshEngine),
        ("mesh", MeshEngine::mesh_only),
    ] {
        match engine().build_within(&solid, Duration::from_secs(120)) {
            Ok(m) => {
                let bad = check_body(&format!("{label} [{route}]"), &m, truth, miss);
                let v = m.shown_volume(miss);
                let a = m.shown_area(miss);
                let (c, e) = m.shown_centre(miss);
                if bad.is_empty() {
                    println!(
                        "OK   {label} [{route}] exact={} V={} (step {} raw {:.6} err {:.3e}) A={} (step {}) C=({:.4},{:.4},{:.4}) (step {})",
                        m.exact,
                        rounded_within(v.value, v.error), shown_step(v.error), v.value, v.error,
                        rounded_within(a.value, a.error), shown_step(a.error),
                        rounded_within(c[0], e), rounded_within(c[1], e), rounded_within(c[2], e), shown_step(e)
                    );
                } else {
                    for line in bad {
                        println!("{line}");
                    }
                }
            }
            Err(e) => println!("REF  {label} [{route}]: {}", e.message),
        }
    }
}

#[test]
fn p1_replay_de_docs_and_new_places() {
    let truth = hand_shell2();
    let de_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-de/out";
    let docs = [
        "bool_roundtrip_335000000.solid.unchecked",
        "bool_roundtrip_10000000000.solid.unchecked",
        "pat_roundtrip_335000000.solid.unchecked",
        "pat_roundtrip_3000000000.solid.unchecked",
        "pat_roundtrip_10000000000.solid.unchecked",
        "pat_roundtrip_45848969577.solid.unchecked",
    ];
    for name in docs {
        let text = std::fs::read_to_string(format!("{de_dir}/{name}")).unwrap();
        let d = Document::from_json(&text).unwrap();
        let id = d.items().last().unwrap().id;
        run_doc(&format!("DE_DOC {name}"), &d, id, truth);
    }

    // Finding 1 (Pattern round-trip) at places DE did not try
    let new_places = [
        ("1e7", 1e7_f64),
        ("1e8", 1e8),
        ("-3.35e8", -334664010.61363024),
        ("7.5e8", 7.5e8),
        ("2.5e9", 2.5e9),
        ("7.5e9", 7.5e9),
        ("2e10", 2e10),
        ("-4.58e10", -4.5848969577067345e10),
        ("1e11", 1e11),
        ("5e11", 5e11),
        ("1e12", 1e12),
        ("5.5e12", 5.5e12),
    ];
    for (tag, p) in new_places {
        let keep_sz = 400. + 8e-9 * p.abs();
        // Linear along X
        let mut d = Document::new();
        let sh = make_shell2(&mut d);
        let row1 = d.pattern(sh, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 }).unwrap();
        let cut_box = make_box(&mut d, [keep_sz; 3], [0.; 3]);
        let only_far = d.combine(CombineMode::Cut, &[row1, cut_box]).unwrap();
        let row2 = d.pattern(only_far, PatternKind::Linear { axis: Axis::X, spacing: -p, count: 2 }).unwrap();
        d.set_whole_body(row2, true);
        let keep_box = make_box(&mut d, [keep_sz; 3], [0.; 3]);
        let back = d.combine(CombineMode::Intersect, &[row2, keep_box]).unwrap();
        run_doc(&format!("F1_PAT_X {tag}"), &d, back, truth);

        // Finding 2 (Boolean stock-frame round-trip) at [p, p, p] and [p, -0.7*p, 0.4*p]
        let eraser_sz = (20. + 8e-9 * p.abs()).max(20.);
        for (mode, far) in [("diag", [p, p, p]), ("asym", [p, -0.7 * p, 0.4 * p])] {
            let mut d = Document::new();
            let cube = make_box(&mut d, [0.2; 3], far);
            let sh = make_shell2(&mut d);
            let u = d.combine(CombineMode::Union, &[cube, sh]).unwrap();
            let er = make_box(&mut d, [eraser_sz; 3], far);
            let res = d.combine(CombineMode::Cut, &[u, er]).unwrap();
            run_doc(&format!("F2_BOOL_{mode} {tag}"), &d, res, truth);
        }
    }
    // Also Pattern round-trip along Y and Z at 4.6e10
    let p = 4.5848969577067345e10;
    let keep_sz = 400. + 8e-9 * p;
    for (ax_name, ax) in [("Y", Axis::Y), ("Z", Axis::Z)] {
        let mut d = Document::new();
        let sh = make_shell2(&mut d);
        let row1 = d.pattern(sh, PatternKind::Linear { axis: ax, spacing: p, count: 2 }).unwrap();
        let cut_box = make_box(&mut d, [keep_sz; 3], [0.; 3]);
        let only_far = d.combine(CombineMode::Cut, &[row1, cut_box]).unwrap();
        let row2 = d.pattern(only_far, PatternKind::Linear { axis: ax, spacing: -p, count: 2 }).unwrap();
        d.set_whole_body(row2, true);
        let keep_box = make_box(&mut d, [keep_sz; 3], [0.; 3]);
        let back = d.combine(CombineMode::Intersect, &[row2, keep_box]).unwrap();
        run_doc(&format!("F1_PAT_{ax_name} 4.58e10"), &d, back, truth);
    }
}

#[test]
fn p2_class_one_step_aside() {
    let places = [1e8_f64, 3.35e8, 1e10, 4.5848969577067345e10, 5.5e12];

    // 2A. Loft's frames (3 sections: s0 at [-p, -p, -100], s1 at [0, 0, -60], s2 at [0, 0, 60];
    // Intersect at origin z in [-59, 59] -> clean 200 x 240 x 118 box at origin!)
    // Also with a Box whose base is [-p, -p, -100] and a thin 1 mm or 0.05 mm height, or 200x240x118.
    let loft_truth = [200. * 240. * 118., 2. * (200. * 240. + 240. * 118. + 200. * 118.), 0., 0., 0.];
    for &p in &places {
        let mut d = Document::new();
        let s0 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s0, Outline::Rect { center: [0., 0.], size: [200., 240.] }).unwrap();
        d.set_position(s0, [-p, -p, -100.]);
        let s1 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s1, Outline::Rect { center: [0., 0.], size: [200., 240.] }).unwrap();
        d.set_position(s1, [0., 0., -60.]);
        let s2 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s2, Outline::Rect { center: [0., 0.], size: [200., 240.] }).unwrap();
        d.set_position(s2, [0., 0., 60.]);
        if let Ok(loft) = d.loft(&[s0, s1, s2]) {
            let keep = make_box(&mut d, [400. + 8e-9 * p, 400. + 8e-9 * p, 118.], [0., 0., 0.]);
            if let Some(res) = d.combine(CombineMode::Intersect, &[loft, keep]) {
                run_doc(&format!("2A_LOFT3_FRAME p={p:e}"), &d, res, loft_truth);
            } else {
                println!("REF  2A_LOFT3_FRAME p={p:e}: combine failed");
            }
        } else {
            println!("REF  2A_LOFT3_FRAME p={p:e}: loft failed");
        }
    }

    // 2A2. Loft built out at [p, 0, 0] and brought back by Pattern / Placed / Mirror
    let box_truth = [200. * 240. * 120., 2. * (200. * 240. + 240. * 120. + 200. * 120.), 0., 0., 0.];
    for &p in &[1e8_f64, 4.5848969577067345e10] {
        let mut d = Document::new();
        let s0 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s0, Outline::Rect { center: [0., 0.], size: [200., 240.] }).unwrap();
        d.set_position(s0, [p, 0., -60.]);
        let s1 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s1, Outline::Rect { center: [0., 0.], size: [200., 240.] }).unwrap();
        d.set_position(s1, [p, 0., 60.]);
        if let Ok(loft) = d.loft(&[s0, s1]) {
            let row = d.pattern(loft, PatternKind::Linear { axis: Axis::X, spacing: -p, count: 2 }).unwrap();
            d.set_whole_body(row, true);
            let keep = make_box(&mut d, [400. + 8e-9 * p; 3], [0.; 3]);
            let back = d.combine(CombineMode::Intersect, &[row, keep]).unwrap();
            run_doc(&format!("2A2_LOFT2_OUTBACK p={p:e}"), &d, back, box_truth);
        }
    }

    // 2B. Sweep's path: profile at [0,0,0], path at [p, p, 0] along Z (length 120)!
    // Both 1-segment straight path (exact + mesh) and 2-segment straight path (forces mesh on new too!)
    for &p in &places {
        // 1-segment
        {
            let mut d = Document::new();
            let prof = d.add_sketch(Plane::Xy);
            d.try_sketch_add(prof, Outline::Rect { center: [0., 0.], size: [200., 240.] }).unwrap();
            d.set_position(prof, [0., 0., 0.]);
            let path = d.add_sketch(Plane::Xz);
            d.sketch_add_curve(path, solid_model::LooseCurve::Line { a: At([0., -60.]), b: At([0., 60.]) }).unwrap();
            d.set_position(path, [p, p, 0.]);
            if let Ok(sw) = d.sweep(prof, path) {
                run_doc(&format!("2B_SWEEP1_OFFPATH p={p:e}"), &d, sw, box_truth);
            } else {
                println!("REF  2B_SWEEP1_OFFPATH p={p:e}: sweep refused");
            }
        }
        // 2-segment collinear or slight L-bend (forces mesh route on MeshEngine::new()!)
        // Wait: 2 segments forming a 90-deg L-bend? Let's use 2 collinear segments (0,-60)->(0,0)->(0,60): exact refuses >1 segment!
        {
            let mut d = Document::new();
            let prof = d.add_sketch(Plane::Xy);
            d.try_sketch_add(prof, Outline::Rect { center: [0., 0.], size: [200., 240.] }).unwrap();
            d.set_position(prof, [0., 0., 0.]);
            let path = d.add_sketch(Plane::Xz);
            d.sketch_add_curve(path, solid_model::LooseCurve::Line { a: At([0., -60.]), b: At([0., 0.]) }).unwrap();
            d.sketch_add_curve(path, solid_model::LooseCurve::Line { a: At([0., 0.]), b: At([0., 60.]) }).unwrap();
            d.set_position(path, [p, p, 0.]);
            if let Ok(sw) = d.sweep(prof, path) {
                run_doc(&format!("2B_SWEEP2_OFFPATH p={p:e}"), &d, sw, box_truth);
            } else {
                println!("REF  2B_SWEEP2_OFFPATH p={p:e}: sweep refused");
            }
        }
        // Thin-walled hollow square swept along 2-segment off-origin path (huge area / tiny volume!)
        {
            let mut d = Document::new();
            let prof = d.add_sketch(Plane::Xy);
            d.try_sketch_add(prof, Outline::Rect { center: [0., 0.], size: [200., 240.] }).unwrap();
            d.try_sketch_add(prof, Outline::Rect { center: [0., 0.], size: [199.9, 239.9] }).unwrap();
            d.set_position(prof, [0., 0., 0.]);
            let path = d.add_sketch(Plane::Xz);
            d.sketch_add_curve(path, solid_model::LooseCurve::Line { a: At([0., -60.]), b: At([0., 0.]) }).unwrap();
            d.sketch_add_curve(path, solid_model::LooseCurve::Line { a: At([0., 0.]), b: At([0., 60.]) }).unwrap();
            d.set_position(path, [p, p, 0.]);
            let t = 0.05;
            let s = 200. * 240. - 199.9 * 239.9;
            let v = s * 120.;
            let a = 2. * s + 120. * (2. * (200. + 240.) + 2. * (199.9 + 239.9));
            if let Ok(sw) = d.sweep(prof, path) {
                run_doc(&format!("2B_SWEEP2_TUBE_OFFPATH p={p:e}"), &d, sw, [v, a, 0., 0., 0.]);
            } else {
                println!("REF  2B_SWEEP2_TUBE_OFFPATH p={p:e}: sweep refused");
            }
        }
    }

    // 2C. Exact Sweep with tilted profile (45 deg) and path at [p, 0, -p] perpendicular to normal
    for &p in &[1e5_f64, 1e6, 1e7, 1e8, 1e10] {
        let mut d = Document::new();
        let prof = d.add_sketch(Plane::Xy);
        d.try_sketch_add(prof, Outline::Rect { center: [0., 0.], size: [200., 240.] }).unwrap();
        d.set_position(prof, [0., 0., 0.]);
        d.set_rotation(prof, [0., 45., 0.]);
        let path = d.add_sketch(Plane::Xz);
        // On Xz, u=(1,0,0), v=(0,0,-1). Profile normal for Xy rotated [0,45,0] is (sin45, 0, cos45).
        // So along +u and -v gives (+1, 0, +1)/sqrt(2).
        let s = 120. / 2_f64.sqrt();
        d.sketch_add_curve(path, solid_model::LooseCurve::Line { a: At([0., 0.]), b: At([s, -s]) }).unwrap();
        d.set_position(path, [p, 0., -p]);
        let truth_c = [60. / 2_f64.sqrt(), 0., 60. / 2_f64.sqrt()];
        if let Ok(sw) = d.sweep(prof, path) {
            run_doc(&format!("2C_SWEEP_TILTED p={p:e}"), &d, sw, [box_truth[0], box_truth[1], truth_c[0], truth_c[1], truth_c[2]]);
        } else {
            println!("REF  2C_SWEEP_TILTED p={p:e}: sweep refused");
        }
    }

    // 2D. Rib on a far L-stock, brought back by Pattern and Mirror
    for &p in &[1e8_f64, 1e10] {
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
        let keep = make_box(&mut d, [200. + 8e-9 * p; 3], [p + 30., 30., 0.]);
        let stock = d.combine(CombineMode::Intersect, &[ex, keep]).unwrap();
        let rsk = d.add_sketch(Plane::Xy);
        d.sketch_add_curve(rsk, solid_model::LooseCurve::Line { a: At([10., 50.]), b: At([50., 10.]) }).unwrap();
        d.set_position(rsk, [p, 0., 0.]);
        let rev = d.revision();
        if let Ok((kind, _)) = d.rib_candidate_for_selection(&[stock, rsk], 10.) {
            if let Ok(rib) = d.commit_built_section(rev, &kind) {
            let back = d.mirror_with_mode(rib, Plane3::Yz, p / 2., false, true).unwrap();
            // L area = 60*10 + 50*10 = 1100; V_L = 44000. Rib triangle = 0.5*40*40 = 800; V_rib = 8000. Total V = 52000.
            // A_L = 2*1100 + 40*240 = 11800. Rib adds 2*800 (front/back) + 10*40*sqrt(2) (hyp) - 2*10*40 (hidden legs) = 1600 + 565.6854249 - 800 = 1365.6854249. Total A = 13165.685424949238.
            // After mirror in Yz at p/2: x_new = p - (p + x_old) = -x_old!
            // Centroid of L: (600*30 + 500*5)/1100 = 20500/1100, y = 20500/1100.
            // Centroid of rib triangle (10,10)-(50,10)-(10,50): (70/3, 70/3).
            // Weighted cx = (44000*(20500/1100) + 8000*(70/3)) / 52000 = (820000 + 186666.66666666666) / 52000 = 19.35897435897436
            let cx = -(44000. * (20500. / 1100.) + 8000. * (70. / 3.)) / 52000.;
            let cy = -cx;
            let a = 11800. + 1600. + 400. * 2_f64.sqrt() - 800.;
            run_doc(&format!("2D_RIB_MIRRORBACK p={p:e}"), &d, back, [52000., a, cx, cy, 0.]);
            }
        } else {
            println!("REF  2D_RIB_MIRRORBACK p={p:e}: rib refused");
        }
    }

    // 2E. Feature copied by a Mirror (Cut mirrored across far plane, and Union mirrored on a face plane)
    for &p in &[1e8_f64, 4.5848969577067345e10] {
        let mut d = Document::new();
        let stock = make_box(&mut d, [200., 240., 120.], [0.; 3]);
        let cut_tool = make_box(&mut d, [20., 20., 200.], [0., 0., 0.]);
        let drilled = d.combine(CombineMode::Cut, &[stock, cut_tool]).unwrap();
        let m = d.mirror_with_mode(drilled, Plane3::Yz, p / 2., true, false).unwrap();
        // Cut tool was copied to x=p (outside stock) and kept at 0; stock unchanged at 0.
        // Now mirror a Union tool (Shell) by FeatureMirror on an out-and-back with Mirror
        let v = 200. * 240. * 120. - 20. * 20. * 120.;
        let a = 2. * (200. * 240. + 240. * 120. + 200. * 120.) - 2. * 400. + 4. * 20. * 120.;
        run_doc(&format!("2E_FEATMIRROR_CUT p={p:e}"), &d, m, [v, a, 0., 0., 0.]);
    }

    // 2F. Imported STEP body (200x240x120 box) placed out to p and brought back by Pattern / Mirror / Placed
    {
        let mut src_doc = Document::new();
        let b = make_box(&mut src_doc, [200., 240., 120.], [0.; 3]);
        let solid = src_doc.tagged_solid_of(b).unwrap();
        let mut sf = solid_engine::StepFile::default();
        sf.add("box200", &solid, [0.; 3], [0.; 3]).unwrap();
        let step_text = String::from_utf8(sf.finish().unwrap()).unwrap();
        for &p in &[1e8_f64, 1e10, 4.5848969577067345e10] {
            let (mut d, _) = Document::from_step(&step_text).unwrap();
            let imp = d.items()[0].id;
            d.set_position(imp, [p, 0., 0.]);
            let back = d.mirror_with_mode(imp, Plane3::Yz, p / 2., false, true).unwrap();
            run_doc(&format!("2F_IMPORTED_PLACED_MIRRORBACK p={p:e}"), &d, back, box_truth);
        }
        // Also: export a box ALREADY at [p, 0, 0] to STEP, import it, and place it back to 0!
        for &p in &[1e8_f64, 1e10] {
            let mut sf = solid_engine::StepFile::default();
            if sf.add("box_far", &solid, [p, 0., 0.], [0.; 3]).is_ok() {
                if let Ok(bytes) = sf.finish() {
                    let text = String::from_utf8(bytes).unwrap();
                    if let Ok((mut d, _)) = Document::from_step(&text) {
                        let imp = d.items()[0].id;
                        d.set_position(imp, [-p, 0., 0.]);
                        let home = make_box(&mut d, [400. + 8e-9 * p; 3], [0.; 3]);
                        let res = d.combine(CombineMode::Intersect, &[imp, home]).unwrap();
                        run_doc(&format!("2F2_IMPORTED_FAR_BACK p={p:e}"), &d, res, box_truth);
                    } else {
                        println!("REF  2F2_IMPORTED_FAR_BACK p={p:e}: from_step refused");
                    }
                }
            } else {
                println!("REF  2F2_IMPORTED_FAR_BACK p={p:e}: export_step refused");
            }
        }
    }

    // 2G. Combine of bodies that stand apart: stock at +p, tool (Shell) at -p -> stock frame shifts tool to -2p and back!
    for &p in &[1e8_f64, 1e10] {
        let mut d = Document::new();
        let stock = make_box(&mut d, [0.2; 3], [p, p, p]);
        let sh = make_shell2(&mut d);
        d.set_position(sh, [-p, -p, -p]);
        let u = d.combine(CombineMode::Union, &[stock, sh]).unwrap();
        let er = make_box(&mut d, [20. + 8e-9 * p; 3], [p, p, p]);
        let left = d.combine(CombineMode::Cut, &[u, er]).unwrap();
        // Now bring left (at -p,-p,-p) back to 0 via Pattern
        let row = d.pattern(left, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 }).unwrap();
        d.set_whole_body(row, true);
        let bx = make_box(&mut d, [400. + 8e-9 * p; 3], [0., -p, -p]);
        let back1 = d.combine(CombineMode::Intersect, &[row, bx]).unwrap();
        let back2 = d.mirror_with_mode(back1, Plane3::Xz, -p / 2., false, true).unwrap();
        let back3 = d.mirror_with_mode(back2, Plane3::Xy, -p / 2., false, true).unwrap();
        run_doc(&format!("2G_COMBINE_APART p={p:e}"), &d, back3, hand_shell2());
    }
}
