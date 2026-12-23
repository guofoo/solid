//! Review DR Item 1: replay finding 1 and test tight rings and 45-degree rows.
//! Single-threaded (<= 4 threads), exact builds asked with build_within(120s).
use solid_engine::{Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Segment, P3};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{f64::consts::PI, path::Path, sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(120);
const RADIAL_VOL: f64 = 9.345840;
const RADIAL_OUT: f64 = 3.487543;

fn build_exact(eng: &mut MeshEngine, doc: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    let solid = doc.tagged_solid_of(id).ok_or_else(|| format!("no solid for {id}"))?;
    eng.build_within(&solid, CPU).map_err(|e| e.message)
}

fn measure_hole(eng: &mut MeshEngine, doc: &Document, body: ItemId, hole: ItemId) -> Result<(f64, f64, P3, bool), String> {
    let b = build_exact(eng, doc, body)?;
    let a = build_exact(eng, doc, hole)?;
    let dv = a.volume - b.volume;
    let at = [0, 1, 2].map(|i| (a.volume * a.centre[i] - b.volume * b.centre[i]) / dv);
    Ok((a.volume, dv, at, a.exact))
}

fn circle_sketch(d: &mut Document, at: [f64; 2], rot_z: f64) -> ItemId {
    let s = d.add_sketch_placed(Plane::Xy, [at[0], at[1], 0.], [0., 0., rot_z]).unwrap();
    d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
    s
}

fn plate(d: &mut Document, size: f64) -> ItemId {
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [size; 2] }).unwrap();
    d.extrude(s, 4.).unwrap()
}

fn plate_45(d: &mut Document) -> ItemId {
    // 100x100 square turned 45 degrees so one side runs along (+1/sqrt2, +1/sqrt2, 0).
    let s = d.add_sketch_placed(Plane::Xy, [25., 25., 0.], [0., 0., 45.]).unwrap();
    d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [120.; 2] }).unwrap();
    d.extrude(s, 4.).unwrap()
}

fn radial_on(eng: &mut MeshEngine, d: &mut Document, body: ItemId, centre: [f64; 2], outward: [f64; 2], z: f64, from: f64) -> Result<ItemId, String> {
    let m = build_exact(eng, d, body)?;
    let normal = [outward[0], outward[1], 0.];
    let point = [centre[0] + 5. * outward[0], centre[1] + 5. * outward[1], z];
    let face = m.face_at(point, normal).ok_or_else(|| format!("no face at {point:?}"))?;
    let mut pick = m
        .cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point, normal })
        .map_err(|e| e.message)?
        .ok_or_else(|| "cylinder_hole_pick returned None".to_string())?;
    pick.location.upper = false;
    pick.location.from_end = from;
    let h = d.hole_on_cylinder(body, pick, 2.).ok_or_else(|| "hole_on_cylinder None".to_string())?;
    assert!(d.set_hole(h, 2., Some(3.)));
    Ok(h)
}

