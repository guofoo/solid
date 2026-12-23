//! Review DR Item 6: what held before still holds + Hole made before repeat.
//! Uses MeshEngine::build_within(120s).
use solid_engine::{FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, P3};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{path::Path, sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(120);

fn build(eng: &mut MeshEngine, d: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    let s = d.tagged_solid_of(id).ok_or_else(|| format!("no solid {id}"))?;
    eng.build_within(&s, CPU).map_err(|e| e.message)
}

fn measure(eng: &mut MeshEngine, d: &Document, body: ItemId, feat: ItemId) -> Result<(f64, f64, P3, bool), String> {
    let b = build(eng, d, body)?;
    let a = build(eng, d, feat)?;
    let dv = a.volume - b.volume;
    let at = [0, 1, 2].map(|i| (a.volume * a.centre[i] - b.volume * b.centre[i]) / dv);
    Ok((a.volume, dv, at, a.exact))
}

fn report(tag: &str, res: Result<(f64, f64, P3, bool), String>) {
    match res {
        Ok((vol, dv, at, exact)) => println!("{tag}\tOK\tvol={vol:.6}\tdv={dv:.6}\tat=({:.6},{:.6},{:.6})\texact={exact}", at[0], at[1], at[2]),
        Err(e) => println!("{tag}\tFAIL\t-\t-\t-\t{}", e.replace('\n', " ")),
    }
}

fn rect(d: &mut Document, z: f64, center: [f64; 2], size: [f64; 2]) -> ItemId {
    let s = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
    d.try_sketch_add(s, Outline::Rect { center, size }).unwrap();
    s
}

fn centre_hole(eng: &mut MeshEngine, d: &mut Document, body: ItemId, pt: P3) -> ItemId {
    let m = build(eng, d, body).unwrap();
    let f = m.face_at(pt, [0., 0., 1.]).unwrap() as usize;
    let fname = m.face_name(f).unwrap();
    let (at, name) = m.anchored_hole_entry(fname, FacePick { point: pt, normal: [0., 0., 1.] }).unwrap();
    let h = d.hole(body, 2., Some(2.), at).unwrap();
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let (at, cname) = HolePlacement::new(&m, id, at, Some(&name)).unwrap().centred().unwrap();
    d.set_hole_pick(h, at);
    d.set_pick_names(h, vec![Some(cname)]);
    h
}

fn radial_hole(eng: &mut MeshEngine, d: &mut Document, body: ItemId, z: f64, from: f64, upper: bool, depth: Option<f64>) -> ItemId {
    let m = build(eng, d, body).unwrap();
    let pt = [5., 0., z];
    let n = [1., 0., 0.];
    let f = m.face_at(pt, n).unwrap();
    let mut pick = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: pt, normal: n }).unwrap().unwrap();
    pick.location.upper = upper;
    pick.location.from_end = from;
    let h = d.hole_on_cylinder(body, pick, 2.).unwrap();
    if depth.is_some() {
        assert!(d.set_hole(h, 2., depth));
    }
    h
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    let win_dir = Path::new("/private/tmp/claude-501/s/283008210176/scratchpad/opus/mirrorfuse1-r5/dr/win6");
    let main_dir = Path::new("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr/win");
    std::fs::create_dir_all(win_dir).unwrap();
    let mut eng = MeshEngine::new();
    println!("# item6 mode={mode}");

    // 1. Stock wall under a boss (Centre at (-18, -5, 19))
    {
        let mut d = Document::new();
        let s = rect(&mut d, 0., [0.; 2], [100.; 2]);
        let base = d.extrude(s, 10.).unwrap();
        let ws = rect(&mut d, 10., [-35.5, 0.], [29., 100.]);
        let stock = d.extrude_on_body(CombineMode::Union, base, ws, 20.).unwrap().0;
        let bs = rect(&mut d, 10., [-20., -15.], [10.; 2]);
        let boss = d.extrude_on_body(CombineMode::Union, stock, bs, 10.).unwrap().0;
        let pat = |sp| PatternKind::Linear { axis: Axis::Y, count: 2, spacing: sp };
        let r = d.pattern(boss, pat(20.)).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let h = centre_hole(&mut eng, &mut d, r, [-18., 5., 20.]);
        report("6_1_stock_wall:made", measure(&mut eng, &d, r, h));
        assert!(d.set_pattern(r, pat(10.)));
        report("6_1_stock_wall:joined(exp -18,-5,19)", measure(&mut eng, &d, r, h));
        let re = Document::from_json(&d.to_json()).unwrap();
        report("6_1_stock_wall:reopen", measure(&mut eng, &re, r, h));
        assert!(d.undo());
        assert!(d.redo());
        report("6_1_stock_wall:undo_redo", measure(&mut eng, &d, r, h));
    }

    // 2. Cut after the pattern on the original cylinder (z = 6)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude(s, 10.).unwrap();
        let pat = |sp| PatternKind::Linear { axis: Axis::Z, count: 2, spacing: sp };
        let r = d.pattern(cyl, pat(20.)).unwrap();
        let cs = rect(&mut d, 0., [0.; 2], [20.; 2]);
        let body = d.extrude_on_body(CombineMode::Cut, r, cs, 3.).unwrap().0;
        let h = radial_hole(&mut eng, &mut d, body, 6., 3., false, None);
        report("6_2_cut_after_pat_cyl:made", measure(&mut eng, &d, body, h));
        assert!(d.set_pattern(r, pat(10.)));
        report("6_2_cut_after_pat_cyl:joined(exp z=6)", measure(&mut eng, &d, body, h));
        let re = Document::from_json(&d.to_json()).unwrap();
        report("6_2_cut_after_pat_cyl:reopen", measure(&mut eng, &re, body, h));
    }

    // 3. Mirror's copy cut 2 mm (z = 14)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude(s, 10.).unwrap();
        let r = d.mirror_with_mode(cyl, Plane3::Xy, 10., false, true).unwrap();
        let cs = rect(&mut d, 18., [0.; 2], [20.; 2]);
        let body = d.extrude_on_body(CombineMode::Cut, r, cs, 5.).unwrap().0;
        let h = radial_hole(&mut eng, &mut d, body, 14., 4., false, None);
        report("6_3_mirror_cut2mm:made", measure(&mut eng, &d, body, h));
        assert!(d.set_mirror(r, Plane3::Xy, 10., true));
        report("6_3_mirror_cut2mm:joined(exp z=14)", measure(&mut eng, &d, body, h));
        let re = Document::from_json(&d.to_json()).unwrap();
        report("6_3_mirror_cut2mm:reopen", measure(&mut eng, &re, body, h));
    }

    // 4. Three bosses whose spacing goes 15, 12, 10 (centred Hole on last boss at x = 0)
    // Also save at spacing 15 for Item 7 windows!
    {
        let mut d = Document::new();
        let s = rect(&mut d, 0., [0.; 2], [100.; 2]);
        let base = d.extrude(s, 10.).unwrap();
        let bs = rect(&mut d, 10., [-20., -15.], [10.; 2]);
        let boss = d.extrude_on_body(CombineMode::Union, base, bs, 10.).unwrap().0;
        let pat = |sp| PatternKind::Linear { axis: Axis::X, count: 3, spacing: sp };
        let r = d.pattern(boss, pat(15.)).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let h = centre_hole(&mut eng, &mut d, r, [10., -15., 20.]);
        std::fs::write(win_dir.join(format!("three-bosses-{mode}-sp15.solid.unchecked")), d.to_json()).unwrap();
        report("6_4_three_bosses:sp15(exp 10,-15,19)", measure(&mut eng, &d, r, h));
        assert!(d.set_pattern(r, pat(12.)));
        report("6_4_three_bosses:sp12(exp 4,-15,19)", measure(&mut eng, &d, r, h));
        assert!(d.set_pattern(r, pat(10.)));
        report("6_4_three_bosses:sp10(exp 0,-15,19)", measure(&mut eng, &d, r, h));
        let re = Document::from_json(&d.to_json()).unwrap();
        report("6_4_three_bosses:sp10_reopen", measure(&mut eng, &re, r, h));
    }

    // 5. Hole made BEFORE the repeat: Radial Hole 3 mm from upper end of 10 mm cyl,
    //    second cylinder joined end to end by Pattern: z=7 on trial, z=17 on main;
    //    main's saved file with Hole at 17 opened on trial!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let h = radial_hole(&mut eng, &mut d, seed, 7., 3., true, Some(3.));
        let kind = |sp| PatternKind::Linear { axis: Axis::Z, spacing: sp, count: 2 };
        let p = d.wrap_body(seed, |d| d.pattern(seed, kind(20.))).expect("wrap_body");
        report("6_5_before_repeat:sp20(exp z=7)", measure(&mut eng, &d, p, h));
        assert!(d.set_pattern(p, kind(10.)));
        report("6_5_before_repeat:sp10(trial z=7, main z=17)", measure(&mut eng, &d, p, h));
        let path = win_dir.join(format!("before-repeat-{mode}-sp10.solid.unchecked"));
        std::fs::write(&path, d.to_json()).unwrap();
        let re = Document::from_json(&d.to_json()).unwrap();
        report("6_5_before_repeat:reopen", measure(&mut eng, &re, p, h));
    }

    if mode == "trial" || mode == "r6" {
        let main_path = main_dir.join("before-repeat-main-sp10.solid.unchecked");
        if main_path.exists() {
            let doc = Document::from_json(&std::fs::read_to_string(&main_path).unwrap()).unwrap();
            // Find Pattern and Hole ids
            let pat_id = doc.items().iter().find(|i| i.name.starts_with("Linear Pattern")).unwrap().id;
            let hole_id = doc.items().iter().find(|i| i.name.starts_with("Hole")).unwrap().id;
            report("6_5_open_main_file_on_trial(exp z=7)", measure(&mut eng, &doc, pat_id, hole_id));
        }
    }
}
