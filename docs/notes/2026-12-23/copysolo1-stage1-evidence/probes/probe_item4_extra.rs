//! Follow-up probe for Item 4: Shell opening Copy 2, Cut on joined cap, repeat of drills debug, 2000mm exact radial.
use solid_engine::{FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, P3};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{sync::Arc, time::Duration};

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
            format!("OK\tdv={dv:.6}\tat=({:.6},{:.6},{:.6})\texact={}", at[0], at[1], at[2], a.exact)
        }
        Err(e) => format!("FAIL\t{}", e.replace('\n', " ")),
    }
}

fn centre_pick_d(eng: &mut MeshEngine, d: &mut Document, body: ItemId, pt: P3, n: P3, dia: f64, depth: f64) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?}"))? as usize;
    let fname = m.face_name(f).ok_or_else(|| "no face_name".to_string())?;
    let (at, name) = m.anchored_hole_entry(fname, FacePick { point: pt, normal: n }).ok_or_else(|| "anchored None".to_string())?;
    let h = d.hole(body, dia, Some(depth), at).ok_or_else(|| "hole None".to_string())?;
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let (at, cname) = HolePlacement::new(&m, id, at, Some(&name)).ok_or_else(|| "HolePlacement None".to_string())?.centred().map_err(|e| e.message)?;
    d.set_hole_pick(h, at);
    d.set_pick_names(h, vec![Some(cname)]);
    Ok(h)
}

