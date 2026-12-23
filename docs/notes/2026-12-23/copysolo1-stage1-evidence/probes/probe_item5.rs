//! Item 5 probe: CPU cost (CLOCK_PROCESS_CPUTIME_ID, never wall clock) on five large parts.
//! Measures cold build CPU, solo builds count, and 5s/120s allowance pass/fail.
use solid_engine::{FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, P3};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{sync::Arc, time::Duration};

const CPU_120: Duration = Duration::from_secs(120);
const CPU_5: Duration = Duration::from_secs(5);
const UP: P3 = [0., 0., 1.];

#[repr(C)]
struct Timespec {
    tv_sec: i64,
    tv_nsec: i64,
}
extern "C" {
    fn clock_gettime(clk_id: i32, tp: *mut Timespec) -> i32;
}
fn proc_cpu_s() -> f64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { clock_gettime(12, &mut ts); } // CLOCK_PROCESS_CPUTIME_ID on macOS
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}

fn build(eng: &mut MeshEngine, d: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    let s = d.tagged_solid_of(id).ok_or_else(|| format!("no solid {id}"))?;
    eng.build_within(&s, CPU_120).map_err(|e| e.message)
}

fn centre_pick(eng: &mut MeshEngine, d: &mut Document, body: ItemId, pt: P3, n: P3) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?}"))? as usize;
    let fname = m.face_name(f).ok_or_else(|| "no face_name".to_string())?;
    let (at, name) = m.anchored_hole_entry(fname, FacePick { point: pt, normal: n }).ok_or_else(|| "anchored None".to_string())?;
    let h = d.hole(body, 2., Some(2.), at).ok_or_else(|| "hole None".to_string())?;
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let (at, cname) = HolePlacement::new(&m, id, at, Some(&name)).ok_or_else(|| "HolePlacement None".to_string())?.centred().map_err(|e| e.message)?;
    d.set_hole_pick(h, at);
    d.set_pick_names(h, vec![Some(cname)]);
    Ok(h)
}

fn radial_pick(eng: &mut MeshEngine, d: &mut Document, body: ItemId, pt: P3, n: P3, from_end: f64) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?}"))?;
    let mut pick = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: pt, normal: n }).map_err(|e| e.message)?.ok_or_else(|| "cylinder_hole_pick None".to_string())?;
    pick.location.upper = false;
    pick.location.from_end = from_end;
    let h = d.hole_on_cylinder(body, pick, 2.).ok_or_else(|| "hole_on_cylinder None".to_string())?;
    assert!(d.set_hole(h, 2., Some(3.)));
    Ok(h)
}

#[cfg(feature = "has_solo_counter")]
fn solo_count() -> u64 { solid_engine::solo_builds_count() }
#[cfg(not(feature = "has_solo_counter"))]
fn solo_count() -> u64 { 0 }

#[cfg(feature = "has_solo_counter")]
fn reset_solo() { solid_engine::reset_solo_builds_count(); }
#[cfg(not(feature = "has_solo_counter"))]
fn reset_solo() {}

