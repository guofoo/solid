//! Follow-up probe for Item 5:
//! 1) Why P1b (20 cyl) and P2b (100 bosses) had face_name=None (check count threshold).
//! 2) Sequential Hole 1 on copy 1 -> Hole 2 on copy 2 (two copies only!).
//! 3) Three picks on three copies (independent roots on P20, plus P16 cyl, plus 4x4=16 bosses) for exact CPU & solo count.
use solid_engine::{FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, P3};
use solid_model::{Axis, Document, ItemId, PatternKind};
use std::{sync::Arc, time::Duration};

const CPU_120: Duration = Duration::from_secs(120);
const CPU_5: Duration = Duration::from_secs(5);
const UP: P3 = [0., 0., 1.];

#[repr(C)]
struct Timespec { tv_sec: i64, tv_nsec: i64 }
extern "C" { fn clock_gettime(clk_id: i32, tp: *mut Timespec) -> i32; }
fn proc_cpu_s() -> f64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { clock_gettime(12, &mut ts); }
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

#[cfg(all())]
fn solo_count() -> u64 { solid_engine::solo_builds_count() }
#[cfg(all())]
fn reset_solo() { solid_engine::reset_solo_builds_count(); }

fn main() {
    let mut setup_eng = MeshEngine::new();

    // 1. Check cylinder join count threshold (2, 4, 8, 12, 16, 20)
    for count in [2u32, 4, 8, 12, 16, 20] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let p = d.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 12., count }).unwrap();
        let h = radial_pick(&mut setup_eng, &mut d, p, [5., 0., (count - 1) as f64 * 12. + 5.], [1., 0., 0.], 5.).unwrap();
        assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::Z, spacing: 10., count }));
        let solid = d.tagged_solid_of(h).unwrap();
        reset_solo();
        let mut eng = MeshEngine::new();
        let t0 = proc_cpu_s();
        let res = eng.build_within(&solid, CPU_120);
        let cpu = proc_cpu_s() - t0;
        let solos = solo_count();
        let st = match res {
            Ok(m) => format!("OK(exact={},vol={:.3})", m.exact, m.volume),
            Err(e) => format!("FAIL({})", e.message.chars().take(65).collect::<String>()),
        };
        println!("cyl_join_N={count}\tcpu={cpu:.4}\tsolos={solos}\t{st}");
    }

    // 2. Check 2D grid boss join count threshold (3x3=9, 4x4=16, 5x5=25, 8x8=64, 10x10=100)
    for n in [3u32, 4, 5, 8, 10] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let px = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 12., count: n }).unwrap();
        let py = d.pattern(px, PatternKind::Linear { axis: Axis::Y, spacing: 12., count: n }).unwrap();
        let h = centre_pick(&mut setup_eng, &mut d, py, [(n - 1) as f64 * 12., (n - 1) as f64 * 12., 10.], UP).unwrap();
        assert!(d.set_pattern(px, PatternKind::Linear { axis: Axis::X, spacing: 10., count: n }));
        assert!(d.set_pattern(py, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: n }));
        let solid = d.tagged_solid_of(h).unwrap();
        reset_solo();
        let mut eng = MeshEngine::new();
        let t0 = proc_cpu_s();
        let res = eng.build_within(&solid, CPU_120);
        let cpu = proc_cpu_s() - t0;
        let solos = solo_count();
        let st = match res {
            Ok(m) => format!("OK(exact={},vol={:.3})", m.exact, m.volume),
            Err(e) => format!("FAIL({})", e.message.chars().take(65).collect::<String>()),
        };
        println!("boss_grid_{n}x{n}={}\tcpu={cpu:.4}\tsolos={solos}\t{st}", n * n);
    }

    // 3. Two copies only: Hole 1 on Copy 1 -> Hole 2 on Copy 2!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let p = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        let h1 = centre_pick(&mut setup_eng, &mut d, p, [0., 0., 10.], UP).unwrap();
        let h2 = centre_pick(&mut setup_eng, &mut d, h1, [20., 0., 10.], UP).unwrap();
        assert!(d.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        let solid = d.tagged_solid_of(h2).unwrap();
        reset_solo();
        let mut eng = MeshEngine::new();
        let t0 = proc_cpu_s();
        let res = eng.build_within(&solid, CPU_120);
        let cpu = proc_cpu_s() - t0;
        let solos = solo_count();
        let st = match res {
            Ok(m) => format!("OK(exact={},vol={:.3})", m.exact, m.volume),
            Err(e) => format!("FAIL({})", e.message),
        };
        println!("two_copies_seq_holes_c1_then_c2\tcpu={cpu:.4}\tsolos={solos}\t{st}");
    }

    // 4. Three independent picks on 3 copies of Pat 20 (built sequentially on ONE shared MeshEngine, as a document with 3 features on 3 copies)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let p = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 12., count: 20 }).unwrap();
        let mut d1 = Document::from_json(&d.to_json()).unwrap();
        let h1 = centre_pick(&mut setup_eng, &mut d1, p, [0., 0., 10.], UP).unwrap();
        let mut d2 = Document::from_json(&d.to_json()).unwrap();
        let h2 = centre_pick(&mut setup_eng, &mut d2, p, [9. * 12., 0., 10.], UP).unwrap();
        let mut d3 = Document::from_json(&d.to_json()).unwrap();
        let h3 = centre_pick(&mut setup_eng, &mut d3, p, [19. * 12., 0., 10.], UP).unwrap();
        for dx in [&mut d1, &mut d2, &mut d3] {
            assert!(dx.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 20 }));
        }
        reset_solo();
        let mut eng = MeshEngine::new();
        let t0 = proc_cpu_s();
        let r1 = eng.build_within(&d1.tagged_solid_of(h1).unwrap(), CPU_120);
        let r2 = eng.build_within(&d2.tagged_solid_of(h2).unwrap(), CPU_120);
        let r3 = eng.build_within(&d3.tagged_solid_of(h3).unwrap(), CPU_120);
        let cpu = proc_cpu_s() - t0;
        let solos = solo_count();
        println!("pat20_3indep_picks_shared_eng\tcpu={cpu:.4}\tsolos={solos}\tok=({},{},{})", r1.is_ok(), r2.is_ok(), r3.is_ok());

        // Also check 5s allowance on 3 picks
        let _ = CPU_5;
    }

    // 5. Repeat of repeat: 3x3=9 boxes + Cut + Hole, and Circ 4 x Lin Z 2 (non-splitting R=12 -> R=12, Z=12->10)
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [12., 0., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let pc = d.pattern(c, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        let pz = d.pattern(pc, PatternKind::Linear { axis: Axis::Z, spacing: 12., count: 4 }).unwrap();
        let a = -std::f64::consts::FRAC_PI_3;
        let n = [a.cos(), a.sin(), 0.];
        let pt = [17. * a.cos(), 17. * a.sin(), 3. * 12. + 5.];
        let h = radial_pick(&mut setup_eng, &mut d, pz, pt, n, 5.).unwrap();
        assert!(d.set_pattern(pz, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 4 }));
        let solid = d.tagged_solid_of(h).unwrap();
        reset_solo();
        let mut eng = MeshEngine::new();
        let t0 = proc_cpu_s();
        let res = eng.build_within(&solid, CPU_120);
        let cpu = proc_cpu_s() - t0;
        let solos = solo_count();
        let st = match res {
            Ok(m) => format!("OK(exact={},vol={:.3})", m.exact, m.volume),
            Err(e) => format!("FAIL({})", e.message.chars().take(65).collect::<String>()),
        };
        println!("P3b_circ6_linZ4_axial_join\tcpu={cpu:.4}\tsolos={solos}\t{st}");
    }
}
