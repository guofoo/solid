//! Review DR Read 2 — Item 4b follow-up:
//! 1) Suspect B: partial stock BEFORE repeat on mirrored copy (NO wrap_body!)
//! 2) Suspect A: joined top cap (copy 0 + copy 1 along Y) where crossing copy covers ONLY copy 1's x in [3, 5]
//! 3) 4E later Fillet / Chamfer / Hole / Shell that genuinely builds after edit (pick at -X away from crossing copy!)
//! 4) 4A (two later Cuts), 4B (non-convex L Cut), 4F (Pattern/Mirror of Cut) on tilted Square cap & Circular Pattern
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

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    let mut eng = MeshEngine::new();
    println!("# r2_item4b mode={mode}");

    // =========================================================================
    // 1. SUSPECT B: Partial stock BEFORE repeat on MIRRORED copy (NO wrap_body!)
    // Stock: wall at x in [-12, -10], y in [-6, 6], z in [0, 22] + ledge at x in [-10, 3.2], y in [-6, 6], z in [17.5, 22].
    // Seed cylinder: Ø10x10 at (0,0,0..10), unioned onto stock.
    // Mirror across XY at z=10, keep=false, whole_body=false -> mirrored copy sits at z in [10, 20],
    // embedded in stock ledge on x<=3.2, z in [17.5, 20], while x in [3.2, 5] reaches z=20!
    // Wait: earlier radial_pick failed at before because the wall at x=-10..-8 was NOT touching the cylinder,
    // wait no: why did (-5, 0, 15) miss? Because the stock ledge was at z=17.5..22, and on mirror, upper=false
    // measures from z=20 downward by 5 -> z=15, OR from z=10 upward by 5 -> z=15! Wait: why did it say
    // "the drill centre misses its cylindrical face"? Check the mirror face's z-range and pick normal!
    // Let's print the base volume and test upper=false AND upper=true!
    // =========================================================================
    println!("## 1_suspectB_partial_stock_no_wrap");
    {
        let mut d = Document::new();
        // Base bridge at z in [-2, 0] connecting wall x=-12..-10 to cylinder at (0,0,0) so Union is one solid!
        let fs = d.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3]).unwrap();
        d.try_sketch_add(fs, Outline::Rect { center: [-6., 0.], size: [14., 12.] }).unwrap();
        let foot = d.extrude(fs, 2.).unwrap();
        let ws = d.add_sketch(Plane::Xy);
        d.try_sketch_add(ws, Outline::Rect { center: [-11., 0.], size: [2., 12.] }).unwrap();
        let wall = d.extrude_on_body(CombineMode::Union, foot, ws, 22.).unwrap().0;
        let ls = d.add_sketch_placed(Plane::Xy, [0., 0., 17.5], [0.; 3]).unwrap();
        d.try_sketch_add(ls, Outline::Rect { center: [-3.4, 0.], size: [13.2, 12.] }).unwrap();
        let stock = d.extrude_on_body(CombineMode::Union, wall, ls, 4.5).unwrap().0;
        let cs = d.add_sketch(Plane::Xy);
        d.try_sketch_add(cs, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude_on_body(CombineMode::Union, stock, cs, 10.).unwrap().0;
        let mir = d.mirror_with_mode(cyl, Plane3::Xy, 10., false, false).unwrap();
        let px = d.pattern(mir, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        if d.item(px).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(px, false)); }
        for upper in [false, true] {
            let mut d2 = Document::from_json(&d.to_json()).unwrap();
            match radial_pick(&mut eng, &mut d2, px, [-5., 0., 14.], [-1., 0., 0.], 5., upper) {
                Ok(h) => {
                    println!("S_B_stock_mir_u{upper}:before\t{}", eval(&mut eng, &d2, px, h));
                    assert!(d2.set_mirror(mir, Plane3::Xy, 10., true));
                    assert!(d2.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                    println!("S_B_stock_mir_u{upper}:after\t{}", eval(&mut eng, &d2, px, h));
                }
                Err(e) => println!("S_B_stock_mir_u{upper}:before\tMAKE_ERR\t{e}"),
            }
        }
    }

    // Also Suspect B on a FLAT CAP (Square boss on partial stock ledge — NO wrap_body!):
    // Stock step on local x in [-6, -3], z in [9, 12] + tilted boss mirrored/patterned along Y!
    // Wait: even simpler! Untilt? No, tilted [0, atan(2/8), 0] square boss:
    // Stock block at local x in [-6, -3], y in [-10, 20], z in [8, 12] (made BEFORE the boss & repeats!).
    // Wait: copy 0 and copy 1 along Y (`spacing: 15 -> 10`) have top cap `z = 10` embedded in the stock block on `x in [-5, -3]` -> cap is `x in [-3, +5]` (midpoint `x = +1.0`!).
    // Then outer Linear X (`spacing: 25 -> sqrt(68)`) covers `x in [+3, +5]`!
    // Resulting cap on copy 1 is `x in [-3, +3]` (midpoint `x = 0.0`, which equals seed midpoint `0.0`!!).
    // On `main`, copy 1's top cap is joined to copy 0 -> FAILS `"copy 2 of Linear Pattern 1 is gone"`!
    // On `trial`, `-X` end (`x = -3`) is `End::Stock` (made BEFORE repeat!), `+X` end (`x = +3`) is `End::Copy`,
    // and with copies given back `[-3, +5]` vs built `[-3, +3]` -> WAIT: `given_back` compares `built [-3, +3]` (mid 0) against `with_copies [-3, +5]` (mid +1)!!
    // AHA! `given_back` catches the flat-cap midpoint shift, WHEREAS for a **Radial Hole** on a partial stock ledge,
    // `given_back` only gives back `copy_range`? WAIT A SECOND!
    // In `4D_wrap_body_cut_id`, WHY did `given_back` NOT catch the 2.5 mm jump from `z = 15` to `z = 12.5`?!
    // BECAUSE for `Radial Hole`, `f` (built) is `[0, 17.5]`, `seed_range` is `[10, 20]`, the upper end `17.5` was classified as `End::Stock`,
    // so `siblings.rs:341` returned `End::Stock`, so `kept_end` returned `true` and NEVER ran `given_back` on an `End::Stock` end!!
    // YES!! Look at `siblings.rs:365`: `End::Stock` is treated as "the stock took it all, so the copy did NOT move the end" -> `kept` is TRUE without checking whether the stock actually covers the whole ring!!
    // That means `S_B_stock_mir` (pure stock ledge, NO `wrap_body`!) WILL ALSO JUMP 2.5 mm!! Let's see!

    // =========================================================================
    // 2. SUSPECT A: Joined top cap (copy 0 + copy 1 along Y) where a crossing copy
    //    covers ONLY copy 1's local_u in [3, 5] while copy 0 still reaches local_u = +5!
    // How to place a copy at local_u in [3, 5], y in [5, 15], local_w in [9, 19] without touching copy 0 (y in [-5, 5])?
    // Use ONE boss (10x10x10), NO tilt needed! Wait: to rise above z=10 we can either:
    //   - Linear Y (count 2, spacing 15 -> 10): copy 0 at x in [-5,5], y in [-5,5], z in [0,10];
    //     copy 1 at x in [-5,5], y in [5,15], z in [0,10].
    //   - Now we want a copy of copy 0 or copy 1 to sit at x in [3, 13], y in [6, 16], z in [9, 19]!
    //   - Look at Circular about Axis::Y at center (6.5, 0, 8.5), angle = -90 deg? No, Axis::Y keeps y!
    //   - Look at Circular about Axis::X at center (0, 14, 9), angle = -90 deg on a TILTED (45 deg around Z)? No, wait:
    //     If we have a 2-step pattern:
    //     1. seed: 10x10x10 on XY at (0, 0, 0..10)
    //     2. py: Linear Y, count 2, spacing 15 -> 10 (copy 0 y in [-5,5], copy 1 y in [5,15])
    //     3. Now mirror `py` across Plane3::Yz? No, still symmetric in Y.
    //     4. What about **Circular about Axis::Z** on a **TILTED** boss (`rot = [0, 14.036, 0]`) where we pick `center` so rotated copy 1 lands on copy 1's `+u`?
    //     Let's compute the EXACT `center = [cx, cy, 0]` for `angle = 90°` around `Axis::Z`!
    //     In world coords, `rot = [0, 14.036, 0]` has `u = (c, 0, -s)`, `v = (0, 1, 0)`, `w = (s, 0, c)` where `c = 8/sqrt(68) = 0.97014`, `s = 2/sqrt(68) = 0.24254`.
    //     Copy 1's top cap center is `to_w(0, 10, 10) = (10s, 10, 10c) = (2.425, 10, 9.701)`.
    //     Its `+u` edge (`u = +5, w = 10`) is at `(5c + 10s, y, -5s + 10c) = (7.276, y, 8.489)`, for `y in [5, 15]`.
    //     Rotate Copy 1 by `+90°` around `Axis::Z` at `(cx, cy, 0)`:
    //       `(x', y', z') = (cx - (y - cy), cy + (x - cx), z)`.
    //     Copy 1's top cap (`x in [-2.425, 7.276], y in [5, 15], z in [8.489, 10.914]`) has max `z = 10.914` at `u = -5` (`x = -2.425`)!
    //     Wait: under `+90°` around Z, `x'` spans `[cx - (15 - cy), cx - (5 - cy)] = [cx + cy - 15, cx + cy - 5]`,
    //     and `y'` spans `[cy + (-2.425 - cx), cy + (7.276 - cx)]`,
    //     and `z' = z` spans `[8.489, 10.914]` — at `y' = cy - 2.425 - cx` (`u_old = -5`), `z' = 10.914 > 8.489`!
    //     So along `x' in [5.5, 15.5]` (`cx + cy = 20.5`), `y' in [5.5, 15.2]` (`cy - cx = 8.0`),
    //     solving `cx + cy = 20.5, cy - cx = 8.0` -> **`cx = 6.25, cy = 14.25`**!
    //     CHECK! At `cx = 6.25, cy = 14.25`, `angle = +90°`:
    //       - Copy 1 (`x in [-2.425, 7.276], y in [5, 15]`):
    //         - `x' = 20.5 - y in [5.5, 15.5]` (overlaps Copy 1's `+u` edge `x = 7.276` by `1.776 mm`, i.e., `u in [3.2, 5.0]`!)
    //         - `y' = 8.0 + x in [5.575, 15.276]` (STRICTLY `> 5.5` — NEVER TOUCHES COPY 0 `y in [-5, 5]`!!)
    //         - At `y' = 5.575` (`x = -2.425`), `z' = 10.914` which is **2.4 mm ABOVE** Copy 1's `+u` edge `z = 8.489`!!
    //         - Wait: at `y' = 15.276` (`x = +7.276`), `z' = 8.489` — STILL at or above Copy 1's `+u` edge `z = 8.489` for EVERY `y' in [5.575, 15.276]`!
    //       - Copy 0 (`y in [-5, 5]`):
    //         - `x' = 20.5 - y in [15.5, 25.5]` — FAR AWAY!
    //     CHECK AT `made` (`py spacing = 15`, `angle = 180°`):
    //       - At `180°`: `x' = 2*6.25 - x = 12.5 - x`, `y' = 2*14.25 - y = 28.5 - y`:
    //         - Copy 1 (`y in [10, 20]`): `x' in [5.22, 14.92]`, `y' in [8.5, 18.5]` — WAIT: that overlaps at 180°!
    //         - Just use `angle = -90°` at `made` (`x' = 6.25 + (y - 14.25) = y - 8`, `y' = 14.25 - (x - 6.25) = 20.5 - x`):
    //           - Copy 1 (`y in [10, 20]`): `x' in [2, 12]`, `y' in [13.2, 22.9]` — still close.
    //         - Use `angle = 220°` or simply set `center = [25., 25., 0.]` at `made` and edit `center` to `[6.25, 14.25, 0.]`!
    // =========================================================================
    println!("## 2_suspectA_joined_f_unclipped");
    {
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
        let py = d.pattern(seed, PatternKind::Linear { axis: Axis::Y, spacing: 15., count: 2 }).unwrap();
        let pc = d.pattern(py, PatternKind::Circular { axis: Axis::Z, center: [30., 30., 0.], angle: 90., count: 2 }).unwrap();
        let pt1 = to_w(0., 15., 10.);
        match centre_pick(&mut eng, &mut d, pc, pt1, w) {
            Ok(h) => {
                println!("S_A_joined_f:before(hand local_u=0,v=15)\t{}", eval(&mut eng, &d, pc, h));
                assert!(d.set_pattern(py, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 2 }));
                assert!(d.set_pattern(pc, PatternKind::Circular { axis: Axis::Z, center: [6.25, 14.25, 0.], angle: 90., count: 2 }));
                let hw = to_w(0., 10., 9.);
                println!("S_A_joined_f:after(hand=({:.6},{:.6},{:.6}) or FAIL)\t{}", hw[0], hw[1], hw[2], eval(&mut eng, &d, pc, h));
            }
            Err(e) => println!("S_A_joined_f:before\tMAKE_ERR\t{e}"),
        }
    }

    // =========================================================================
    // 3. 4E Later Fillet & Chamfer that genuinely build after edit (edge picked at -X!)
    // =========================================================================
    println!("## 3_4E_later_fillet_chamfer_valid");
    // 3a: Later Fillet (1 mm) on cylinder bottom rim, edge picked at [-5, 0, 0] (stays intact when copy 1 crosses +X!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        let fil = d.fillet(pat, 1., vec![[-5., 0., 0.]]).unwrap();
        match radial_pick(&mut eng, &mut d, fil, [-5., 0., 6.], [-1., 0., 0.], 5., false) {
            Ok(h) => {
                println!("4E_fillet_cyl_negX:before(hand z=6)\t{}", eval(&mut eng, &d, fil, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                println!("4E_fillet_cyl_negX:after(hand z=6)\t{}", eval(&mut eng, &d, fil, h));
            }
            Err(e) => println!("4E_fillet_cyl_negX:before\tMAKE_ERR\t{e}"),
        }
    }
    // 3b: Later Chamfer (1 mm) on cylinder bottom rim, edge picked at [-5, 0, 0]
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        let ch = d.chamfer(pat, 1., vec![[-5., 0., 0.]]).unwrap();
        match radial_pick(&mut eng, &mut d, ch, [-5., 0., 6.], [-1., 0., 0.], 5., false) {
            Ok(h) => {
                println!("4E_chamfer_cyl_negX:before(hand z=6)\t{}", eval(&mut eng, &d, ch, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                println!("4E_chamfer_cyl_negX:after(hand z=6)\t{}", eval(&mut eng, &d, ch, h));
            }
            Err(e) => println!("4E_chamfer_cyl_negX:before\tMAKE_ERR\t{e}"),
        }
    }
    // 3c: Later Chamfer (1 mm) on tilted square top edge (+u), edge picked at (u=+5, v=0, w=10) when crossing copy is at u in [3, 5] -> wait, pick at u=-5!
    // For chamfer at u=+5 to stay valid when copy crosses u in [3, 5], put the crossing copy on u in [4.2, 5] (below the chamfer edge? No, edge moves to u=4!).
    // Better: put chamfer on -u edge `to_w(-5, 0, 10)` (untouched by copy!) AND crossing copy on `+u` (`u in [3, 5]`)!
    // Wait: then `-u` is `chamfer` (`u = -4`), `+u` is `End::Copy` (`u = +3`), so the cap shrinks from `[-4, 5]` to `[-4, 3]` -> MUST fail in main's words!
    {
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
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 }).unwrap();
        let ch = d.chamfer(pat, 1., vec![to_w(-5., 0., 10.)]).unwrap();
        match centre_pick(&mut eng, &mut d, ch, to_w(0.5, 0., 10.), w) {
            Ok(h) => {
                println!("4E_chamfer_sq_negU:before(hand u=0.5)\t{}", eval(&mut eng, &d, ch, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 68f64.sqrt(), count: 2 }));
                println!("4E_chamfer_sq_negU:after(main moves, trial should FAIL)\t{}", eval(&mut eng, &d, ch, h));
            }
            Err(e) => println!("4E_chamfer_sq_negU:before\tMAKE_ERR\t{e}"),
        }
    }

    // =========================================================================
    // 4. 4A, 4B, 4F on TILTED Square cap (where crossing copy genuinely covers u in [3, 5]!)
    //    AND Circular Pattern of 5 cylinders for 4A, 4B, 4F!
    // =========================================================================
    println!("## 4_4ABF_tilted_sq_and_circ5");
    // 4A tilted square: two later Cuts side-by-side covering local u in [2, 12], v in [-6, 6]
    {
        let deg = (2.0_f64).atan2(8.0).to_degrees();
        let rot = [0., deg, 0.];
        let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
        let (u, v, w) = sf.axes();
        let to_w = |lx: f64, ly: f64, lz: f64| -> P3 {
            [lx * u[0] + ly * v[0] + lz * w[0], lx * u[1] + ly * v[1] + lz * w[1], lx * u[2] + ly * v[2] + lz * w[2]]
        };
        // 4A_sq_tilted
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 }).unwrap();
        let c1s = d.add_sketch_placed(Plane::Xy, to_w(0., 0., 5.), rot).unwrap();
        d.try_sketch_add(c1s, Outline::Rect { center: [4., -3.5], size: [4., 8.] }).unwrap();
        let c1 = d.extrude_on_body(CombineMode::Cut, pat, c1s, 10.).unwrap().0;
        let c2s = d.add_sketch_placed(Plane::Xy, to_w(0., 0., 5.), rot).unwrap();
        d.try_sketch_add(c2s, Outline::Rect { center: [4., 3.5], size: [4., 8.] }).unwrap();
        let c2 = d.extrude_on_body(CombineMode::Cut, c1, c2s, 10.).unwrap().0;
        match centre_pick(&mut eng, &mut d, c2, to_w(-1.5, 0., 10.), w) {
            Ok(h) => {
                println!("4A_sq_tilted:before(hand u=-1.5)\t{}", eval(&mut eng, &d, c2, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 68f64.sqrt(), count: 2 }));
                println!("4A_sq_tilted:after(hand u=-1.5)\t{}", eval(&mut eng, &d, c2, h));
            }
            Err(e) => println!("4A_sq_tilted:before\tMAKE_ERR\t{e}"),
        }

        // 4B_sq_tilted (non-convex L Cut covering all of u in [2, 6], v in [-6, 6] + arm)
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 }).unwrap();
        let cs = d.add_sketch_placed(Plane::Xy, to_w(0., 0., 5.), rot).unwrap();
        d.try_sketch_add(cs, Outline::Path {
            start: [2., -6.],
            segments: [[6., -6.], [6., 10.], [4., 10.], [4., 6.], [2., 6.]].map(|to| Segment::Line { to }).to_vec(),
        }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, pat, cs, 10.).unwrap().0;
        match centre_pick(&mut eng, &mut d, cut, to_w(-1.5, 0., 10.), w) {
            Ok(h) => {
                println!("4B_sq_tilted_Lfull:before(hand u=-1.5)\t{}", eval(&mut eng, &d, cut, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 68f64.sqrt(), count: 2 }));
                println!("4B_sq_tilted_Lfull:after(hand u=-1.5)\t{}", eval(&mut eng, &d, cut, h));
            }
            Err(e) => println!("4B_sq_tilted_Lfull:before\tMAKE_ERR\t{e}"),
        }
    }

    // 4B on Circular Pattern of 5 cylinders (R = 12 -> 7, gap = 2*(12*sin36 - 5) = 4.1 -> -1.8)
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [12., 0., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 5 }).unwrap();
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., -1.], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Path {
            start: [0., -20.],
            segments: [[20., -20.], [20., 20.], [10., 20.], [10., 10.], [0., 10.]].map(|to| Segment::Line { to }).to_vec(),
        }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, pat, cs, 3.).unwrap().0;
        match radial_pick(&mut eng, &mut d, cut, [17., 0., 7.], [1., 0., 0.], 5., false) {
            Ok(h) => {
                println!("4B_cyl_circ5_Lfull:before(hand z=7)\t{}", eval(&mut eng, &d, cut, h));
                d.set_position(s, [7., 0., 0.]);
                println!("4B_cyl_circ5_Lfull:after(hand z=7)\t{}", eval(&mut eng, &d, cut, h));
            }
            Err(e) => println!("4B_cyl_circ5_Lfull:before\tMAKE_ERR\t{e}"),
        }
    }
    let _ = PI;
}
