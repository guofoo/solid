//! Review DW independent probes for Items 6 (nothing is lost), 7 (from-triangles route),
//! and 9 (CPU cost on five large parts of our own).
use solid_engine::{shown_step, BuildError, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Segment, Solid};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Shape, ShapeKind};
use std::collections::BTreeSet;
use std::f64::consts::{PI, SQRT_2};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const OUT_DIR: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/tables";
const PARTS_LIST: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/notes/chamferweld2-evidence/parts3.tsv";

fn tag() -> String {
    std::env::var("DW_TAG").unwrap_or_else(|_| "trial".to_string())
}

fn built(solid: &Solid) -> Result<Arc<Mesh>, BuildError> {
    MeshEngine::new().build_within(solid, Duration::from_secs(120))
}

// Measure CPU time of the current thread (macOS mach_thread_info / getrusage RUSAGE_SELF or clock_gettime CLOCK_THREAD_CPUTIME_ID).
// Note: clock_gettime(CLOCK_THREAD_CPUTIME_ID) is POSIX and available on macOS via libc!
// Avoid external crate dependency: use raw extern "C" clock_gettime for macOS (CLOCK_THREAD_CPUTIME_ID = 16 on macOS).
#[repr(C)]
struct Timespec {
    tv_sec: i64,
    tv_nsec: i64,
}
extern "C" {
    fn clock_gettime(clk_id: i32, tp: *mut Timespec) -> i32;
}
fn thread_cpu_secs() -> f64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    // macOS CLOCK_THREAD_CPUTIME_ID = 16; CLOCK_PROCESS_CPUTIME_ID = 12
    // Wait: MeshEngine spawns a worker thread for exact builds! So thread CPU time of the test thread would miss the worker thread!
    // Process CPU time (CLOCK_PROCESS_CPUTIME_ID = 12) captures BOTH the test thread and the exact worker thread when run with --test-threads=1!
    unsafe {
        let rc = clock_gettime(12, &mut ts);
        assert_eq!(rc, 0, "clock_gettime(CLOCK_PROCESS_CPUTIME_ID) failed");
    }
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}

fn add_poly_extrude(d: &mut Document, plane: Plane, pts: &[[f64; 2]], h: f64) -> ItemId {
    let sk = d.add_sketch(plane);
    let mut segs: Vec<Segment> = pts[1..].iter().map(|&to| Segment::Line { to }).collect();
    segs.push(Segment::Line { to: pts[0] });
    d.sketch_add(sk, Outline::Path { start: pts[0], segments: segs }).unwrap();
    d.extrude(sk, h).unwrap()
}

fn chamfer_at(d: &mut Document, body: ItemId, size: f64, picks: &[[f64; 3]]) -> ItemId {
    let ch = d.chamfer(body, size, picks.to_vec()).unwrap();
    if let Ok(m) = built(&d.tagged_solid_of(body).unwrap()) {
        let mut names = Vec::new();
        let mut all_ok = true;
        for &p in picks {
            if let Some(ix) = m.edge_at(p) {
                names.push(m.edge_name_at(ix as usize, p));
            } else {
                all_ok = false;
            }
        }
        if all_ok {
            d.set_pick_names(ch, names);
        }
    }
    ch
}

fn write_mesh_row(f: &mut File, name: &str, res: &Result<Arc<Mesh>, BuildError>) {
    match res {
        Err(e) => {
            let msg = e.to_string().replace(['\t', '\n'], " ");
            writeln!(f, "{name}\trefused\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t{msg}").unwrap();
        }
        Ok(m) => {
            let route = if m.exact { "exact" } else { "about" };
            let v = m.shown_volume(0.0);
            let a = m.shown_area(0.0);
            let (c, dc) = m.shown_centre(0.0);
            let reason = m
                .approximation_reason()
                .map(|r| r.replace(['\t', '\n'], " "))
                .unwrap_or_else(|| "-".to_string());
            writeln!(
                f,
                "{name}\t{route}\t{:.15}\t{:.15}\t{:.15e}\t{}\t{:.15}\t{:.15}\t{:.15e}\t{}\t{:.15}\t{:.15}\t{:.15}\t{:.15e}\t{reason}",
                v.value,
                v.shown(),
                v.error,
                shown_step(v.error),
                a.value,
                a.shown(),
                a.error,
                shown_step(a.error),
                c[0],
                c[1],
                c[2],
                dc,
            )
            .unwrap();
        }
    }
}

