//! Review DR Read 2 — Item 1 (and Item 9 document saves):
//! Replay the three findings across made, edited, reopened, undone, redone on trial and main.
//! Uses MeshEngine::build_within(120s).
use solid_engine::{FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, P3};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{path::Path, sync::Arc, time::Duration};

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
            let at = [0, 1, 2].map(|i| (a.volume * a.centre[i] - b.volume * b.centre[i]) / dv);
            format!("OK\tdv={dv:.6}\tat=({:.6},{:.6},{:.6})\texact={}", at[0], at[1], at[2], a.exact)
        }
        Err(e) => format!("FAIL\t{}", e.replace('\n', " ")),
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

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    let fdir = Path::new("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr/r2/files");
    std::fs::create_dir_all(fdir).unwrap();
    let mut eng = MeshEngine::new();
    println!("# r2_item1 mode={mode}");

    // Finding 1: 3C_cancel_joined_c2
    {
        let deg = (2.0_f64).atan2(8.0).to_degrees();
        let rot = [0., deg, 0.];
        let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
        let (u, _v, w) = sf.axes();
        let to_world = |lx: f64, ly: f64, lz: f64| -> P3 { [lx * u[0] + lz * w[0], ly, lx * u[2] + lz * w[2]] };
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let py = d.pattern(seed, PatternKind::Linear { axis: Axis::Y, spacing: 15., count: 2 }).unwrap();
        let px = d.pattern(py, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 }).unwrap();
        let cs = d.add_sketch_placed(Plane::Xy, to_world(0., 0., 5.), rot).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [-4.5, 10.], size: [3., 40.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, px, cs, 10.).unwrap().0;
        let h = centre_pick(&mut eng, &mut d, cut, to_world(1., 15., 10.), w).unwrap();
        println!("F1_made\t{}", eval(&mut eng, &d, cut, h));
        assert!(d.set_pattern(py, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 2 }));
        assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 68f64.sqrt(), count: 2 }));
        println!("F1_edited\t{}", eval(&mut eng, &d, cut, h));
        let json = d.to_json();
        std::fs::write(fdir.join(format!("finding1-{mode}.solid.unchecked")), &json).unwrap();
        let re = Document::from_json(&json).unwrap();
        assert_eq!(re.to_json(), json);
        println!("F1_reopened\t{}", eval(&mut eng, &re, cut, h));
        assert!(d.undo());
        assert!(d.undo());
        println!("F1_undone\t{}", eval(&mut eng, &d, cut, h));
        assert!(d.redo());
        assert!(d.redo());
        println!("F1_redone\t{}", eval(&mut eng, &d, cut, h));
    }

    // Finding 2: 3D_mir_copy_uf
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
        let h = radial_pick(&mut eng, &mut d, cut, [-5., 0., 15.], [-1., 0., 0.], 5., false).unwrap();
        println!("F2_made\t{}", eval(&mut eng, &d, cut, h));
        assert!(d.set_mirror(mir, Plane3::Xy, 10., true));
        assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
        println!("F2_edited\t{}", eval(&mut eng, &d, cut, h));
        let json = d.to_json();
        std::fs::write(fdir.join(format!("finding2-{mode}.solid.unchecked")), &json).unwrap();
        let re = Document::from_json(&json).unwrap();
        assert_eq!(re.to_json(), json);
        println!("F2_reopened\t{}", eval(&mut eng, &re, cut, h));
        assert!(d.undo());
        assert!(d.undo());
        println!("F2_undone\t{}", eval(&mut eng, &d, cut, h));
        assert!(d.redo());
        assert!(d.redo());
        println!("F2_redone\t{}", eval(&mut eng, &d, cut, h));
    }

    // Finding 3: four cells (h=10 gap=1e-8, h=10 gap=1e-10, h=100 gap=5e-8, h=1000 gap=5e-7)
    for &(tag, h_cyl, gap, from) in &[
        ("F3_h10_1e-8", 10.0_f64, 1e-8_f64, 3.0_f64),
        ("F3_h10_1e-10", 10.0, 1e-10, 3.0),
        ("F3_h100_5e-8", 100.0, 5e-8, 6.0),
        ("F3_h1000_5e-7", 1000.0, 5e-7, 6.0),
    ] {
        let r = 10. + gap;
        let mut d = Document::new();
        let p = plate(&mut d, 80.);
        let s = d.add_sketch_placed(Plane::Xy, [r, 0., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude_on_body(CombineMode::Union, p, s, h_cyl).unwrap().0;
        let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        if d.item(pat).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(pat, false)); }
        let z_pick = 4. + from;
        let h = match radial_pick(&mut eng, &mut d, pat, [r + 5., 0., z_pick], [1., 0., 0.], from, false) {
            Ok(h) => h,
            Err(e) => {
                println!("{tag}_made\tMAKE_ERR\t{e}");
                continue;
            }
        };
        println!("{tag}_made\t{}", eval(&mut eng, &d, pat, h));
        if tag == "F3_h10_1e-8" {
            std::fs::write(fdir.join(format!("finding3-{mode}.solid.unchecked")), d.to_json()).unwrap();
        }
        // Edit radius slightly wider (+1 mm) and back to test edit/reopen/undo/redo
        d.set_position(s, [r + 1.0, 0., 0.]);
        println!("{tag}_edited(+1)\t{}", eval(&mut eng, &d, pat, h));
        d.set_position(s, [r, 0., 0.]);
        println!("{tag}_edited(back)\t{}", eval(&mut eng, &d, pat, h));
        let json = d.to_json();
        let re = Document::from_json(&json).unwrap();
        assert_eq!(re.to_json(), json);
        println!("{tag}_reopened\t{}", eval(&mut eng, &re, pat, h));
        assert!(d.undo());
        println!("{tag}_undone\t{}", eval(&mut eng, &d, pat, h));
        assert!(d.redo());
        println!("{tag}_redone\t{}", eval(&mut eng, &d, pat, h));
    }
}