fn check_case(
    eng: &mut MeshEngine,
    label: &str,
    d: &mut Document,
    body: ItemId,
    hole_res: Result<ItemId, String>,
    expected_at: P3,
    save_path: Option<&Path>,
) {
    let hole = match hole_res {
        Ok(h) => h,
        Err(e) => {
            println!("{label}\tMAKE_ERR\t-\t-\t-\t{e}");
            return;
        }
    };
    if let Some(p) = save_path {
        std::fs::write(p, d.to_json()).unwrap();
    }
    let check_state = |eng: &mut MeshEngine, doc: &Document, state: &str| {
        match measure_hole(eng, doc, body, hole) {
            Ok((vol, dv, at, exact)) => {
                let err = (0..3).map(|i| (at[i] - expected_at[i]).abs()).fold(0., f64::max);
                let dv_err = (dv + RADIAL_VOL).abs();
                let ok = exact && err < 1e-3 && dv_err < 1e-3;
                println!(
                    "{label}:{state}\t{}\t{vol:.6}\t{dv:.6}\t({:.6},{:.6},{:.6})\terr={err:.2e} dv_err={dv_err:.2e} exact={exact}",
                    if ok { "AT" } else { "OFF" },
                    at[0], at[1], at[2]
                );
            }
            Err(e) => {
                println!("{label}:{state}\tFAIL\t-\t-\t-\t{e}");
            }
        }
    };
    check_state(eng, d, "made");
    let text = d.to_json();
    let reopened = Document::from_json(&text).unwrap();
    check_state(eng, &reopened, "reopen");
    assert!(d.undo());
    assert!(d.redo());
    check_state(eng, d, "undo_redo");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("trial");
    let out_dir = Path::new("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr/win");
    std::fs::create_dir_all(out_dir).unwrap();
    let mut eng = MeshEngine::new();

    println!("# item1 mode={mode}");

    // 1a. Six cylinders R=12, gap=2 (free & plate), copy 2 (60 deg) and original (0 deg)
    for (slot, stock) in [(2u32, false), (0, false), (2, true), (0, true)] {
        let mut d = Document::new();
        let s = circle_sketch(&mut d, [12., 0.], 0.);
        let seed = if stock {
            let p = plate(&mut d, 80.);
            d.extrude_on_body(CombineMode::Union, p, s, 10.).unwrap().0
        } else {
            d.extrude(s, 10.).unwrap()
        };
        let r = d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        if stock && d.item(r).unwrap().kind.whole_body() == Some(true) {
            assert!(d.set_whole_body(r, false));
        }
        if !stock && slot == 0 && mode == "trial" {
            std::fs::write(out_dir.join("six.solid.unchecked"), d.to_json()).unwrap();
        }
        let a = (PI / 3.) * f64::from(slot);
        let (z, from) = if stock { (7., 3.) } else { (5., 5.) };
        let h = radial_on(&mut eng, &mut d, r, [12. * a.cos(), 12. * a.sin()], [a.cos(), a.sin()], z, from);
        let out = 12. + RADIAL_OUT;
        let expected = [out * a.cos(), out * a.sin(), z];
        let save = if mode == "main" && !stock {
            Some(out_dir.join(if slot == 2 { "main-six-copy2.solid.unchecked" } else { "main-six-orig.solid.unchecked" }))
        } else {
            None
        };
        check_case(
            &mut eng,
            &format!("six_c{slot}_{}", if stock { "plate" } else { "free" }),
            &mut d,
            r,
            h,
            expected,
            save.as_deref(),
        );
    }

    // 1b. Open main's saved six-cylinder files on trial (or main)
    if mode == "trial" {
        for (tag, fname, slot) in [
            ("open_main_six_c2", "main-six-copy2.solid.unchecked", 2u32),
            ("open_main_six_c0", "main-six-orig.solid.unchecked", 0u32),
        ] {
            let path = out_dir.join(fname);
            if path.exists() {
                let text = std::fs::read_to_string(&path).unwrap();
                let doc = Document::from_json(&text).unwrap();
                // Pattern is item 3, Hole is item 4
                let a = (PI / 3.) * f64::from(slot);
                let out = 12. + RADIAL_OUT;
                let expected = [out * a.cos(), out * a.sin(), 5.];
                match measure_hole(&mut eng, &doc, 3, 4) {
                    Ok((vol, dv, at, exact)) => {
                        let err = (0..3).map(|i| (at[i] - expected[i]).abs()).fold(0., f64::max);
                        println!("{tag}\t{}\t{vol:.6}\t{dv:.6}\t({:.6},{:.6},{:.6})\terr={err:.2e} exact={exact}",
                            if exact && err < 1e-3 { "AT" } else { "OFF" }, at[0], at[1], at[2]);
                    }
                    Err(e) => println!("{tag}\tFAIL\t-\t-\t-\t{e}"),
                }
            }
        }
    }

    // 1c. Eight pins on a circle, gaps 2, 0.5, 0.1 mm, free and in plate
    for stock in [false, true] {
        for gap in [2.0_f64, 0.5, 0.1] {
            let rad = (10. + gap) / (2. * (PI / 8.).sin());
            for slot in [0u32, 1, 7] {
                let mut d = Document::new();
                let s = circle_sketch(&mut d, [rad, 0.], 0.);
                let seed = if stock {
                    let p = plate(&mut d, 100.);
                    d.extrude_on_body(CombineMode::Union, p, s, 10.).unwrap().0
                } else {
                    d.extrude(s, 10.).unwrap()
                };
                let r = d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 8 }).unwrap();
                if stock && d.item(r).unwrap().kind.whole_body() == Some(true) {
                    assert!(d.set_whole_body(r, false));
                }
                let a = (PI / 4.) * f64::from(slot);
                let (z, from) = if stock { (7., 3.) } else { (5., 5.) };
                let h = radial_on(&mut eng, &mut d, r, [rad * a.cos(), rad * a.sin()], [a.cos(), a.sin()], z, from);
                let out = rad + RADIAL_OUT;
                let expected = [out * a.cos(), out * a.sin(), z];
                check_case(
                    &mut eng,
                    &format!("eight_g{gap}_c{slot}_{}", if stock { "plate" } else { "free" }),
                    &mut d,
                    r,
                    h,
                    expected,
                    None,
                );
            }
        }
    }

    // 1d. Row of 4 pins along a line at 45 degrees, gaps 2, 0.5, 0.1 mm
    // Free (sketch rotated 45 deg, Linear along X so boxes are at 45 deg to spacing)
    // and in a 45-degree plate using LinearEdge along the 45-degree edge.
    let s2 = std::f64::consts::FRAC_1_SQRT_2;
    for gap in [2.0_f64, 0.5, 0.1] {
        let sp = 10. + gap;
        // Free: sketch rotated 45 deg, Linear X
        for slot in [0u32, 3] {
            let mut d = Document::new();
            let s = circle_sketch(&mut d, [0., 0.], 45.);
            let seed = d.extrude(s, 10.).unwrap();
            let r = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: sp, count: 4 }).unwrap();
            let cx = sp * f64::from(slot);
            let h = radial_on(&mut eng, &mut d, r, [cx, 0.], [0., 1.], 5., 5.);
            check_case(
                &mut eng,
                &format!("row45_free_g{gap}_c{slot}"),
                &mut d,
                r,
                h,
                [cx, RADIAL_OUT, 5.],
                None,
            );
        }
        // In plate along genuine 45 deg edge using pattern_on_edge
        for slot in [0u32, 3] {
            let mut d = Document::new();
            let p = plate_45(&mut d);
            let s = circle_sketch(&mut d, [0., 0.], 0.);
            let seed = d.extrude_on_body(CombineMode::Union, p, s, 10.).unwrap().0;
            let pm = build_exact(&mut eng, &d, seed).unwrap();
            // Pick the 45-degree edge on the top of the rotated plate (local y = -60, z = 4)
            let edge_pt = [25. + 60. * s2, 25. - 60. * s2, 4.];
            let eid = pm.edge_at(edge_pt).expect("45 deg plate edge") as usize;
            let [ea, eb] = pm.straight_edge(eid).expect("straight edge pts");
            let sign = if eb[0] - ea[0] > 0. { 1. } else { -1. };
            let edge = pm.straight_edge_name(eid).expect("straight edge name");
            let r = d.pattern_on_edge(seed, sign * sp, 4, edge).unwrap();
            if d.item(r).unwrap().kind.whole_body() == Some(true) {
                assert!(d.set_whole_body(r, false));
            }
            let cx = sp * s2 * f64::from(slot);
            let cy = sp * s2 * f64::from(slot);
            // Drill perpendicular to the 45-deg row: outward (-s2, s2)
            let h = radial_on(&mut eng, &mut d, r, [cx, cy], [-s2, s2], 7., 3.);
            check_case(
                &mut eng,
                &format!("row45_plate_g{gap}_c{slot}"),
                &mut d,
                r,
                h,
                [cx - RADIAL_OUT * s2, cy + RADIAL_OUT * s2, 7.],
                None,
            );
        }
    }
    let _ = Segment::Line { to: [0.; 2] };
}