// ============================================================================
// ITEM 6a: 48 ordinary Chamfers far from any contact
// ============================================================================
#[test]
fn item6_ordinary_chamfers() {
    fs::create_dir_all(OUT_DIR).unwrap();
    let mut f = File::create(PathBuf::from(OUT_DIR).join(format!("{}-item6-ordinary.tsv", tag()))).unwrap();
    writeln!(
        f,
        "case\troute\tv_raw\tv_shown\tv_err\tv_step\ta_raw\ta_shown\ta_err\ta_step\tcx\tcy\tcz\tc_err\treason"
    )
    .unwrap();

    let mut count = 0usize;

    // 1. Boxes (8): various sizes & positions, far from any contact
    for (i, &(w, h, dep, s)) in [
        (20., 12., 16., 1.0),
        (30., 20., 10., 2.5),
        (50., 50., 50., 4.0),
        (100., 25., 40., 3.0),
        (8., 8., 8., 0.75),
        (200., 80., 60., 5.0),
        (15., 35., 18., 1.25),
        (40., 14., 22., 1.8),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: w, height: h, depth: dep });
        let ch = chamfer_at(&mut d, b, s, &[[0.0, h / 2.0, dep / 2.0]]);
        let res = built(&d.tagged_solid_of(ch).unwrap());
        write_mesh_row(&mut f, &format!("box_{i}"), &res);
        count += 1;
    }

    // 2. Steps (8): L-shaped / stepped blocks chamfered on outer and inner edges
    for (i, &(s, pick)) in [
        (1.0, [15., 0., 0.]),
        (1.5, [15., 0., 20.]),
        (1.2, [0., 6., 0.]),
        (1.8, [30., 3., 0.]),
        (1.0, [15., 6., 10.]),
        (2.0, [0., 0., 10.]),
        (1.5, [30., 0., 10.]),
        (1.0, [15., 6., 20.]),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let ex = add_poly_extrude(
            &mut d,
            Plane::Xy,
            &[[0., 0.], [30., 0.], [30., 6.], [15., 6.], [15., 12.], [0., 12.]],
            20.0,
        );
        let ch = chamfer_at(&mut d, ex, s, &[pick]);
        let res = built(&d.tagged_solid_of(ch).unwrap());
        write_mesh_row(&mut f, &format!("step_{i}"), &res);
        count += 1;
    }

    // 3. Cylinders & cones rims (8)
    for (i, &(r, h, s, top)) in [
        (10., 20., 1.0, true),
        (15., 30., 2.5, false),
        (6., 12., 0.8, true),
        (25., 40., 3.0, true),
        (12., 18., 1.5, false),
        (8., 24., 1.2, true),
        (30., 15., 2.0, true),
        (5., 10., 0.5, false),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let c = d.add(ShapeKind::Cylinder);
        d.set_shape(c, Shape::Cylinder { radius: r, height: h });
        let y = if top { h / 2.0 } else { -h / 2.0 };
        let ch = chamfer_at(&mut d, c, s, &[[r, y, 0.0]]);
        let res = built(&d.tagged_solid_of(ch).unwrap());
        write_mesh_row(&mut f, &format!("cyl_{i}"), &res);
        count += 1;
    }

    // 4. Loft faces (6)
    for (i, &(dx, dy, s)) in [
        (0., 0., 1.0),
        (4., 0., 1.2),
        (0., 3., 1.5),
        (3., 3., 1.0),
        (-2., 2., 0.8),
        (5., 2., 1.4),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let s0 = d.add_sketch(Plane::Xy);
        d.sketch_add(s0, Outline::Rect { center: [10., 7.], size: [20., 14.] }).unwrap();
        let s1 = d.add_sketch(Plane::Xy);
        d.set_position(s1, [dx, dy, 18.]);
        d.sketch_add(s1, Outline::Rect { center: [10., 7.], size: [16., 10.] }).unwrap();
        let lf = d.loft(&[s0, s1]).unwrap();
        let ch = chamfer_at(&mut d, lf, s, &[[10.0, 0.0, 0.0]]);
        let res = built(&d.tagged_solid_of(ch).unwrap());
        write_mesh_row(&mut f, &format!("loft_{i}"), &res);
        count += 1;
    }

    // 5. After Shell (6)
    for (i, &(w, h, dep, wall, s)) in [
        (30., 20., 20., 2.0, 0.8),
        (40., 24., 24., 3.0, 1.0),
        (25., 16., 18., 2.5, 0.6),
        (50., 30., 20., 4.0, 1.5),
        (36., 18., 22., 2.0, 0.5),
        (28., 22., 28., 3.0, 1.2),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: w, height: h, depth: dep });
        let sh = d
            .shell(
                b,
                wall,
                Some(FacePick {
                    point: [0.0, h / 2.0, 0.0],
                    normal: [0.0, 1.0, 0.0],
                }),
            )
            .unwrap();
        let ch = chamfer_at(&mut d, sh, s, &[[0.0, -h / 2.0, dep / 2.0]]);
        let res = built(&d.tagged_solid_of(ch).unwrap());
        write_mesh_row(&mut f, &format!("after_shell_{i}"), &res);
        count += 1;
    }

    // 6. After Pattern (6)
    for (i, &(cnt, sp, s)) in [
        (2, 30., 1.0),
        (3, 25., 1.5),
        (2, 20., 1.2),
        (4, 22., 0.8),
        (2, 16., 1.0), // touching!
        (3, 28., 2.0),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 16., height: 12., depth: 14. });
        d.set_position(b, [0., 0., 0.]);
        let pat = d
            .pattern(
                b,
                PatternKind::Linear {
                    axis: Axis::X,
                    spacing: sp,
                    count: cnt,
                },
            )
            .unwrap();
        d.set_whole_body(pat, true);
        let ch = chamfer_at(&mut d, pat, s, &[[0.0, 6.0, 7.0]]);
        let res = built(&d.tagged_solid_of(ch).unwrap());
        write_mesh_row(&mut f, &format!("after_pat_{i}"), &res);
        count += 1;
    }

    // 7. Two edges (4)
    for (i, &(s, p1, p2)) in [
        (1.0, [0., 6., 7.], [0., -6., 7.]),
        (1.5, [0., 6., 7.], [8., 6., 0.]),
        (2.0, [0., 6., 7.], [0., 6., -7.]),
        (1.2, [8., 0., 7.], [-8., 0., 7.]),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 16., height: 12., depth: 14. });
        d.set_position(b, [0., 0., 0.]);
        let ch = chamfer_at(&mut d, b, s, &[p1, p2]);
        let res = built(&d.tagged_solid_of(ch).unwrap());
        write_mesh_row(&mut f, &format!("two_edges_{i}"), &res);
        count += 1;
    }

    // 8. Tangent chains (4): stadium / rounded rectangle profiles chamfered along bottom rim
    for (i, &(r, l, s)) in [(4., 20., 0.8), (6., 30., 1.5), (5., 18., 1.0), (8., 24., 2.0)]
        .iter()
        .enumerate()
    {
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        d.sketch_add(
            sk,
            Outline::Path {
                start: [0., 0.],
                segments: vec![
                    Segment::Line { to: [l, 0.] },
                    Segment::Arc { through: [l + r, r], to: [l, 2. * r] },
                    Segment::Line { to: [0., 2. * r] },
                    Segment::Arc { through: [-r, r], to: [0., 0.] },
                ],
            },
        )
        .unwrap();
        let ex = d.extrude(sk, 16.0).unwrap();
        let ch = chamfer_at(&mut d, ex, s, &[[l / 2.0, 0.0, 0.0]]);
        let res = built(&d.tagged_solid_of(ch).unwrap());
        write_mesh_row(&mut f, &format!("chain_{i}"), &res);
        count += 1;
    }

    eprintln!("[item6_ordinary] tag={} count={count}", tag());
    assert!(count >= 40);
}

