//! Review DR Items 3 & 4: each new rule from both sides + seed_face_whole alone candidate.
//! Single-threaded (<= 4 threads), exact builds with MeshEngine::build_within(120s).
use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Segment, P3,
};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(120);

fn build(eng: &mut MeshEngine, d: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    let s = d.tagged_solid_of(id).ok_or_else(|| format!("no solid {id}"))?;
    eng.build_within(&s, CPU).map_err(|e| e.message)
}

fn measure(eng: &mut MeshEngine, d: &Document, body: ItemId, feat: ItemId) -> Result<(f64, P3, bool), String> {
    let b = build(eng, d, body)?;
    let a = build(eng, d, feat)?;
    let dv = a.volume - b.volume;
    let at = if dv.abs() > 1e-9 {
        [0, 1, 2].map(|i| (a.volume * a.centre[i] - b.volume * b.centre[i]) / dv)
    } else {
        [f64::NAN; 3]
    };
    Ok((dv, at, a.exact))
}

fn report(tag: &str, res: Result<(f64, P3, bool), String>) {
    match res {
        Ok((dv, at, exact)) => println!("{tag}\tOK\t{dv:.6}\t({:.6},{:.6},{:.6})\texact={exact}", at[0], at[1], at[2]),
        Err(e) => println!("{tag}\tFAIL\t-\t-\t{}", e.replace('\n', " ")),
    }
}

fn plate(d: &mut Document, size: f64) -> ItemId {
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [size; 2] }).unwrap();
    d.extrude(s, 4.).unwrap()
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
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?} n={n:?}"))?;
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
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?} n={n:?}"))? as usize;
    let fname = m.face_name(f).ok_or_else(|| "no face_name".to_string())?;
    let (at, name) = m.anchored_hole_entry(fname, FacePick { point: pt, normal: n }).ok_or_else(|| "anchored None".to_string())?;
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

fn offset_pick(
    eng: &mut MeshEngine,
    d: &mut Document,
    body: ItemId,
    pt: P3,
    n: P3,
    off: [f64; 2],
    diam: f64,
    depth: f64,
) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?} n={n:?}"))? as usize;
    let fname = m.face_name(f).ok_or_else(|| "no face_name".to_string())?;
    let (at, name) = m.anchored_hole_entry(fname, FacePick { point: pt, normal: n }).ok_or_else(|| "anchored None".to_string())?;
    let h = d.hole(body, diam, Some(depth), at).ok_or_else(|| "hole None".to_string())?;
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let (at, oname) = HolePlacement::new(&m, id, at, Some(&name))
        .ok_or_else(|| "HolePlacement None".to_string())?
        .at_offset(off)
        .map_err(|e| e.message)?;
    d.set_hole_pick(h, at);
    d.set_pick_names(h, vec![oname]);
    Ok(h)
}

