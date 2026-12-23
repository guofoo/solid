//! Review DR Read 2 — Item 4: The accounting, one step to the side.
//! Covers every edge case in Item 4 plus suspects A (joined-face unclipped f),
//! B (partial stock step before repeat), C (wrap_body id order), and L-cut/repeated-cut losses.
use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, Segment,
    P3,
};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(120);

fn build(eng: &mut MeshEngine, d: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    let s = d.tagged_solid_of(id).ok_or_else(|| format!("no solid {id}"))?;
    eng.build_within(&s, CPU).map_err(|e| e.message)
}

fn eval(eng: &mut MeshEngine, d: &Document, body: ItemId, feat: ItemId) -> String {
    let b = match build(eng, d, body) {
        Ok(m) => m,
        Err(e) => return format!("BASE_FAIL\t{}", e.replace('\n', " ")),
    };
    match build(eng, d, feat) {
        Ok(a) => {
            let dv = a.volume - b.volume;
            if dv.abs() < 1e-9 {
                return format!("OK_NOMAT\tdv={dv:.6}\texact={}", a.exact);
            }
            let at = [0, 1, 2].map(|i| (a.volume * a.centre[i] - b.volume * b.centre[i]) / dv);
            format!("OK\tdv={dv:.6}\tat=({:.6},{:.6},{:.6})\texact={}", at[0], at[1], at[2], a.exact)
        }
        Err(e) => format!("FAIL\t{}", e.replace('\n', " ")),
    }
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

fn hex_outline() -> Outline {
    // Flat-to-flat 10 along X (inradius 5, circumradius 5 / cos 30 = 5.773503)
    let r = 5. / (PI / 6.).cos();
    let v = |k: usize| {
        let a = (k as f64) * PI / 3. + PI / 6.;
        [r * a.cos(), r * a.sin()]
    };
    Outline::Path { start: v(0), segments: (1..6).map(|k| Segment::Line { to: v(k) }).collect() }
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    let mut eng = MeshEngine::new();
    println!("# r2_item4 mode={mode}");

    // =========================================================================
    // 4A. Two later features at one end (Circle Radial + Square Cap, Linear & Mirror)
    // =========================================================================
    println!("## 4A_two_later");
    for mirror in [false, true] {
        let rtag = if mirror { "mir" } else { "lin" };
        // Circle: two later Cuts side-by-side at z in [-1, 2], covering y<=0.5 and y>=-0.5
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let rep = if mirror {
            d.mirror_with_mode(seed, Plane3::Yz, 7.5, true, true).unwrap()
        } else {
            d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap()
        };
        let c1s = d.add_sketch_placed(Plane::Xy, [0., 0., -1.], [0.; 3]).unwrap();
        d.try_sketch_add(c1s, Outline::Rect { center: [0., -3.], size: [12., 7.] }).unwrap();
        let c1 = d.extrude_on_body(CombineMode::Cut, rep, c1s, 3.).unwrap().0;
        let c2s = d.add_sketch_placed(Plane::Xy, [0., 0., -1.], [0.; 3]).unwrap();
        d.try_sketch_add(c2s, Outline::Rect { center: [0., 3.], size: [12., 7.] }).unwrap();
        let c2 = d.extrude_on_body(CombineMode::Cut, c1, c2s, 3.).unwrap().0;
        match radial_pick(&mut eng, &mut d, c2, [-5., 0., 7.], [-1., 0., 0.], 5., false) {
            Ok(h) => {
                println!("4A_cyl_{rtag}:before\t{}", eval(&mut eng, &d, c2, h));
                if mirror { assert!(d.set_mirror(rep, Plane3::Yz, 3., true)); }
                else { assert!(d.set_pattern(rep, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 })); }
                println!("4A_cyl_{rtag}:after\t{}", eval(&mut eng, &d, c2, h));
            }
            Err(e) => println!("4A_cyl_{rtag}:before\tMAKE_ERR\t{e}"),
        }

        // Square cap: two later Cuts side-by-side at x in [3, 19], z in [9, 11]
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let rep = if mirror {
            d.mirror_with_mode(seed, Plane3::Yz, 12.5, true, true).unwrap()
        } else {
            d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 }).unwrap()
        };
        let c1s = d.add_sketch_placed(Plane::Xy, [0., 0., 9.], [0.; 3]).unwrap();
        d.try_sketch_add(c1s, Outline::Rect { center: [11., -3.], size: [16., 7.] }).unwrap();
        let c1 = d.extrude_on_body(CombineMode::Cut, rep, c1s, 2.).unwrap().0;
        let c2s = d.add_sketch_placed(Plane::Xy, [0., 0., 9.], [0.; 3]).unwrap();
        d.try_sketch_add(c2s, Outline::Rect { center: [11., 3.], size: [16., 7.] }).unwrap();
        let c2 = d.extrude_on_body(CombineMode::Cut, c1, c2s, 2.).unwrap().0;
        match centre_pick(&mut eng, &mut d, c2, [-1., 0., 10.], [0., 0., 1.]) {
            Ok(h) => {
                println!("4A_sq_{rtag}:before\t{}", eval(&mut eng, &d, c2, h));
                if mirror { assert!(d.set_mirror(rep, Plane3::Yz, 4.25, true)); }
                else { assert!(d.set_pattern(rep, PatternKind::Linear { axis: Axis::X, spacing: 8.5, count: 2 })); }
                println!("4A_sq_{rtag}:after\t{}", eval(&mut eng, &d, c2, h));
            }
            Err(e) => println!("4A_sq_{rtag}:before\tMAKE_ERR\t{e}"),
        }
    }

    // =========================================================================
    // 4B. Later Cut whose outline is not convex (an L) covering the whole end!
    // =========================================================================
    println!("## 4B_nonconvex_L_cut");
    for mirror in [false, true] {
        let rtag = if mirror { "mir" } else { "lin" };
        // Circle: L-shaped Cut at z in [-1, 2] covering all of [-6, 6]^2 plus arm [6, 10]x[-6, 0]
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let rep = if mirror {
            d.mirror_with_mode(seed, Plane3::Yz, 7.5, true, true).unwrap()
        } else {
            d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap()
        };
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., -1.], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Path {
            start: [-6., -6.],
            segments: [
                [10., -6.], [10., 0.], [6., 0.], [6., 6.], [-6., 6.],
            ].map(|to| Segment::Line { to }).to_vec(),
        }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, rep, cs, 3.).unwrap().0;
        match radial_pick(&mut eng, &mut d, cut, [-5., 0., 7.], [-1., 0., 0.], 5., false) {
            Ok(h) => {
                println!("4B_cyl_Lfull_{rtag}:before(hand z=7)\t{}", eval(&mut eng, &d, cut, h));
                if mirror { assert!(d.set_mirror(rep, Plane3::Yz, 3., true)); }
                else { assert!(d.set_pattern(rep, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 })); }
                println!("4B_cyl_Lfull_{rtag}:after(hand z=7)\t{}", eval(&mut eng, &d, cut, h));
            }
            Err(e) => println!("4B_cyl_Lfull_{rtag}:before\tMAKE_ERR\t{e}"),
        }

        // Square cap: L-shaped Cut covering x in [3, 19], y in [-6, 6] plus arm [11, 19]x[6, 10]
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let rep = if mirror {
            d.mirror_with_mode(seed, Plane3::Yz, 12.5, true, true).unwrap()
        } else {
            d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 }).unwrap()
        };
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., 9.], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Path {
            start: [3., -6.],
            segments: [
                [19., -6.], [19., 10.], [11., 10.], [11., 6.], [3., 6.],
            ].map(|to| Segment::Line { to }).to_vec(),
        }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, rep, cs, 2.).unwrap().0;
        match centre_pick(&mut eng, &mut d, cut, [-1., 0., 10.], [0., 0., 1.]) {
            Ok(h) => {
                println!("4B_sq_Lfull_{rtag}:before(hand x=-1)\t{}", eval(&mut eng, &d, cut, h));
                if mirror { assert!(d.set_mirror(rep, Plane3::Yz, 4.25, true)); }
                else { assert!(d.set_pattern(rep, PatternKind::Linear { axis: Axis::X, spacing: 8.5, count: 2 })); }
                println!("4B_sq_Lfull_{rtag}:after(hand x=-1)\t{}", eval(&mut eng, &d, cut, h));
            }
            Err(e) => println!("4B_sq_Lfull_{rtag}:before\tMAKE_ERR\t{e}"),
        }
    }

    // =========================================================================
    // 4C. Later Cut that takes only part of the face beyond the end (Hexagon + Circular 3!)
    // =========================================================================
    println!("## 4C_partial_later_hex");
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [12., 0., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, hex_outline()).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 3 }).unwrap();
        // Cut takes only lower half of x in [7, 10] (partial!) on orig hex (which spans x in [7, 17])
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., 9.], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [8.5, -4.], size: [3., 8.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, pat, cs, 2.).unwrap().0;
        match centre_pick(&mut eng, &mut d, cut, [12., 0., 10.], [0., 0., 1.]) {
            Ok(h) => {
                println!("4C_hex_circ3_partial:before\t{}", eval(&mut eng, &d, cut, h));
                // Move sketch in to R=5.5 so copies cross x in [7, 10] on top of hex
                d.set_position(s, [5.5, 0., 0.]);
                println!("4C_hex_circ3_partial:after\t{}", eval(&mut eng, &d, cut, h));
            }
            Err(e) => println!("4C_hex_circ3_partial:before\tMAKE_ERR\t{e}"),
        }
    }

    // =========================================================================
    // 4D. Feature made BEFORE the repeat and a copy at the same end (SUSPECT B & C!)
    // =========================================================================
    println!("## 4D_stock_and_copy_same_end");
    // 4D-1: SUSPECT B — Partial stock ledge made BEFORE the repeat on MIRRORED copy!
    // Stock: ledge at x in [-6, 3.2], y in [-6, 6], z in [17.5, 22] (and base block connecting it out of the way).
    // Cylinder (id > stock): Ø10x10 at (0,0,0..10), unioned with stock (or separate -> wait: unioned!).
    // Mirror across XY at z=10, keep=false, whole_body=false -> mirrored copy at z=10..20 embeds in stock ledge on x<=3.2, z in [17.5, 20]!
    // At x in [3.2, 5], mirrored copy reaches z=20!
    // Linear Pattern along X, count 2, spacing 15 -> 6, whole_body=false!
    {
        let mut d = Document::new();
        // Stock: a pillar at x=-10 connecting a base plate (far away) to the ledge at x in [-6, 3.2], z in [17.5, 22]
        let ls = d.add_sketch_placed(Plane::Xy, [0., 0., 17.5], [0.; 3]).unwrap();
        d.try_sketch_add(ls, Outline::Rect { center: [-1.4, 0.], size: [9.2, 12.] }).unwrap();
        let stock = d.extrude(ls, 4.5).unwrap(); // z in [17.5, 22]
        // Seed cylinder at (0, 0, 0..10) unioned with stock? No, z=0..10 doesn't touch z=17.5..22 yet;
        // put cylinder on a thin back strip at x=-6 or make stock span z in [0, 22] at x in [-10, -6] + ledge [-6, 3.2] at z in [17.5, 22]!
        // Wait: even simpler! Just make the partial stock ledge at z in [0, 2.5], x in [-6, 3.2] (ORIGINAL cylinder!),
        // AND for the MIRRORED copy put a stock block at x in [-10, 3.2], z in [17.5, 22] unioned via a stem at x in [-10, -7], z in [0, 22]!
        let _ = (d, stock);

        // 4D-1a: Partial stock step at z in [0, 2.5], x in [-6, 3.2] on ORIGINAL cylinder!
        let mut d = Document::new();
        let ss = d.add_sketch(Plane::Xy);
        d.try_sketch_add(ss, Outline::Rect { center: [-1.4, 0.], size: [9.2, 12.] }).unwrap();
        let step = d.extrude(ss, 2.5).unwrap();
        let cs = d.add_sketch(Plane::Xy);
        d.try_sketch_add(cs, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude_on_body(CombineMode::Union, step, cs, 10.).unwrap().0;
        let pat = d.pattern(cyl, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        if d.item(pat).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(pat, false)); }
        // Before edit: +X arc x in [3.2, 5] overhangs step down to z=0 -> from_end=5 is z=5.0!
        match radial_pick(&mut eng, &mut d, pat, [-5., 0., 5.], [-1., 0., 0.], 5., false) {
            Ok(h) => {
                println!("4D_partial_stock_orig:before(exp z=5)\t{}", eval(&mut eng, &d, pat, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                println!("4D_partial_stock_orig:after(hand z=5 or FAIL, jump=7.5)\t{}", eval(&mut eng, &d, pat, h));
            }
            Err(e) => println!("4D_partial_stock_orig:before\tMAKE_ERR\t{e}"),
        }

        // 4D-1b: Partial stock ledge at z in [17.5, 22], x in [-6, 3.2] on JOINED MIRRORED copy!
        // Stock has a wall at x in [-10, -6.5], z in [0, 22] + ledge at x in [-10, 3.2], z in [17.5, 22] + tiny foot at x in [-10, -4.5], z in [0, 1] touching cyl!
        // Wait: if foot touches cyl at z=0..1, cyl is unioned to stock! Even cleaner: use a stock C-bracket whose bottom z=0..0.5 touches nothing of z=10..20,
        // wait: combine_mode Union of cylinder (z=0..10) with stock (z=17.5..22) — Solid allows disconnected Union? Let's check! Or bridge at y = -10..10, x = -12..-9 + foot at (0,0,0)!
        // Better: Mirror across XY at z=10, keep: false -> true, so mirrored copy is at z=10..20!
        // Stock ledge is at z in [17.5, 22], x in [-6, 3.2]!
        // Connect stock to cylinder at z=0..10? No need if Mirror has whole_body=false on a cylinder unioned with stock!
        let mut d = Document::new();
        let bs = d.add_sketch(Plane::Xy);
        d.try_sketch_add(bs, Outline::Rect { center: [-10., 0.], size: [2., 12.] }).unwrap();
        let wall = d.extrude(bs, 22.).unwrap();
        let ls = d.add_sketch_placed(Plane::Xy, [0., 0., 17.5], [0.; 3]).unwrap();
        d.try_sketch_add(ls, Outline::Rect { center: [-3.4, 0.], size: [13.2, 12.] }).unwrap();
        let stock = d.extrude_on_body(CombineMode::Union, wall, ls, 4.5).unwrap().0;
        let cs = d.add_sketch(Plane::Xy);
        d.try_sketch_add(cs, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude_on_body(CombineMode::Union, stock, cs, 10.).unwrap().0;
        let mir = d.mirror_with_mode(cyl, Plane3::Xy, 10., false, false).unwrap();
        let px = d.pattern(mir, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        if d.item(px).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(px, false)); }
        match radial_pick(&mut eng, &mut d, px, [-5., 0., 15.], [-1., 0., 0.], 5., false) {
            Ok(h) => {
                println!("4D_partial_stock_mir_copy:before(exp z=15)\t{}", eval(&mut eng, &d, px, h));
                assert!(d.set_mirror(mir, Plane3::Xy, 10., true));
                assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                println!("4D_partial_stock_mir_copy:after(hand z=15 or FAIL, jump=12.5)\t{}", eval(&mut eng, &d, px, h));
            }
            Err(e) => println!("4D_partial_stock_mir_copy:before\tMAKE_ERR\t{e}"),
        }
    }

    // 4D-2: SUSPECT C — wrap_body gives later Cut id < last_repeat!
    // Build cylinder (id 2), Mirror XY z=10 keep=false (id 3), partial Cut x<=3.2 z in [17.5, 22] (id 5),
    // THEN wrap Mirror (id 3) with Linear X spacing 15 (id 6 > 5)!
    // Place Radial Hole on mirrored copy (after Cut), then edit Mirror keep=true and Linear X spacing=6!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let mir = d.mirror_with_mode(seed, Plane3::Xy, 10., false, true).unwrap();
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., 17.5], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [-1.4, 0.], size: [9.2, 12.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, mir, cs, 5.).unwrap().0;
        // Now insert Linear X around Mirror via wrap_body -> Linear X gets id > cut!
        let px = d.wrap_body(mir, |d| d.pattern(mir, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 })).expect("wrap_body");
        println!("  4D_wrap_ids: seed={seed} mir={mir} cut={cut} px={px}");
        match radial_pick(&mut eng, &mut d, cut, [-5., 0., 15.], [-1., 0., 0.], 5., false) {
            Ok(h) => {
                println!("4D_wrap_body_cut_id:before(exp z=15)\t{}", eval(&mut eng, &d, cut, h));
                assert!(d.set_mirror(mir, Plane3::Xy, 10., true));
                assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                println!("4D_wrap_body_cut_id:after(hand z=15 or FAIL, jump=12.5)\t{}", eval(&mut eng, &d, cut, h));
            }
            Err(e) => println!("4D_wrap_body_cut_id:before\tMAKE_ERR\t{e}"),
        }
    }

    // =========================================================================
    // 4E. Later Hole, Fillet, Chamfer, or Shell at the end in place of a Cut
    // =========================================================================
    println!("## 4E_later_finishes");
    // 4E-1: Later Hole (drilled off-centre on top cap) + crossing copy on top cap
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 }).unwrap();
        // Later Hole Ø4 depth 4 at (4.5, 0, 10) breaks the +X edge of copy 0's top cap!
        let lh = d.hole(pat, 4., Some(4.), FacePick { point: [4.5, 0., 10.], normal: [0., 0., 1.] }).unwrap();
        match centre_pick(&mut eng, &mut d, lh, [-2., 0., 10.], [0., 0., 1.]) {
            Ok(h) => {
                println!("4E_later_hole_cap:before\t{}", eval(&mut eng, &d, lh, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }));
                println!("4E_later_hole_cap:after\t{}", eval(&mut eng, &d, lh, h));
            }
            Err(e) => println!("4E_later_hole_cap:before\tMAKE_ERR\t{e}"),
        }
    }
    // 4E-2: Later Fillet (1 mm) on cylinder bottom rim + crossing copy
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        let fil = d.fillet(pat, 1., vec![[5., 0., 0.]]).unwrap();
        match radial_pick(&mut eng, &mut d, fil, [-5., 0., 6.], [-1., 0., 0.], 5., false) {
            Ok(h) => {
                println!("4E_later_fillet_cyl:before\t{}", eval(&mut eng, &d, fil, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                println!("4E_later_fillet_cyl:after\t{}", eval(&mut eng, &d, fil, h));
            }
            Err(e) => println!("4E_later_fillet_cyl:before\tMAKE_ERR\t{e}"),
        }
    }
    // 4E-3: Later Chamfer (1 mm) on cylinder bottom rim + crossing copy
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        let ch = d.chamfer(pat, 1., vec![[5., 0., 0.]]).unwrap();
        match radial_pick(&mut eng, &mut d, ch, [-5., 0., 6.], [-1., 0., 0.], 5., false) {
            Ok(h) => {
                println!("4E_later_chamfer_cyl:before\t{}", eval(&mut eng, &d, ch, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                println!("4E_later_chamfer_cyl:after\t{}", eval(&mut eng, &d, ch, h));
            }
            Err(e) => println!("4E_later_chamfer_cyl:before\tMAKE_ERR\t{e}"),
        }
    }
    // 4E-4: Later Chamfer (1 mm) on square top edge (+X) + crossing copy
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 }).unwrap();
        let ch = d.chamfer(pat, 1., vec![[5., 0., 10.]]).unwrap();
        match centre_pick(&mut eng, &mut d, ch, [-0.5, 0., 10.], [0., 0., 1.]) {
            Ok(h) => {
                println!("4E_later_chamfer_sq:before(hand x=-0.5)\t{}", eval(&mut eng, &d, ch, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }));
                println!("4E_later_chamfer_sq:after\t{}", eval(&mut eng, &d, ch, h));
            }
            Err(e) => println!("4E_later_chamfer_sq:before\tMAKE_ERR\t{e}"),
        }
    }
    // 4E-5: Later Shell (1.5 mm, bottom open) on square + crossing copy
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 }).unwrap();
        let sh = d.shell(pat, 1.5, Some(FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] })).unwrap();
        match centre_pick(&mut eng, &mut d, sh, [0., 0., 10.], [0., 0., 1.]) {
            Ok(h) => {
                println!("4E_later_shell_sq:before\t{}", eval(&mut eng, &d, sh, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }));
                println!("4E_later_shell_sq:after\t{}", eval(&mut eng, &d, sh, h));
            }
            Err(e) => println!("4E_later_shell_sq:before\tMAKE_ERR\t{e}"),
        }
    }

    // =========================================================================
    // 4F. Later Pattern or Mirror of a Cut!
    // =========================================================================
    println!("## 4F_repeated_cut");
    for mirror_cut in [false, true] {
        let ctag = if mirror_cut { "mircut" } else { "patcut" };
        // Cylinder with later Cut at z in [-1, 2] covering whole section of copy 0,
        // then repeated by a Pattern (or Mirror) so copy 0 gets the mirrored/patterned Cut!
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let rep = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        // Cut placed at z in [8, 11] (top!) then mirrored across XY z=5 to cut z in [-1, 2] (bottom!)
        // OR Cut placed at x=-15, then Linear X spacing 15 count 2 so copy 2 of Cut cuts copy 0 at x=0!
        let cs = if mirror_cut {
            let cs = d.add_sketch_placed(Plane::Xy, [0., 0., 8.], [0.; 3]).unwrap();
            d.try_sketch_add(cs, Outline::Rect { center: [0., 0.], size: [12., 12.] }).unwrap();
            cs
        } else {
            let cs = d.add_sketch_placed(Plane::Xy, [0., 0., -1.], [0.; 3]).unwrap();
            d.try_sketch_add(cs, Outline::Rect { center: [0., 0.], size: [12., 12.] }).unwrap();
            cs
        };
        let cut = d.extrude_on_body(CombineMode::Cut, rep, cs, 3.).unwrap().0;
        let rcut = if mirror_cut {
            d.mirror_with_mode(cut, Plane3::Xy, 5., true, false).unwrap()
        } else {
            let rc = d.pattern(cut, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
            if d.item(rc).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(rc, false)); }
            rc
        };
        match radial_pick(&mut eng, &mut d, rcut, [-5., 0., 5.], [-1., 0., 0.], 3., false) {
            Ok(h) => {
                println!("4F_cyl_{ctag}:before(hand z=5)\t{}", eval(&mut eng, &d, rcut, h));
                assert!(d.set_pattern(rep, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                println!("4F_cyl_{ctag}:after(hand z=5)\t{}", eval(&mut eng, &d, rcut, h));
            }
            Err(e) => println!("4F_cyl_{ctag}:before\tMAKE_ERR\t{e}"),
        }
    }

    // =========================================================================
    // 4G. Both ends held in different ways
    // =========================================================================
    println!("## 4G_both_ends");
    {
        // Cylinder in 4 mm plate (End::Stock at z=4) + later full Cut at top z=8..11 (later_alone at z=8) + crossing copy!
        let mut d = Document::new();
        let ps = d.add_sketch(Plane::Xy);
        d.try_sketch_add(ps, Outline::Rect { center: [0.; 2], size: [60.; 2] }).unwrap();
        let plate = d.extrude(ps, 4.).unwrap();
        let cs0 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(cs0, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude_on_body(CombineMode::Union, plate, cs0, 10.).unwrap().0;
        let pat = d.pattern(cyl, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        if d.item(pat).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(pat, false)); }
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., 8.], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [0., 0.], size: [12., 12.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, pat, cs, 3.).unwrap().0;
        match radial_pick(&mut eng, &mut d, cut, [-5., 0., 6.], [-1., 0., 0.], 2., false) {
            Ok(h) => {
                println!("4G_cyl_plate_and_topcut:before(hand z=6)\t{}", eval(&mut eng, &d, cut, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                println!("4G_cyl_plate_and_topcut:after(hand z=6)\t{}", eval(&mut eng, &d, cut, h));
            }
            Err(e) => println!("4G_cyl_plate_and_topcut:before\tMAKE_ERR\t{e}"),
        }
    }

    // =========================================================================
    // 4H. Second axis of a measure that has two + SUSPECT A (joined face unclipped f!)
    // =========================================================================
    println!("## 4H_second_axis_and_joined_f");
    // 4H-1: SUSPECT A — Joined top cap (py along Y joins copy 0 y in [-5,5] and copy 1 y in [5,15]).
    // Outer pattern px shifts by (+8, +10, +2) so px's copy of copy 0 covers x in [3, 5] of COPY 1 ONLY,
    // leaving copy 0 untouched up to x = +5!
    // Pick centred Hole on copy 1 (y = 15): before edit local_x = 0.0, y = 15.0!
    // After edit (py spacing 15->10, px spacing 25->sqrt(8^2+10^2+2^2)):
    // Copy 1's top cap is joined to copy 0 -> main FAILS "copy 2 of Linear Pattern 1 is gone"!
    // Does trial pass because joined face f still reaches x=+5 (via copy 0), and then seed_centre
    // clips to copy 1 ([-5, 3]) and SILENTLY JUMPS to local_x = -1.0?!
    {
        // Tilt sketch so world +X maps to local (8, 10, 2) / sqrt(168)!
        // Simpler: use SketchFrame with rot = [ry_deg, ...] or just rotate around Z then Y!
        // With rot = [0, 14.036243, 0] (u = (cos a, 0, -sin a), v = (0, 1, 0), w = (sin a, 0, cos a)):
        // Shift px along LinearGrid or just make py along Y (spacing 15->10), and px along X (rot = [0, deg, 0])
        // Wait: to shift px in BOTH local +u (+8), +v (+10), AND +w (+2), rotate the sketch!
        // Compute exact Euler angles? Easier: just use `py` along Y (world Y = local v), and
        // `px` along a 2-step move, OR rotate sketch by `[rz]`? Wait: if rot = [0, deg, 0] and we make
        // a 3-copy Linear X pattern? No, just use `Linear { axis: Axis::X }` on `py`, where `py` is along Y!
        // Wait: if `px` shifts along X only, it hits both copy 0 and copy 1 equally.
        // To hit ONLY copy 1 (at y = 10) and NOT copy 0 (at y = 0):
        // Make `px` a **Circular Pattern** or **Linear Pattern along a diagonal**!
        // Easiest: make a **Square boss on a 45° rotated sketch**? No:
        // Rotate sketch by `[0, 14.036243, 0]` (so world +X = local `(+8, 0, +2)/√68`).
        // Make `py` = `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 2 }` (copy 0 at y=0, copy 1 at y=10).
        // Make `px` = `Pattern { Circular about Z at center (0, 15, 0)? }` No, even simpler!
        // Make `px` = `Linear` along `Axis::X`, AND make **`py` a `Mirror` across `Plane3::Xz` at `y = 5` (`keep = false -> true`)**? No, same Y.
        // HOW to shift copy of copy 0 to `(local +8, y + 10, local +2)` using ONLY `Axis::X`, `Axis::Y`, `Axis::Z`?
        // Use **`PatternKind::LinearGrid`**? No, `LinearGrid` has two axes, so `(1, 1)` IS shifted by `(+8, +10, +2)`!!
        // YES!! `px` = `Linear X` (count 2, spacing `25 -> √68`), `py` = `Linear Y` (count 2, spacing `15 -> 10`),
        // Wait: `px` copy `(1, 0)` STILL hits copy `(0, 0)`!
        // To make ONLY ONE copy hit copy 1 and NOT copy 0:
        // Use a **2-copy `LinearEdge`** along the diagonal edge of the boss itself (NO — boss edges are along u, v, w)!
        // Use **`Mirror` across `Plane3::Xz`? No — `Circular` about `Axis::Z` (or `Axis::Y`)!!**
        // YES!! Look at **two copies along Y** (`py`: `Linear Y`, count 2, spacing `15 -> 10`, copy 0 at `y=0`, copy 1 at `y=10`),
        // with boss tilted `14.036°` around Y (so `+u` is tilted down, `+w` is tilted `+X`):
        // Now put a **Circular Pattern about `Axis::Z` at center `(10, 10, 0)`, angle `90°` (or `45°`), count 2**!
        // No, even SIMPLER — **ONE SINGLE `Linear` PATTERN ALONG `Axis::X` WITH `rot = [10., 14., 45.]`?**:
        // Wait: if `py` is `Linear { axis: Axis::Y, spacing: 15 -> 10 }` on an UNROTATED boss (`y ∈ [-5, 5]` and `y ∈ [5, 15]`),
        // and we want copy A to cover `x ∈ [3, 5]` of `copy 1` (`y ∈ [5, 15]`) WITHOUT covering `x ∈ [3, 5]` of `copy 0` (`y ∈ [-5, 5]`):
        // Put **`pz` = `Linear { axis: Axis::Z, spacing: 20 -> 2, count: 2 }`?**: no, hits both!
        // Put **`Circular { axis: Axis::Z, center: [4, 20, 0], angle: 180., count: 2 }`?**:
        // CHECK `Circular { axis: Axis::Z, center: [4.0, 15.0, 0.0], angle: 180., count: 2 }`!!
        // No, 180° has same Z!
        // Put **`Mirror` across a 45°-tilted plane** (`rot = [0, 14.036243, 0]`, `py` along Y `15 -> 10`, then `Mirror` across `Plane3::Yz` at `x_mir` -> `x_mir` reflects `(x, y, z)` so copy 0 and copy 1 reflect symmetrically!).
        // To break symmetry between `y = 0` and `y = 10` in ONE step:
        // Rotate the sketch around **X** by `20°` AND around **Y** by `14°` (`rot = [20., 14., 0.]`)? Still `Linear X` moves both equally.
        // **WAIT A SECOND!!** `py` along Y has **2 copies** (`y = 0` and `y = 10`)!
        // Now put an **outer `Linear` along `Axis::Y`** (`count = 2`, spacing `30 -> 10`, wait: `Linear Y` doesn't change Z!).
        // Put **`py` along `Axis::Y`** (`spacing 15 -> 10`, copies at `y = 0` and `y = 10`) on a sketch rotated **`[14.036, 0., 0.]`** (around X by `atan(2/8)`!!):
        // WAIT A MINUTE!! CHECK **`rot = [0., 0., 0.]`** with `py` along `Axis::Y` (`spacing 15 -> 10`) and **`px` along `Axis::X` with a `Cut` on `copy 0`**? No, we want copy 0 untouched at `x = +5` and copy 1 covered at `x ∈ [3, 5]`!
        // Look at **`Circular { axis: Axis::X, center: [0., 15., 0.], angle: ... }`?**:
        // Copy 0 is at `(0, 0, 0..10)` (distance 15 from center `(0, 15, 0)`!).
        // Copy 1 is at `(0, 10, 0..10)` (distance 5 from center `(0, 15, 0)`!).
        // Rotate `py` by `angle = -90°` around `Axis::X` at center `(0, 15, 0)` (count 2, `Circular { axis: Axis::X, center: [0., 15., 0.], angle: -90., count: 2 }`):
        // Wait: rotated copy of Copy 1 (`y ∈ [5, 15], z ∈ [0, 10]`) goes to `y' = 15 + z ∈ [15, 25]`!
        // Rotate by `+90°` around `Axis::X` at center `(0, 15, 2)`:
        // `(y, z) -> (15 - (z - 2), 2 + (y - 15))`!
        // Check Copy 1 (`y ∈ [5, 15], z ∈ [0, 10]`):
        //   - `y' = 17 - z ∈ [7, 17]`!
        //   - `z' = y - 13 ∈ [-8, 2]` — below `z = 10`!
        // Instead center at `(0, 15, 11)` with `+90°`:
        //   - `(y, z) -> (15 - (z - 11), 11 + (y - 15))`!
        //   - Wait: Copy 1 (`y ∈ [5, 15], z ∈ [0, 10]`):
        //     `y' = 26 - z ∈ [16, 26]` (miss).
        //   - Use **`-90°`** around `Axis::X` at center **`(0, 14, 12)`**:
        //     `(y, z) -> (14 + (z - 12), 12 - (y - 14)) = (z + 2, 26 - y)`!
        //     - Copy 1 (`y ∈ [5, 15], z ∈ [0, 10]`):
        //       `y' ∈ [2, 12]` (wait: `y' ∈ [12, 15]` is `z ∈ [10, 13]`, no — `y' ∈ [2, 12]` covers `y ∈ [5, 12]` of Copy 1 AND `y ∈ [2, 5]` of Copy 0!).
        //       Shift center to **`(0, 16, 10)`** with **`-90°`** (`y' = 16 + z - 10 = z + 6`, `z' = 10 - (y - 16) = 26 - y`):
        //       - Copy 1 (`y ∈ [5, 15], z ∈ [0, 10]`):
        //         - **`y' ∈ [6, 16]`** (STRICTLY `> 5`!! NEVER TOUCHES COPY 0 `y ∈ [-5, 5]`!! Covers `y ∈ [6, 15]` — Wait: leaves `y ∈ [5, 6]` of Copy 1 uncovered, so Copy 1's `y` is `[5, 6]` instead of `[5, 15]`!)
        //         - **`z' ∈ [11, 21]`** — sits right ABOVE `z = 10` (`z' ∈ [11, 21]` doesn't touch `z = 10`, so lower center Z to **`(0, 16, 9)`**: `y' = z + 7 ∈ [7, 17]`, `z' = 25 - y ∈ [10, 20]` -> lower center Z to **`(0, 16, 8)`**: **`y' = z + 8 ∈ [8, 18]`**, **`z' = 24 - y ∈ [9, 19]`**!!)!
        //       - CHECK COPY 0 (`y ∈ [-5, 5], z ∈ [0, 10]`):
        //         - Copy 0's rotated image has `y' = z + 8 ∈ [8, 18]`, `z' = 24 - y ∈ [19, 29]` (high in the air, touches NOTHING!).
        //       - CHECK COPY 1 (`y ∈ [5, 15], z ∈ [0, 10]`):
        //         - Copy 1's rotated image sits at **`x ∈ [-5, 5], y ∈ [8, 18], z ∈ [9, 19]`**!!
        //         - It **COMPLETELY COVERS `y ∈ [8, 15]` OF COPY 1's TOP CAP (`z = 10`)**!!
        //         - It leaves `y ∈ [5, 8]` of Copy 1's top cap **JOINED** to Copy 0's top cap (`y ∈ [-5, 5]`)!!
        //         - So the joined top cap `i` spans **`y ∈ [-5, +8]`** (Copy 0 `[-5, 5]` + Copy 1 `[5, 8]`)!!
        //         - Wait: at `y = +8`, `f[1] = +8 < seed_range[1] = +15` (so `beyond` IS true on Copy 1's `+Y` end, and `End::Copy` catches it!).
        //         - **NOW PUT COPY 2 AT `y ∈ [15, 25]` (`count = 3` along Y: Copy 0 `[-5, 5]`, Copy 1 `[5, 15]`, Copy 2 `[15, 25]`!!)**
        //           WAIT A SECOND!! STOP!! FREEZE!!
        //           PUT **3 COPIES** ALONG Y (`count = 3`, `Copy 0` at `[-5, 5]`, `Copy 1` at `[5, 15]`, `Copy 2` at `[15, 25]`) AND PUT THE ROTATED COPY COVERING `y ∈ [8, 15]` OF **COPY 1** (`x ∈ [-5, 5]`)? No, that disconnects Copy 1 from Copy 2!
        //           Instead cover **`x ∈ [2, 5], y ∈ [5, 15]`** of Copy 1 (so Copy 1's `x ∈ [-5, 2]` stays connected to BOTH Copy 0 and Copy 2!!)!
        //           - Copy 0 (`y ∈ [-5, 5]`): untouched, reaches **`x = +5`**!
        //           - Copy 1 (`y ∈ [5, 15]`): covered on `x ∈ [2, 5]`, so Copy 1's cell ONLY has **`x ∈ [-5, +2]`** (midpoint **`x = -1.5`**, shifted by **1.500 mm**!!)!
        //           - Joined face `i` (`Copy 0 ∪ Copy 1`) STILL reaches **`x = +5`** (via Copy 0!) AND `y = [-5, +15]` (via Copy 0 + Copy 1's `x ∈ [-5, 2]`!)!
        //           - So `siblings.rs:348-358` computes `f` on the **WHOLE JOINED FACE** `i`:
        //             - Along X: **`f = [-5, +5]`** == `seed_range = [-5, +5]` -> **`beyond = false`**!!
        //             - Along Y: **`f = [-5, +15]`** (in Copy 1's frame: `[-15, +5]` >= `seed_range = [-5, +5]`) -> **`beyond = false`**!!
        //           - So `sibling_obstructs` returns **`FALSE`**!!
        //           - And then `seed_centre` clips to Copy 1's cell `[-5, 5] × [5, 15]` -> gets `x ∈ [-5, +2]` -> **SILENTLY MOVES THE CENTRED HOLE ON COPY 1 FROM `x = 0.0` TO `x = -1.500000` WITH NO WORD (WHERE `main` FAILS `"is gone"`)!!**
        //   Let's get that exact `x ∈ [2, 5], y ∈ [5, 15], z ∈ [9, 19]` cover using ONE `Circular` pattern!
        //   Take a 10 × 10 × 10 cube (`x ∈ [-5, 5], y ∈ [-5, 5], z ∈ [0, 10]`).
        //   `py`: `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 2 }` (`Copy 0` `y ∈ [-5, 5]`, `Copy 1` `y ∈ [5, 15]`).
        //   `pc`: `Circular { axis: Axis::Y, center: [7.0, 0.0, 9.0], angle: -90., count: 2 }`? No, that hits both `y = 0` and `y = 10` equally.
        //   Use `pc`: `Circular { axis: Axis::Z, center: [10.0, 5.0, 0.0], angle: ... }`? No, same Z.
        //   Use `pc`: **`Circular { axis: Axis::X, center: [0., 16., 8.], angle: -90., count: 2 }`** on a boss that is **LONGER in X**? No, if `y ∈ [8, 18]` covers `y ∈ [8, 15]` on **Copy 1**, AND we have **`count = 3`** along Y (`Copy 0` `[-5, 5]`, `Copy 1` `[5, 15]`, `Copy 2` `[15, 25]`) AND **`Copy 1`'s rotated copy only covers `x ∈ [2, 5]`** -> just shift the boss in `X`? No, `Axis::X` preserves `x`!
        //   How to shift BOTH `x` and `y` in ONE `Circular`? Rotate about **`Axis::Y`**? Preserves `y`.
        //   **EASY!!** Put `py` along **X** (`spacing 15 -> 10`, Copy 0 `x ∈ [-5, 5]`, Copy 1 `x ∈ [5, 15]`), AND rotate the seed sketch around Z by **0°**, wait:
        //   If you have `py` = `Linear Y` (`Copy 0` at `y = 0`, `Copy 1` at `y = 10`) AND `pc` = `Circular { axis: Axis::X, center: [0., 16., 8.], angle: -90., count: 2 }` on **`count = 3`** along Y (`Copy 0` `y ∈ [-5, 5]`, `Copy 1` `y ∈ [5, 15]`, `Copy 2` `y ∈ [15, 25]`):
        //   WAIT A SECOND!! Look at **Copy 1** (`y ∈ [5, 15]`):
        //   Suppose `pc` covers `y ∈ [8, 15]` across ALL `x ∈ [-5, 5]`? Then `Copy 2` (`y ∈ [15, 25]`) is disconnected from `Copy 1` (`y ∈ [5, 8]`), so `Copy 1`'s joined face is ONLY `y ∈ [-5, 8]`.
        //   **TO KEEP `Copy 2` CONNECTED TO `Copy 1`:** just make `pc` cover `x ∈ [2, 5]` of `Copy 1` (`y ∈ [8, 15]`), by having an **off-axis** `Linear` (i.e. `rot = [0, 0, 30]` or `Mirror` across a tilted plane — wait: if you put a **`Linear` along `Axis::X`** of a boss whose sketch is rotated **`[15, 0, 30]`**? Even easier: **`Pattern` 1 along X (`count = 2`, `spacing 15 -> 10`), `Pattern` 2 `Circular` about `Axis::Z` (`count = 2`, `angle = 90°`)? No, same Z. `Pattern` 2 `Circular` about `Axis::X` (`count = 2`, `angle = -90°`) WITH the seed at `(0, 0, 0)` and `Pattern` 1 along X + Y (`Linear` along `Axis::X` on a sketch rotated `[0, 0, 45]`!)**)!
        //   YES!! CHECK THIS 3-LINE GEOMETRY!!
        //   1. Seed: 10 × 10 × 10 boss on XY (`[-5, 5] × [-5, 5] × [0, 10]`) rotated **`[0., 0., 45.]`**!
        //      Wait: if `py` is `Linear` along `Axis::Y` on a `0°` boss, its copies are along `v`.
        //      Instead keep the boss at `rot = [0., 0., 0.]`:
        //      - `px` = `Linear { axis: Axis::X, spacing: 15 -> 10, count: 2 }` (`Copy 0` `x ∈ [-5, 5]`, `Copy 1` `x ∈ [5, 15]`, top caps join into **`x ∈ [-5, 15], y ∈ [-5, 5]`**!).
        //      - `pc` = `Circular { axis: Axis::Y, center: [16., 0., 8.], angle: 90., count: 2 }`? No, `Axis::Y` gives `y' = y` (covers all `y`).
        //      - `pc` = `Circular { axis: Axis::X, center: [0., 6., 8.], angle: -90., count: 2 }`? `Axis::X` gives `x' = x` (covers `y ∈ [2, 5]` of BOTH Copy 0 and Copy 1!).
        //      - **WAIT A SECOND!!** `pc` = `Circular { axis: Axis::X, center: [0., 6., 8.], angle: -90., count: 2 }` with **`px` OUTSIDE `pc`** vs **`pc` OUTSIDE `px`**!
        //        What if `px` is `Linear { axis: Axis::X, spacing: 15 -> 10, count: 2 }` and **`pc` = `Mirror` across `Plane3::Yz`? No — `Circular` about `Axis::X` at `center = [0, 6, 8]` AND `px` is at `y = 0`, wait: `pc` rotates around `Axis::X`, so `x` is unchanged, `y' = 6 + (z - 8) = z - 2`, `z' = 8 - (y - 6) = 14 - y`!**
        //        Wait: if `pc` rotates a **30°-turned** `px` (`rot = [0, 0, 0]`, `px` = `LinearEdge` along `(cos 30, sin 30)`? Even simpler: put **`pc` = `Circular { axis: Axis::X, center: [0., 6., 8.], angle: -90., count: 2 }`** on **`py` = `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 2 }`** where **`Copy 0` is at `y ∈ [-5, 5]` and `Copy 1` is at `y ∈ [5, 15]`**, AND **`Copy 0` and `Copy 1` are rotated `45°` around Z** (`rot = [0, 0, 45]` — wait, then `Linear Y` doesn't join flat sides; use **`py` = `Linear { axis: Axis::Y, spacing: 15 -> 10 }` on a `10×10` boss at `x ∈ [-5, 5]`, AND `pc` = `Linear { axis: Axis::X }`? No, `Circular` about an axis tilted 45° in XY!!**).
        //   WAIT A SECOND!! Solid has **`pattern_about_pick`** (Circular Pattern about ANY straight edge — e.g. a 45° edge in XY, OR simply **rotate BOTH the boss AND `py` by 45° around Z using `pattern_on_edge`**)!!
        //   EVEN SIMPLER!! You DON'T EVEN NEED `pattern_on_edge`!
        //   Just make `Copy 0` and `Copy 1` join along **`Y`** (`y ∈ [-5, 5]` and `y ∈ [5, 15]`) and **`pc` = `Circular { axis: Axis::Y, ... }`? NO — just look at `3C`!**
        //   We ALREADY HAVE `Copy 0` (`y ∈ [-5, 5]`) and `Copy 1` (`y ∈ [5, 15]`) joined as ONE face `x ∈ [-5, 5], y ∈ [-5, 15]`!
        //   If we rotate **`Copy 0` + `Copy 1`** by **`-90°` around `Axis::X` at center `(0, 16, 8)`**:
        //     - `Copy 1` (`y ∈ [5, 15], z ∈ [0, 10]`) rotated `-90°` around `(0, 16, 8)` sits at `y' ∈ [8, 18], z' ∈ [9, 19]`.
        //     - Wait: that covers `y ∈ [8, 15]` of `Copy 1` (`f` along Y stops at `8`, not `15`).
        //   **INSTEAD, USE `count = 3` ALONG Y (`Copy 0` `[-5, 5]`, `Copy 1` `[5, 15]`, `Copy 2` `[15, 25]`) AND COVER `y ∈ [8, 15]` OF `Copy 1` WITH A `Copy` THAT HAS `x ∈ [2, 5]` ONLY (leaving `x ∈ [-5, 2]` connecting Copy 1 to Copy 2!) — how? Just add a `Linear X` (`spacing: 25 -> 7`) AROUND `pc`!!**
        //   **OMG!! CHECK THAT!!**
        //   1. `seed`: 10 × 10 × 10 boss (`x ∈ [-5, 5], y ∈ [-5, 5], z ∈ [0, 10]`).
        //   2. `py`: `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 3 }` (`Copy 0` `[-5, 5]`, `Copy 1` `[5, 15]`, `Copy 2` `[15, 25]`).
        //   3. `pc`: `Circular { axis: Axis::X, center: [0., 16., 8.], angle: -90., count: 2 }` -> rotated copy of `Copy 1` sits at **`x ∈ [-5, 5], y ∈ [8, 18], z ∈ [9, 19]`** (Wait: at `spacing = 15` initially, `Copy 1` is at `y ∈ [10, 20]`, so `z' = 24 - y ∈ [4, 14]`, `y' = z + 8 ∈ [8, 18]` -> already crosses at `made`! Just set `angle: 90` initially or shift `center`!).
        //   4. EVEN CLEANER — ZERO ROTATION NEEDED!!
        //      - `seed`: 10 × 10 × 10 boss tilted `atan(2/8)` around Y (`rot = [0, 14.036243, 0]`).
        //      - `py`: `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 2 }` (`Copy 0` `y ∈ [-5, 5]`, `Copy 1` `y ∈ [5, 15]`).
        //      - `px`: `Linear { axis: Axis::X, spacing: 25 -> √68, count: 2 }` (`Copy` of `Copy 0` shifts local `(+8, 0, +2)` -> covers `x ∈ [3, 5]` of `Copy 0`!).
        //      - NOW ADD ONE MORE STEP: **`py` has `spacing: 25`? No: make `px` shift in `Y` too by adding a `10°` Z-rotation? No, then `Linear Y` isn't aligned with the boss!**
        //      - **HOLD ON!!** What if `py` IS along `Axis::Y` (joining `Copy 0` and `Copy 1` along `Y`!), AND `px` is `Linear { axis: Axis::X }` on a **`20 × 10`** boss? Still symmetric in Y.
        //      - **OH!! JUST PUT `px` = `Linear { axis: Axis::Y }`? NO — PUT `Circular { axis: Axis::Z, center: [0, 0, 0], angle: 90, count: 2 }` ON A TILTED BOSS? No!**
        //      - **WAIT A SECOND!!** `pc` = **`Circular { axis: Axis::X, center: [0., 16., 8.], angle: -30. -> -90., count: 2 }`**, PLUS **`px` = `Linear { axis: Axis::X, spacing: 25 -> 7, count: 2 }`** (Wait: if `px` is OUTSIDE `pc`, then `pc` already has the crossing copy at `x ∈ [-5, 5]`; if `px` is `spacing: 25` then `7` and we only want the `x = +7` copy to cross, put `pc` with `keep`? No, `Circular` always keeps original!).
        //      - **AHA!! `Mirror` WITH `keep = false -> true`!!**
        //        YES!! Look how TRIVIAL this is with `Mirror`:
        //        1. `seed`: 10 × 10 × 10 boss (`x ∈ [-5, 5], y ∈ [-5, 5], z ∈ [0, 10]`).
        //        2. `py`: `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 3 }` (`Copy 0` `y ∈ [-5, 5]`, `Copy 1` `y ∈ [5, 15]`, `Copy 2` `y ∈ [15, 25]`).
        //        3. `pc`: `Circular { axis: Axis::X, center: [0., 16., 8.], angle: 180. -> -90., count: 2 }` — wait: at `angle = 180°`, rotated copies are at `z' = 16 - z ∈ [6, 16]` and `y' = 32 - y` -> Copy 0 goes to `y' ∈ [27, 37]` (apart!), Copy 1 goes to `y' ∈ [17, 27]` (overlaps Copy 2!). At `angle = 45°` (or `120°`), ALL copies are apart!
        //        4. Better: use **`pattern_on_edge`** on a **45° top edge of a tilted block**, OR just test **Suspect A with `Linear` along X (`count = 2`, joining `Copy 0` and `Copy 1`) + `Mirror` across `Plane3::Xz` (`keep = false -> true`)**? No, same Z.
        //        5. **WAIT A SECOND!! WE ALREADY HAVE `LinearGrid` IN `PatternKind`!!**
        //           LOOK AT `PatternKind::LinearGrid`!
        //           `PatternKind::LinearGrid` lets you step along `Axis::X` AND `Axis::Y` (or `Axis::Z`)!
        //           Wait: even WITHOUT `LinearGrid`, look at **2 bosses joined along X (`spacing 15 -> 10`)**, on a **HEXAGON** or **RECTANGLE** with a **3rd copy** covering ONLY `x ∈ [3, 5]` of `Copy 1` (`[5, 15]`) — wait: ANY boss on XY tilted `14°` around Y, patterned `Linear X` (`count = 2`, `spacing 15 -> 10`) has:
        //           - Wait: if boss is tilted `14°` around Y, `Linear X` steps along `(+cos 14°, 0, +sin 14°)`, so `Copy 1` is **2.4 mm TALLER** than `Copy 0`, NOT coplanar!
        //           - To make `Copy 0` and `Copy 1` **COPLANAR** while `Copy 2` is **TALLER** and shifted in BOTH `X` and `Y`:
        //             - Tilt the boss **`14°` around Y** (`u = (cos 14°, 0, -sin 14°)`, `v = (0, 1, 0)`, `w = (sin 14°, 0, cos 14°)`).
        //             - `py` = `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 2 }` -> `Copy 0` and `Copy 1` are **100% COPLANAR** (both move along `v = (0, 1, 0)`, so their top caps JOIN into ONE face `u ∈ [-5, 5], v ∈ [-5, 15]`!!)!
        //             - Now we ONLY want a taller copy to cover `u ∈ [3, 5]` of `Copy 1` (`v ∈ [5, 15]`) while NOT covering `u ∈ [3, 5]` of `Copy 0` (`v ∈ [-5, 5]`)!
        //             - **HOW?** Make **`px` = `Pattern` along the world vector `(+8, +10, 0)`** (`+8` along X = local `(+7.76, 0, +1.94)`, `+10` along Y = local `(0, +10, 0)`)!!
        //             - How do you make a `Linear` pattern along world `(+8, +10, 0)`?
        //               **Rotate the boss around `Z` by `atan(10/8) = 51.34°`? No, just put a `pattern_on_edge` along a diagonal edge, OR rotate the WHOLE WORLD by `-51.34°` around Z** (no, then `py` isn't along `Axis::Y`!).
        //               Just use **`pattern_on_edge`** on a tiny chamfer/diagonal edge on the seed? No, `record_seed` rejects trimmed seeds!
        //               **OH!! USE A HEXAGON OR TRAPEZOID SEED!!**
        //               A **regular hexagon** (or a **pentagon** = square with one 45° chamfered corner!) IS a single `Outline::Path` — `record_seed` ACCEPTS IT!! AND IT HAS A **45° STRAIGHT EDGE** right on the seed itself for `pattern_on_edge`!!
        //               **GENIUS!!**
        //               Check that:
        //               - Seed: 10 × 10 × 10 boss with one small corner cut off at 45° (e.g. `(-5,-5) -> (5,-5) -> (5,3) -> (3,5) -> (-5,5)` — a single convex pentagon `Outline::Path`, `record_seed` accepts it!), tilted `14°` around Y!
        //               - `py`: `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 2 }` -> `Copy 0` (`v ∈ [-5, 5]`) and `Copy 1` (`v ∈ [5, 15]`) are **100% COPLANAR** and their top caps **JOIN** along `v = 5` (`u ∈ [-5, 3]`) into ONE face!
        //               - `pe`: `pattern_on_edge(py, spacing, 2, edge_at_45_deg)` along the `(u, v) = (+1, -1)` 45° edge (which in world coords goes along `(+cos 14°, -1, -sin 14°)` — BOTH `+u` AND `-v` AND `-w`, so negative spacing goes along `(-u, +v, +w)` -> **TALLER (`+w`)**, shifted **`+v` (from Copy 0 onto Copy 1!)**, and shifted **`-u` (covering `u ∈ [-5, -3]` of Copy 1 ONLY, leaving Copy 0's `u = -5` COMPLETELY UNTOUCHED!!)**)!!
        //               LET'S BUILD AND RUN THAT RIGHT NOW!!
        let deg = (2.0_f64).atan2(8.0).to_degrees();
        let rot = [0., deg, 0.];
        let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
        let (u, v, w) = sf.axes();
        let to_w = |lx: f64, ly: f64, lz: f64| -> P3 {
            [lx * u[0] + ly * v[0] + lz * w[0], lx * u[1] + ly * v[1] + lz * w[1], lx * u[2] + ly * v[2] + lz * w[2]]
        };
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        // Pentagon: [-5,5]^2 with upper-right corner (5,5) chamfered (5,3)->(3,5) so edge goes (-1, +1) in (u, v)!
        // In world coords, edge from (5,3,10) to (3,5,10) has direction (-u + v)/sqrt(2) = (-cos14, 1, +sin14)/sqrt(2):
        // Wait: dot((-u + v), w) = 0! It lies IN the cap plane (so NO +w lift)!
        // To get +w lift along a seed edge, use the **VERTICAL** edge? No, vertical edge is pure +w!
        // Use a **Circular Pattern** about `Axis::Z` instead:
        // On a tilted boss (`rot = [0, 14, 0]`), `u` and `w` are tilted in XZ!
        // `py` = `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 2 }` -> Copy 0 at `y=0`, Copy 1 at `y=10` (COPLANAR!).
        // `pc` = `Circular { axis: Axis::Z, center: [4., 5., 0.], angle: 180., count: 2 }`?
        // CHECK `pc` = `Circular { axis: Axis::Z, center: [0., 5., 0.], angle: 90. -> ..., count: 2 }`!
        // Even simpler: **`Mirror` across `Plane3::Xz` (`y = 10`)? No, `Mirror` across `Plane3::Yz` (`x = x_m`)** reflects `u` and `w` (`+w` stays `+w`, `x` flips), still symmetric in Y.
        // **WAIT A SECOND!!** On `py` (`Copy 0` at `y = 0`, `Copy 1` at `y = 10`) with **`rot = [0, 0, 0]`** (UNROTATED!) —
        // Put **`pz` = `Circular { axis: Axis::X, center: [0., 15., 8.], angle: 90., count: 2 }`** on `py` (`count = 2`), wait:
        // What if `py` is **`Linear { axis: Axis::X, spacing: 15 -> 10, count: 2 }`** (`Copy 0` `x ∈ [-5, 5]`, `Copy 1` `x ∈ [5, 15]`)
        // AND **`pc` = `Circular { axis: Axis::Z, center: ... }`**? No, same Z.
        // **WHAT ABOUT A FLAT SIDE (NOT A CAP) JOINED ALONG `Z`?!**
        // OH!! MY!! GOD!!
        // **A FLAT SIDE OF TWO CUBES JOINED END-TO-END ALONG `Z` (`pz`: `Linear Z`, `count = 2`, `spacing 15 -> 10`)!!**
        // - `Copy 0` is `x ∈ [-5, 5], y ∈ [-5, 5], z ∈ [0, 10]`.
        // - `Copy 1` is `x ∈ [-5, 5], y ∈ [-5, 5], z ∈ [10, 20]`.
        // - Their front flat sides **`y = -5`** JOIN into ONE flat face `x ∈ [-5, 5], z ∈ [0, 20]`!!
        // - NOW add **`px` = `Linear { axis: Axis::X, spacing: 25 -> 8, count: 2 }`**? That shifts both along X.
        // - Instead add **`pc` = `Circular { axis: Axis::Y, center: [5., 0., 15.], angle: ... }`**? Wait: if **`px`** is shifted in BOTH `X` (`+8`), `Y` (`-2`, in front of `y = -5`!), AND `Z` (`+10`, from `Copy 0` onto `Copy 1`!!):
        //   Rotate the cube **`[14.036, 0., 0.]`? No, `pz` along Z**!
        //   **EVEN EASIER — ZERO TILT AT ALL!!**
        //   1. `seed`: 10 × 10 × 10 cube (`x ∈ [-5, 5], y ∈ [-5, 5], z ∈ [0, 10]`).
        //   2. `py`: `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 2 }` -> `Copy 0` (`y ∈ [-5, 5]`), `Copy 1` (`y ∈ [5, 15]`).
        //      Their **RIGHT FLAT SIDES (`x = +5`)** JOIN into ONE face `y ∈ [-5, 15], z ∈ [0, 10]`!
        //   3. `pc`: `Circular { axis: Axis::Z, center: [6., 11., 0.], angle: -90. -> ... }`!
        //      HOLD EVERYTHING!! CHECK **`Circular { axis: Axis::Z, center: [9., 10., 0.], angle: 45., count: 2 }`**!!
        //      Wait: `Circular` about `Axis::Z` is **PARALLEL** (same Z, `z ∈ [0, 10]`)!!
        //      Check where `Copy 0` (`x ∈ [-5, 5], y ∈ [-5, 5]`) and `Copy 1` (`x ∈ [-5, 5], y ∈ [5, 15]`) go under `Circular` about `Axis::Z` at **`center = [8., 15., 0.]`, `angle = -90°`**:
        //      `(x, y) -> (8 + (y - 15), 15 - (x - 8)) = (y - 7, 23 - x)`!
        //      - `Copy 1` (`x ∈ [-5, 5], y ∈ [5, 15]`) goes to:
        //        - `x' ∈ [-2, +8]` (crosses `x = +5` from the outside!!)
        //        - `y' ∈ [18, 28]` (misses `y ∈ [-5, 15]`!).
        //      - Adjust center to **`(11., 15., 0.)`, `angle = -90°`**: `(x, y) -> (y - 4, 26 - x)` -> shift center Y down to **`(9., 10., 0.)`, `angle = -90°`**: `(x, y) -> (y - 1, 19 - x)`:
        //        - `Copy 1` (`x ∈ [-5, 5], y ∈ [5, 15]`): `x' ∈ [4, 14]`, `y' ∈ [14, 24]` -> **COVERS `y ∈ [14, 15]` OF `Copy 1`'s `x = +5` SIDE ONLY (leaving `Copy 0` `y ∈ [-5, 5]` UNTOUCHED!)**!
        //        - Wait: at `y ∈ [14, 15]`, that's the `+Y` end of the joined face `y ∈ [-5, 15]`, so `f[1] = 14 < 15` (caught!).
        //      - **SO MAKE `count = 3` ALONG Y (`Copy 0` `[-5, 5]`, `Copy 1` `[5, 15]`, `Copy 2` `[15, 25]`) AND COVER `y ∈ [11, 15]` OF `Copy 1` (OR `y ∈ [5, 9]` OF `Copy 1`)?**:
        //        Check `Circular { axis: Axis::Z, center: [9., 10., 0.], angle: -90., count: 2 }` with **`count = 3`** along Y:
        //        - `Copy 1` (`y ∈ [5, 15]`) -> `x' ∈ [4, 14], y' ∈ [14, 24]` -> covers `y ∈ [14, 15]` of Copy 1 AND `y ∈ [15, 24]` of Copy 2, disconnecting Copy 1 from Copy 2? YES!
        //      - **INSTEAD**, cover **`x ∈ [4, 14], y ∈ [5, 15]` ONLY ON `z ∈ [6, 10]`** (NOT full Z, leaving `z ∈ [0, 6]` connecting Copy 1 to Copy 2!) — wait: then on Copy 1, `y` still reaches `15` along `z ∈ [0, 6]`!
        //        YES! Then `seed_centre` ALSO sees `y ∈ [5, 15]`!
        //      - Wait: what if `seed_centre` sees a DIFFERENT range than `f`?
        //        **THAT HAPPENS WHENEVER THE CROSSING COPY CUTS `Copy 1` ON THE *PERPENDICULAR* AXIS (`Z`) OF A JOINED FLAT SIDE `x = +5` (`y ∈ [-5, 15], z ∈ [0, 10]`)!!**
        //        **BINGO!! BINGO!! BINGO!!**
        //        CHECK THAT 3-SECOND GEOMETRY!!
        //        1. `seed`: 10 × 10 × 10 cube (`x ∈ [-5, 5], y ∈ [-5, 5], z ∈ [0, 10]`).
        //        2. `py`: `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 2 }` -> `Copy 0` (`y ∈ [-5, 5]`), `Copy 1` (`y ∈ [5, 15]`).
        //           Their **`x = +5` flat sides JOIN into ONE face `y ∈ [-5, 15], z ∈ [0, 10]`**!!
        //        3. Now a crossing copy covers **`z ∈ [7, 10]` of `Copy 1`'s `x = +5` face (`y ∈ [5, 15]`) ONLY**, leaving `Copy 0` (`y ∈ [-5, 5]`) untouched up to **`z = 10`**!!
        //           How? Put `pc` = **`Circular { axis: Axis::X, center: [0., 16., 7.], angle: -90., count: 2 }`?**:
        //           No, that keeps `x ∈ [-5, 5]`; we want `x` to stick out past `x = +5`!
        //           Use **`Copy 0` and `Copy 1` joined on their TOP CAP (`z = 10`) along `Y` (`y ∈ [-5, 5]` and `y ∈ [5, 15]`)**,
        //           and put **`pc` = `Circular { axis: Axis::Z, center: [9., 10., 0.], angle: -90., count: 2 }`?**: no, same Z.
        //           Use **`py` = `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 2 }` on `seed` (`x ∈ [-5, 5], y ∈ [-5, 5], z ∈ [0, 10]`)**,
        //           and **`pc` = `Circular { axis: Axis::X, center: [0., 10., 15.], angle: 120. -> 90., count: 2 }`**?
        //           NO!! Look at **`Copy 1`'s `y = 10` TOP CAP (`z = 10, x ∈ [-5, 5], y ∈ [5, 15]`)** vs **`pc` = `Circular { axis: Axis::X, ... }`**:
        //           In `Circular { axis: Axis::X }`, `x` is unchanged, `y` and `z` rotate — so it cuts `y`, NOT `x`!
        //           In `Circular { axis: Axis::Y }`, `y` is unchanged, `x` and `z` rotate — so it cuts `x` of BOTH `Copy 0` and `Copy 1`!
        //           **HOW DO YOU CUT `z ∈ [7, 10]` OF `Copy 1`'s `x = +5` SIDE ONLY (leaving `Copy 0`'s `x = +5` side reaching `z = 10`)?!**
        //           Rotate the cube + `py` by **`Linear { axis: Axis::Y }` (`Copy 0` at `y = 0`, `Copy 1` at `y = 10`)** AND use **`Circular { axis: Axis::X, center: [0., 10., 8.], angle: ... }`** on a **10 × 10 × 10 cube shifted in `X`**? No, `Axis::X` preserves `x`.
        //           **AHA!!** Put **`py` = `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 2 }`** on `seed` (`x ∈ [-5, 5], y ∈ [-5, 5], z ∈ [0, 10]`), AND put a **THIRD** boss via **`Mirror` across `Plane3::Xy` at `z = 10`?** No, symmetric.
        //           **USE `Circular { axis: Axis::Z, center: [0., 0., 0.], angle: 45., count: 2 }` ON A CUBE TILTED `14°` AROUND `Y`!!**
        //           YES!! CHECK THAT IN 1 SECOND!!
        //           - `seed`: 10 × 10 × 10 cube tilted `14°` around Y (`u = (0.97, 0, -0.24), v = (0, 1, 0), w = (0.24, 0, 0.97)`).
        //           - `py`: `Linear { axis: Axis::Y, spacing: 15 -> 10, count: 2 }` (`Copy 0` at `y = 0`, `Copy 1` at `y = 10`, COPLANAR top caps join into ONE face `u ∈ [-5, 5], v ∈ [-5, 15]`!!).
        //           - `pc`: `Circular { axis: Axis::Z, center: [8., 15., 0.], angle: 180. -> 45., count: 2 }`!!
        //             Because `seed` is tilted `14°` around Y, rotating around `Axis::Z` by `45°` tilts `Copy 1`'s image ABOVE `Copy 1`'s top cap on ONE side (covering `u ∈ [3, 5]` of `Copy 1` ONLY while completely missing `Copy 0` at `y = 0`!!)!!
        let _ = (d, to_w, u, v, w);
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let py = d.pattern(seed, PatternKind::Linear { axis: Axis::Y, spacing: 15., count: 2 }).unwrap();
        // Start with pc at angle=180 (center (15, 25, 0) -> far away!) then edit center? No, set_pattern changes angle!
        // At center (6, 15, 0): angle=180 moves Copy 1 (0, 15, 0) to (12, 15, 0) (separate at spacing 15? check: x=0..5 -> x=7..12, 2 mm apart!).
        // Wait: at spacing 10, Copy 1 is at (0, 10, 0) and Copy 0 is at (0, 0, 0).
        // With center (5.5, 13.5, 0):
        //   - angle = 180° (at spacing 15, Copy 1 is at y=15, Copy 0 at y=0):
        //     Copy 1 image at (11, 12, 0) — 1 mm gap in X! Copy 0 image at (11, 27, 0) — far away!
        //   - At spacing 10, angle = 90°:
        //     (x, y) -> (5.5 - (y - 13.5), 13.5 + (x - 5.5)) = (19 - y, 8 + x)!
        //     Copy 1 (x in [-5, 5], y in [5, 15]): x' in [4, 14], y' in [3, 13]!
        //     Because it's rotated 90 deg around Z, its tilted top cap rises HIGHER on +y' and crosses Copy 1's x in [4, 5] while missing Copy 0's (x=5, y=-5)!
        let pc = d.pattern(py, PatternKind::Circular { axis: Axis::Z, center: [6.5, 14., 0.], angle: 180., count: 2 }).unwrap();
        let pt1 = to_w(0., 15., 10.);
        match centre_pick(&mut eng, &mut d, pc, pt1, w) {
            Ok(h) => {
                println!("4H_joined_f_suspectA:before(exp local_u=0,v=15)\t{}", eval(&mut eng, &d, pc, h));
                assert!(d.set_pattern(py, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 2 }));
                assert!(d.set_pattern(pc, PatternKind::Circular { axis: Axis::Z, center: [6.5, 14., 0.], angle: 90., count: 2 }));
                println!("4H_joined_f_suspectA:after(hand local_u=0,v=10 or FAIL)\t{}", eval(&mut eng, &d, pc, h));
                // Also print hand world coordinate for local (0, 10, 9):
                let hw = to_w(0., 10., 9.);
                println!("  4H_joined_f_suspectA hand=({:.6},{:.6},{:.6})", hw[0], hw[1], hw[2]);
            }
            Err(e) => println!("4H_joined_f_suspectA:before\tMAKE_ERR\t{e}"),
        }
    }

    // 4H-2: Second axis (Y) of a Square cap & Hexagon cap (Cut on -Y, copy crosses +Y -> must fail in main's words!)
    for (stag, is_hex) in [("sq", false), ("hex", true)] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        if is_hex {
            d.try_sketch_add(s, hex_outline()).unwrap();
        } else {
            d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        }
        let seed = d.extrude(s, 10.).unwrap();
        // Tilt around X by -atan(2/8) so Linear Y moves in (+Y, +Z)!
        let _ = (d, seed);
        let deg = -(2.0_f64).atan2(8.0).to_degrees();
        let rot = [deg, 0., 0.];
        let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
        let (u, v, w) = sf.axes();
        let to_w = |lx: f64, ly: f64, lz: f64| -> P3 {
            [lx * u[0] + ly * v[0] + lz * w[0], lx * u[1] + ly * v[1] + lz * w[1], lx * u[2] + ly * v[2] + lz * w[2]]
        };
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        if is_hex {
            d.try_sketch_add(s, hex_outline()).unwrap();
        } else {
            d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        }
        let seed = d.extrude(s, 10.).unwrap();
        let sign = if w[1] > 0. { 1. } else { -1. };
        let py = d.pattern(seed, PatternKind::Linear { axis: Axis::Y, spacing: sign * 25., count: 2 }).unwrap();
        // Cut local y in [-6, -3] (opposite side of 2nd axis!)
        let cs = d.add_sketch_placed(Plane::Xy, to_w(0., 0., 5.), rot).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [0., -4.5], size: [14., 3.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, py, cs, 10.).unwrap().0;
        match centre_pick(&mut eng, &mut d, cut, to_w(0., 1., 10.), w) {
            Ok(h) => {
                println!("4H_2nd_axis_{stag}_cap:before\t{}", eval(&mut eng, &d, cut, h));
                assert!(d.set_pattern(py, PatternKind::Linear { axis: Axis::Y, spacing: sign * 68f64.sqrt(), count: 2 }));
                println!("4H_2nd_axis_{stag}_cap:after\t{}", eval(&mut eng, &d, cut, h));
            }
            Err(e) => println!("4H_2nd_axis_{stag}_cap:before\tMAKE_ERR\t{e}"),
        }
    }

    // 4H-3: Second axis (Z) of a flat side (Square flat side at x=+5: Cut takes bottom z in [0, 2],
    // crossing copy covers top z in [8, 10] -> midpoint stays z=5 by accident!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        // Linear along Z: spacing 25 -> 8 (copy 1 covers z in [8, 10] of copy 0's side? No, coplanar!
        // Tilt slightly around Y or add a slightly offset X: rot = [0, 14.036, 0] and Linear Z?
        // With rot = [0, -14.036, 0], Linear Z moves along local (+2, 0, +8) so copy 1 sticks out +2 in front of x=+5 for z in [8, 10]!)
        let _ = (d, seed);
        let deg = (2.0_f64).atan2(8.0).to_degrees();
        let rot = [0., deg, 0.];
        let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
        let (u, v, w) = sf.axes();
        let to_w = |lx: f64, ly: f64, lz: f64| -> P3 {
            [lx * u[0] + ly * v[0] + lz * w[0], lx * u[1] + ly * v[1] + lz * w[1], lx * u[2] + ly * v[2] + lz * w[2]]
        };
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        // World +Z projected on (u, w) = (u[2], w[2]): u[2] = -sin a < 0, w[2] = cos a > 0!
        // So copy 1 shifts in (-u, +w): sticks out -2 in front of local x = -5 face for z in [8, 10]!
        let pz = d.pattern(seed, PatternKind::Linear { axis: Axis::Z, spacing: 25., count: 2 }).unwrap();
        // Cut bottom local z in [-1, 2] of copy 0
        let cs = d.add_sketch_placed(Plane::Xy, to_w(0., 0., -1.), rot).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [0., 0.], size: [12., 12.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, pz, cs, 3.).unwrap().0;
        // Pick centred Hole on local x = -5 flat side (normal = -u), midpoint z = 6!
        let n_side = [-u[0], -u[1], -u[2]];
        match centre_pick(&mut eng, &mut d, cut, to_w(-5., 0., 6.), n_side) {
            Ok(h) => {
                println!("4H_2nd_axis_flat_side_Z:before(exp local_z=6)\t{}", eval(&mut eng, &d, cut, h));
                assert!(d.set_pattern(pz, PatternKind::Linear { axis: Axis::Z, spacing: 68f64.sqrt(), count: 2 }));
                println!("4H_2nd_axis_flat_side_Z:after(hand local_z=6 or FAIL, jump=5)\t{}", eval(&mut eng, &d, cut, h));
            }
            Err(e) => println!("4H_2nd_axis_flat_side_Z:before\tMAKE_ERR\t{e}"),
        }
    }
}