// ============================================================================
// ITEM 6b: All tracked parts with a Chamfer from parts3.tsv
// ============================================================================
#[test]
fn item6_tracked_parts() {
    fs::create_dir_all(OUT_DIR).unwrap();
    let mut f = File::create(PathBuf::from(OUT_DIR).join(format!("{}-item6-tracked.tsv", tag()))).unwrap();
    writeln!(
        f,
        "part_and_root\troute\tv_raw\tv_shown\tv_err\tv_step\ta_raw\ta_shown\ta_err\ta_step\tcx\tcy\tcz\tc_err\treason"
    )
    .unwrap();

    let file = File::open(PARTS_LIST).unwrap();
    let mut entries = BTreeSet::new();
    for line in BufReader::new(file).lines().skip(1) {
        let line = line.unwrap();
        if let Some(first) = line.split('\t').next() {
            if !first.is_empty() {
                entries.insert(first.to_string());
            }
        }
    }

    let entries_vec: Vec<String> = entries.into_iter().collect();
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")); // crates/model
    let repo_root = manifest_dir.parent().unwrap().parent().unwrap().to_path_buf();

    // Run on at most 4 worker threads (decision N-568)
    let next_idx = std::sync::atomic::AtomicUsize::new(0);
    let results_mutex = std::sync::Mutex::new(vec![String::new(); entries_vec.len()]);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| {
                for _ in 0..entries_vec.len() {
                    let i = next_idx.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= entries_vec.len() {
                        break;
                    }
                    let entry = &entries_vec[i];
                    let Some((rel_path, id_str)) = entry.rsplit_once(" #") else { continue };
                    let item_id: u64 = id_str.parse().unwrap();
                    let full_path = repo_root.join(rel_path);
                    let line = if !full_path.exists() {
                        format!("{entry}\tmissing\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\tnot_found")
                    } else {
                        let doc = Document::open(&full_path).unwrap();
                        let solid = doc.tagged_solid_of(item_id).unwrap();
                        match built(&solid) {
                            Err(e) => {
                                let msg = e.to_string().replace(['\t', '\n'], " ");
                                format!("{entry}\trefused\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t{msg}")
                            }
                            Ok(m) => {
                                let route = if m.exact { "exact" } else { "about" };
                                let v = m.shown_volume(0.0);
                                let a = m.shown_area(0.0);
                                let (c, dc) = m.shown_centre(0.0);
                                let reason = m
                                    .approximation_reason()
                                    .map(|r| r.replace(['\t', '\n'], " "))
                                    .unwrap_or_else(|| "-".to_string());
                                format!(
                                    "{entry}\t{route}\t{:.15}\t{:.15}\t{:.15e}\t{}\t{:.15}\t{:.15}\t{:.15e}\t{}\t{:.15}\t{:.15}\t{:.15}\t{:.15e}\t{reason}",
                                    v.value,
                                    v.shown(),
                                    v.error,
                                    shown_step(v.error),
                                    a.value,
                                    a.shown(),
                                    a.error,
                                    shown_step(a.error),
                                    c[0],
                                    c[1],
                                    c[2],
                                    dc,
                                )
                            }
                        }
                    };
                    results_mutex.lock().unwrap()[i] = line;
                }
            });
        }
    });
    let lines = results_mutex.into_inner().unwrap();
    let mut count = 0usize;
    let mut missing = 0usize;
    for l in lines {
        if !l.is_empty() {
            writeln!(f, "{l}").unwrap();
            if l.contains("\tmissing\t") {
                missing += 1;
            } else {
                count += 1;
            }
        }
    }
    eprintln!("[item6_tracked] tag={} count={count} missing={missing}", tag());
}

