//! Review DR Read 2 — Items 5, 6, 7 (+ Suspect B partial-stock check without wrap_body).
use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, P3,
};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(120);
const OUT: f64 = 3.487543;

fn build(eng: &mut MeshEngine, d: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    let s = d.tagged_solid_of(id).ok_or_else(|| format!("no solid {id}"))?;
    eng.build_within(&s, CPU).map_err(|e| e.message)
}

fn eval_history(eng: &mut MeshEngine, d: &Document, body: ItemId, hole: ItemId) -> String {
    let b = match build(eng, d, body) {
        Ok(m) => m,
        Err(e) => return format!("BASE_FAIL\t{}", e.replace('\n', " ")),
    };
    let h = match d.build_history(hole, eng, &|| false) {
        Some(h) => h,
        None => return "HIST_NONE\t-".to_string(),
    };
    if let Some(reason) = h.rows[&hole].reason() {
        return format!("FAIL\t{}", reason.replace('\n', " "));
    }
    let a = match h.rows[&hole].mesh.as_ref() {
        Some(m) => m,
        None => return "NO_MESH\t-".to_string(),
    };
    let dv = a.volume - b.volume;
    if dv.abs() < 1e-12 {
        return format!("OK_NOMAT\tdv={dv:.9}\texact={}", a.exact);
    }
    let at = [0, 1, 2].map(|i| (a.volume * a.centre[i] - b.volume * b.centre[i]) / dv);
    format!(
        "OK\tdv={dv:.6}\tat=({:.6},{:.6},{:.6})\texact={}",
        at[0], at[1], at[2], a.exact
    )
}

fn eval_build(eng: &mut MeshEngine, d: &Document, body: ItemId, hole: ItemId) -> String {
    let b = match build(eng, d, body) {
        Ok(m) => m,
        Err(e) => return format!("BASE_FAIL\t{}", e.replace('\n', " ")),
    };
    match build(eng, d, hole) {
        Ok(a) => {
            let dv = a.volume - b.volume;
            if dv.abs() < 1e-12 {
                return format!("OK_NOMAT\tdv={dv:.12}\texact={}", a.exact);
            }
            let at = [0, 1, 2].map(|i| (a.volume * a.centre[i] - b.volume * b.centre[i]) / dv);
            format!(
                "OK\tdv={dv:.9}\tat=({:.9},{:.9},{:.9})\texact={}",
                at[0], at[1], at[2], a.exact
            )
        }
        Err(e) => format!("FAIL\t{}", e.replace('\n', " ")),
    }
}

fn centre_pick(
    eng: &mut MeshEngine,
    d: &mut Document,
    body: ItemId,
    pt: P3,
    n: P3,
    diam: f64,
    depth: f64,
) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?}"))? as usize;
    let fname = m.face_name(f).ok_or_else(|| "no face_name".to_string())?;
    let (at, name) = m
        .anchored_hole_entry(fname, FacePick { point: pt, normal: n })
        .ok_or_else(|| "anchored None".to_string())?;
    let h = d.hole(body, diam, Some(depth), at).ok_or_else(|| "hole None".to_string())?;
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let (at, cname) = HolePlacement::new(&m, id, at, Some(&name))
        .ok_or_else(|| "HolePlacement None".to_string())?
        .centred()
        .map_err(|e| e.message)?;
    d.set_hole_pick(h, at);
    d.set_pick_names(h, vec![Some(cname)]);
    Ok(h)
}

