//! Review DR Items 3 & 4 follow-up:
//! - 3D on mirrored copy (joined cylinder + crossing sibling + later Cut)
//! - 3A height scaling (h=100, h=1000) and rect30 edit from separate -> 1e-7..0
//! - 3E tilted Mirror (rotated seed mirrored across YZ) and CircX orig & c1
//! - 4 candidate cases where seed_face_whole ALONE decides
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

fn plate(d: &mut Document, size: f64) -> ItemId {
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [size; 2] }).unwrap();
    d.extrude(s, 4.).unwrap()
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    println!("# item3_4b mode={mode}");
    let mut eng = MeshEngine::new();

    // =========================================================================
    // 1. 3D on MIRRORED copy (joined end-to-end along Z + crossing sibling + later Cut)!
    // Seed: Ø10x10 cyl at (0,0), z=0..10.
    // Mirror across XY at z=10, keep=false -> copy is at z=10..20.
    // Linear X count=2, spacing=15.
    // Later Cut removes x in [-6, 3.2], y in [-6, 6], z in [17.5, 22].
    // Before edit: mirrored copy's +X arc reaches z=20 -> Radial Hole upper=true, from_end=5 -> z=15.0!
    // Edit: Mirror keep=true (joins z=0..10 and z=10..20 -> main fails "is gone"!), Linear X spacing=6
    // (copy at x=6 swallows x>=3.0, Cut removes x<=3.2 at z in [17.5, 20] -> upper rim drops to z=17.5!).
    // =========================================================================
    println!("## 3D_mirrored_copy");
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let mir = d.mirror_with_mode(seed, Plane3::Xy, 10., false, true).unwrap();
        let px = d.pattern(mir, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., 17.5], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [-1.4, 0.], size: [9.2, 12.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, px, cs, 5.).unwrap().0;
        match radial_pick(&mut eng, &mut d, cut, [-5., 0., 15.], [-1., 0., 0.], 5., true, 2., 3.) {
            Ok(h) => {
                report("3D_mir_copy:before(exp z=15)", measure(&mut eng, &d, cut, h));
                assert!(d.set_mirror(mir, Plane3::Xy, 10., true));
                assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
                report("3D_mir_copy:after(hand z=15 or FAIL, jump=12.5)", measure(&mut eng, &d, cut, h));
            }
            Err(e) => println!("3D_mir_copy:before\tMAKE_ERR\t-\t-\t{e}"),
        }
    }

    // =========================================================================
    // 2. 3A height scaling (tall cylinders in a plate, gap 5e-8 and 5e-7!)
    // =========================================================================
    println!("## 3A_tall_cyl_plate");
    for &(h_cyl, glabel, gap) in &[
        (100.0_f64, "5e-8", 5e-8_f64),
        (100.0, "2e-7", 2e-7),
        (1000.0, "5e-7", 5e-7),
        (1000.0, "2e-6", 2e-6),
    ] {
        let r = 10. + gap;
        let mut d = Document::new();
        let p = plate(&mut d, 80.);
        let s = d.add_sketch_placed(Plane::Xy, [r, 0., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude_on_body(CombineMode::Union, p, s, h_cyl).unwrap().0;
        let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        if d.item(pat).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(pat, false)); }
        let res = radial_pick(&mut eng, &mut d, pat, [r + 5., 0., 10.], [1., 0., 0.], 6., false, 2., 3.)
            .and_then(|h| measure(&mut eng, &d, pat, h));
        report(&format!("3A_cyl_h{h_cyl}_plate_{glabel}"), res);
    }

    // 3A rect30 edited from separate (gap=2) down to 1e-7, 2e-8, 1e-8, 1e-10, 0!
    println!("## 3A_rect30_edit");
    for &(glabel, gap) in &[("1e-6", 1e-6_f64), ("1e-7", 1e-7), ("2e-8", 2e-8), ("1e-8", 1e-8), ("1e-10", 1e-10), ("0", 0.0)] {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], [0., 0., -30.]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 6.] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let flush = 10. / (PI / 6.).cos();
        let pat = d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: flush + 2.0, count: 3 }).unwrap();
        let (sin, cos) = (-PI / 6.).sin_cos();
        let h = centre_pick(&mut eng, &mut d, pat, [5. * cos, 5. * sin, 5.], [cos, sin, 0.], 2., 2.).unwrap();
        if glabel == "1e-6" {
            report("3A_rect30_edit:before(exp 3.464102,-2.000000)", measure(&mut eng, &d, pat, h));
        }
        assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: flush + gap, count: 3 }));
        report(&format!("3A_rect30_edit_to_{glabel}"), measure(&mut eng, &d, pat, h));
    }

    // =========================================================================
    // 3. 3E Mirror across a plane tilted 30 deg off vertical!
    // Rotate seed sketch 30 deg around Y, mirror across Plane3::Yz at x=x_off!
    // Sweeps meet at 60 deg (non-parallel!).
    // =========================================================================
    println!("## 3E_tilted_mirror");
    for &(tag, x_off, cut_trim) in &[
        ("apart_whole", 15.0_f64, false),
        ("apart_trimmed", 15.0, true),
        ("box_overlap_apart_whole", 9.0, false),
        ("box_overlap_apart_trimmed", 9.0, true),
        ("cross_whole", 4.0, false),
    ] {
        let rot = [0., 30., 0.];
        let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
        let (u, _v, w) = sf.axes();
        let pt_local = |lx: f64, ly: f64, lz: f64| -> P3 {
            [lx * u[0] + lz * w[0], ly, lx * u[2] + lz * w[2]]
        };
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let mir = d.mirror_with_mode(seed, Plane3::Yz, x_off, true, true).unwrap();
        let body = if cut_trim {
            // Trim bottom 2 mm of original cylinder along its axis
            let cs = d.add_sketch_placed(Plane::Xy, pt_local(0., 0., -1.), rot).unwrap();
            d.try_sketch_add(cs, Outline::Rect { center: [0.; 2], size: [12.; 2] }).unwrap();
            d.extrude_on_body(CombineMode::Cut, mir, cs, 3.).unwrap().0
        } else {
            mir
        };
        // Radial Hole on original cylinder facing -u (away from mirror plane YZ at +x_off)
        let r_pt = pt_local(-5., 0., 6.);
        let r_n = [-u[0], -u[1], -u[2]];
        let from = if cut_trim { 4. } else { 6. };
        let res_r = radial_pick(&mut eng, &mut d, body, r_pt, r_n, from, false, 2., 3.)
            .and_then(|h| measure(&mut eng, &d, body, h));
        report(&format!("3E_tilt_mir_radial_{tag}"), res_r);

        // Centre Hole on top cap of original cylinder
        let c_pt = pt_local(0., 0., 10.);
        let res_c = centre_pick(&mut eng, &mut d, body, c_pt, w, 2., 2.)
            .and_then(|h| measure(&mut eng, &d, body, h));
        report(&format!("3E_tilt_mir_centre_{tag}"), res_c);
    }

    // 3E Circular Pattern about Axis::X (cylinders & rects, orig & copy 1)
    println!("## 3E_circX");
    for &(tag, y0, trimmed) in &[("apart_y14", 14.0_f64, false), ("tight_y10.5", 10.5, false), ("tight_y10.5_trim", 10.5, true), ("cross_y6", 6.0, false)] {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0., y0, 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::X, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        let body = if trimmed {
            // Trim bottom 2 mm of original cylinder at (0, y0, 0..2)
            let cs = d.add_sketch_placed(Plane::Xy, [0., y0, -1.], [0.; 3]).unwrap();
            d.try_sketch_add(cs, Outline::Rect { center: [0.; 2], size: [12.; 2] }).unwrap();
            d.extrude_on_body(CombineMode::Cut, pat, cs, 3.).unwrap().0
        } else {
            pat
        };
        let from = if trimmed { 4. } else { 6. };
        let res_r = radial_pick(&mut eng, &mut d, body, [5., y0, 6.], [1., 0., 0.], from, false, 2., 3.)
            .and_then(|h| measure(&mut eng, &d, body, h));
        report(&format!("3E_circX_radial_{tag}"), res_r);
        let res_c = centre_pick(&mut eng, &mut d, body, [0., y0, 10.], [0., 0., 1.], 2., 2.)
            .and_then(|h| measure(&mut eng, &d, body, h));
        report(&format!("3E_circX_centre_{tag}"), res_c);
    }

    // =========================================================================
    // 4. Item 4: Case where seed_face_whole ALONE decides!
    // U-shape with two collinear front faces on y = -5 (x in [-10,-6] and [6,10]),
    // deep notch x in [-6, 6], y in [-5, 3], back bar y in [3, 5], extruded z in [0, 3].
    // Rotate sketch [0, 45, 45] (non-parallel under Mirror across YZ!) and choose x_off
    // so the mirrored copy's bounding box intersects the picked copy's supporting plane
    // (passing near/into the notch!) WITHOUT touching the U-shape!
    // Also test simpler: U-shape on XY at (0, 0, 0) rotated [45, 0, 0], Circular about Axis::Z? No, Axis::X!
    // Let's also test a U-shape with tilted Mirror at several x_off values!
    // =========================================================================
    println!("## 4_seed_face_whole");
    for &(tag, rot, x_off) in &[
        ("u_mir_rot45_0_45_x8", [45.0_f64, 0.0, 45.0], 8.0_f64),
        ("u_mir_rot45_0_45_x6", [45.0, 0.0, 45.0], 6.0),
        ("u_mir_rot30_30_0_x9", [30.0, 30.0, 0.0], 9.0),
        ("u_mir_rot30_30_0_x7.5", [30.0, 30.0, 0.0], 7.5),
    ] {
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
        // U-shape: outer [-10, 10] x [-5, 5], notch [-6, 6] x [-5, 2], height 4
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
        let bm = build(&mut eng, &d, mir);
        if let Ok(bm) = &bm {
            // Two separate copies have volume 2 * (20*10 - 12*7) * 4 = 2 * 116 * 4 = 928.0
            println!("  {tag}: vol={:.3} (apart=928.000)", bm.volume);
        }
        // Pick the collinear side x in [-10, -6], y = -5, z in [0, 4], midpoint (-8, -5, 2), normal -v
        let pt = to_w(-8., -5., 2.);
        let n = [-v[0], -v[1], -v[2]];
        let res = centre_pick(&mut eng, &mut d, mir, pt, n, 1.5, 2.)
            .and_then(|h| measure(&mut eng, &d, mir, h));
        report(&format!("4_{tag}"), res);
    }
}
