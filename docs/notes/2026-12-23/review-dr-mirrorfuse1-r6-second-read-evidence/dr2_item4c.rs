//! Review DR Read 2 — Item 4c: Verify Suspect B (partial stock BEFORE repeat, NO wrap_body!),
//! larger Suspect A shift, later Chamfer at +u (same end as crossing copy), and Circ5 L-cut!
use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, Segment,
    P3,
};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{sync::Arc, time::Duration};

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
    println!("# r2_item4c mode={mode}");

    // 1. SUSPECT B (NO wrap_body!): Partial stock ledge BEFORE repeat on copy 2 of Linear Z!
    // Stock: base slab at x in [-12, -8], y in [-6, 6], z in [-1, 22] + ledge at x in [-10, 3.2], y in [-6, 6], z in [17.5, 22]
    //        + bottom pad at x in [-12, 5], y in [-6, 6], z in [-1, 0] (connects cylinder z=0..10 to stock cleanly!).
    // Seed cylinder: Ø10x10 at (0,0,0..10), CombineMode::Union onto stock.
    // pz: Linear Z count=2, spacing=15 -> 10, whole_body=false!
    //     At spacing=15: copy 2 is at z=15..25! Ledge at z=17.5..22 cuts a notch in the middle?
    //     Put ledge at z=22.5..26 (or spacing=10 from start? No, we want separate at made -> spacing=15 -> 10!).
    //     Better: Mirror across XY at z=10, keep=false -> true, whole_body=false!
    //     Why did S_B_stock_mir say "drill centre misses" earlier?
    //     BECAUSE in `S_B_stock_mir` the stock ledge at z=17.5..22 was at x in [-10, 3.2], AND `px` patterned `mir` (`whole_body=false`)
    //     with `mir` having `keep=false`, so `mir` STILL HAD `cyl` missing? Let's check what `mir` built!
    //     Even simpler: put the stock ledge at **z in [-2, 2.5], x in [-10, 3.2]** (at the BOTTOM of copy 0) AND use **Linear Z count=2, spacing=-15 -> -10** (copy 2 at z=-15..-5 -> -10..0, NO — copy 2 is BELOW copy 0, and copy 1's bottom is z=0)!
    //     Wait: at `spacing = 10`, copy 1 is at `z = 0..10` and copy 2 is at `z = 10..20`!
    //     To put the partial stock ledge at the TOP of copy 2 (NO `keep=false` needed — just `Linear Z` with `spacing = 12 -> 10`!):
    //     No, if copy 2 moves from `z = 12..22` to `z = 10..20`, the ledge at `z = 17.5..23` stays on copy 2!
    //     Even simpler: put stock ledge at **`z = 0..2.5, x in [-10, 3.2]`** on **COPY 2 of Mirror across XY at `z = 10`? NO, Mirror across YZ at `x = 0` (`seed` at `x = 12`, mirrored copy at `x = -12`)**?
    //     Wait: we want `main` to FAIL `"is gone"` when `copy 2` joins `copy 1`!
    //     So put `seed` at `(0, 0, 0..10)` (z in [0, 10]), and **`pz` = Linear Z, count = 2, spacing = 12 -> 10** (`copy 2` moves from `z = 12..22` to `z = 10..20`, fusing with `copy 1` at `z = 10` so `main` FAILS `"copy 2 of Linear Pattern 1 is gone"`!!).
    //     Stock ledge BEFORE `seed`: covers `x in [-10, 3.2], y in [-6, 6], z in [19.5, 25]`?
    //     Wait: when `copy 2` is at `z = 12..22`, ledge `z in [19.5, 25]` cuts `z = 19.5..22` on `x <= 3.2` (leaving `x in [3.2, 5]` reaching `z = 22` -> upper=true, from_end=5 drills at `z = 17.0`!).
    //     When `pz` edits to `spacing = 10`, `copy 2` moves to `z = 10..20`, ledge `z in [19.5, 25]` cuts `z = 19.5..20` (only 0.5 mm — make ledge `z in [17.5, 25]` so at `z = 12..22` it cuts `17.5..22` leaving `x in [3.2, 5]` up to `z = 22` -> hand `z = 17.0` -> after edit to `z = 10..20`, hand is `z = 15.0`, while ledge cuts `17.5..20` -> jump is **`z = 12.5`**, a **2.500 mm** jump!!)!
    //     CHECK `from_end = 5` at `z = 12..22`: `z = 22 - 5 = 17.0`, which is BELOW `17.5` (strictly on the cylinder at `x = -5`!!)!
    //     (AHA!! THAT'S why `S_B_stock_mir` missed before: `cyl` was `z = 10..20` and `17.5` was at `z = 17.5`, and `upper=false` + `from_end=5` put it at `15`, wait — why did `S_B_stock_mir` miss? Because `mir` had `whole_body=false`, let's see what `S_B_stock_linZ` does!)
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
        let stock = d.extrude_on_body(CombineMode::Union, wall, ls, 7.5).unwrap().0; // z in [17.5, 25]
        let cs = d.add_sketch(Plane::Xy);
        d.try_sketch_add(cs, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude_on_body(CombineMode::Union, stock, cs, 10.).unwrap().0;
        let pz = d.pattern(cyl, PatternKind::Linear { axis: Axis::Z, spacing: 12., count: 2 }).unwrap();
        if d.item(pz).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(pz, false)); }
        let px = d.pattern(pz, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        if d.item(px).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(px, false)); }
        match radial_pick(&mut eng, &mut d, px, [-5., 0., 15.], [-1., 0., 0.], 5., true) {
            Ok(h) => {
                println!("S_B_stock_linZ_c2:before(hand z=17)\t{}", eval(&mut eng, &d, px, h));
                assert!(d.set_pattern(pz, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 }));
                assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                println!("S_B_stock_linZ_c2:after(hand z=15 or FAIL, jump=12.5)\t{}", eval(&mut eng, &d, px, h));
            }
            Err(e) => println!("S_B_stock_linZ_c2:before\tMAKE_ERR\t{e}"),
        }
    }

    // 2. SUSPECT A with BIGGER jump (shift cx to 5.25 -> crosses u in [1.2, 5.0] -> jump ~1.9 mm!):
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
                println!("S_A_big:before(hand local_u=0,v=15)\t{}", eval(&mut eng, &d, pc, h));
                assert!(d.set_pattern(py, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 2 }));
                assert!(d.set_pattern(pc, PatternKind::Circular { axis: Axis::Z, center: [5.25, 13.25, 0.], angle: 90., count: 2 }));
                let hw = to_w(0., 10., 9.);
                println!("S_A_big:after(hand=({:.6},{:.6},{:.6}) or FAIL)\t{}", hw[0], hw[1], hw[2], eval(&mut eng, &d, pc, h));
            }
            Err(e) => println!("S_A_big:before\tMAKE_ERR\t{e}"),
        }
    }

    // 3. 4E Later Chamfer at +u (SAME end as crossing copy, copy only reaches u in [4.3, 5.0] inside chamfer [4, 5]!)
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
        // Chamfer 1.5 mm on +u edge (top cap now u in [-5, 3.5], midpoint u = -0.75!)
        let ch = d.chamfer(pat, 1.5, vec![to_w(5., 0., 10.)]).unwrap();
        match centre_pick(&mut eng, &mut d, ch, to_w(-0.75, 0., 10.), w) {
            Ok(h) => {
                println!("4E_chamfer_sq_posU:before(hand u=-0.75)\t{}", eval(&mut eng, &d, ch, h));
                // spacing = sqrt(9^2 + 2.25^2) = 9.277 -> copy 1 starts at u = 4.0 (strictly beyond chamfer edge 3.5!)
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 9.277, count: 2 }));
                println!("4E_chamfer_sq_posU:after(hand u=-0.75)\t{}", eval(&mut eng, &d, ch, h));
            }
            Err(e) => println!("4E_chamfer_sq_posU:before\tMAKE_ERR\t{e}"),
        }
    }

    // 4. 4B Circ5 L-cut with shallow overlap (R = 8.0 instead of 7.0 so arc does NOT split!)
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
                println!("4B_cyl_circ5_R8_Lfull:before(hand z=7)\t{}", eval(&mut eng, &d, cut, h));
                d.set_position(s, [8., 0., 0.]);
                println!("4B_cyl_circ5_R8_Lfull:after(hand z=7)\t{}", eval(&mut eng, &d, cut, h));
            }
            Err(e) => println!("4B_cyl_circ5_R8_Lfull:before\tMAKE_ERR\t{e}"),
        }
    }
}