fn measure_cold(label: &str, d: &Document, root: ItemId) {
    let solid = d.tagged_solid_of(root).unwrap();
    // Cold build with 120s allowance
    reset_solo();
    let mut eng = MeshEngine::new();
    let t0 = proc_cpu_s();
    let res120 = eng.build_within(&solid, CPU_120);
    let cpu120 = proc_cpu_s() - t0;
    let solos120 = solo_count();
    let st120 = match &res120 {
        Ok(m) => format!("OK(exact={},vol={:.3})", m.exact, m.volume),
        Err(e) => format!("FAIL({})", e.message.replace('\n', " ").chars().take(60).collect::<String>()),
    };

    // Cold build with 5s first allowance
    reset_solo();
    let mut eng5 = MeshEngine::new();
    let t1 = proc_cpu_s();
    let res5 = eng5.build_within(&solid, CPU_5);
    let cpu5 = proc_cpu_s() - t1;
    let solos5 = solo_count();
    let st5 = match &res5 {
        Ok(m) => format!("OK(exact={})", m.exact),
        Err(e) => format!("FAIL({})", e.message.replace('\n', " ").chars().take(60).collect::<String>()),
    };

    println!("{label}\tcpu120={cpu120:.4}\tsolos={solos120}\t120s={st120}\tcpu5={cpu5:.4}\tsolos5={solos5}\t5s={st5}");
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "solo".into());
    println!("# item5 mode={mode}");
    let mut setup_eng = MeshEngine::new();

    // Part 1a: Pattern of 20 bosses joining along X (spacing 12 -> 10), Centred Hole on copy 20
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let p = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 12., count: 20 }).unwrap();
        let h = centre_pick(&mut setup_eng, &mut d, p, [19. * 12., 0., 10.], UP).unwrap();
        measure_cold("P1a_pat20_boss_apart", &d, h);
        assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 20 }));
        measure_cold("P1a_pat20_boss_joined", &d, h);
    }

    // Part 1b: Pattern of 20 cylinders joining end-to-end along Z (spacing 12 -> 10), Radial Hole on copy 20
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let p = d.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 12., count: 20 }).unwrap();
        let h = radial_pick(&mut setup_eng, &mut d, p, [5., 0., 19. * 12. + 5.], [1., 0., 0.], 5.).unwrap();
        measure_cold("P1b_pat20_cyl_apart", &d, h);
        assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 20 }));
        measure_cold("P1b_pat20_cyl_joined", &d, h);
    }

    // Part 2a: Single Pattern of 100 bosses (exceeds EXACT_GROUP_LIMIT=32!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let p = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 100 }).unwrap();
        measure_cold("P2a_pat100_single_node", &d, p);
    }

    // Part 2b: 10x10 Pattern of Pattern = 100 EXACT copies joining (spacing 12 -> 10), Centred Hole on copy (10, 10)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let px = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 12., count: 10 }).unwrap();
        let py = d.pattern(px, PatternKind::Linear { axis: Axis::Y, spacing: 12., count: 10 }).unwrap();
        let h = centre_pick(&mut setup_eng, &mut d, py, [9. * 12., 9. * 12., 10.], UP).unwrap();
        measure_cold("P2b_pat10x10_100_apart", &d, h);
        assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 10 }));
        assert!(d.set_pattern(py, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 10 }));
        measure_cold("P2b_pat10x10_100_joined", &d, h);
    }

    // Part 3: Repeat of a repeat (Circular 6 x Linear Z 4 = 24 cylinders joining radially and axially, Radial Hole on (6, 4))
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [12., 0., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let pc = d.pattern(c, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        let pz = d.pattern(pc, PatternKind::Linear { axis: Axis::Z, spacing: 12., count: 4 }).unwrap();
        // Copy 6 of circular is at -60 deg -> (6, -10.392305); outward normal (0.5, -0.866025)
        let a = -std::f64::consts::FRAC_PI_3;
        let n = [a.cos(), a.sin(), 0.];
        let pt = [17. * a.cos(), 17. * a.sin(), 3. * 12. + 5.];
        let h = radial_pick(&mut setup_eng, &mut d, pz, pt, n, 5.).unwrap();
        measure_cold("P3_circ6_linZ4_apart", &d, h);
        d.set_position(s, [9., 0., 0.]); // 9 apart < 10 -> cylinders overlap around circle
        assert!(d.set_pattern(pz, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 4 }));
        measure_cold("P3_circ6_linZ4_joined", &d, h);
    }

    // Part 4: Three picks on three copies (Pattern of 20 joining bosses, 3 Centred Holes on copy 1, copy 10, copy 20)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let p = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 12., count: 20 }).unwrap();
        let h1 = centre_pick(&mut setup_eng, &mut d, p, [0., 0., 10.], UP).unwrap();
        let h2 = centre_pick(&mut setup_eng, &mut d, h1, [9. * 12., 0., 10.], UP).unwrap();
        let h3 = centre_pick(&mut setup_eng, &mut d, h2, [19. * 12., 0., 10.], UP).unwrap();
        measure_cold("P4_pat20_3picks_apart", &d, h3);
        assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 20 }));
        measure_cold("P4_pat20_3picks_joined", &d, h3);
    }

    // Part 5: Heavy part with later Cut + 3 Radial Holes on 3 copies (20 joining cylinders + later Cut + 3 Radial Holes on copies 1, 10, 20)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let p = d.pattern(c, PatternKind::Linear { axis: Axis::X, spacing: 12., count: 20 }).unwrap();
        let cs = d.add_sketch_placed(Plane::Xy, [0., 0., -1.], [0.; 3]).unwrap();
        d.try_sketch_add(cs, Outline::Rect { center: [110., 0.], size: [260., 12.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, p, cs, 3.).unwrap().0;
        // Holes facing -Y on copies 1, 10, 20 (outward normal (0, -1, 0), z = 7)
        let h1 = radial_pick(&mut setup_eng, &mut d, cut, [0., -5., 7.], [0., -1., 0.], 5.).unwrap();
        let h2 = radial_pick(&mut setup_eng, &mut d, h1, [9. * 12., -5., 7.], [0., -1., 0.], 5.).unwrap();
        let h3 = radial_pick(&mut setup_eng, &mut d, h2, [19. * 12., -5., 7.], [0., -1., 0.], 5.).unwrap();
        measure_cold("P5_pat20_cyl_cut_3radial_apart", &d, h3);
        assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 9., count: 20 }));
        measure_cold("P5_pat20_cyl_cut_3radial_joined", &d, h3);
    }
}
