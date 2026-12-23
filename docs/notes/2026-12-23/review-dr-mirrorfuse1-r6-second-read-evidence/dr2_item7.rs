//! Review DR Read 2 — Item 7 (Allowance 64*eps*(1 + max_coord) at origin, 1000, 1_000_000, and 1/1000 size)
//! + Suspect B pure partial-stock (no wrap_body) confirmation.
use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, P3,
};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{sync::Arc, time::Duration};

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
    if dv.abs() < 1e-18 {
        return format!("OK_NOMAT\tdv={dv:.12e}\texact={}", a.exact);
    }
    let at = [0, 1, 2].map(|i| (a.volume * a.centre[i] - b.volume * b.centre[i]) / dv);
    format!(
        "OK\tdv={dv:.9e}\tat=({:.6},{:.6},{:.6})\texact={}",
        at[0], at[1], at[2], a.exact
    )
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
    println!("# r2_item7 mode={mode}");
    let eps64 = 64.0 * f64::EPSILON;

    // =========================================================================
    // 7A. Six cylinders on a circle of R = 2*r + gap with a later Cut by circle 1.04*r
    // (Law 8 setup — exact B-rep!) at origin, 1_000, 1_000_000, and 1/1000 size!
    // =========================================================================
    println!("## 7A_circ6_cut");
    // (tag, cx, rad, height, cut_z, h_from, hd, hdepth)
    // Note: in Circular 6 about [cx, 0, 0], seed is at [cx + 2*rad + gap, 0, 0].
    // In the outlines' plane (XY), max coordinate is roughly |cx| + 3*rad.
    let cases_a: &[(&str, f64, f64, f64, f64, f64, f64, f64)] = &[
        ("origin", 0.0, 5.0, 10.0, 2.0, 3.0, 2.0, 3.0),
        ("at_1000", 1_000.0, 5.0, 10.0, 2.0, 3.0, 2.0, 3.0),
        ("at_1000000", 1_000_000.0, 5.0, 10.0, 2.0, 3.0, 2.0, 3.0),
        ("size_1e-3", 0.0, 0.005, 0.01, 0.002, 0.003, 0.002, 0.003),
        ("size_1e-2", 0.0, 0.05, 0.1, 0.02, 0.03, 0.02, 0.03),
        ("size_1e-1", 0.0, 0.5, 1.0, 0.2, 0.3, 0.2, 0.3),
    ];
    for &(stag, cx, rad, h_cyl, cut_z, h_from, hd, hdepth) in cases_a {
        let max_c = (cx + 3.0 * rad).abs().max(rad);
        let tol = eps64 * (1.0 + max_c);
        // Test BOTH made-at-gap AND edited-from-separate-to-gap!
        for &(mlabel, mult) in &[
            ("0.5x", 0.5_f64),
            ("0.9x", 0.9),
            ("1.1x", 1.1),
            ("2x", 2.0),
            ("10x", 10.0),
            ("1000x", 1000.0),
            ("1e-8_abs", 1e-8 / tol),
        ] {
            let gap = tol * mult;
            let r_pat = 2.0 * rad + gap;
            // Made at separate (r_pat = 2.4*rad), then edited to 2*rad + gap:
            let mut d = Document::new();
            let r_init = 2.4 * rad;
            let s = d.add_sketch_placed(Plane::Xy, [cx + r_init, 0., 0.], [0.; 3]).unwrap();
            d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: rad }).unwrap();
            let seed = d.extrude(s, h_cyl).unwrap();
            let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [cx, 0., 0.], angle: 360., count: 6 }).unwrap();
            let cs = d.add_sketch_placed(Plane::Xy, [cx + r_init, 0., -0.5 * cut_z], [0.; 3]).unwrap();
            d.try_sketch_add(cs, Outline::Circle { center: [0.; 2], radius: rad * 1.04 }).unwrap();
            let cut = d.extrude_on_body(CombineMode::Cut, pat, cs, 1.5 * cut_z).unwrap().0;
            let res = radial_pick(&mut eng, &mut d, cut, [cx + r_init + rad, 0., cut_z + h_from], [1., 0., 0.], h_from, false, hd, hdepth)
                .map(|h| {
                    d.set_position(s, [cx + r_pat, 0., 0.]);
                    d.set_position(cs, [cx + r_pat, 0., -0.5 * cut_z]);
                    eval_history(&mut eng, &d, cut, h)
                })
                .unwrap_or_else(|e| format!("MAKE_ERR\t{}", e.replace('\n', " ")));
            println!("7A_edit\t{stag}\ttol={tol:.3e}\tmult={mlabel}\tgap={gap:.3e}\t{res}");
        }
    }

    // =========================================================================
    // 7B. Two SQUARES (Linear X, edited from separate spacing=1.5*side down to side+gap!)
    //     with a partial later Cut on -X of copy 0 so seed_face_whole is FALSE!
    //     At gap < tol: outlines touch -> sibling_obstructs? Wait: coplanar top caps!
    //     Tilt around Y by 14.036 deg? No: keep untitled first so we see kernel join vs separate,
    //     AND ALSO test a 14.036 deg tilted square where copy 1 rises above copy 0's cap!
    // =========================================================================
    println!("## 7B_sq_edit_tilted");
    let deg = (2.0_f64).atan2(8.0).to_degrees();
    let rot = [0., deg, 0.];
    let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
    let (u, v, w) = sf.axes();
    let to_w = |ox: f64, lx: f64, ly: f64, lz: f64| -> P3 {
        [ox + lx * u[0] + ly * v[0] + lz * w[0], lx * u[1] + ly * v[1] + lz * w[1], lx * u[2] + ly * v[2] + lz * w[2]]
    };
    for &(stag, x0, side) in &[
        ("origin", 0.0_f64, 10.0_f64),
        ("at_1000", 1_000.0, 10.0),
        ("at_1000000", 1_000_000.0, 10.0),
        ("size_1e-3", 0.0, 0.01),
        ("size_1e-1", 0.0, 1.0),
    ] {
        // Projection of copy 1 shift (spacing along world X) onto local u is spacing * u[0].
        // Outlines touch when spacing * u[0] == side, i.e. spacing = side / u[0]!
        // Gap in outlines' plane = spacing * u[0] - side!
        let max_c = (x0 + 2.0 * side).abs().max(side);
        let tol = eps64 * (1.0 + max_c);
        for &(mlabel, mult) in &[("0.5x", 0.5_f64), ("0.9x", 0.9), ("1.1x", 1.1), ("2x", 2.0), ("10x", 10.0), ("1000x", 1000.0)] {
            let gap = tol * mult;
            let mut d = Document::new();
            let s = d.add_sketch_placed(Plane::Xy, [x0, 0., 0.], rot).unwrap();
            d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [side; 2] }).unwrap();
            let seed = d.extrude(s, side).unwrap();
            let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 2.5 * side, count: 2 }).unwrap();
            // Partial Cut on -u of copy 0: u in [-0.6*side, -0.3*side] -> cap becomes [-0.3*side, +0.5*side], mid = +0.1*side
            let cs = d.add_sketch_placed(Plane::Xy, to_w(x0, 0., 0., 0.5 * side), rot).unwrap();
            d.try_sketch_add(cs, Outline::Rect { center: [-0.45 * side, 0.], size: [0.3 * side, 1.2 * side] }).unwrap();
            let cut = d.extrude_on_body(CombineMode::Cut, pat, cs, side).unwrap().0;
            let res = centre_pick(&mut eng, &mut d, cut, to_w(x0, 0.1 * side, 0., side), w, 0.2 * side, 0.2 * side)
                .map(|h| {
                    let sp = (side + gap) / u[0];
                    assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: sp, count: 2 }));
                    eval_history(&mut eng, &d, cut, h)
                })
                .unwrap_or_else(|e| format!("MAKE_ERR\t{}", e.replace('\n', " ")));
            println!("7B_sq\t{stag}\ttol={tol:.3e}\tmult={mlabel}\tgap={gap:.3e}\t{res}");
        }
    }

    // =========================================================================
    // SUSPECT B (PURE partial stock BEFORE repeat, NO wrap_body!)
    // Cylinder h=10 at z=0..10, unioned onto stock.
    // Stock has ledge at x in [-10, 3.2], z in [17.5, 25], wall at x in [-12, -10], foot at z in [-2, 0].
    // pz = Linear Z count=2, spacing=12 -> 10 (copy 2 moves z=12..22 -> z=10..20, joining copy 1 at z=10!).
    // Wait: why did `S_B_linZ_fe7:before` say "drill centre misses" earlier?
    // BECAUSE `upper = true` measures from z_max of copy 2 (`22`), wait: at `before` we picked `[-5, 0, 15]`
    // and set `from_end = 7`, which is `22 - 7 = 15`... UNLESS `d.pattern(cyl, ...)` with `whole_body = false`
    // had copy 2 at `z = 12..22` AND `cyl` is ONLY `z = 0..10`, wait: `cylinder_hole_pick` reads `m.face_at`!
    // Let's print the actual `pick` returned by `cylinder_hole_pick` so we see `upper` and `from_end` directly!
    // =========================================================================
    println!("## SUSPECT_B_PURE_STOCK");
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
        let m = build(&mut eng, &d, px).unwrap();
        let f = m.face_at([-5., 0., 15.], [-1., 0., 0.]).unwrap();
        let pick0 = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: [-5., 0., 15.], normal: [-1., 0., 0.] }).unwrap().unwrap();
        println!("  S_B pick0={:?}", pick0.location);
        // Use pick0's exact upper/from_end (it drills right where we clicked: z=15, which is 7 mm below z=22 -> upper=true, from_end=7)!
        let mut pick = pick0;
        pick.location.upper = true;
        pick.location.from_end = 5.5; // z = 22 - 5.5 = 16.5 (below 17.5!); after edit z=10..20: hand z=14.5, jump z=12.0 (inside [10, 17.5]!)
        let h = d.hole_on_cylinder(px, pick, 2.).unwrap();
        assert!(d.set_hole(h, 2., Some(3.)));
        println!("S_B_pure_stock:before(hand z=16.5)\t{}", eval_history(&mut eng, &d, px, h));
        assert!(d.set_pattern(pz, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 }));
        assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
        println!("S_B_pure_stock:after(hand z=14.5 or FAIL, jump=12.0)\t{}", eval_history(&mut eng, &d, px, h));
    }
}