fn radial_pick(
    eng: &mut MeshEngine,
    d: &mut Document,
    body: ItemId,
    pt: P3,
    n: P3,
    from_end: f64,
    upper: bool,
    diam: f64,
    depth: f64,
) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?}"))?;
    let mut pick = m
        .cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: pt, normal: n })
        .map_err(|e| e.message)?
        .ok_or_else(|| "cylinder_hole_pick None".to_string())?;
    pick.location.upper = upper;
    pick.location.from_end = from_end;
    let h = d.hole_on_cylinder(body, pick, diam).ok_or_else(|| "hole_on_cylinder None".to_string())?;
    assert!(d.set_hole(h, diam, Some(depth)));
    Ok(h)
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    let mut eng = MeshEngine::new();
    println!("# r2_item5_6_7 mode={mode}");

    // =========================================================================
    // ITEM 5: Exact 24 edited cells of crates/model/tests/copy_frames/class.rs
    // =========================================================================
    println!("## ITEM5_CLASS_TABLE");
    for &(seed_tag, is_sq) in &[("Circle", false), ("Square", true)] {
        for &(rep_tag, is_mir) in &[("Linear", false), ("Mirror", true)] {
            for &toward in &[1.0_f64, -1.0] {
                for &side in &[1.0_f64, -1.0] {
                    let mut d = Document::new();
                    let s = d.add_sketch(Plane::Xy);
                    if is_sq {
                        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
                    } else {
                        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
                    }
                    let body = d.extrude(s, 10.).unwrap();
                    let at = 25. * toward;
                    let r = if is_mir {
                        d.mirror_with_mode(body, Plane3::Yz, at / 2., true, true).unwrap()
                    } else {
                        d.pattern(body, PatternKind::Linear { axis: Axis::X, spacing: at, count: 2 }).unwrap()
                    };
                    let cs = d.add_sketch_placed(Plane::Xy, [0., 0., 9.], [0.; 3]).unwrap();
                    d.try_sketch_add(cs, Outline::Rect { center: [11. * side, 0.], size: [16., 12.] }).unwrap();
                    let cut = d.extrude_on_body(CombineMode::Cut, r, cs, 2.).unwrap().0;
                    let h = centre_pick(&mut eng, &mut d, cut, [-side, 0., 10.], [0., 0., 1.], 2., 2.).unwrap();
                    let made = eval_history(&mut eng, &d, cut, h);
                    if is_mir {
                        assert!(d.set_mirror(r, Plane3::Yz, 8.5 * toward / 2., true));
                    } else {
                        assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 8.5 * toward, count: 2 }));
                    }
                    let edited = eval_history(&mut eng, &d, cut, h);
                    println!(
                        "I5\t{seed_tag}\t{rep_tag}\ttoward={toward:+}\tCap(side={side:+})\thand=({:.6},0.000000,9.000000)\tMADE:{made}\tEDIT:{edited}",
                        -side
                    );
                }
                if !is_sq {
                    for &whole in &[true, false] {
                        let mut d = Document::new();
                        let s = d.add_sketch(Plane::Xy);
                        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
                        let body = d.extrude(s, 10.).unwrap();
                        let at = 25. * toward;
                        let r = if is_mir {
                            d.mirror_with_mode(body, Plane3::Yz, at / 2., true, true).unwrap()
                        } else {
                            d.pattern(body, PatternKind::Linear { axis: Axis::X, spacing: at, count: 2 }).unwrap()
                        };
                        let (centre, size) = if whole {
                            ([0., 0.], [12., 12.])
                        } else {
                            ([toward * (3.2 - 4.6), 0.], [9.2, 12.])
                        };
                        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., -1.], [0.; 3]).unwrap();
                        d.try_sketch_add(cs, Outline::Rect { center: centre, size }).unwrap();
                        let cut = d.extrude_on_body(CombineMode::Cut, r, cs, 3.).unwrap().0;
                        let h = radial_pick(&mut eng, &mut d, cut, [-5. * toward, 0., 6.], [-toward, 0., 0.], 5., false, 2., 3.).unwrap();
                        let made = eval_history(&mut eng, &d, cut, h);
                        if is_mir {
                            assert!(d.set_mirror(r, Plane3::Yz, 6.0 * toward / 2., true));
                        } else {
                            assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 6.0 * toward, count: 2 }));
                        }
                        let edited = eval_history(&mut eng, &d, cut, h);
                        let hz = if whole { 7.0 } else { 5.0 };
                        println!(
                            "I5\t{seed_tag}\t{rep_tag}\ttoward={toward:+}\tRadial(whole={whole})\thand=({:.6},0.000000,{hz:.6})\tMADE:{made}\tEDIT:{edited}",
                            -OUT * toward
                        );
                    }
                }
            }
        }
    }

    // =========================================================================
    // ITEM 6: apart.rs row (10x6 rect turned -30°, Linear X 10/cos30 + gap)
    // =========================================================================
    println!("## ITEM6_APART_JOINED_INSIDE");
    for &(glabel, gap) in &[
        ("1e-12", 1e-12_f64),
        ("1e-10", 1e-10),
        ("1e-8", 1e-8),
        ("2e-8", 2e-8),
        ("1e-7", 1e-7),
        ("1e-6", 1e-6),
        ("1e-5", 1e-5),
    ] {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], [0., 0., -30.]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 6.] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let spacing = 10. / (PI / 6.).cos() + gap;
        let r = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing, count: 3 }).unwrap();
        let (sin, cos) = (-PI / 6.).sin_cos();
        match centre_pick(&mut eng, &mut d, r, [5. * cos, 5. * sin, 5.], [cos, sin, 0.], 2., 2.) {
            Ok(h) => println!("I6\tgap={glabel}\t{}", eval_history(&mut eng, &d, r, h)),
            Err(e) => println!("I6\tgap={glabel}\tMAKE_ERR\t{}", e.replace('\n', " ")),
        }
    }

    // =========================================================================
    // ITEM 7: The allowance 64 * eps * (1 + max_coord) at:
    //   origin (~10), 1_000, 1_000_000, and 1/1000 size!
    // Use two cylinders (Linear X count=2) with a later Cut by a circle of 5.2*scale
    // (like law 8 test!) so seed_face_whole is FALSE and outlines-apart allowance decides!
    // =========================================================================
    println!("## ITEM7_ALLOWANCE");
    let eps64 = 64.0 * f64::EPSILON;
    // (tag, x_origin, radius, height, cut_z, hole_from, hole_d, hole_depth)
    let scales: &[(&str, f64, f64, f64, f64, f64, f64, f64)] = &[
        ("origin_10", 0.0, 5.0, 10.0, 2.0, 3.0, 2.0, 3.0),
        ("at_1000", 1_000.0, 5.0, 10.0, 2.0, 3.0, 2.0, 3.0),
        ("at_1000000", 1_000_000.0, 5.0, 10.0, 2.0, 3.0, 2.0, 3.0),
        ("size_1e-3", 0.0, 0.005, 0.01, 0.002, 0.003, 0.002, 0.003),
        ("size_1e-2", 0.0, 0.05, 0.1, 0.02, 0.03, 0.02, 0.03),
    ];
    for &(stag, x0, rad, h_cyl, cut_z, h_from, hd, hdepth) in scales {
        // Two copies: copy 0 at x0, copy 1 at x0 + 2*rad + gap.
        // Max coord of copy 1 in plane is ~ (x0 + 3*rad).
        let max_c = (x0 + 3.0 * rad).abs().max(rad);
        let tol = eps64 * (1.0 + max_c);
        for &(mlabel, mult) in &[
            ("0x", 0.0_f64),
            ("0.5x", 0.5),
            ("0.9x", 0.9),
            ("1.1x", 1.1),
            ("2x", 2.0),
            ("10x", 10.0),
            ("1000x", 1000.0),
        ] {
            let gap = tol * mult;
            let spacing = 2.0 * rad + gap;
            let mut d = Document::new();
            let s = d.add_sketch_placed(Plane::Xy, [x0, 0., 0.], [0.; 3]).unwrap();
            d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: rad }).unwrap();
            let seed = d.extrude(s, h_cyl).unwrap();
            let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing, count: 2 }).unwrap();
            // Later Cut by circle of radius 1.04*rad under copy 0 only (does not cover box, so crossing copy refuses!)
            let cs = d.add_sketch_placed(Plane::Xy, [x0, 0., -0.5 * cut_z], [0.; 3]).unwrap();
            d.try_sketch_add(cs, Outline::Circle { center: [0.; 2], radius: rad * 1.04 }).unwrap();
            let cut = d.extrude_on_body(CombineMode::Cut, pat, cs, 1.5 * cut_z).unwrap().0;
            let pick_z = cut_z + h_from;
            let res = radial_pick(&mut eng, &mut d, cut, [x0 - rad, 0., pick_z], [-1., 0., 0.], h_from, false, hd, hdepth)
                .map(|h| eval_build(&mut eng, &d, cut, h))
                .unwrap_or_else(|e| format!("MAKE_ERR\t{}", e.replace('\n', " ")));
            println!("I7_cyl\t{stag}\ttol={tol:.3e}\tmult={mlabel}\tgap={gap:.3e}\t{res}");
        }
    }

    // Also Item 7 with SQUARES (Linear X) at origin, 1000, 1_000_000, size_1e-3 (flat top cap + later Cut on -X)!
    for &(stag, x0, side, h_box) in &[
        ("origin_10", 0.0_f64, 10.0_f64, 10.0_f64),
        ("at_1000", 1_000.0, 10.0, 10.0),
        ("at_1000000", 1_000_000.0, 10.0, 10.0),
        ("size_1e-3", 0.0, 0.01, 0.01),
    ] {
        let max_c = (x0 + 1.5 * side).abs().max(0.5 * side);
        let tol = eps64 * (1.0 + max_c);
        for &(mlabel, mult) in &[("0.5x", 0.5_f64), ("2x", 2.0), ("100x", 100.0)] {
            let gap = tol * mult;
            let mut d = Document::new();
            let s = d.add_sketch_placed(Plane::Xy, [x0, 0., 0.], [0.; 3]).unwrap();
            d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [side; 2] }).unwrap();
            let seed = d.extrude(s, h_box).unwrap();
            let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: side + gap, count: 2 }).unwrap();
            // Partial Cut on -X edge of copy 0: x in [x0 - 0.6*side, x0 - 0.3*side] (top cap becomes [-0.3*side, +0.5*side] -> mid = x0 + 0.1*side)
            let cs = d.add_sketch_placed(Plane::Xy, [x0, 0., 0.8 * h_box], [0.; 3]).unwrap();
            d.try_sketch_add(cs, Outline::Rect { center: [-0.45 * side, 0.], size: [0.3 * side, 1.2 * side] }).unwrap();
            let cut = d.extrude_on_body(CombineMode::Cut, pat, cs, 0.4 * h_box).unwrap().0;
            let res = centre_pick(&mut eng, &mut d, cut, [x0 + 0.1 * side, 0., h_box], [0., 0., 1.], 0.2 * side, 0.2 * h_box)
                .map(|h| eval_build(&mut eng, &d, cut, h))
                .unwrap_or_else(|e| format!("MAKE_ERR\t{}", e.replace('\n', " ")));
            println!("I7_sq\t{stag}\ttol={tol:.3e}\tmult={mlabel}\tgap={gap:.3e}\t{res}");
        }
    }

    // =========================================================================
    // Quick check of Suspect B (partial stock BEFORE repeat, NO wrap_body!)
    // Use from_end = 7.0 (z = 15.0, clear of ledge at z = 17.5!) AND debug why 5.0 missed.
    // =========================================================================
    println!("## SUSPECT_B_NO_WRAP_CHECK");
    {
        let mut d = Document::new();
        let fs = d.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3]).unwrap();
        d.try_sketch_add(fs, Outline::Rect { center: [-6., 0.], size: [14., 12.] }).unwrap();
        let foot = d.extrude(fs, 2.).unwrap();
        let ws = d.add_sketch(Plane::Xy);
        d.try_sketch_add(ws, Outline::Rect { center: [-11., 0.], size: [2., 12.] }).unwrap();
        let wall = d.extrude_on_body(CombineMode::Union, foot, ws, 27.).unwrap().0;
        let ls = d.add_sketch_placed(Plane::Xy, [0., 0., 17.5], [0.; 3]).unwrap();
        d.try_sketch_add(ls, Outline::Rect { center: [-3.4, 0.], size: [13.2, 12.] }).unwrap();
        let stock = d.extrude_on_body(CombineMode::Union, wall, ls, 7.5).unwrap().0;
        let cs = d.add_sketch(Plane::Xy);
        d.try_sketch_add(cs, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude_on_body(CombineMode::Union, stock, cs, 10.).unwrap().0;
        let pz = d.pattern(cyl, PatternKind::Linear { axis: Axis::Z, spacing: 12., count: 2 }).unwrap();
        if d.item(pz).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(pz, false)); }
        let px = d.pattern(pz, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        if d.item(px).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(px, false)); }
        match radial_pick(&mut eng, &mut d, px, [-5., 0., 15.], [-1., 0., 0.], 7., true, 2., 3.) {
            Ok(h) => {
                println!("S_B_linZ_fe7:before(hand z=15)\t{}", eval_history(&mut eng, &d, px, h));
                assert!(d.set_pattern(pz, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 }));
                assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                println!("S_B_linZ_fe7:after(hand z=13 or FAIL, jump=10.5)\t{}", eval_history(&mut eng, &d, px, h));
            }
            Err(e) => println!("S_B_linZ_fe7:before\tMAKE_ERR\t{e}"),
        }
    }
}
