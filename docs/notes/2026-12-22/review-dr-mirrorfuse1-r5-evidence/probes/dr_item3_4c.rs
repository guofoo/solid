//! Review DR Items 3 & 4 final verification probe:
//! 1) 3D mirrored copy with upper=false (measures from z=20 rim cut by Cut+Sibling!)
//! 2) 3E tilted Mirror & CircX with fresh Document per reader (orig + copy, separate & cross)
//! 3) Item 4: non-parallel apart U-shape with overlapping bounding boxes!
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

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    println!("# item3_4c mode={mode}");
    let mut eng = MeshEngine::new();

    // =========================================================================
    // 1. 3D on MIRRORED copy: upper=false measures from z=20 (reflected lower end!)
    // Also test Linear Z copy 2 (z=20..30 -> 10..20) with upper=true measuring from z=30 -> 20!
    // =========================================================================
    println!("## 3D_mir_copy_from_cut_end");
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let mir = d.mirror_with_mode(seed, Plane3::Xy, 10., false, true).unwrap();
        let px = d.pattern(mir, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        // Cut removes x in [-6, 3.2], y in [-6, 6], z in [17.5, 22] (top 2.5 mm of mirrored copy!)
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., 17.5], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [-1.4, 0.], size: [9.2, 12.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, px, cs, 5.).unwrap().0;
        // upper=false in reflected frame measures from z=20 downward by 5 -> z=15.0!
        match radial_pick(&mut eng, &mut d, cut, [-5., 0., 15.], [-1., 0., 0.], 5., false, 2., 3.) {
            Ok(h) => {
                report("3D_mir_copy_uf:before(exp z=15)", measure(&mut eng, &d, cut, h));
                assert!(d.set_mirror(mir, Plane3::Xy, 10., true));
                assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                report("3D_mir_copy_uf:after(hand z=15 or FAIL, jump=12.5)", measure(&mut eng, &d, cut, h));
            }
            Err(e) => println!("3D_mir_copy_uf:before\tMAKE_ERR\t-\t-\t{e}"),
        }
    }

    // Also: 3D on Linear Z copy 1 (z=0..10) + Linear X (spacing 15->6) + Cut z=0..2.5 on copy 0,
    // AND Linear Z copy 2 (z=20..30 -> 10..20) + Linear X (spacing 15->6) + Cut z=17.5..21 (when joined)
    // Wait: simpler — make Cut at z=0..2.5 on copy 0, and pick copy 0 with Linear Z keep joining!
    // We already saw 3D_joinedZ_cut2.5_fe5 jumped 5 -> 7.5 on BOTH trees; let's check WHY main jumped on copy 0:
    // because on main, copy 0's name didn't have "copy 2" so main kept it, whereas on MIRRORED copy (3D_mir_copy_uf above)
    // main FAILS with "the copy of Mirror 1 along Circle 1 is gone"!

    // =========================================================================
    // 2. 3E non-parallel: fresh Document per reader!
    // =========================================================================
    println!("## 3E_fresh");
    // 2a. Tilted Mirror (rot = [0, 30, 45] mirrored across YZ at x_off):
    // Circle max X = 5*sqrt(0.875) + 10*sin(30)*... wait: let's print volume to verify apart (1570.796)!
    for &(tag, rot, x_off, cut_trim) in &[
        ("mir30_apart_whole", [0.0_f64, 30.0, 0.0], 12.0_f64, false),
        ("mir30_apart_trim", [0.0, 30.0, 0.0], 12.0, true),
        ("mir30_45_boxov_whole", [0.0, 30.0, 45.0], 10.2, false),
        ("mir30_45_boxov_trim", [0.0, 30.0, 45.0], 10.2, true),
        ("mir30_cross_whole", [0.0, 30.0, 0.0], 4.0, false),
        ("mir30_cross_trim", [0.0, 30.0, 0.0], 4.0, true),
    ] {
        let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
        let (u, _v, w) = sf.axes();
        let pt_local = |lx: f64, ly: f64, lz: f64| -> P3 {
            [lx * u[0] + lz * w[0], lx * u[1] + lz * w[1] + ly * _v[1], lx * u[2] + lz * w[2]]
        };
        let make_doc = || {
            let mut d = Document::new();
            let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
            d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
            let seed = d.extrude(s, 10.).unwrap();
            let mir = d.mirror_with_mode(seed, Plane3::Yz, x_off, true, true).unwrap();
            let body = if cut_trim {
                let cs = d.add_sketch_placed(Plane::Xy, pt_local(0., 0., -1.), rot).unwrap();
                d.try_sketch_add(cs, Outline::Rect { center: [0.; 2], size: [12.; 2] }).unwrap();
                d.extrude_on_body(CombineMode::Cut, mir, cs, 3.).unwrap().0
            } else {
                mir
            };
            (d, mir, body)
        };
        // Check base volume
        {
            let (d, mir, _) = make_doc();
            if let Ok(bm) = build(&mut eng, &d, mir) {
                println!("  {tag}: mir_vol={:.3} (apart=1570.796)", bm.volume);
            }
        }
        // Radial
        {
            let (mut d, _, body) = make_doc();
            let from = if cut_trim { 4. } else { 6. };
            let r_pt = pt_local(-5., 0., 6.);
            let r_n = [-u[0], -u[1], -u[2]];
            let res = radial_pick(&mut eng, &mut d, body, r_pt, r_n, from, false, 2., 3.)
                .and_then(|h| measure(&mut eng, &d, body, h));
            report(&format!("3E_{tag}_radial"), res);
        }
        // Centre on top cap
        {
            let (mut d, _, body) = make_doc();
            let c_pt = pt_local(0., 0., 10.);
            let res = centre_pick(&mut eng, &mut d, body, c_pt, w, 2., 2.)
                .and_then(|h| measure(&mut eng, &d, body, h));
            report(&format!("3E_{tag}_centre"), res);
        }
    }

    // 2b. Circular about Axis::X (count=6): made at y0=14 (apart), then edit to y0=10.5 (crosses top cap!)
    for reader in ["radial", "centre"] {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0., 14., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::X, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        let h = if reader == "radial" {
            radial_pick(&mut eng, &mut d, pat, [5., 14., 6.], [1., 0., 0.], 6., false, 2., 3.)
        } else {
            centre_pick(&mut eng, &mut d, pat, [0., 14., 10.], [0., 0., 1.], 2., 2.)
        };
        match h {
            Ok(h) => {
                report(&format!("3E_circX_edit_{reader}:before(y=14)"), measure(&mut eng, &d, pat, h));
                d.set_position(s, [0., 10.5, 0.]);
                report(&format!("3E_circX_edit_{reader}:after(y=10.5)"), measure(&mut eng, &d, pat, h));
            }
            Err(e) => println!("3E_circX_edit_{reader}:before\tMAKE_ERR\t-\t-\t{e}"),
        }
    }

    // =========================================================================
    // 3. Item 4: Sweep x_off for U-shape tilted Mirror to find strictly apart (vol==928.000)
    //    AND overlapping bounding boxes!
    // =========================================================================
    println!("## 4_sweep_apart_U");
    for &x_off in &[8.5_f64, 9.0, 9.5, 10.0, 10.5, 11.0] {
        let rot = [30.0_f64, 30.0, 0.0];
        let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
        let (u, v, w) = sf.axes();
        let to_w = |lx: f64, ly: f64, lz: f64| -> P3 {
            [
                lx * u[0] + ly * v[0] + lz * w[0],
                lx * u[1] + ly * v[1] + lz * w[1],
                lx * u[2] + ly * v[2] + lz * w[2],
            ]
        };
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d.try_sketch_add(s, Outline::Path {
            start: [-10., -5.],
            segments: vec![
                Segment::Line { to: [-6., -5.] },
                Segment::Line { to: [-6., 2.] },
                Segment::Line { to: [6., 2.] },
                Segment::Line { to: [6., -5.] },
                Segment::Line { to: [10., -5.] },
                Segment::Line { to: [10., 5.] },
                Segment::Line { to: [-10., 5.] },
            ],
        }).unwrap();
        let seed = d.extrude(s, 4.).unwrap();
        let mir = d.mirror_with_mode(seed, Plane3::Yz, x_off, true, true).unwrap();
        if let Ok(bm) = build(&mut eng, &d, mir) {
            println!("  u_mir_30_30_x{x_off}: vol={:.3} (apart=928.000)", bm.volume);
        }
        let pt = to_w(-8., -5., 2.);
        let n = [-v[0], -v[1], -v[2]];
        let res = centre_pick(&mut eng, &mut d, mir, pt, n, 1.5, 2.)
            .and_then(|h| measure(&mut eng, &d, mir, h));
        report(&format!("4_u_mir_30_30_x{x_off}"), res);
    }
    let _ = PI;
}
