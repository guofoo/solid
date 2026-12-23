//! Item 4 probe: One step to the side of Law S.
//! Every case measures hand place, main, and Trial S using MeshEngine::build_within(120s).
use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, Segment,
    P3,
};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(120);
const UP: P3 = [0., 0., 1.];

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
            format!(
                "OK\tdv={dv:.6}\tat=({:.6},{:.6},{:.6})\texact={}",
                at[0], at[1], at[2], a.exact
            )
        }
        Err(e) => format!("FAIL\t{}", e.replace('\n', " ")),
    }
}

fn centre_pick_d(
    eng: &mut MeshEngine,
    d: &mut Document,
    body: ItemId,
    pt: P3,
    n: P3,
    dia: f64,
    depth: f64,
) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?}"))? as usize;
    let fname = m.face_name(f).ok_or_else(|| "no face_name".to_string())?;
    let (at, name) = m
        .anchored_hole_entry(fname, FacePick { point: pt, normal: n })
        .ok_or_else(|| "anchored None".to_string())?;
    let h = d.hole(body, dia, Some(depth), at).ok_or_else(|| "hole None".to_string())?;
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let (at, cname) = HolePlacement::new(&m, id, at, Some(&name))
        .ok_or_else(|| "HolePlacement None".to_string())?
        .centred()
        .map_err(|e| e.message)?;
    d.set_hole_pick(h, at);
    d.set_pick_names(h, vec![Some(cname)]);
    Ok(h)
}

fn centre_pick(eng: &mut MeshEngine, d: &mut Document, body: ItemId, pt: P3, n: P3) -> Result<ItemId, String> {
    centre_pick_d(eng, d, body, pt, n, 2., 2.)
}

fn radial_pick_d(
    eng: &mut MeshEngine,
    d: &mut Document,
    body: ItemId,
    pt: P3,
    n: P3,
    from_end: f64,
    upper: bool,
    dia: f64,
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
    let h = d.hole_on_cylinder(body, pick, dia).ok_or_else(|| "hole_on_cylinder None".to_string())?;
    assert!(d.set_hole(h, dia, Some(depth)));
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
    radial_pick_d(eng, d, body, pt, n, from_end, upper, 2., 3.)
}

fn attach_rect_cut(
    eng: &mut MeshEngine,
    d: &mut Document,
    body: ItemId,
    face_pt: P3,
    normal: P3,
    rect_center_world: P3,
    size: [f64; 2],
    depth: f64,
) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let f = m.face_at(face_pt, normal).ok_or_else(|| format!("no sketch face at {face_pt:?}"))? as usize;
    let (name, grid, plane) = m.sketch_support(f).ok_or_else(|| "no sketch_support".to_string())?;
    let frame = m.resolve_sketch_plane(&name, &grid, plane).map_err(|e| e.message)?;
    let (u, v, _) = frame.axes();
    let center = [u, v].map(|a| (0..3).map(|i| a[i] * (rect_center_world[i] - frame.position[i])).sum());
    let sk = d.add_sketch(plane);
    d.attach_sketch(sk, body, name, grid, plane, (frame.position, frame.rotation))
        .map_err(|e| format!("{e:?}"))?;
    d.try_sketch_add(sk, Outline::Rect { center, size }).map_err(|e| format!("{e:?}"))?;
    d.extrude_on_body(CombineMode::Cut, body, sk, depth)
        .map(|(id, _)| id)
        .map_err(|e| format!("{e:?}"))
}