// ============================================================================
// ITEM 7: The from-triangles route (chamfer_as_before) & area price
// ============================================================================
#[test]
fn item7_from_triangles() {
    fs::create_dir_all(OUT_DIR).unwrap();
    let mut f = File::create(PathBuf::from(OUT_DIR).join(format!("{}-item7-triangles.tsv", tag()))).unwrap();
    writeln!(
        f,
        "case\tangle\tsize\troute\tv_raw\tv_err\tv_hand\tv_ok\ta_raw\ta_err\ta_step\ta_hand\ta_miss\ta_ok\treason"
    )
    .unwrap();

    let mut record = |name: &str, ang: f64, s: f64, solid: &Solid, hv: f64, ha: f64| {
        match built(solid) {
            Err(e) => {
                let msg = e.to_string().replace(['\t', '\n'], " ");
                writeln!(f, "{name}\t{ang}\t{s}\trefused\t-\t-\t{hv:.9}\t-\t-\t-\t-\t{ha:.9}\t-\t-\t{msg}").unwrap();
            }
            Ok(m) => {
                let route = if m.exact { "exact" } else { "about" };
                let v = m.shown_volume(0.0);
                let a = m.shown_area(0.0);
                let v_ok = (v.value - hv).abs() <= v.error;
                let a_miss = (a.value - ha).abs();
                let a_ok = a_miss <= a.error;
                let reason = m
                    .approximation_reason()
                    .map(|r| r.replace(['\t', '\n'], " "))
                    .unwrap_or_else(|| "-".to_string());
                writeln!(
                    f,
                    "{name}\t{ang}\t{s}\t{route}\t{:.9}\t{:.9e}\t{hv:.9}\t{v_ok}\t{:.9}\t{:.9e}\t{}\t{ha:.9}\t{a_miss:.9e}\t{a_ok}\t{reason}",
                    v.value,
                    v.error,
                    a.value,
                    a.error,
                    shown_step(a.error),
                )
                .unwrap();
            }
        }
    };

    // 1. ang150 near w=2.0 (known chamfer_as_before at 1.99995), plus sweep angles 45°, 60°, 120°, 135°, 150°, 160°
    //    at w - 5e-5, w - 3e-5, w - 1e-5, and far-from-band sizes (0.5, 1.0) on prisms AND on varying-angle lofts/slanted faces!
    for &deg in &[45.0_f64, 60.0, 120.0, 135.0, 150.0, 160.0] {
        let h = 45.0;
        let l = 28.0;
        let w = 2.0;
        let top_x = if deg < 90.0 { 10.0 } else { 22.0 };
        let top_y = 14.0;
        let b = (180.0 - deg).to_radians();
        let p1 = [l + w * b.cos(), w * b.sin()];
        let pts = vec![[0., 0.], [l, 0.], p1, [top_x, top_y], [0., top_y]];
        for &s in &[1.99995, 1.99997, 1.99999, 1.5] {
            let ps = [l + s * b.cos(), s * b.sin()];
            let mut sec_pts = vec![[0., 0.], [l - s, 0.], ps];
            if (w - s).abs() > 1e-13 {
                sec_pts.push(p1);
            }
            sec_pts.push([top_x, top_y]);
            sec_pts.push([0., top_y]);
            // Exact prism volume & area
            let mut area = 0.0;
            let mut perim = 0.0;
            for i in 0..sec_pts.len() {
                let [x0, y0] = sec_pts[i];
                let [x1, y1] = sec_pts[(i + 1) % sec_pts.len()];
                area += 0.5 * (x0 * y1 - x1 * y0);
                perim += (x1 - x0).hypot(y1 - y0);
            }
            let hv = area * h;
            let ha = 2.0 * area + perim * h;

            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &pts, h);
            let ch = chamfer_at(&mut d, ex, s, &[[l, 0.0, 0.5 * h]]);
            record(&format!("prism_{deg:.0}_s{s}"), deg, s, &d.tagged_solid_of(ch).unwrap(), hv, ha);
        }
    }

    // 2. Exact Loft of two rectangles (leaning walls) + lateral Fillet (r=2.0) + near-fit Chamfer on bottom rim ->
    //    hits Link 3 (`chamfer_as_before`, "built as before") OUTSIDE the weld band!
    //    Vary wall lean across obtuse and acute angles!
    for &(label, w0, d0, w1, d1, h_l, s) in &[
        ("loft_fillet_obtuse_105", 16.0_f64, 10.0_f64, 30.0_f64, 24.0_f64, 30.0_f64, 1.999_f64),
        ("loft_fillet_obtuse_115", 16.0, 10.0, 44.0, 38.0, 30.0, 1.999),
        ("loft_fillet_obtuse_125", 16.0, 10.0, 58.0, 52.0, 30.0, 1.999),
        ("loft_fillet_acute_75", 30.0, 24.0, 16.0, 10.0, 30.0, 1.999),
        ("loft_fillet_acute_65", 44.0, 38.0, 16.0, 10.0, 30.0, 1.999),
        ("loft_fillet_obtuse_far", 16.0, 10.0, 50.0, 44.0, 30.0, 1.995),
    ] {
        let mut d = Document::new();
        let s0 = d.add_sketch(Plane::Xy);
        d.sketch_add(s0, Outline::Rect { center: [0., 0.], size: [w0, d0] }).unwrap();
        let s1 = d.add_sketch(Plane::Xy);
        d.set_position(s1, [0., 0., h_l]);
        d.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [w1, d1] }).unwrap();
        let lf = d.loft(&[s0, s1]).unwrap();
        // Fillet lateral edge from (w0/2, d0/2, 0) to (w1/2, d1/2, h_l) at midpoint
        let lat_mid = [0.25 * (w0 + w1), 0.25 * (d0 + d1), 0.5 * h_l];
        let fil = d.fillet(lf, 2.0, vec![lat_mid]).unwrap();
        // Chamfer bottom edge (w0/2, 0, 0) (runs around the tangent arc of the lateral fillet!)
        let ch = chamfer_at(&mut d, fil, s, &[[0.5 * w0, 0.0, 0.0]]);
        let slope = (0.5 * (w1 - w0)) / h_l;
        let ang_deg = 90.0 + slope.atan().to_degrees();
        // Compute reference hand volume/area by comparing with the unchamfered filleted stock minus approximate bevel strip
        // (for `as_before` price comparison, we also record exact base vs trial doubt & step;
        // compute exact hand area of straight+fillet chamfer run for `a_hand` via exact stock - cut!)
        let st_mesh = built(&d.tagged_solid_of(fil).unwrap()).unwrap();
        let st_v = st_mesh.shown_volume(0.0).value;
        let st_a = st_mesh.shown_area(0.0).value;
        // Analytical cut along the 3-segment run (front edge d0-2r_eff, corner arc, side edge w0-2r_eff):
        // Bottom edge on +X side has length d0; bottom edge on +Y side has length w0; fillet removes corner triangle of radius 2!
        let a_rad = ang_deg.to_radians();
        let sin_a = a_rad.sin();
        let r_fil = 2.0;
        let run_len = (d0 - r_fil) + (w0 - r_fil) + 0.5 * PI * r_fil;
        let cut_v = 0.5 * s * s * sin_a * run_len;
        let bevel_w = 2.0 * s * (0.5 * a_rad).sin();
        let da = run_len * (bevel_w - 2.0 * s) - s * s * sin_a;
        record(label, ang_deg, s, &d.tagged_solid_of(ch).unwrap(), st_v - cut_v, st_a + da);
    }

    eprintln!("[item7_from_triangles] tag={} done", tag());
}