fn rot_y_point(deg: f64, p: P3) -> P3 {
    let (s, c) = deg.to_radians().sin_cos();
    [c * p[0] + s * p[2], p[1], -s * p[0] + c * p[2]]
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    println!("# item3_4 mode={mode}");
    let mut eng = MeshEngine::new();

    // =========================================================================
    // 3A. Outlines apart: 1e-6, 1e-7, 2e-8, 1e-8, 1e-10, 0.0 (exact touching)
    // =========================================================================
    println!("## 3A outlines_apart");
    for stock in [false, true] {
        for &(glabel, gap) in &[
            ("1e-6", 1e-6_f64),
            ("1e-7", 1e-7),
            ("2e-8", 2e-8),
            ("1e-8", 1e-8),
            ("1e-10", 1e-10),
            ("0", 0.0),
        ] {
            let r = 10. + gap;
            let mut d = Document::new();
            let s = d.add_sketch_placed(Plane::Xy, [r, 0., 0.], [0.; 3]).unwrap();
            d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
            let seed = if stock {
                let p = plate(&mut d, 80.);
                d.extrude_on_body(CombineMode::Union, p, s, 10.).unwrap().0
            } else {
                d.extrude(s, 10.).unwrap()
            };
            let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }).unwrap();
            if stock && d.item(pat).unwrap().kind.whole_body() == Some(true) {
                assert!(d.set_whole_body(pat, false));
            }
            let (z, from) = if stock { (7., 3.) } else { (5., 5.) };
            let res = radial_pick(&mut eng, &mut d, pat, [r + 5., 0., z], [1., 0., 0.], from, false, 2., 3.)
                .and_then(|h| measure(&mut eng, &d, pat, h));
            report(&format!("3A_cyl_circ6_{}_{glabel}", if stock { "plate" } else { "free" }), res);

            // Turned rect 10x6 at -30 deg, Linear X, flush spacing = 10 / cos 30 + gap
            let mut d = Document::new();
            let s = d.add_sketch_placed(Plane::Xy, [0.; 3], [0., 0., -30.]).unwrap();
            d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 6.] }).unwrap();
            let seed = if stock {
                let p = plate(&mut d, 80.);
                d.extrude_on_body(CombineMode::Union, p, s, 10.).unwrap().0
            } else {
                d.extrude(s, 10.).unwrap()
            };
            let sp = 10. / (PI / 6.).cos() + gap;
            let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: sp, count: 3 }).unwrap();
            if stock && d.item(pat).unwrap().kind.whole_body() == Some(true) {
                assert!(d.set_whole_body(pat, false));
            }
            let (sin, cos) = (-PI / 6.).sin_cos();
            let z = if stock { 7. } else { 5. };
            let res = centre_pick(&mut eng, &mut d, pat, [5. * cos, 5. * sin, z], [cos, sin, 0.], 2., 2.)
                .and_then(|h| measure(&mut eng, &d, pat, h));
            report(&format!("3A_rect30_linX_{}_{glabel}", if stock { "plate" } else { "free" }), res);
        }
    }

    // =========================================================================
    // 3B. Crossing cylinders: 3, 4, 6, 12 copies; just open vs just closed; angle into wedge
    // =========================================================================
    println!("## 3B crossing_cylinders");
    for &count in &[3u32, 4, 6, 12] {
        for stock in [false, true] {
            let rad = 9. / (2. * (PI / f64::from(count)).sin());
            let mut d = Document::new();
            let s = d.add_sketch_placed(Plane::Xy, [rad, 0., 0.], [0.; 3]).unwrap();
            d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
            let seed = if stock {
                let p = plate(&mut d, 100.);
                d.extrude_on_body(CombineMode::Union, p, s, 10.).unwrap().0
            } else {
                d.extrude(s, 10.).unwrap()
            };
            let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count }).unwrap();
            if stock && d.item(pat).unwrap().kind.whole_body() == Some(true) {
                assert!(d.set_whole_body(pat, false));
            }
            let (z, from) = if stock { (7., 3.) } else { (5., 5.) };
            let res = radial_pick(&mut eng, &mut d, pat, [rad + 5., 0., z], [1., 0., 0.], from, false, 2., 3.)
                .and_then(|h| measure(&mut eng, &d, pat, h));
            report(&format!("3B_cross_c{count}_{}", if stock { "plate" } else { "free" }), res);
        }
    }

    // 3B-2: Just fails to close vs just closes the ring!
    // 3x3 square grid (centre copy surrounded by 4 cardinal neighbours at distance s).
    // At s = 5*sqrt(2) = 7.0710678 the 4 arcs meet!
    // Make hole at spacing 15 at angle 22.5 deg (completely clear of all 8 neighbours!)
    // then edit spacing to 7.08 (just open: arcs leave 0.15 deg gaps at +-45, +-135)
    // vs 7.06 (just closed: arcs close the full 360 deg ring!).
    // Test in a plate so own_ends != seed_limits (measure_kept is false -> covers_circle decides!).
    for stock in [false, true] {
        for &(tag, sp_edit) in &[("open_8.0", 8.0_f64), ("just_open_7.08", 7.08), ("just_closed_7.06", 7.06)] {
            let mut d = Document::new();
            let s = d.add_sketch(Plane::Xy);
            d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
            let seed = if stock {
                let p = plate(&mut d, 100.);
                d.extrude_on_body(CombineMode::Union, p, s, 10.).unwrap().0
            } else {
                d.extrude(s, 10.).unwrap()
            };
            let r1 = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 3 }).unwrap();
            if stock && d.item(r1).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r1, false)); }
            let r2 = d.pattern(r1, PatternKind::Linear { axis: Axis::Y, spacing: 15., count: 3 }).unwrap();
            if stock && d.item(r2).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r2, false)); }
            let ang = 22.5_f64.to_radians();
            let (sa, ca) = ang.sin_cos();
            let (z, from) = if stock { (7., 3.) } else { (5., 5.) };
            let h = radial_pick(&mut eng, &mut d, r2, [15. + 5. * ca, 15. + 5. * sa, z], [ca, sa, 0.], from, false, 1.0, 2.0);
            match h {
                Ok(h) => {
                    report(&format!("3B_grid3x3_{}_{tag}:made", if stock { "plate" } else { "free" }), measure(&mut eng, &d, r2, h));
                    assert!(d.set_pattern(r1, PatternKind::Linear { axis: Axis::X, spacing: sp_edit, count: 3 }));
                    assert!(d.set_pattern(r2, PatternKind::Linear { axis: Axis::Y, spacing: sp_edit, count: 3 }));
                    report(&format!("3B_grid3x3_{}_{tag}:edit", if stock { "plate" } else { "free" }), measure(&mut eng, &d, r2, h));
                }
                Err(e) => println!("3B_grid3x3_{}_{tag}:made\tMAKE_ERR\t-\t-\t{e}", if stock { "plate" } else { "free" }),
            }
        }
    }

    // 3B-3: Radial Hole whose angle points into the wedge another copy took!
    // Linear X count 2: spacing 15 -> 8 (overlap 2 mm, wedge |angle| <= acos(0.8) = 36.8699 deg).
    // Pick at angle 0 (copy 0) fails at spacing 15 because copy 1 blocks the +X ray; pick at 10, 20, 35, 36.8, 37.5, 45, 90, 180 deg!
    // Also test angle 0 made BEFORE pattern? No, at spacing 15, copy 1 is at x=15 (y in [-5,5]), so angle 10 deg at x=15 has y=15*tan(10)=2.64 (blocked too unless spacing=40!).
    // Use initial spacing = 40 so copy 1 is far away (y=40*tan(10)=7.05 > 5 -> clear at 10 deg!), and for 0 deg use Circular 3!
    for &deg in &[10.0_f64, 20.0, 35.0, 36.8, 37.5, 45.0, 90.0, 180.0] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 40., count: 2 }).unwrap();
        let rad = deg.to_radians();
        let (sin, cos) = rad.sin_cos();
        let h = radial_pick(&mut eng, &mut d, pat, [5. * cos, 5. * sin, 5.], [cos, sin, 0.], 5., false, 2., 3.);
        match h {
            Ok(h) => {
                report(&format!("3B_wedge_orig_deg{deg}:before"), measure(&mut eng, &d, pat, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }));
                report(&format!("3B_wedge_orig_deg{deg}:after"), measure(&mut eng, &d, pat, h));
            }
            Err(e) => println!("3B_wedge_orig_deg{deg}:before\tMAKE_ERR\t-\t-\t{e}"),
        }
    }
    // Wedge on copy 1 (marked copy) pointing toward copy 0 (at -X = 180 deg -> angles 170, 160, 145, 143.2, 142.5, 135, 0)
    for &deg in &[170.0_f64, 160.0, 145.0, 143.2, 142.5, 135.0, 0.0] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 40., count: 2 }).unwrap();
        let rad = deg.to_radians();
        let (sin, cos) = rad.sin_cos();
        let h = radial_pick(&mut eng, &mut d, pat, [40. + 5. * cos, 5. * sin, 5.], [cos, sin, 0.], 5., false, 2., 3.);
        match h {
            Ok(h) => {
                report(&format!("3B_wedge_c1_deg{deg}:before"), measure(&mut eng, &d, pat, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }));
                report(&format!("3B_wedge_c1_deg{deg}:after"), measure(&mut eng, &d, pat, h));
            }
            Err(e) => println!("3B_wedge_c1_deg{deg}:before\tMAKE_ERR\t-\t-\t{e}"),
        }
    }

    // =========================================================================
    // 3C. measure_kept: even, uneven, asymmetric-middle-by-accident (2 kinds!)
    // =========================================================================
    println!("## 3C measure_kept");
    // 3C-1: even vs uneven on a Hexagon's flat side in Circular 3 (360 vs 250)
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [6., 0., 0.], [0.; 3]).unwrap();
        let v30 = |k: usize| { let a = (k as f64) * PI / 3. + PI / 6.; [5. * a.cos(), 5. * a.sin()] };
        d.try_sketch_add(s, Outline::Path { start: v30(0), segments: (1..6).map(|k| Segment::Line { to: v30(k) }).collect() }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 3 }).unwrap();
        let xface = 6. - 2.5 * 3f64.sqrt();
        match centre_pick(&mut eng, &mut d, pat, [xface, 0., 5.], [-1., 0., 0.], 2., 2.) {
            Ok(h) => {
                report("3C_hex_even_360", measure(&mut eng, &d, pat, h));
                assert!(d.set_pattern(pat, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 250., count: 3 }));
                report("3C_hex_uneven_250", measure(&mut eng, &d, pat, h));
            }
            Err(e) => println!("3C_hex_even_360\tMAKE_ERR\t-\t-\t{e}"),
        }
    }

    // 3C-2: Asymmetric L-shaped remainder on top cap whose bounding-box midpoint stays (0, 0)!
    // Place 10x10x10 boss with sketch rotated [0, -19.471221, 45] (Wait: simpler: rotate by Y=-15 deg, Z=45 deg!).
    // Use solid_engine::SketchFrame to get exact world point & normal of the top cap!
    // Even simpler: use a 3D rotation around Y=-14.036243 deg (so world +X is local (cos a, 0, +sin a) = (8, 0, 2)/sqrt(68)!)
    // AND place the 10x10 square rotated 45 deg inside that sketch (or shift along X and Y in two patterns)!
    // Wait: with Linear X (count 2, spacing sp) on a sketch rotated around Y by -14.036243 deg:
    // World +X vector in local sketch coords is (+cos a, 0, +sin a) where a = atan(2/8) = 14.036243 deg!
    // If we ALSO rotate the rectangle inside the sketch by 45 deg, world +X moves diagonally across the rectangle's corner AND up in Z!
    // Let's check exact coordinates!
    // In sketch local: square [-5,5]x[-5,5] turned 45 deg? No, if square is [-5,5]x[-5,5], its local x,y axes are u,v.
    // To step along local (6, 6, 3) (length 9):
    // First rotate sketch by [0, 0, -45] then tilt? Let's just use `SketchFrame` to compute exact world points!
    {
        // 3C-2a: Asymmetric corner cover via 2-step pattern or tilted sketch!
        // Put 10x10x10 boss on XY (unrotated!), then put a 2-copy Linear Pattern along a 3D edge of a small bevel/prism
        // that is PART of the seed? No, just rotate the sketch [15., -15., 0.]!
        // Let's compute exact frame via solid_engine::SketchFrame:
        for &(tag, sp) in &[("corner_L_sp9", 9.0_f64), ("cover_centre_sp5.5", 5.5)] {
            let mut d = Document::new();
            let rot = [-14.0, -14.0, 0.0];
            let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
            d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
            let seed = d.extrude(s, 10.).unwrap();
            // Linear along Axis::X -> in local frame, world +X has components along u, v, AND +w (up)!
            // Wait: check if world +X has non-zero u, v, w: let's inspect the top cap from SketchFrame!
            let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
            let (u, v, w) = sf.axes();
            // Check: world +X projected onto (u, v, w) = (u[0], v[0], w[0]).
            // To guarantee all 3 are nonzero, rotate around X by 15, Y by -15, Z by 45!
            let _ = (u, v, w);
            let rot3 = [15.0, -15.0, 45.0];
            let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot3 };
            let (u, v, w) = sf.axes();
            // Recreate with rot3
            let mut d = Document::new();
            let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot3).unwrap();
            d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
            let seed = d.extrude(s, 10.).unwrap();
            // Pick sign of spacing so copy 1 moves in +w direction (stands taller over copy 0's top cap!)
            let sign = if w[0] > 0. { 1. } else { -1. };
            let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: sign * 25., count: 2 }).unwrap();
            let top_pt = [10. * w[0], 10. * w[1], 10. * w[2]];
            let hc = centre_pick(&mut eng, &mut d, pat, top_pt, w, 2., 2.);
            let ho = offset_pick(&mut eng, &mut d, pat, top_pt, w, [-2., -2.], 2., 2.);
            if let Ok(hc) = hc { report(&format!("3C_{tag}_centre:before"), measure(&mut eng, &d, pat, hc)); }
            if let Ok(ho) = ho { report(&format!("3C_{tag}_offset:before"), measure(&mut eng, &d, pat, ho)); }
            assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: sign * sp, count: 2 }));
            if let Ok(hc) = hc { report(&format!("3C_{tag}_centre:after"), measure(&mut eng, &d, pat, hc)); }
            if let Ok(ho) = ho { report(&format!("3C_{tag}_offset:after"), measure(&mut eng, &d, pat, ho)); }
            let _ = (u, v);
        }
    }

    // 3C-3: Cut on left (local x in [-5, -3]) + Sibling covering right (local x in [3, 5])!
    // Rotate sketch around Y by -atan(2/8) = -14.036243467926479 deg!
    // In world coords, local +u = (cos a, 0, sin a), local +w = (-sin a, 0, cos a).
    // Wait: for world +X = (1, 0, 0), its local components are (u[0], v[0], w[0]) = (cos a, 0, -sin a).
    // So rotate by +14.036243 deg around Y -> u = (cos a, 0, -sin a), w = (sin a, 0, cos a)!
    // Then world +X * sqrt(68) = (8, 0, 2) in local (u, v, w)!!
    // Check: copy 1 shifts by (+8, 0, +2) in local (u, v, w), covering local x in [3, 5] of copy 0's top cap!
    // Cut removes local x in [-6, -3], z in [5, 12] of copy 0!
    // Before edit (spacing 25): copy 0's top cap is local x in [-3, 5] -> Centre Hole at local x = +1.0!
    // After edit (spacing sqrt(68)): copy 1 covers local x in [3, 5] -> remaining cap is local x in [-3, 3] -> midpoint = 0.0 == seed whole!
    {
        let deg = (2.0_f64).atan2(8.0).to_degrees();
        let rot = [0., deg, 0.];
        let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
        let (u, _v, w) = sf.axes();
        // Verify u[0] > 0 and w[0] > 0
        let sign = if w[0] > 0. { 1. } else { -1. };
        let to_world = |lx: f64, ly: f64, lz: f64| -> P3 {
            [lx * u[0] + lz * w[0], ly, lx * u[2] + lz * w[2]]
        };
        let to_local_x = |p: P3| p[0] * u[0] + p[2] * u[2];

        // Case A: original only
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: sign * 25., count: 2 }).unwrap();
        let cs = d.add_sketch_placed(Plane::Xy, to_world(0., 0., 5.), rot).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [-4.5, 0.], size: [3., 12.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, pat, cs, 10.).unwrap().0;
        let pick_pt = to_world(1., 0., 10.);
        match centre_pick(&mut eng, &mut d, cut, pick_pt, w, 2., 2.) {
            Ok(h) => {
                let r1 = measure(&mut eng, &d, cut, h);
                if let Ok((_, at, _)) = r1 { println!("  3C_cancel_orig before local_x = {:.6} (expected 1.0)", to_local_x(at)); }
                report("3C_cancel_orig:before", r1);
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: sign * 68f64.sqrt(), count: 2 }));
                let r2 = measure(&mut eng, &d, cut, h);
                if let Ok((_, at, _)) = r2 { println!("  3C_cancel_orig after  local_x = {:.6} (hand=1.0, seed_whole=0.0!)", to_local_x(at)); }
                report("3C_cancel_orig:after", r2);
            }
            Err(e) => println!("3C_cancel_orig:before\tMAKE_ERR\t-\t-\t{e}"),
        }

        // Case B: joined copy 2 (inner Y pattern joins top caps at spacing 10, outer X pattern covers right edge!)
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let py = d.pattern(seed, PatternKind::Linear { axis: Axis::Y, spacing: 15., count: 2 }).unwrap();
        let px = d.pattern(py, PatternKind::Linear { axis: Axis::X, spacing: sign * 25., count: 2 }).unwrap();
        let cs = d.add_sketch_placed(Plane::Xy, to_world(0., 0., 5.), rot).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [-4.5, 10.], size: [3., 40.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, px, cs, 10.).unwrap().0;
        let pick_pt = to_world(1., 15., 10.);
        match centre_pick(&mut eng, &mut d, cut, pick_pt, w, 2., 2.) {
            Ok(h) => {
                let r1 = measure(&mut eng, &d, cut, h);
                if let Ok((_, at, _)) = r1 { println!("  3C_cancel_joined_c2 before local_x = {:.6}, y = {:.6}", to_local_x(at), at[1]); }
                report("3C_cancel_joined_c2:before", r1);
                assert!(d.set_pattern(py, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 2 }));
                assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: sign * 68f64.sqrt(), count: 2 }));
                let r2 = measure(&mut eng, &d, cut, h);
                if let Ok((_, at, _)) = r2 { println!("  3C_cancel_joined_c2 after  local_x = {:.6}, y = {:.6} (hand local_x=1.0, y=10.0!)", to_local_x(at), at[1]); }
                report("3C_cancel_joined_c2:after", r2);
            }
            Err(e) => println!("3C_cancel_joined_c2:before\tMAKE_ERR\t-\t-\t{e}"),
        }
    }

    // =========================================================================
    // 3D. Later Cut removes the rest of a ring that copies had already crossed!
    // Intersection of x^2+y^2=25 and (x-6)^2+y^2=25 is at x = 3.0!
    // So Cut must remove x in [-6, 3.2] (past x=3.0!), z in [0, cut_h]!
    // Before edit (spacing 15): copy 0's +X arc (x in [3.2, 5]) reaches z=0 -> lower end is z=0!
    // After edit (spacing 6): copy 1 swallows x >= 3.0; Cut removes x <= 3.2 at z in [0, cut_h]!
    // Together they remove the ENTIRE ring z in [0, cut_h], raising lower end from 0 to cut_h!
    // =========================================================================
    println!("## 3D later_cut_closes_ring");
    for &(tag, cut_h, from) in &[("cut2.5_fe5", 2.5_f64, 5.0_f64), ("cut3.0_fe4.5", 3.0, 4.5)] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        // Cut removes x in [-6, 3.2], y in [-6, 6], z in [0, cut_h]
        let cs = d.add_sketch(Plane::Xy);
        d.try_sketch_add(cs, Outline::Rect { center: [-1.4, 0.], size: [9.2, 12.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, pat, cs, cut_h).unwrap().0;

        match radial_pick(&mut eng, &mut d, cut, [-5., 0., from], [-1., 0., 0.], from, false, 2., 3.) {
            Ok(h) => {
                report(&format!("3D_{tag}:before(exp z={from})"), measure(&mut eng, &d, cut, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                report(&format!("3D_{tag}:after(hand z={from}, jump would be z={})", cut_h + from), measure(&mut eng, &d, cut, h));
            }
            Err(e) => println!("3D_{tag}:before\tMAKE_ERR\t-\t-\t{e}"),
        }
    }
    // Same 3D case where a second cylinder ALSO joins end-to-end along Z (so joined_instance=true on trial, main fails/jumps)!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pz = d.pattern(seed, PatternKind::Linear { axis: Axis::Z, spacing: 20., count: 2 }).unwrap();
        let px = d.pattern(pz, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        // Cut removes x in [-6, 3.2], y in [-6, 6], z in [0, 2.5] on the lower cylinder
        let cs = d.add_sketch(Plane::Xy);
        d.try_sketch_add(cs, Outline::Rect { center: [-1.4, 0.], size: [9.2, 12.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, px, cs, 2.5).unwrap().0;
        match radial_pick(&mut eng, &mut d, cut, [-5., 0., 5.], [-1., 0., 0.], 5., false, 2., 3.) {
            Ok(h) => {
                report("3D_joinedZ_cut2.5_fe5:before(exp z=5)", measure(&mut eng, &d, cut, h));
                assert!(d.set_pattern(pz, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 }));
                assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                report("3D_joinedZ_cut2.5_fe5:after(hand z=5, jump=7.5)", measure(&mut eng, &d, cut, h));
            }
            Err(e) => println!("3D_joinedZ_cut2.5_fe5:before\tMAKE_ERR\t-\t-\t{e}"),
        }
    }

    // =========================================================================
    // 3E. Non-parallel copies: Mirror across tilted plane; Circular about Axis::X (in XY plane)
    // =========================================================================
    println!("## 3E non_parallel");
    // 3E-1: Mirror across a plane tilted 30 deg off vertical!
    for &(tag, x_off, stock) in &[("apart", 12.0_f64, false), ("apart_plate", 12.0, true), ("tight_box_overlap", 7.0, false), ("cross", 3.0, false)] {
        let mut d = Document::new();
        let ws = d.add_sketch_placed(Plane::Xz, [0., 40., 0.], [0.; 3]).unwrap();
        let dx = 10. * (PI / 6.).tan();
        d.try_sketch_add(ws, Outline::Path {
            start: [x_off - 20., 0.],
            segments: vec![
                Segment::Line { to: [x_off, 0.] },
                Segment::Line { to: [x_off - dx, 10.] },
                Segment::Line { to: [x_off - 20., 10.] },
            ],
        }).unwrap();
        let wedge = d.extrude(ws, 4.).unwrap();
        let wm = build(&mut eng, &d, wedge).unwrap();
        let f_slanted = wm.face_info.iter().enumerate()
            .find(|(_, fi)| fi.normal.is_some_and(|n| n[0].abs() > 0.5 && n[2].abs() > 0.2 && n[1].abs() < 1e-6))
            .map(|(i, _)| i)
            .expect("slanted wedge face");
        let mirror_face = wm.face_name(f_slanted).unwrap().clone();

        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = if stock {
            let p = plate(&mut d, 40.);
            d.extrude_on_body(CombineMode::Union, p, s, 10.).unwrap().0
        } else {
            d.extrude(s, 10.).unwrap()
        };
        let mir = d.mirror_on_face(seed, mirror_face).unwrap();
        if stock && d.item(mir).unwrap().kind.whole_body() == Some(true) {
            assert!(d.set_whole_body(mir, false));
        }
        let (z, from) = if stock { (7., 3.) } else { (5., 5.) };
        let res_r = radial_pick(&mut eng, &mut d, mir, [-5., 0., z], [-1., 0., 0.], from, false, 2., 3.)
            .and_then(|h| measure(&mut eng, &d, mir, h));
        report(&format!("3E_tilt_mirror_cyl_radial_{tag}"), res_r);

        let res_c = centre_pick(&mut eng, &mut d, mir, [0., 0., 10.], [0., 0., 1.], 2., 2.)
            .and_then(|h| measure(&mut eng, &d, mir, h));
        report(&format!("3E_tilt_mirror_cyl_centre_{tag}"), res_c);
    }

    // 3E-2: Circular Pattern about Axis::X (in the XY sketch plane!)
    for &(tag, y0, stock) in &[("apart_y14", 14.0_f64, false), ("tight_y12", 12.0, false), ("tight_y10.5", 10.5, false), ("cross_y6", 6.0, false)] {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0., y0, 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let _ = stock;
        let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::X, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        let res_r = radial_pick(&mut eng, &mut d, pat, [5., y0, 5.], [1., 0., 0.], 5., false, 2., 3.)
            .and_then(|h| measure(&mut eng, &d, pat, h));
        report(&format!("3E_circX_cyl_radial_{tag}"), res_r);
        let res_c = centre_pick(&mut eng, &mut d, pat, [0., y0, 10.], [0., 0., 1.], 2., 2.)
            .and_then(|h| measure(&mut eng, &d, pat, h));
        report(&format!("3E_circX_cyl_centre_{tag}"), res_c);
    }

    // =========================================================================
    // 4. Item 4: Case where seed_face_whole ALONE decides!
    // U-shape (two collinear front straight sides at y=-5: [-5,-2] and [2,5])
    // repeated non-parallelly (Circular about Axis::X, copies apart, boxes overlap!).
    // =========================================================================
    println!("## 4 seed_face_whole_alone");
    for &(tag, y0, count) in &[("u_circX_y12_c6", 12.0_f64, 6u32), ("u_circX_y10_c4", 10.0, 4), ("u_circX_y11_c6", 11.0, 6)] {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0., y0, 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Path {
            start: [-5., -5.],
            segments: vec![
                Segment::Line { to: [-2., -5.] },
                Segment::Line { to: [-2., -1.] },
                Segment::Line { to: [2., -1.] },
                Segment::Line { to: [2., -5.] },
                Segment::Line { to: [5., -5.] },
                Segment::Line { to: [5., 5.] },
                Segment::Line { to: [-5., 5.] },
            ],
        }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::X, center: [0.; 3], angle: 360., count }).unwrap();
        let res_orig = centre_pick(&mut eng, &mut d, pat, [-3.5, y0 - 5., 5.], [0., -1., 0.], 1.5, 2.)
            .and_then(|h| measure(&mut eng, &d, pat, h));
        report(&format!("4_{tag}_orig"), res_orig);
        let a = 2. * PI / f64::from(count);
        let (sa, ca) = a.sin_cos();
        let p0 = [-3.5, y0 - 5., 5.];
        let p1 = [p0[0], ca * p0[1] - sa * p0[2], sa * p0[1] + ca * p0[2]];
        let n1 = [0., -ca, -sa];
        let res_c1 = centre_pick(&mut eng, &mut d, pat, p1, n1, 1.5, 2.)
            .and_then(|h| measure(&mut eng, &d, pat, h));
        report(&format!("4_{tag}_c1"), res_c1);
    }
    let _ = rot_y_point;
}
