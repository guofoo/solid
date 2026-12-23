//! Review DR Item 8: verify every sentence in CHANGELOG.md under
//! "Sketches, Holes and Planes on copies" and its "Still open" list,
//! plus measure the saved files from Item 7's three-bosses hidden windows.
use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, P3,
};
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
    let at = if dv.abs() > 1e-9 {
        [0, 1, 2].map(|i| (a.volume * a.centre[i] - b.volume * b.centre[i]) / dv)
    } else {
        [f64::NAN; 3]
    };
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

fn centre_hole(eng: &mut MeshEngine, d: &mut Document, body: ItemId, pt: P3, n: P3) -> Result<ItemId, String> {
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

fn radial_hole(eng: &mut MeshEngine, d: &mut Document, body: ItemId, z: f64, from: f64, upper: bool, diam: f64, depth: f64) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let pt = [5., 0., z];
    let n = [1., 0., 0.];
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?}"))?;
    let mut pick = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: pt, normal: n }).map_err(|e| e.message)?.ok_or_else(|| "None".to_string())?;
    pick.location.upper = upper;
    pick.location.from_end = from;
    let h = d.hole_on_cylinder(body, pick, diam).ok_or_else(|| "hole None".to_string())?;
    assert!(d.set_hole(h, diam, Some(depth)));
    Ok(h)
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    let mut eng = MeshEngine::new();
    println!("# item8 mode={mode}");

    // 0. Measure saved window files from Item 7 if present
    for b in ["trial", "main"] {
        let p = Path::new("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr/win")
            .join(format!("three-{b}/three-bosses-{b}-win.solid.unchecked"));
        if p.exists() && b == mode {
            let doc = Document::from_json(&std::fs::read_to_string(&p).unwrap()).unwrap();
            let pat = doc.items().iter().find(|i| i.name.starts_with("Linear Pattern")).unwrap().id;
            let hole = doc.items().iter().find(|i| i.name.starts_with("Hole")).unwrap().id;
            report(&format!("7_win_saved_three_{b}"), measure(&mut eng, &doc, pat, hole));
        }
    }

    // 8a. Three-boss pattern shortened from 20 to 10 mm spacing: Hole centred on last boss moves x=20 -> 0
    {
        let mut d = Document::new();
        let s = rect(&mut d, 0., [0.; 2], [100.; 2]);
        let base = d.extrude(s, 10.).unwrap();
        let bs = rect(&mut d, 10., [-20., -15.], [10.; 2]);
        let boss = d.extrude_on_body(CombineMode::Union, base, bs, 10.).unwrap().0;
        let pat = |sp| PatternKind::Linear { axis: Axis::X, count: 3, spacing: sp };
        let r = d.pattern(boss, pat(20.)).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let h = centre_hole(&mut eng, &mut d, r, [20., -15., 20.], [0., 0., 1.]).unwrap();
        report("8a_20to10:sp20(exp x=20)", measure(&mut eng, &d, r, h));
        assert!(d.set_pattern(r, pat(10.)));
        report("8a_20to10:sp10(exp x=0)", measure(&mut eng, &d, r, h));
    }

    // 8b. Join two 10 mm cylinders end to end: Hole 5 mm up the second stays at 15 mm from base
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude(s, 10.).unwrap();
        let pat = |sp| PatternKind::Linear { axis: Axis::Z, count: 2, spacing: sp };
        let r = d.pattern(cyl, pat(20.)).unwrap();
        let h = radial_hole(&mut eng, &mut d, r, 25., 5., false, 2., 3.).unwrap();
        report("8b_two_cyl:sp20(exp z=25)", measure(&mut eng, &d, r, h));
        assert!(d.set_pattern(r, pat(10.)));
        report("8b_two_cyl:sp10(exp z=15)", measure(&mut eng, &d, r, h));
    }

    // 8c. "A Hole made on a boss or cylinder before a Pattern or Mirror, or saved by an older version
    //     without a copy reference, can move without warning when the faces join."
    // 8c-1: Made before Pattern on cylinder (upper end 3 -> z=7)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let h = radial_hole(&mut eng, &mut d, seed, 7., 3., true, 2., 3.).unwrap();
        let pat = |sp| PatternKind::Linear { axis: Axis::Z, spacing: sp, count: 2 };
        let p = d.wrap_body(seed, |d| d.pattern(seed, pat(20.))).unwrap();
        assert!(d.set_pattern(p, pat(10.)));
        report("8c1_before_pat_cyl(hand z=7)", measure(&mut eng, &d, p, h));
        println!("  8c1_pick_names: {:?}", d.item(h).unwrap().pick_names);
    }
    // 8c-1b: Made before Mirror (cylinder upper 3, Mirror XY at z=10, keep=true)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let h = radial_hole(&mut eng, &mut d, seed, 7., 3., true, 2., 3.).unwrap();
        let m = d.wrap_body(seed, |d| d.mirror_with_mode(seed, solid_engine::Plane3::Xy, 10., true, true)).unwrap();
        report("8c1b_before_mir_cyl(hand z=7)", measure(&mut eng, &d, m, h));
    }
    // 8c-2: Made before Pattern on boss (Centre -> x=-20)
    {
        let mut d = Document::new();
        let ps = rect(&mut d, 0., [0.; 2], [100.; 2]);
        let plate = d.extrude(ps, 10.).unwrap();
        let bs = rect(&mut d, 10., [-20., -15.], [10.; 2]);
        let boss = d.extrude_on_body(CombineMode::Union, plate, bs, 10.).unwrap().0;
        let h = centre_hole(&mut eng, &mut d, boss, [-20., -15., 20.], [0., 0., 1.]).unwrap();
        let pat = |sp| PatternKind::Linear { axis: Axis::X, spacing: sp, count: 2 };
        let p = d.wrap_body(boss, |d| d.pattern(boss, pat(20.))).unwrap();
        if d.item(p).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(p, false)); }
        assert!(d.set_pattern(p, pat(10.)));
        report("8c2_before_pat_boss_centre(hand x=-20)", measure(&mut eng, &d, p, h));
    }
    // 8c-3: File WITHOUT a copy reference (older version: stripped fixed_to, version 16)
    //   (i) on ORIGINAL cylinder (radial upper 3, sp 20->10)
    //   (ii) on ORIGINAL boss (centre, sp 20->10)
    //   (iii) on COPY 2 of boss (centre, fixed_to stripped -> version 16, sp 20->10)
    //   (iv) on COPY 2 of cylinder (radial lower 5, fixed_to stripped -> version 16, sp 20->10)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude(s, 10.).unwrap();
        let pat = |sp| PatternKind::Linear { axis: Axis::Z, count: 2, spacing: sp };
        let r = d.pattern(cyl, pat(20.)).unwrap();
        let h = radial_hole(&mut eng, &mut d, r, 7., 3., true, 2., 3.).unwrap();
        // Original already has no fixed_to; edit to 10
        let old = d.to_json();
        assert!(!old.contains("fixed_to"));
        let mut d_old = Document::from_json(&old).unwrap();
        assert!(d_old.set_pattern(r, pat(10.)));
        report("8c3_old_no_ref_orig_cyl(hand z=7)", measure(&mut eng, &d_old, r, h));
    }
    {
        let mut d = Document::new();
        let ps = rect(&mut d, 0., [0.; 2], [100.; 2]);
        let plate = d.extrude(ps, 10.).unwrap();
        let bs = rect(&mut d, 10., [-20., -15.], [10.; 2]);
        let boss = d.extrude_on_body(CombineMode::Union, plate, bs, 10.).unwrap().0;
        let pat = |sp| PatternKind::Linear { axis: Axis::X, count: 2, spacing: sp };
        let r = d.pattern(boss, pat(20.)).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let h = centre_hole(&mut eng, &mut d, r, [-20., -15., 20.], [0., 0., 1.]).unwrap();
        let old = d.to_json();
        assert!(!old.contains("fixed_to"));
        let mut d_old = Document::from_json(&old).unwrap();
        assert!(d_old.set_pattern(r, pat(10.)));
        report("8c3_old_no_ref_orig_boss(hand x=-20)", measure(&mut eng, &d_old, r, h));
    }
    {
        // Copy 2 of boss, strip fixed_to & downgrade version to 45 (simulating pre-v46 older file)
        let mut d = Document::new();
        let ps = rect(&mut d, 0., [0.; 2], [100.; 2]);
        let plate = d.extrude(ps, 10.).unwrap();
        let bs = rect(&mut d, 10., [-20., -15.], [10.; 2]);
        let boss = d.extrude_on_body(CombineMode::Union, plate, bs, 10.).unwrap().0;
        let pat = |sp| PatternKind::Linear { axis: Axis::X, count: 2, spacing: sp };
        let r = d.pattern(boss, pat(20.)).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let h = centre_hole(&mut eng, &mut d, r, [0., -15., 20.], [0., 0., 1.]).unwrap();
        let old = d.to_json()
            .replace(&format!(r#","fixed_to":[{r}]"#), "")
            .replace(&format!(r#""fixed_to":[{r}],"#), "")
            .replace(r#""version": 46"#, r#""version": 45"#);
        assert!(!old.contains("fixed_to"), "{old}");
        let mut d_old = Document::from_json(&old).unwrap();
        assert!(d_old.set_pattern(r, pat(10.)));
        report("8c3_old_no_ref_copy2_boss(sp 20->10)", measure(&mut eng, &d_old, r, h));
    }
    {
        // Copy 2 of cylinder, strip fixed_to & downgrade version to 45
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude(s, 10.).unwrap();
        let pat = |sp| PatternKind::Linear { axis: Axis::Z, count: 2, spacing: sp };
        let r = d.pattern(cyl, pat(20.)).unwrap();
        let h = radial_hole(&mut eng, &mut d, r, 25., 5., false, 2., 3.).unwrap();
        let old = d.to_json()
            .replace(&format!(r#","fixed_to":[{r}]"#), "")
            .replace(&format!(r#""fixed_to":[{r}],"#), "")
            .replace(r#""version": 46"#, r#""version": 45"#);
        assert!(!old.contains("fixed_to"));
        let mut d_old = Document::from_json(&old).unwrap();
        assert!(d_old.set_pattern(r, pat(10.)));
        report("8c3_old_no_ref_copy2_cyl(sp 20->10)", measure(&mut eng, &d_old, r, h));
    }

    // 8d. Tilted cube: 10 mm cube tilted 30 deg, horizontal spacing 25 -> 8 mm, centred Hole on original top
    {
        let rot = [0., 30., 0.];
        let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
        let (_u, _v, w) = sf.axes();
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let cube = d.extrude(s, 10.).unwrap();
        let pat = |sp| PatternKind::Linear { axis: Axis::X, count: 2, spacing: sp };
        let r = d.pattern(cube, pat(25.)).unwrap();
        let h = centre_hole(&mut eng, &mut d, r, [10. * w[0], 10. * w[1], 10. * w[2]], w).unwrap();
        report("8d_tilted_cube:sp25", measure(&mut eng, &d, r, h));
        assert!(d.set_pattern(r, pat(8.)));
        report("8d_tilted_cube:sp8(exp FAIL is gone)", measure(&mut eng, &d, r, h));
    }

    // 8e. "a small bore at one corner" and "a 10 mm long tube" (spacing 20 -> 10)
    // 8e-1a: 10 mm square with Ø2 bore at corner (3, 3) in one sketch (2 outlines)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [3., 3.], radius: 1. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = |sp| PatternKind::Linear { axis: Axis::X, count: 2, spacing: sp };
        let r = d.pattern(seed, pat(20.)).unwrap();
        let h = centre_hole(&mut eng, &mut d, r, [20., 0., 10.], [0., 0., 1.]).unwrap();
        report("8e_bore_sketch:sp20", measure(&mut eng, &d, r, h));
        assert!(d.set_pattern(r, pat(10.)));
        report("8e_bore_sketch:sp10(exp FAIL is gone)", measure(&mut eng, &d, r, h));
    }
    // 8e-1b: 10 mm square with Ø2 bore cut by Extrude Cut before Pattern
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let sq = d.extrude(s, 10.).unwrap();
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Circle { center: [3., 3.], radius: 1. }).unwrap();
        let seed = d.extrude_on_body(CombineMode::Cut, sq, cs, -10.).unwrap().0;
        let pat = |sp| PatternKind::Linear { axis: Axis::X, count: 2, spacing: sp };
        let r = d.pattern(seed, pat(20.)).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(false) { assert!(d.set_whole_body(r, true)); }
        let h = centre_hole(&mut eng, &mut d, r, [20., 0., 10.], [0., 0., 1.]).unwrap();
        report("8e_bore_cut:sp20", measure(&mut eng, &d, r, h));
        assert!(d.set_pattern(r, pat(10.)));
        report("8e_bore_cut:sp10(exp FAIL is gone)", measure(&mut eng, &d, r, h));
    }
    // 8e-2: 10 mm long tube along Z (2 concentric circles in sketch), Radial Hole on second tube, sp 20 -> 10
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 2.5 }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = |sp| PatternKind::Linear { axis: Axis::Z, count: 2, spacing: sp };
        let r = d.pattern(seed, pat(20.)).unwrap();
        let h = radial_hole(&mut eng, &mut d, r, 25., 5., false, 1.6, 2.0).unwrap();
        report("8e_tube_sketch:sp20", measure(&mut eng, &d, r, h));
        assert!(d.set_pattern(r, pat(10.)));
        report("8e_tube_sketch:sp10(exp FAIL is gone)", measure(&mut eng, &d, r, h));
    }
    // 8e-3: Hole by two edges where join removes one edge
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = |sp| PatternKind::Linear { axis: Axis::X, count: 2, spacing: sp };
        let r = d.pattern(seed, pat(20.)).unwrap();
        let m = build(&mut eng, &d, r).unwrap();
        let f = m.face_at([20., 0., 10.], [0., 0., 1.]).unwrap() as usize;
        let fname = m.face_name(f).unwrap();
        let (at, name) = m.anchored_hole_entry(fname, FacePick { point: [20., 0., 10.], normal: [0., 0., 1.] }).unwrap();
        let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
        let hp = HolePlacement::new(&m, id, at, Some(&name)).unwrap();
        let e1 = hp.edge_at(m.edge_at([15., 0., 10.]).unwrap() as usize, [15., 0., 10.]).unwrap(); // facing neighbour!
        let e2 = hp.edge_at(m.edge_at([20., 5., 10.]).unwrap() as usize, [20., 5., 10.]).unwrap();
        let (at, names) = hp.from_edges(&[e1, e2]).unwrap();
        let h = d.hole(r, 2., Some(2.), at).unwrap();
        d.set_pick_names(h, names);
        report("8e_two_edges:sp20", measure(&mut eng, &d, r, h));
        assert!(d.set_pattern(r, pat(10.)));
        report("8e_two_edges:sp10(exp FAIL edge gone)", measure(&mut eng, &d, r, h));
    }

    // 8f. Pick made after copies overlap: 6-position Circular Pattern around Z, first boss at (-20, -15),
    //     sweep 30 deg -> 90 deg, 2 mm^3 Extrude on last boss stays at (-9.82, -22.99) while boss moves to (15, -20)!
    {
        let mut d = Document::new();
        let ps = rect(&mut d, 0., [0.; 2], [100.; 2]);
        let plate = d.extrude(ps, 10.).unwrap();
        let bs = rect(&mut d, 10., [-20., -15.], [10.; 2]);
        let boss = d.extrude_on_body(CombineMode::Union, plate, bs, 10.).unwrap().0;
        let pat = |ang| PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: ang, count: 6 };
        let r = d.pattern(boss, pat(30.)).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        // Last boss at 30 deg: (-20*cos30 + 15*sin30, -20*sin30 - 15*cos30) = (-9.820508, -22.990381)
        let (s30, c30) = 30f64.to_radians().sin_cos();
        let p_last = [-20. * c30 + 15. * s30, -20. * s30 - 15. * c30, 20.];
        let m = build(&mut eng, &d, r).unwrap();
        let f = m.face_at(p_last, [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = m.sketch_support(f).unwrap();
        let frame = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let (u, v, _) = frame.axes();
        let c2 = [u, v].map(|a| (0..3).map(|j| a[j] * (p_last[j] - frame.position[j])).sum());
        let sk = d.add_sketch(plane);
        d.attach_sketch(sk, r, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        d.try_sketch_add(sk, Outline::Rect { center: c2, size: [1.; 2] }).unwrap();
        let ex = d.extrude_on_body(CombineMode::Union, r, sk, 2.).unwrap().0;
        report("8f_overlap_pick:sweep30(exp -9.82,-22.99)", measure(&mut eng, &d, r, ex));
        assert!(d.set_pattern(r, pat(90.)));
        report("8f_overlap_pick:sweep90(stays -9.82,-22.99 vs boss 15,-20)", measure(&mut eng, &d, r, ex));
    }
}