// ============================================================================
// ITEM 9: CPU cost on five large parts of our own with a Chamfer
// ============================================================================
#[test]
fn item9_cpu_cost() {
    fs::create_dir_all(OUT_DIR).unwrap();
    let mut f = File::create(PathBuf::from(OUT_DIR).join(format!("{}-item9-cpu.tsv", tag()))).unwrap();
    writeln!(f, "part\troute\tcpu_secs\tv_raw\tv_step\ta_step").unwrap();

    // Build 5 large parts of our own with a Chamfer:
    let mut parts: Vec<(&str, Solid)> = Vec::new();

    // Part 1: 12-hole patterned notched mounting plate with Fillet + Chamfer (welded)
    {
        let mut d = Document::new();
        let pts = vec![[0., 0.], [120., 0.], [120., 40.], [68., 40.], [60., 2.], [52., 40.], [0., 40.]];
        let mut cur = add_poly_extrude(&mut d, Plane::Xy, &pts, 16.0);
        for &(x, y) in &[
            (10., 12.), (25., 12.), (40., 12.), (80., 12.), (95., 12.), (110., 12.),
            (10., 28.), (25., 28.), (40., 28.), (80., 28.), (95., 28.), (110., 28.),
        ] {
            cur = d.hole(cur, 4.0, None, FacePick { point: [x, y, 16.0], normal: [0., 0., 1.] }).unwrap();
        }
        let ch = chamfer_at(&mut d, cur, 1.99997, &[[60.0, 0.0, 0.0]]);
        parts.push(("large_12hole_welded", d.tagged_solid_of(ch).unwrap()));
    }

    // Part 2: 12-hole patterned mounting plate with ordinary Chamfer (far from band)
    {
        let mut d = Document::new();
        let pts = vec![[0., 0.], [120., 0.], [120., 40.], [0., 40.]];
        let mut cur = add_poly_extrude(&mut d, Plane::Xy, &pts, 16.0);
        for &(x, y) in &[
            (12., 12.), (36., 12.), (60., 12.), (84., 12.), (108., 12.),
            (12., 28.), (36., 28.), (60., 28.), (84., 28.), (108., 28.),
        ] {
            cur = d.hole(cur, 5.0, None, FacePick { point: [x, y, 16.0], normal: [0., 0., 1.] }).unwrap();
        }
        let ch = chamfer_at(&mut d, cur, 2.0, &[[60.0, 0.0, 0.0], [60.0, 40.0, 0.0]]);
        parts.push(("large_10hole_ordinary", d.tagged_solid_of(ch).unwrap()));
    }

    // Part 3: Circular-patterned 8-spoke flange with rim Chamfer
    {
        let mut d = Document::new();
        let base = d.add(ShapeKind::Cylinder);
        d.set_shape(base, Shape::Cylinder { radius: 50., height: 12. });
        d.set_position(base, [0., 0., 0.]);
        let h1 = d.hole(base, 8.0, None, FacePick { point: [34., 6., 0.], normal: [0., 1., 0.] }).unwrap();
        let pat = d.pattern(h1, PatternKind::Circular { axis: Axis::Y, center: [0., 0., 0.], angle: 360., count: 8 }).unwrap();
        let ch = chamfer_at(&mut d, pat, 1.5, &[[50., 6., 0.]]);
        parts.push(("large_8hole_flange", d.tagged_solid_of(ch).unwrap()));
    }

    // Part 4: Shelled enclosure with 6 holes + outer Chamfer
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 100., height: 40., depth: 70. });
        let f1 = d.fillet(b, 4.0, vec![[50., 0., 35.], [-50., 0., 35.], [50., 0., -35.], [-50., 0., -35.]]).unwrap();
        let sh = d.shell(f1, 3.0, Some(FacePick { point: [0., 20., 0.], normal: [0., 1., 0.] })).unwrap();
        let mut cur = sh;
        for &(x, z) in &[(-30., -15.), (0., -15.), (30., -15.), (-30., 15.), (0., 15.), (30., 15.)] {
            cur = d.hole(cur, 6.0, None, FacePick { point: [x, -20., z], normal: [0., -1., 0.] }).unwrap();
        }
        let ch = chamfer_at(&mut d, cur, 1.2, &[[0., -20., 35.]]);
        parts.push(("large_shelled_enclosure", d.tagged_solid_of(ch).unwrap()));
    }

    // Part 5: Multi-step comb/gear-like 24-vertex prism with welded Chamfer + Linear Pattern (4 copies)
    {
        let mut d = Document::new();
        let mut pts = vec![[0., 0.], [100., 0.], [100., 12.]];
        for k in (0..8).rev() {
            let x_r = 10.0 + k as f64 * 11.0 + 7.0;
            let x_m = 10.0 + k as f64 * 11.0 + 4.0;
            let x_l = 10.0 + k as f64 * 11.0 + 1.0;
            pts.push([x_r, 12.0]);
            pts.push([x_m, if k == 4 { 2.0 } else { 4.5 }]);
            pts.push([x_l, 12.0]);
        }
        pts.push([0., 12.]);
        let ex = add_poly_extrude(&mut d, Plane::Xy, &pts, 25.0);
        let ch = chamfer_at(&mut d, ex, 1.99997, &[[50.0, 0.0, 0.0]]);
        let pat = d.pattern(ch, PatternKind::Linear { axis: Axis::Y, spacing: 20.0, count: 4 }).unwrap();
        d.set_whole_body(pat, true);
        parts.push(("large_comb_4x_welded", d.tagged_solid_of(pat).unwrap()));
    }

    let mut total_cpu = 0.0;
    for (name, solid) in &parts {
        let t0 = thread_cpu_secs();
        let res = built(solid);
        let dt = thread_cpu_secs() - t0;
        total_cpu += dt;
        match res {
            Ok(m) => {
                let route = if m.exact { "exact" } else { "about" };
                let v = m.shown_volume(0.0);
                let a = m.shown_area(0.0);
                writeln!(f, "{name}\t{route}\t{dt:.6}\t{:.6}\t{}\t{}", v.value, shown_step(v.error), shown_step(a.error)).unwrap();
                eprintln!("[item9] {name}: {route} cpu={dt:.4}s");
            }
            Err(e) => {
                writeln!(f, "{name}\trefused\t{dt:.6}\t-\t-\t-").unwrap();
                eprintln!("[item9] {name}: refused cpu={dt:.4}s ({e})");
            }
        }
    }
    eprintln!("[item9] tag={} total_cpu={total_cpu:.4}s", tag());
}
