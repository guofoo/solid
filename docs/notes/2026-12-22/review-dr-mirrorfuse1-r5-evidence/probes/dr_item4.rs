//! Review DR Item 4: find a case where seed_face_whole ALONE decides
//! (trial passes with it, fails without it, while main builds at hand).
//! Also checks 3E_circX_edit_centre on orig and copy 1.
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

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    println!("# item4 mode={mode}");
    let mut eng = MeshEngine::new();

    // 1. U-shape tilted Mirror: sweep x_off around apart threshold (928.000)
    // Also pick the collinear face on BOTH original and mirrored copy!
    for &x_off in &[10.5_f64, 11.2, 11.4, 11.6, 12.0] {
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
        let make = || {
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
            (d, mir)
        };
        {
            let (d, mir) = make();
            let bm = build(&mut eng, &d, mir).unwrap();
            println!("  u_mir_x{x_off}: vol={:.3} (apart=928.000)", bm.volume);
        }
        // Pick on the RIGHT collinear leg (x in [6, 10], y=-5, CLOSER to the mirror plane!)
        // AND on the LEFT collinear leg (x in [-10, -6], y=-5)!
        for &(leg, lx) in &[("left", -8.0_f64), ("right", 8.0)] {
            let (mut d, mir) = make();
            let pt = to_w(lx, -5., 2.);
            let n = [-v[0], -v[1], -v[2]];
            let res = centre_pick(&mut eng, &mut d, mir, pt, n, 1.5, 2.)
                .and_then(|h| measure(&mut eng, &d, mir, h));
            report(&format!("4_u_mir_x{x_off}_{leg}_orig"), res);
        }
        // Also on mirrored copy (right leg reflected across x = x_off)
        {
            let (mut d, mir) = make();
            let p0 = to_w(8., -5., 2.);
            let pt = [2. * x_off - p0[0], p0[1], p0[2]];
            let n = [v[0], -v[1], -v[2]];
            let res = centre_pick(&mut eng, &mut d, mir, pt, n, 1.5, 2.)
                .and_then(|h| measure(&mut eng, &d, mir, h));
            report(&format!("4_u_mir_x{x_off}_right_copy"), res);
        }
    }

    // 2. U-shape in a PARALLEL Circular Pattern of 6 around Z!
    // Even for parallel copies, if copies stand apart (vol == 6 * 464 = 2784), apart() returns true!
    // What if a U-shape is in a NON-PARALLEL Circular Pattern of 6 around Axis::X (y0 = 11.5, apart!)
    // where copy 1's bounding box overlaps copy 0's front face rectangle?!
    for &(y0, count) in &[(11.5_f64, 6u32), (10.5, 6), (9.5, 6), (8.0, 4)] {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0., y0, 0.], [0.; 3]).unwrap();
        // U-shape with two collinear sides on y = -5 (facing Axis::X!)
        // Make it deep enough that copy 1's box overlaps copy 0's y = y0 - 5 plane while solids stay apart!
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
        let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::X, center: [0.; 3], angle: 360., count }).unwrap();
        let bm = build(&mut eng, &d, pat).unwrap();
        let apart_vol = 464.0 * f64::from(count);
        println!("  u_circX_y{y0}_c{count}: vol={:.3} (apart={apart_vol:.3})", bm.volume);
        let res = centre_pick(&mut eng, &mut d, pat, [-8., y0 - 5., 2.], [0., -1., 0.], 1.5, 2.)
            .and_then(|h| measure(&mut eng, &d, pat, h));
        report(&format!("4_u_circX_y{y0}_c{count}_orig"), res);
    }

    // 3. U-shape with 90-deg Circular Pattern around Axis::Y where copy 1's box overlaps copy 0's
    //    collinear front face (y = -10, x in [-10, -6] and [6, 10]) while the solids are STRICTLY APART!
    //    Put U-shape at x in [-10, 10], y in [-10, -2], notch x in [-5, 5], y in [-10, -4], back y in [-4, -2], z in [1, 3].
    //    Wait: rotate around Y through (0,0,0) by 90 deg -> copy 1 has x in [1, 3], z in [-10, 10], y in [-10, -2] -> hits back bar y in [-4, -2]!
    //    Instead, shift copy 0 in X to x in [2, 18] (notch x in [6, 14]), z in [7, 9], rotate 90 deg around Y through (0, 0, 0):
    //    Copy 0: x in [2, 18], z in [7, 9], y in [-10, -2].
    //    Copy 1 (x' = z, z' = -x): x' in [7, 9] (INSIDE notch [6, 14]!), z' in [-18, -2] (STRICTLY BELOW z in [7, 9], 9 mm apart!).
    //    WAIT: z' in [-18, -2] is separated by plane z = 0!
    //    To make copy 1 overlap copy 0's Z range [7, 9] WITHOUT hitting copy 0's back bar y in [-4, -2]:
    //    Make copy 0's notch on the +Z side? No, an extrude's notch is in XY!
    //    If copy 0 is in XY and copy 1 is tilted 45 deg around Z? No, parallel!
    //    Tilt copy 0 by [0, 30, 0] and mirror across x = x_off (test above), OR test a C-shape with a hole-free
    //    narrow tooth where copy 1 (rotated 60 deg around X) passes right in front of the notch!
    //    Wait: in u_mir_x11.2 above, let's check if ANY of them already fail when seed_face_whole is taken out!

    // 4. Also check 3E_circX_edit_centre on COPY 1 (y0 = 14 -> 10.5) and print face names!
    println!("## 3E_circX_edit_centre_c1");
    for &(slot, label) in &[(0u32, "orig"), (1u32, "copy1")] {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0., 14., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::X, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        let a = (PI / 3.) * f64::from(slot);
        let (sa, ca) = a.sin_cos();
        // Rotate (0, 14, 10) and normal (0, 0, 1) around X by +a
        let pt = [0., 14. * ca - 10. * sa, 14. * sa + 10. * ca];
        let n = [0., -sa, ca];
        let m = build(&mut eng, &d, pat).unwrap();
        let fi = m.face_at(pt, n).unwrap() as usize;
        println!("  {label} face_name: {:?}", m.face_name(fi).map(|f| (&f.description, &f.fixed_to, &f.faces[0].parents)));
        let h = centre_pick(&mut eng, &mut d, pat, pt, n, 2., 2.).unwrap();
        report(&format!("3E_circX_edit_centre_{label}:before(y=14)"), measure(&mut eng, &d, pat, h));
        d.set_position(s, [0., 10.5, 0.]);
        report(&format!("3E_circX_edit_centre_{label}:after(y=10.5)"), measure(&mut eng, &d, pat, h));
    }

    // 5. Also test a simple cylinder tilted [0, 30, 45] mirrored across YZ at x_off = 10.2 (apart, boxes overlap!)
    //    AND at x_off = 10.2 with a tiny tolerance difference or with seed_face_whole out!
    {
        let rot = [0.0_f64, 30.0, 45.0];
        let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
        let (u, _v, w) = sf.axes();
        let pt_local = |lx: f64, ly: f64, lz: f64| -> P3 {
            [lx * u[0] + lz * w[0], lx * u[1] + lz * w[1] + ly * _v[1], lx * u[2] + lz * w[2]]
        };
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let mir = d.mirror_with_mode(seed, Plane3::Yz, 10.2, true, true).unwrap();
        let res = radial_pick(&mut eng, &mut d, mir, pt_local(-5., 0., 6.), [-u[0], -u[1], -u[2]], 6., false, 2., 3.)
            .and_then(|h| measure(&mut eng, &d, mir, h));
        report("4_cyl_mir30_45_x10.2_radial", res);
    }
}