fn radial_pick_d(eng: &mut MeshEngine, d: &mut Document, body: ItemId, pt: P3, n: P3, from_end: f64, upper: bool, dia: f64, depth: f64) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?}"))?;
    let mut pick = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: pt, normal: n }).map_err(|e| e.message)?.ok_or_else(|| "cylinder_hole_pick None".to_string())?;
    pick.location.upper = upper;
    pick.location.from_end = from_end;
    let h = d.hole_on_cylinder(body, pick, dia).ok_or_else(|| "hole_on_cylinder None".to_string())?;
    assert!(d.set_hole(h, dia, Some(depth)));
    Ok(h)
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "solo".into());
    let mut eng = MeshEngine::new();
    println!("# item4_extra mode={mode}");

    // 4.1g_valid: Two 10x10x10 boxes joined at spacing=10 (x in [-5, 15]).
    // Shell 1mm opening Copy 2's outermost +X face at (15, 0, 5).
    // Centred Hole (Ø2 x 0.5) on Copy 1's untouched -X face at (-5, 0, 5).
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
        let m = build(&mut eng, &d, pat).unwrap();
        let f = m.face_at([15., 0., 5.], [1., 0., 0.]).unwrap();
        let fname = m.face_name(f as usize).cloned();
        let sh = d.shell(pat, 1., Some(FacePick { point: [15., 0., 5.], normal: [1., 0., 0.] })).unwrap();
        if let Some(fnm) = fname { d.set_pick_names(sh, vec![Some(fnm)]); }
        match centre_pick_d(&mut eng, &mut d, sh, [-5., 0., 5.], [-1., 0., 0.], 2., 0.5) {
            Ok(h) => println!("4.1g_shell_open_copy2_outer_hole_copy1_left\thand=(-4.75,0,5)\t{}", eval(&mut eng, &d, sh, h)),
            Err(e) => println!("4.1g_shell_open_copy2_outer_hole_copy1_left\tMAKE_ERR\t{e}"),
        }
    }

    // 4.1j: Two 10x10x10 boxes joined at spacing=10; Sketch on the JOINED top cap cutting a pocket at x in [-5, -3], z in [8, 10];
    // Centred Hole on Copy 1's -X face at (-5, 0, 4) (trimmed to z in [0, 8], midpoint z=4)!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
        let m = build(&mut eng, &d, pat).unwrap();
        let f = m.face_at([5., 0., 10.], UP).unwrap() as usize;
        let (name, grid, plane) = m.sketch_support(f).unwrap();
        let frame = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let (u, v, _) = frame.axes();
        let c = [u, v].map(|a| (0..3).map(|i| a[i] * ([-4., 0., 10.][i] - frame.position[i])).sum());
        let sk = d.add_sketch(plane);
        d.attach_sketch(sk, pat, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        d.try_sketch_add(sk, Outline::Rect { center: c, size: [4., 12.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, pat, sk, -2.).unwrap().0;
        match centre_pick_d(&mut eng, &mut d, cut, [-5., 0., 4.], [-1., 0., 0.], 2., 2.) {
            Ok(h) => println!("4.1j_cut_on_joined_cap_hole_copy1_left\thand=(-4,0,4)\t{}", eval(&mut eng, &d, cut, h)),
            Err(e) => println!("4.1j_cut_on_joined_cap_hole_copy1_left\tMAKE_ERR\t{e}"),
        }
    }

    // 4.1k: Fillet on the join edge of 4.1c -> Cut sketched on the bevel face -> Hole on Copy 1's untouched side!
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], [0., 0., 45.]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
        let m = build(&mut eng, &d, pat).unwrap();
        let yj = 5. * 2f64.sqrt() - 5.;
        let ei = m.edge_at([5., yj, 5.]).unwrap();
        let en = m.edge_name(ei as usize);
        let ch = d.chamfer(pat, 1.0, vec![[5., yj, 5.]]).unwrap();
        if let Some(en) = en { d.set_pick_names(ch, vec![Some(en)]); }
        let mc = build(&mut eng, &d, ch).unwrap();
        let bevel = (0..mc.face_info.len()).find(|&fi| {
            let f = &mc.face_info[fi];
            f.normal.is_some_and(|n| n[1] > 0.8 && n[2].abs() < 0.1) && (f.middle[0] - 5.).abs() < 1.
        });
        if let Some(bf) = bevel {
            let fp = mc.face_info[bf].middle;
            let fnm = mc.face_info[bf].normal.unwrap();
            let sup = mc.sketch_support(bf);
            if let Some((name, grid, plane)) = sup {
                let frame = mc.resolve_sketch_plane(&name, &grid, plane).unwrap();
                let (u, v, _) = frame.axes();
                let c = [u, v].map(|a| (0..3).map(|i| a[i] * (fp[i] - frame.position[i])).sum());
                let sk = d.add_sketch(plane);
                d.attach_sketch(sk, ch, name, grid, plane, (frame.position, frame.rotation)).unwrap();
                d.try_sketch_add(sk, Outline::Rect { center: c, size: [1., 2.] }).unwrap();
                let cut = d.extrude_on_body(CombineMode::Cut, ch, sk, -1.).unwrap().0;
                let s2h = 5. / 2f64.sqrt();
                let n = [-1. / 2f64.sqrt(), -1. / 2f64.sqrt(), 0.];
                let p = [-s2h, -s2h, 5.];
                match centre_pick_d(&mut eng, &mut d, cut, p, n, 2., 2.) {
                    Ok(h) => println!("4.1k_cut_on_join_chamfer_bevel_hole_side\thand=({:.6},{:.6},5)\t{}", p[0]-n[0], p[1]-n[1], eval(&mut eng, &d, cut, h)),
                    Err(e) => println!("4.1k_cut_on_join_chamfer_bevel_hole_side\tMAKE_ERR\t{e}"),
                }
            } else {
                println!("4.1k_cut_on_join_chamfer_bevel_hole_side\tSETUP_ERR\tno sketch_support on bevel {bf} {fp:?} {fnm:?}");
            }
        } else {
            println!("4.1k_cut_on_join_chamfer_bevel_hole_side\tSETUP_ERR\tno bevel face");
        }
    }

    // 4.2d_debug: Inspect PickName and joined face for 4.2d repeat of drills!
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
        if d.item(hpat).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(hpat, false)); }
        let m10 = build(&mut eng, &d, hpat).unwrap();
        let f10 = m10.face_at([5., 0., 5.], UP).unwrap() as usize;
        println!("4.2d_debug_sp10\tface_name={:?}", m10.face_name(f10));
        assert!(d.set_pattern(hpat, PatternKind::Linear { axis: Axis::X, spacing: 4., count: 2 }));
        let m4 = build(&mut eng, &d, hpat).unwrap();
        let f4 = m4.face_at([-1., 0., 5.], UP).unwrap() as usize;
        println!("4.2d_debug_sp4\tface_name={:?}\traw_none={}", m4.face_name(f4), m4.face_names[f4].is_none());
    }

    // 4.6_2000mm_radial_exact: Ø100 x 2000 mm cylinder (exact=true!), Ø20 x 30 radial hole
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 50. }).unwrap();
        let c = d.extrude(s, 2000.).unwrap();
        let p = d.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 4000., count: 2 }).unwrap();
        match radial_pick_d(&mut eng, &mut d, p, [50., 0., 5000.], [1., 0., 0.], 1000., false, 20., 30.) {
            Ok(h) => {
                println!("4.6_2000mm_radial_exact:before\thand_z=5000\t{}", eval(&mut eng, &d, p, h));
                assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::Z, spacing: 2000., count: 2 }));
                println!("4.6_2000mm_radial_exact:after\thand_z=3000\t{}", eval(&mut eng, &d, p, h));
            }
            Err(e) => println!("4.6_2000mm_radial_exact\tMAKE_ERR\t{e}"),
        }
    }
}
