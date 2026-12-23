//! Review DR Read 2 — Item 9 (file cross-opening + zero-byte resave),
//! Item 11 (three changelog sentences), and Suspect B pure-stock bottom-step check.
use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, P3,
};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{fs, sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(120);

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

fn radial_pick(
    eng: &mut MeshEngine,
    d: &mut Document,
    body: ItemId,
    pt: P3,
    n: P3,
    from_end: f64,
    upper: bool,
) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?}"))?;
    let mut pick = m
        .cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: pt, normal: n })
        .map_err(|e| e.message)?
        .ok_or_else(|| "cylinder_hole_pick None".to_string())?;
    pick.location.upper = upper;
    pick.location.from_end = from_end;
    let h = d.hole_on_cylinder(body, pick, 2.).ok_or_else(|| "hole_on_cylinder None".to_string())?;
    assert!(d.set_hole(h, 2., Some(3.)));
    Ok(h)
}

fn centre_pick(eng: &mut MeshEngine, d: &mut Document, body: ItemId, pt: P3, n: P3) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?}"))? as usize;
    let fname = m.face_name(f).ok_or_else(|| "no face_name".to_string())?;
    let (at, name) = m.anchored_hole_entry(fname, FacePick { point: pt, normal: n }).ok_or_else(|| "anchored None".to_string())?;
    let h = d.hole(body, 2., Some(2.), at).ok_or_else(|| "hole None".to_string())?;
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let (at, cname) = HolePlacement::new(&m, id, at, Some(&name))
        .ok_or_else(|| "HolePlacement None".to_string())?
        .centred()
        .map_err(|e| e.message)?;
    d.set_hole_pick(h, at);
    d.set_pick_names(h, vec![Some(cname)]);
    Ok(h)
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    let mut eng = MeshEngine::new();
    println!("# r2_item9_11 mode={mode}");

    // =========================================================================
    // ITEM 9: Cross-open saved finding files (main -> trial and trial -> main)
    //         and check saving again changes zero bytes!
    // =========================================================================
    println!("## ITEM9_FILES");
    let fdir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr/r2/files";
    for fname in [
        "finding1-main.solid.unchecked",
        "finding1-trial.solid.unchecked",
        "finding2-main.solid.unchecked",
        "finding2-trial.solid.unchecked",
        "finding3-main.solid.unchecked",
        "finding3-trial.solid.unchecked",
    ] {
        let path = format!("{fdir}/{fname}");
        let raw = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                println!("I9\t{fname}\tREAD_ERR\t{e}");
                continue;
            }
        };
        let d = Document::from_json(&raw).expect("from_json");
        let resaved = d.to_json();
        let bytes_diff = raw.as_bytes() != resaved.as_bytes();
        // Find the Hole item (last item) and its parent body!
        let mut hole_id = None;
        let mut body_id = None;
        for item in d.items() {
            if let solid_model::Kind::Hole { source, .. } = &item.kind {
                hole_id = Some(item.id);
                body_id = Some(*source);
            }
        }
        let res = match (body_id, hole_id) {
            (Some(b), Some(h)) => eval_history(&mut eng, &d, b, h),
            _ => "NO_HOLE\t-".to_string(),
        };
        println!("I9\t{fname}\tlen={}\tresave_diff={bytes_diff}\t{res}", raw.len());
    }

    // =========================================================================
    // ITEM 11: Three changelog sentences
    // =========================================================================
    println!("## ITEM11_CHANGELOG");
    // Sentence 1a: Hole made BEFORE repeat (10 mm cyl, Radial Hole 3 mm from upper end -> z=7;
    // then Pattern Linear Z spacing 10 joins 2nd cyl end to end!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude(s, 10.).unwrap();
        let h = radial_pick(&mut eng, &mut d, cyl, [-5., 0., 7.], [-1., 0., 0.], 3., true).unwrap();
        println!("I11_S1a_before_pat\t{}", eval_history(&mut eng, &d, cyl, h));
        // Insert Linear Z spacing 10 around cyl (so Hole is now on the patterned body, pick made BEFORE repeat!)
        let pz = d.wrap_body(cyl, |d| d.pattern(cyl, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 })).unwrap();
        println!("I11_S1a_after_linZ(hand z=7, main=17)\t{}", eval_history(&mut eng, &d, pz, h));
    }
    // Sentence 1b: Hole made BEFORE repeat (with partial later Cut + crossing copy -> should fail in main's words!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude(s, 10.).unwrap();
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., -1.], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [-1.4, 0.], size: [9.2, 12.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, cyl, cs, 3.5).unwrap().0;
        let h = radial_pick(&mut eng, &mut d, cut, [-5., 0., 5.], [-1., 0., 0.], 5., false).unwrap();
        println!("I11_S1b_before_pat(hand z=5)\t{}", eval_history(&mut eng, &d, cut, h));
        let px = d.wrap_body(cyl, |d| d.pattern(cyl, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 })).unwrap();
        let _ = px;
        println!("I11_S1b_after_cross(hand z=5 or FAIL, jump=7.5)\t{}", eval_history(&mut eng, &d, cut, h));
    }
    // Sentence 2: Older file without a copy reference!
    // Build a document with a Hole on copy 0 (original) of a Pattern, save JSON, inspect/verify it has no copy ref
    // (or strip copy refs from a pick), and test both (a) whole face / apart, (b) crossing copy unaccounted!
    {
        // Case 2a: whole face (two cylinders 15 apart, Hole on original, strip copy ref if any)
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(cyl, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        let h = radial_pick(&mut eng, &mut d, pat, [-5., 0., 5.], [-1., 0., 0.], 5., false).unwrap();
        let json = d.to_json();
        // Strip `"copies":[...]` or `"copy":...` if present so it simulates an older file without copy reference
        let old_json = strip_copy_fields(&json);
        let d_old = Document::from_json(&old_json).unwrap();
        println!("I11_S2a_old_whole\tstripped={}\t{}", json != old_json, eval_history(&mut eng, &d_old, pat, h));

        // Case 2b: crossing copy leaving an end unaccounted for (partial Cut + crossing copy, older file w/o copy ref)
        let mut d2 = Document::new();
        let s2 = d2.add_sketch(Plane::Xy);
        d2.try_sketch_add(s2, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl2 = d2.extrude(s2, 10.).unwrap();
        let pat2 = d2.pattern(cyl2, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        let cs2 = d2.add_sketch_placed(Plane::Xy, [0., 0., -1.], [0.; 3]).unwrap();
        d2.try_sketch_add(cs2, Outline::Rect { center: [-1.4, 0.], size: [9.2, 12.] }).unwrap();
        let cut2 = d2.extrude_on_body(CombineMode::Cut, pat2, cs2, 3.5).unwrap().0;
        let h2 = radial_pick(&mut eng, &mut d2, cut2, [-5., 0., 5.], [-1., 0., 0.], 5., false).unwrap();
        assert!(d2.set_pattern(pat2, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
        let json2 = d2.to_json();
        let old_json2 = strip_copy_fields(&json2);
        let d2_old = Document::from_json(&old_json2).unwrap();
        println!("I11_S2b_old_unaccounted\tstripped={}\t{}", json2 != old_json2, eval_history(&mut eng, &d2_old, cut2, h2));

        // Case 2c: older file saved on COPY 2 (with copy ref stripped, leaving only seed face name!) —
        // when copy 1 & 2 are joined (spacing 10), what happens?
        let mut d3 = Document::new();
        let s3 = d3.add_sketch(Plane::Xy);
        d3.try_sketch_add(s3, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let b3 = d3.extrude(s3, 10.).unwrap();
        let p3 = d3.pattern(b3, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        let h3 = centre_pick(&mut eng, &mut d3, p3, [15., 0., 10.], [0., 0., 1.]).unwrap();
        let j3 = d3.to_json();
        let old_j3 = strip_copy_fields(&j3);
        let mut d3_old = Document::from_json(&old_j3).unwrap();
        println!("I11_S2c_old_c2_apart\tstripped={}\t{}", j3 != old_j3, eval_history(&mut eng, &d3_old, p3, h3));
        assert!(d3_old.set_pattern(p3, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        println!("I11_S2c_old_c2_joined\t{}", eval_history(&mut eng, &d3_old, p3, h3));
    }

    // =========================================================================
    // SUSPECT B (PURE partial stock step BEFORE repeat — NO wrap_body!)
    // Stock: step at x in [-6, 3.2], y in [-6, 6], z in [0, 2.5], plus wall x in [-10, -8], z in [0, 20]
    //        + top arm x in [-10, 0], z in [19, 20]? No, just connect seed at z in [10, 20] via bridge at z in [10, 11], x in [-10, -4.5]!
    // Seed cylinder: Ø10x10 at (0,0,10..20) unioned onto stock.
    // Mirror across XY at z = 10, keep: false -> true, whole_body = false -> copy lands at z in [0, 10]!
    // At z in [0, 2.5], x <= 3.2 is embedded in stock step, while x in [3.2, 5] reaches z = 0!
    // Linear X count = 2, spacing: 15 -> 6, whole_body = false.
    // =========================================================================
    println!("## SUSPECT_B_BOTTOM_STEP");
    {
        let mut d = Document::new();
        let st_s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(st_s, Outline::Rect { center: [-1.4, 0.], size: [9.2, 12.] }).unwrap();
        let step = d.extrude(st_s, 2.5).unwrap(); // x in [-6, 3.2], z in [0, 2.5]
        let ws = d.add_sketch(Plane::Xy);
        d.try_sketch_add(ws, Outline::Rect { center: [-9., 0.], size: [6., 12.] }).unwrap();
        let wall = d.extrude_on_body(CombineMode::Union, step, ws, 11.).unwrap().0; // x in [-12, -6], z in [0, 11]
        let arm_s = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(arm_s, Outline::Rect { center: [-6., 0.], size: [4., 4.] }).unwrap();
        let stock = d.extrude_on_body(CombineMode::Union, wall, arm_s, 1.).unwrap().0; // connects wall to cyl at z=10..11
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude_on_body(CombineMode::Union, stock, cs, 10.).unwrap().0; // z in [10, 20]
        let mir = d.mirror_with_mode(cyl, Plane3::Xy, 10., false, false).unwrap(); // copy at z in [0, 10]
        let px = d.pattern(mir, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        if d.item(px).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(px, false)); }
        // On mirrored copy z in [0, 10]: check pick0 at [-5, 0, 5]!
        let m = build(&mut eng, &d, px).unwrap();
        let f = m.face_at([-5., 0., 5.], [-1., 0., 0.]).unwrap();
        let pick0 = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: [-5., 0., 5.], normal: [-1., 0., 0.] }).unwrap().unwrap();
        println!("  S_B_bot pick0={:?}", pick0.location);
        // Set upper = false (in reflected frame, z=0 is upper=true! Check which end is z=0 by trying both!)
        for upper in [false, true] {
            let mut d2 = Document::from_json(&d.to_json()).unwrap();
            let mut pick = pick0.clone();
            pick.location.upper = upper;
            pick.location.from_end = 5.0;
            let h = d2.hole_on_cylinder(px, pick, 2.).unwrap();
            assert!(d2.set_hole(h, 2., Some(3.)));
            println!("S_B_bot_u{upper}:before\t{}", eval_history(&mut eng, &d2, px, h));
            assert!(d2.set_mirror(mir, Plane3::Xy, 10., true));
            assert!(d2.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
            println!("S_B_bot_u{upper}:after\t{}", eval_history(&mut eng, &d2, px, h));
        }
    }
}

fn strip_copy_fields(json: &str) -> String {
    // Strip `,{"item":N,"role":"instance K","arity":0}` / mirror parent entries and `,"fixed_to":[...]`
    // so the file has no copy reference (like an older version file).
    let mut out = json.to_string();
    for needle in [",\"fixed_to\":[", "\"fixed_to\":["] {
        while let Some(pos) = out.find(needle) {
            let start_b = pos + needle.len() - 1;
            let mut end = start_b;
            for (i, &b) in out.as_bytes()[start_b..].iter().enumerate() {
                if b == b']' { end = start_b + i + 1; break; }
            }
            if !needle.starts_with(',') && out.as_bytes().get(end) == Some(&b',') { end += 1; }
            out.replace_range(pos..end, "");
        }
    }
    // Remove `{"item":...,"role":"instance ...","arity":0}` and `mirror` parent entries
    let mut result = String::with_capacity(out.len());
    let mut i = 0;
    let bytes = out.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b',' && i + 1 < bytes.len() && bytes[i + 1] == b'{' {
            if let Some(close) = out[i + 1..].find('}') {
                let obj = &out[i + 1..i + 1 + close + 1];
                if obj.contains("\"role\":\"instance ") || obj.contains("\"role\":\"mirror") {
                    i = i + 1 + close + 1;
                    continue;
                }
            }
        }
        result.push(bytes[i] as char);
        i += 1;
    }
    result
}