fn set_feature_repeat(d: &mut Document, id: ItemId) {
    if d.item(id).unwrap().kind.whole_body() == Some(true) {
        assert!(d.set_whole_body(id, false));
    }
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "solo".into());
    let mut eng = MeshEngine::new();
    println!("# item4 mode={mode}");

    // =========================================================================
    // 4.1 Later feature that needs the joined body
    // =========================================================================
    println!("## 4.1_later_needs_join");

    // 4.1a: Fillet on the join edge between two overlapping cylinders (spacing = 6, join at x=3, y=±4)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(cyl, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }).unwrap();
        let m = build(&mut eng, &d, pat).unwrap();
        // Intersection crease between copy 1 and copy 2 is at (3, 4, 5)
        let e = m.edge_at([3., 4., 5.]).unwrap();
        let ename = m.edge_name(e as usize);
        let fil = d.fillet(pat, 0.5, vec![[3., 4., 5.]]).unwrap();
        if let Some(en) = ename { d.set_pick_names(fil, vec![Some(en)]); }
        match radial_pick(&mut eng, &mut d, fil, [-5., 0., 5.], [-1., 0., 0.], 5., false) {
            Ok(h) => println!("4.1a_fillet_on_join_edge_radial\thand=(-3.487543,0,5)\t{}", eval(&mut eng, &d, fil, h)),
            Err(e) => println!("4.1a_fillet_on_join_edge_radial\thand=(-3.487543,0,5)\tMAKE_ERR\t{e}"),
        }
    }

    // 4.1b: Chamfer on the join edge between two overlapping cylinders
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(cyl, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }).unwrap();
        let m = build(&mut eng, &d, pat).unwrap();
        let e = m.edge_at([3., 4., 5.]).unwrap();
        let ename = m.edge_name(e as usize);
        let ch = d.chamfer(pat, 0.5, vec![[3., 4., 5.]]).unwrap();
        if let Some(en) = ename { d.set_pick_names(ch, vec![Some(en)]); }
        match radial_pick(&mut eng, &mut d, ch, [-5., 0., 5.], [-1., 0., 0.], 5., false) {
            Ok(h) => println!("4.1b_chamfer_on_join_edge_radial\thand=(-3.487543,0,5)\t{}", eval(&mut eng, &d, ch, h)),
            Err(e) => println!("4.1b_chamfer_on_join_edge_radial\thand=(-3.487543,0,5)\tMAKE_ERR\t{e}"),
        }
    }

    // 4.1c: Fillet on the join edge + Centred Hole on top cap of copy 1 (picked while apart, wait: join edge only exists when joined! So pick on copy 1 cap via Fillet on join edge? At join, top cap is already joined; test pick on Copy 1 side face of two overlapping squares!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        // Diagonal overlap: spacing [6, 6, 0] via two steps or rotated 45 deg? Let's shift in X and Y via rotated sketch!
        let s2 = d.add_sketch_placed(Plane::Xy, [0.; 3], [0., 0., 45.]).unwrap();
        d.try_sketch_add(s2, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b2 = d.extrude(s2, 10.).unwrap();
        let pat = d.pattern(b2, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
        // Intersection crease at x=5, y=±(5*sqrt(2)-5)=±2.071068
        let m = build(&mut eng, &d, pat).unwrap();
        let yj = 5. * 2f64.sqrt() - 5.;
        let e = m.edge_at([5., yj, 5.]);
        let ch = e.and_then(|ei| {
            let en = m.edge_name(ei as usize);
            let id = d.chamfer(pat, 0.5, vec![[5., yj, 5.]])?;
            if let Some(en) = en { d.set_pick_names(id, vec![Some(en)]); }
            Some(id)
        });
        if let Some(ch) = ch {
            // Side face of copy 1 facing (-cos45, -sin45, 0) at (-5/sqrt2, -5/sqrt2, 5)
            let s2h = 5. / 2f64.sqrt();
            let n = [-1. / 2f64.sqrt(), -1. / 2f64.sqrt(), 0.];
            let p = [-s2h, -s2h, 5.];
            match centre_pick(&mut eng, &mut d, ch, p, n) {
                Ok(h) => println!("4.1c_chamfer_on_join_edge_flat_side\thand=({:.6},{:.6},5)\t{}", p[0]-n[0], p[1]-n[1], eval(&mut eng, &d, ch, h)),
                Err(e) => println!("4.1c_chamfer_on_join_edge_flat_side\tMAKE_ERR\t{e}"),
            }
        } else {
            println!("4.1c_chamfer_on_join_edge_flat_side\tSETUP_ERR\tno join edge");
        }
        let _ = b;
    }

    // 4.1d: Cut sketched on a bevel face created ONLY by a Chamfer on the join edge!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let cyl = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(cyl, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }).unwrap();
        let m = build(&mut eng, &d, pat).unwrap();
        let e = m.edge_at([3., 4., 5.]).unwrap();
        let en = m.edge_name(e as usize);
        let ch = d.chamfer(pat, 1.0, vec![[3., 4., 5.]]).unwrap();
        if let Some(en) = en { d.set_pick_names(ch, vec![Some(en)]); }
        // Find the chamfer bevel face near (3, 4.3, 5)
        let mc = build(&mut eng, &d, ch);
        match mc {
            Ok(mc) => {
                // Find any flat face whose normal is roughly (0, 1, 0) near (3, 4, 5)
                let bevel = (0..mc.face_info.len()).find(|&fi| {
                    let f = &mc.face_info[fi];
                    f.normal.is_some_and(|n| n[1] > 0.7 && n[2].abs() < 0.1) && (f.middle[0] - 3.).abs() < 2.
                });
                if let Some(bf) = bevel {
                    let fp = mc.face_info[bf].middle;
                    let fnm = mc.face_info[bf].normal.unwrap();
                    match attach_rect_cut(&mut eng, &mut d, ch, fp, fnm, [3., fp[1], 1.], [2., 3.], -10.) {
                        Ok(cut) => {
                            match radial_pick(&mut eng, &mut d, cut, [-5., 0., 5.], [-1., 0., 0.], 5., false) {
                                Ok(h) => println!("4.1d_cut_on_join_chamfer_face\thand=(-3.487543,0,5)\t{}", eval(&mut eng, &d, cut, h)),
                                Err(e) => println!("4.1d_cut_on_join_chamfer_face\tMAKE_ERR\t{e}"),
                            }
                        }
                        Err(e) => println!("4.1d_cut_on_join_chamfer_face\tCUT_ERR\t{e}"),
                    }
                } else {
                    println!("4.1d_cut_on_join_chamfer_face\tSETUP_ERR\tno flat bevel face (exact={})", mc.exact);
                }
            }
            Err(e) => println!("4.1d_cut_on_join_chamfer_face\tBASE_ERR\t{e}"),
        }
    }

    // 4.1e: Cut sketched on Copy 2's face, cutting Copy 1! (Pick on Copy 1 before join, then join!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        // Sketch on Copy 2's top cap (15, 0, 10), cutting a pocket at x in [2, 18] (reaches Copy 1 when spacing=10, and already reaches Copy 1 at x in [2,5] at spacing=15!)
        match attach_rect_cut(&mut eng, &mut d, pat, [15., 0., 10.], UP, [10., 0., 10.], [16., 12.], -2.) {
            Ok(cut) => {
                match centre_pick(&mut eng, &mut d, cut, [-1.5, 0., 10.], UP) {
                    Ok(h) => {
                        println!("4.1e_cut_sketched_on_copy2_cutting_copy1:before\thand=(-1.5,0,9)\t{}", eval(&mut eng, &d, cut, h));
                        assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
                        // Copy 2 moves by -5 -> Cut moves by -5 (x in [-3, 13]) -> Copy 1 cap left is x in [-5, -3] -> mid x = -4!
                        println!("4.1e_cut_sketched_on_copy2_cutting_copy1:after\thand=(-4.0,0,9)\t{}", eval(&mut eng, &d, cut, h));
                    }
                    Err(e) => println!("4.1e_cut_sketched_on_copy2_cutting_copy1\tMAKE_ERR\t{e}"),
                }
            }
            Err(e) => println!("4.1e_cut_sketched_on_copy2_cutting_copy1\tCUT_ERR\t{e}"),
        }
    }

    // 4.1f: Fillet on Copy 2's edge (unrelated to Copy 1), then Hole on Copy 1 -> edit to join!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        let m = build(&mut eng, &d, pat).unwrap();
        // Edge on Copy 2 at (25, 0, 10)
        let e = m.edge_at([25., 0., 10.]).unwrap();
        let en = m.edge_name(e as usize);
        let fil = d.fillet(pat, 1., vec![[25., 0., 10.]]).unwrap();
        if let Some(en) = en { d.set_pick_names(fil, vec![Some(en)]); }
        match centre_pick(&mut eng, &mut d, fil, [0., 0., 10.], UP) {
            Ok(h) => {
                println!("4.1f_fillet_on_copy2_hole_on_copy1:before\thand=(0,0,9)\t{}", eval(&mut eng, &d, fil, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
                println!("4.1f_fillet_on_copy2_hole_on_copy1:after\thand=(0,0,9)\t{}", eval(&mut eng, &d, fil, h));
            }
            Err(e) => println!("4.1f_fillet_on_copy2_hole_on_copy1\tMAKE_ERR\t{e}"),
        }
    }

    // 4.1g: Shell opening Copy 2's face, Hole on Copy 1 -> edit to join!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        // Open Copy 2's right face (25, 0, 5) — at spacing=20 it's disjoint so shell of two bodies may fail; put on a plate!
        let mut d2 = Document::new();
        let ps = d2.add_sketch(Plane::Xy);
        d2.try_sketch_add(ps, Outline::Rect { center: [0.; 2], size: [60., 60.] }).unwrap();
        let pl = d2.extrude(ps, 4.).unwrap();
        let bs = d2.add_sketch_placed(Plane::Xy, [0., 0., 4.], [0.; 3]).unwrap();
        d2.try_sketch_add(bs, Outline::Rect { center: [-10., 0.], size: [10., 10.] }).unwrap();
        let boss = d2.extrude_on_body(CombineMode::Union, pl, bs, 10.).unwrap().0;
        let pat2 = d2.pattern(boss, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        set_feature_repeat(&mut d2, pat2);
        // Shell opening Copy 2's +X side face (15, 0, 9)
        let m = build(&mut eng, &d2, pat2).unwrap();
        let f = m.face_at([15., 0., 9.], [1., 0., 0.]).unwrap();
        let fname = m.face_name(f as usize).cloned();
        let sh = d2.shell(pat2, 1., Some(FacePick { point: [15., 0., 9.], normal: [1., 0., 0.] })).unwrap();
        if let Some(fnm) = fname { d2.set_pick_names(sh, vec![Some(fnm)]); }
        match centre_pick_d(&mut eng, &mut d2, sh, [-10., 0., 14.], UP, 2., 0.5) {
            Ok(h) => {
                println!("4.1g_shell_open_copy2_hole_on_copy1:before\thand=(-10,0,13.75)\t{}", eval(&mut eng, &d2, sh, h));
                assert!(d2.set_pattern(pat2, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
                println!("4.1g_shell_open_copy2_hole_on_copy1:after\thand=(-10,0,13.75)\t{}", eval(&mut eng, &d2, sh, h));
            }
            Err(e) => println!("4.1g_shell_open_copy2_hole_on_copy1\tMAKE_ERR\t{e}"),
        }
        let _ = pat;
    }

    // 4.1h: Shell opening bottom of joined bar vs solo boss (inner wall disappears on join, stays on solo!)
    // Pick a Centred Hole on Copy 1's top cap (depth 0.5 through wall 1.0) AND on Copy 1's outer +Y side face!
    {
        let mut d = Document::new();
        let ps = d.add_sketch(Plane::Xy);
        d.try_sketch_add(ps, Outline::Rect { center: [0.; 2], size: [60., 60.] }).unwrap();
        let pl = d.extrude(ps, 4.).unwrap();
        let bs = d.add_sketch_placed(Plane::Xy, [0., 0., 4.], [0.; 3]).unwrap();
        d.try_sketch_add(bs, Outline::Rect { center: [-10., 0.], size: [10., 10.] }).unwrap();
        let boss = d.extrude_on_body(CombineMode::Union, pl, bs, 10.).unwrap().0;
        let pat = d.pattern(boss, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        set_feature_repeat(&mut d, pat);
        let sh = d.shell(pat, 1., Some(FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] })).unwrap();
        match centre_pick_d(&mut eng, &mut d, sh, [10., 0., 14.], UP, 2., 0.5) {
            Ok(h) => {
                println!("4.1h_shell_bottom_hole_copy2_cap:before\thand=(10,0,13.75)\t{}", eval(&mut eng, &d, sh, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
                println!("4.1h_shell_bottom_hole_copy2_cap:after\thand=(0,0,13.75)\t{}", eval(&mut eng, &d, sh, h));
            }
            Err(e) => println!("4.1h_shell_bottom_hole_copy2_cap\tMAKE_ERR\t{e}"),
        }
    }

    // 4.1i: Shell opening the INNER cavity wall? Pick a Hole on the INNER face of a Shell on Copy 2!
    // When Copy 1 & Copy 2 are separate, the inner top ceiling of Copy 2 is 8x8 centred at (10, 0, 13).
    // When Copy 1 & Copy 2 join (spacing=10), the inner ceiling merges into 18x8!
    {
        let mut d = Document::new();
        let ps = d.add_sketch(Plane::Xy);
        d.try_sketch_add(ps, Outline::Rect { center: [0.; 2], size: [60., 60.] }).unwrap();
        let pl = d.extrude(ps, 4.).unwrap();
        let bs = d.add_sketch_placed(Plane::Xy, [0., 0., 4.], [0.; 3]).unwrap();
        d.try_sketch_add(bs, Outline::Rect { center: [-10., 0.], size: [10., 10.] }).unwrap();
        let boss = d.extrude_on_body(CombineMode::Union, pl, bs, 10.).unwrap().0;
        let pat = d.pattern(boss, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        set_feature_repeat(&mut d, pat);
        let sh = d.shell(pat, 1., Some(FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] })).unwrap();
        // Inner ceiling of Copy 2 at (10, 0, 13), normal (0, 0, -1)
        match centre_pick_d(&mut eng, &mut d, sh, [10., 0., 13.], [0., 0., -1.], 2., 0.5) {
            Ok(h) => {
                println!("4.1i_shell_inner_ceiling_copy2:before\thand=(10,0,13.25)\t{}", eval(&mut eng, &d, sh, h));
                assert!(d.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
                println!("4.1i_shell_inner_ceiling_copy2:after\thand=(0,0,13.25)\t{}", eval(&mut eng, &d, sh, h));
            }
            Err(e) => println!("4.1i_shell_inner_ceiling_copy2\tMAKE_ERR\t{e}"),
        }
    }

    // =========================================================================
    // 4.2 Repeats of repeats
    // =========================================================================
    println!("## 4.2_repeats_of_repeats");

    // 4.2a: Pattern of a Pattern (both joining, pick copy (2, 2))
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let px = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        let py = d.pattern(px, PatternKind::Linear { axis: Axis::Y, spacing: 20., count: 2 }).unwrap();
        match centre_pick(&mut eng, &mut d, py, [20., 20., 10.], UP) {
            Ok(h) => {
                println!("4.2a_pat_of_pat_both_join:before\thand=(20,20,9)\t{}", eval(&mut eng, &d, py, h));
                assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
                assert!(d.set_pattern(py, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 2 }));
                println!("4.2a_pat_of_pat_both_join:after\thand=(10,10,9)\t{}", eval(&mut eng, &d, py, h));
            }
            Err(e) => println!("4.2a_pat_of_pat_both_join\tMAKE_ERR\t{e}"),
        }
    }

    // 4.2b: Mirror of a Pattern (both joining, pick mirrored copy 2 of radial cylinder)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let pz = d.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 20., count: 2 }).unwrap();
        let mir = d.mirror_with_mode(pz, Plane3::Xy, 40., true, true).unwrap();
        // Copy 2 of pz is at z in [20, 30]; its mirror across z=40 is at z in [50, 60] (reflected: lower end at z=60, upper at z=50)
        // Pick Radial Hole with upper=false, from_end=3 -> z = 60 - 3 = 57
        match radial_pick(&mut eng, &mut d, mir, [5., 0., 57.], [1., 0., 0.], 3., false) {
            Ok(h) => {
                println!("4.2b_mir_of_pat_radial:before\thand=(3.487543,0,57)\t{}", eval(&mut eng, &d, mir, h));
                assert!(d.set_pattern(pz, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 }));
                assert!(d.set_mirror(mir, Plane3::Xy, 20., true));
                // Now pz copy 2 is z in [10, 20]; mirror across z=20 puts it at z in [20, 30] (lower end = 30 -> from_end=3 -> z=27? Wait: mirror across 20 sends 10->30, 20->20! So lower end of copy 2 is 10->30, upper end is 20->20! from_end=3 from lower end 30 -> z=27!)
                println!("4.2b_mir_of_pat_radial:after\thand=(3.487543,0,27)\t{}", eval(&mut eng, &d, mir, h));
            }
            Err(e) => println!("4.2b_mir_of_pat_radial\tMAKE_ERR\t{e}"),
        }
    }

    // 4.2c: Whole-body repeat of a feature's repeat!
    // Plate + feature Pattern of 2 bosses along X (spacing 20 -> 10), then whole-body Mirror across YZ at x=40 -> 30 (joining plates and bosses!)
    {
        let mut d = Document::new();
        let ps = d.add_sketch(Plane::Xy);
        d.try_sketch_add(ps, Outline::Rect { center: [0.; 2], size: [60., 40.] }).unwrap();
        let pl = d.extrude(ps, 4.).unwrap();
        let bs = d.add_sketch_placed(Plane::Xy, [0., 0., 4.], [0.; 3]).unwrap();
        d.try_sketch_add(bs, Outline::Rect { center: [-10., 0.], size: [10., 10.] }).unwrap();
        let boss = d.extrude_on_body(CombineMode::Union, pl, bs, 10.).unwrap().0;
        let fpat = d.pattern(boss, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        set_feature_repeat(&mut d, fpat);
        let wmir = d.mirror_with_mode(fpat, Plane3::Yz, 40., true, true).unwrap();
        // Boss copy 2 is at x=10; mirrored across x=40 -> x=70!
        match centre_pick(&mut eng, &mut d, wmir, [70., 0., 14.], UP) {
            Ok(h) => {
                println!("4.2c_whole_mir_of_feat_pat:before\thand=(70,0,13)\t{}", eval(&mut eng, &d, wmir, h));
                assert!(d.set_pattern(fpat, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
                assert!(d.set_mirror(wmir, Plane3::Yz, 30., true));
                // Now boss copy 2 is at x=0; mirrored across x=30 -> x=60! (Plates join at x=30, bosses join at x=-5 and x=65!)
                println!("4.2c_whole_mir_of_feat_pat:after\thand=(60,0,13)\t{}", eval(&mut eng, &d, wmir, h));
            }
            Err(e) => println!("4.2c_whole_mir_of_feat_pat\tMAKE_ERR\t{e}"),
        }
    }

    // 4.2d: Repeat of drills! A blind Hole (Ø6, depth 5) on a block, patterned along X (spacing 10 -> 4 so bores overlap!),
    // then a Centred Hole (Ø2, depth 2) on the FLOOR of copy 2 of the patterned Hole!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [40., 20.] }).unwrap();
        let blk = d.extrude(s, 10.).unwrap();
        let m = build(&mut eng, &d, blk).unwrap();
        let f = m.face_at([-5., 0., 10.], UP).unwrap() as usize;
        let (at, name) = m.anchored_hole_entry(m.face_name(f).unwrap(), FacePick { point: [-5., 0., 10.], normal: UP }).unwrap();
        let h1 = d.hole(blk, 6., Some(5.), at).unwrap();
        d.set_pick_names(h1, vec![Some(name)]);
        let hpat = d.pattern(h1, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
        set_feature_repeat(&mut d, hpat);
        // Copy 2's floor is at (5, 0, 5), normal (0, 0, 1)
        match centre_pick_d(&mut eng, &mut d, hpat, [5., 0., 5.], UP, 2., 2.) {
            Ok(h2) => {
                println!("4.2d_repeat_of_drills_floor_overlap:before\thand=(5,0,4)\t{}", eval(&mut eng, &d, hpat, h2));
                assert!(d.set_pattern(hpat, PatternKind::Linear { axis: Axis::X, spacing: 4., count: 2 }));
                // Copy 2 is now at x = -5 + 4 = -1; floors merge into a peanut!
                println!("4.2d_repeat_of_drills_floor_overlap:after\thand=(-1,0,4)\t{}", eval(&mut eng, &d, hpat, h2));
            }
            Err(e) => println!("4.2d_repeat_of_drills_floor_overlap\tMAKE_ERR\t{e}"),
        }
    }

    // =========================================================================
    // 4.3 Repeat inserted before an earlier feature (wrap_body)
    // =========================================================================
    println!("## 4.3_wrap_body");

    // 4.3a: Box + Centred Hole on top cap, THEN wrap_body inserts Linear Pattern X (spacing 10, joined!) around Box!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let h = centre_pick(&mut eng, &mut d, b, [0., 0., 10.], UP).unwrap();
        println!("4.3a_wrap_pat_before_cap_hole:before\thand=(0,0,9)\t{}", eval(&mut eng, &d, b, h));
        let w = d.wrap_body(b, |doc| doc.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 })).unwrap();
        println!("4.3a_wrap_pat_before_cap_hole:after\thand=(0,0,9)\t{}", eval(&mut eng, &d, w, h));
    }

    // 4.3b: Cylinder + Radial Hole (upper=true, from_end=3 -> z=7), THEN wrap_body inserts Linear Pattern Z (spacing 10, joined!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let h = radial_pick(&mut eng, &mut d, c, [5., 0., 7.], [1., 0., 0.], 3., true).unwrap();
        println!("4.3b_wrap_patZ_before_radial:before\thand=(3.487543,0,7)\t{}", eval(&mut eng, &d, c, h));
        let w = d.wrap_body(c, |doc| doc.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 })).unwrap();
        println!("4.3b_wrap_patZ_before_radial:after\thand=(3.487543,0,7)\t{}", eval(&mut eng, &d, w, h));
    }

    // 4.3c: Cylinder + partial Cut (z in [0, 2.5], x <= 3.2) + Radial Hole (from_end=5 -> z=5), THEN wrap_body inserts Pattern X (spacing 6)!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., -1.], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [-1.4, 0.], size: [9.2, 12.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, c, cs, 3.5).unwrap().0;
        let h = radial_pick(&mut eng, &mut d, cut, [-5., 0., 5.], [-1., 0., 0.], 5., false).unwrap();
        println!("4.3c_wrap_patX_before_cut_and_radial:before\thand=(-3.487543,0,5)\t{}", eval(&mut eng, &d, cut, h));
        let _w = d.wrap_body(c, |doc| doc.pattern(c, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 })).unwrap();
        println!("4.3c_wrap_patX_before_cut_and_radial:after\thand=(-3.487543,0,5)\t{}", eval(&mut eng, &d, cut, h));
    }

    // =========================================================================
    // 4.4 Original crossed by copy; face between two copies of Circular Pattern
    // =========================================================================
    println!("## 4.4_orig_crossed_and_between_circ");

    // 4.4a: Original cap crossed partially by copy vs covered at centre by copy
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        // Shorter copy? No, tilted boss: copy crosses +u edge without covering u=0, then crosses past u=0!
        let deg = (2.0_f64).atan2(8.0).to_degrees();
        let rot = [0., deg, 0.];
        let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
        let (u, _, w) = sf.axes();
        let tw = |lx: f64, ly: f64, lz: f64| -> P3 { [lx * u[0] + lz * w[0], ly, lx * u[2] + lz * w[2]] };
        let mut d2 = Document::new();
        let s2 = d2.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d2.try_sketch_add(s2, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b2 = d2.extrude(s2, 10.).unwrap();
        let p2 = d2.pattern(b2, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 }).unwrap();
        let h = centre_pick(&mut eng, &mut d2, p2, tw(0., 0., 10.), w).unwrap();
        let hand = tw(0., 0., 9.);
        println!("4.4a_orig_crossed_partial:before\thand=({:.6},{:.6},{:.6})\t{}", hand[0], hand[1], hand[2], eval(&mut eng, &d2, p2, h));
        // Spacing 9 -> copy crosses +u edge of orig without covering u=0
        assert!(d2.set_pattern(p2, PatternKind::Linear { axis: Axis::X, spacing: 9., count: 2 }));
        println!("4.4a_orig_crossed_partial:after9\thand=({:.6},{:.6},{:.6})\t{}", hand[0], hand[1], hand[2], eval(&mut eng, &d2, p2, h));
        // Spacing 4 -> copy covers u=0!
        assert!(d2.set_pattern(p2, PatternKind::Linear { axis: Axis::X, spacing: 4., count: 2 }));
        println!("4.4a_orig_covered_centre:after4\thand=FAIL_GONE\t{}", eval(&mut eng, &d2, p2, h));
        let _ = b;
    }

    // 4.4b: Face BETWEEN two copies of a Circular Pattern (6 squares at R=12 -> R=7 so adjacent copies overlap across the facing side!)
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [12., 0., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [6., 6.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let p = d.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        // Original's +Y side face at (12, 3, 5), normal (0, 1, 0) faces copy 2 (at 60 deg)!
        let h = centre_pick(&mut eng, &mut d, p, [12., 3., 5.], [0., 1., 0.]).unwrap();
        println!("4.4b_circ6_between_copies:apart_R12\thand=(12,2,5)\t{}", eval(&mut eng, &d, p, h));
        // Move R=12 -> R=6.8: copy 2 clips the inner corner of orig's +Y face, leaving (12->6.8, 3, 5) exposed!
        d.set_position(s, [6.8, 0., 0.]);
        println!("4.4b_circ6_between_copies:clip_corner_R6.8\thand=(6.8,2,5)\t{}", eval(&mut eng, &d, p, h));
        // Move R=6.8 -> R=5.0: copy 2 covers the midpoint (5.0, 3, 5)!
        d.set_position(s, [5.0, 0., 0.]);
        println!("4.4b_circ6_between_copies:cover_mid_R5.0\thand=FAIL_GONE\t{}", eval(&mut eng, &d, p, h));
    }

    // 4.4c: Face between two copies of a Circular Pattern of 4 squares that meet FLUSH on a coplanar face (R=5 -> 4 squares of 10x10? No, 6x6 at R=3 -> inner sides meet at diagonal, wait: 4 squares at (5, 5) rotated 90 deg meet flush at x=0 and y=0!)
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [7., 7., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let p = d.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 4 }).unwrap();
        // Original's -X face at (2, 7, 5) faces copy 2's +X face at (-2, 7, 5)
        let h = centre_pick(&mut eng, &mut d, p, [2., 7., 5.], [-1., 0., 0.]).unwrap();
        println!("4.4c_circ4_facing_wall:apart_7\thand=(3,7,5)\t{}", eval(&mut eng, &d, p, h));
        // Move to (5, 5): the two facing walls meet flush and VANISH inside the solid!
        d.set_position(s, [5., 5., 0.]);
        println!("4.4c_circ4_facing_wall:vanished_5\thand=FAIL_GONE\t{}", eval(&mut eng, &d, p, h));
    }

    // =========================================================================
    // 4.5 Picks made on a face that was already joined (N-615)
    // =========================================================================
    println!("## 4.5_already_joined_N615");

    // 4.5a: Two 10x10 boxes ALREADY joined at spacing=10 (top cap is 20x10, x in [-5, 15]).
    // User clicks top cap and chooses Centred Hole -> lands at (5, 0, 9), the centre of the joined 20x10 bar!
    // What PickName was stored? Then edit spacing 10 -> 12 (separates!), and 10 -> 8 (more overlap)!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let p = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
        let m = build(&mut eng, &d, p).unwrap();
        let f = m.face_at([5., 0., 10.], UP).unwrap() as usize;
        let fname = m.face_name(f).unwrap();
        println!("4.5a_joined_cap_pick_name\tfaces={:?}\tfixed_to={:?}\tdesc={}", fname.faces, fname.fixed_to, fname.description);
        let h = centre_pick(&mut eng, &mut d, p, [5., 0., 10.], UP).unwrap();
        println!("4.5a_joined_cap_centred:made_sp10\tjoined_mid=(5,0,9)\t{}", eval(&mut eng, &d, p, h));
        assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }));
        println!("4.5a_joined_cap_centred:edit_sp8\tjoined_mid=(4,0,9)\t{}", eval(&mut eng, &d, p, h));
        assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }));
        println!("4.5a_joined_cap_centred:edit_sp15_split\texp=FAIL_SPLIT\t{}", eval(&mut eng, &d, p, h));
    }

    // 4.5b: Two cylinders ALREADY joined end-to-end (Linear Z, spacing=10, z in [0, 20]).
    // User picks Radial Hole on joined cylinder (from_end=5, lower -> z=5). Edit spacing 10 -> 8, 10 -> 15!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let p = d.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 }).unwrap();
        let m = build(&mut eng, &d, p).unwrap();
        let f = m.face_at([5., 0., 15.], [1., 0., 0.]).unwrap() as usize;
        let fname = m.face_name(f).unwrap();
        println!("4.5b_joined_cyl_pick_name\tfaces={:?}\tfixed_to={:?}\tdesc={}", fname.faces, fname.fixed_to, fname.description);
        let h = radial_pick(&mut eng, &mut d, p, [5., 0., 15.], [1., 0., 0.], 5., true).unwrap();
        // upper=true, from_end=5 on z in [0, 20] -> z = 15!
        println!("4.5b_joined_cyl_radial:made_sp10\tjoined_top_minus_5=(3.487543,0,15)\t{}", eval(&mut eng, &d, p, h));
        assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::Z, spacing: 8., count: 2 }));
        println!("4.5b_joined_cyl_radial:edit_sp8\tjoined_top_minus_5=(3.487543,0,13)\t{}", eval(&mut eng, &d, p, h));
        assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::Z, spacing: 15., count: 2 }));
        println!("4.5b_joined_cyl_radial:edit_sp15_split\texp=FAIL_SPLIT\t{}", eval(&mut eng, &d, p, h));
    }

    // 4.5c: Already-crossed SIDE face (NOT coplanar-joined, so PickName DOES carry instance 1!).
    // Two 10x10 boxes at spacing=8 along X, rotated 45 deg, pick Centred Hole on copy 1's crossed side face!
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], [0., 0., 45.]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let p = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
        // Copy 1's +X/+Y side face (normal (cos45, sin45, 0)) is crossed by Copy 2!
        // Uncrossed midpoint is (5*cos45, 5*sin45, 5) = (3.535534, 3.535534, 5)
        let s2 = 1. / 2f64.sqrt();
        let n = [s2, s2, 0.];
        let pt = [5. * s2 - 1.5 * s2, 5. * s2 + 1.5 * s2, 5.]; // on exposed portion of copy 1's face
        let m = build(&mut eng, &d, p).unwrap();
        if let Some(f) = m.face_at(pt, n) {
            if let Some(fname) = m.face_name(f as usize) {
                println!("4.5c_already_crossed_side_name\tfaces={:?}\tfixed_to={:?}", fname.faces, fname.fixed_to);
            }
        }
        match centre_pick(&mut eng, &mut d, p, pt, n) {
            Ok(h) => {
                // Solo midpoint carried with copy 1 is (4*s2, 4*s2, 5) = (2.828427, 2.828427, 5)
                println!("4.5c_already_crossed_side:made_sp10\tsolo_hand=({:.6},{:.6},5)\t{}", 4.*s2, 4.*s2, eval(&mut eng, &d, p, h));
                assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }));
                println!("4.5c_already_crossed_side:edit_sp20\tsolo_hand=({:.6},{:.6},5)\t{}", 4.*s2, 4.*s2, eval(&mut eng, &d, p, h));
            }
            Err(e) => println!("4.5c_already_crossed_side\tMAKE_ERR\t{e}"),
        }
    }

    // =========================================================================
    // 4.6 Scale and distance from origin: 2 mm, 2,000 mm, 1 km (1e6 mm), 100 km (1e8 mm)
    // =========================================================================
    println!("## 4.6_scale_and_distance");

    // Flat cap centred Hole on Copy 2: apart -> joined
    for (tag, sz, off) in [
        ("size_2mm", 2.0_f64, 0.0_f64),
        ("size_2000mm", 2000.0_f64, 0.0_f64),
        ("dist_1km", 10.0_f64, 1_000_000.0_f64),
        ("dist_100km", 10.0_f64, 100_000_000.0_f64),
    ] {
        let dia = (sz * 0.2).max(0.4).min(200.0);
        let depth = (sz * 0.2).max(0.4).min(200.0);
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [off, 0., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [sz, sz] }).unwrap();
        let b = d.extrude(s, sz).unwrap();
        let p = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: sz * 2., count: 2 }).unwrap();
        let before_x = off + sz * 2.;
        let after_x = off + sz;
        let hand_z = sz - depth / 2.;
        match centre_pick_d(&mut eng, &mut d, p, [before_x, 0., sz], UP, dia, depth) {
            Ok(h) => {
                println!("4.6_{tag}_cap:before\thand=({before_x:.6},0,{hand_z:.6})\t{}", eval(&mut eng, &d, p, h));
                assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: sz, count: 2 }));
                println!("4.6_{tag}_cap:after\thand=({after_x:.6},0,{hand_z:.6})\t{}", eval(&mut eng, &d, p, h));
            }
            Err(e) => println!("4.6_{tag}_cap\tMAKE_ERR\t{e}"),
        }
    }

    // Cylinder Radial Hole on Copy 2: apart -> joined end-to-end
    for (tag, sz, off) in [
        ("size_2mm", 2.0_f64, 0.0_f64),
        ("size_2000mm", 2000.0_f64, 0.0_f64),
        ("dist_1km", 10.0_f64, 1_000_000.0_f64),
        ("dist_100km", 10.0_f64, 100_000_000.0_f64),
    ] {
        let r = sz / 2.;
        let dia = (sz * 0.2).max(0.4).min(200.0);
        let depth = (sz * 0.3).max(0.6).min(300.0);
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [off, 0., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: r }).unwrap();
        let c = d.extrude(s, sz).unwrap();
        let p = d.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: sz * 2., count: 2 }).unwrap();
        let before_z = sz * 2.5;
        let after_z = sz * 1.5;
        match radial_pick_d(&mut eng, &mut d, p, [off + r, 0., before_z], [1., 0., 0.], sz * 0.5, false, dia, depth) {
            Ok(h) => {
                println!("4.6_{tag}_radial:before\thand_z={before_z:.6}\t{}", eval(&mut eng, &d, p, h));
                assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::Z, spacing: sz, count: 2 }));
                println!("4.6_{tag}_radial:after\thand_z={after_z:.6}\t{}", eval(&mut eng, &d, p, h));
            }
            Err(e) => println!("4.6_{tag}_radial\tMAKE_ERR\t{e}"),
        }
    }
}
