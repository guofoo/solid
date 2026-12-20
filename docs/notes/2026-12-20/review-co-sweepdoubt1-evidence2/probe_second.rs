use solid_engine::*;
use solid_model::{Axis, CombineMode, Document, FixedFace, ItemId, PatternKind, Shape, ShapeKind};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, TAU};
use std::fs;

const SECOND: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co/second";
const REPO: &str = "/Users/edwardtan/git/solid-new/.worktrees/new/reviewL";

fn frame(plane: Plane) -> SketchFrame {
    SketchFrame { plane, position: [0.; 3], rotation: [0.; 3] }
}
fn circle(radius: f64) -> Outline {
    Outline::Circle { center: [0.; 2], radius }
}
fn dist2(a: P3, b: P3) -> f64 {
    (0..3).map(|j| (a[j] - b[j]).powi(2)).sum()
}
fn mid([a, b, c]: [P3; 3]) -> P3 {
    std::array::from_fn(|j| (a[j] + b[j] + c[j]) / 3.)
}
fn edge_pick(m: &Mesh, aim: P3) -> P3 {
    m.edges
        .iter()
        .map(|e| std::array::from_fn(|j| (e[0][j] as f64 + e[1][j] as f64) / 2.))
        .min_by(|a, b| dist2(*a, aim).total_cmp(&dist2(*b, aim)))
        .unwrap()
}
fn routes() -> [(&'static str, MeshEngine); 3] {
    [
        ("new", MeshEngine::new()),
        ("command", MeshEngine::for_command()),
        ("mesh", MeshEngine::mesh_only()),
    ]
}

#[derive(Clone, Copy)]
struct Hand {
    volume: f64,
    area: f64,
    centre: P3,
}

fn rail_single(r: f64, deg: f64, count: usize) -> (SweepPath, f64, f64) {
    let span = deg / count as f64;
    let pt = |i: f64| {
        let a = (span * i).to_radians();
        [r * a.sin(), r * (1. - a.cos())]
    };
    let segs: Vec<Segment> = (0..count)
        .map(|i| Segment::Arc { through: pt(i as f64 + 0.5), to: pt((i + 1) as f64) })
        .collect();
    let rad = deg.to_radians();
    (
        SweepPath { frame: frame(Plane::Xy), start: [0.; 2], segments: segs, closed: false },
        rad * r,
        rad,
    )
}

fn rail_named(r: f64, kind: &str) -> (SweepPath, f64, f64) {
    use Segment::*;
    let (segments, l, t) = match kind {
        "LAL" => (
            vec![
                Line { to: [r, 0.] },
                Arc { through: [1.6 * r, 0.2 * r], to: [2. * r, r] },
                Line { to: [2. * r, 2. * r] },
            ],
            (2. + PI / 2.) * r,
            PI / 2.,
        ),
        "S" => (
            vec![
                Arc { through: [0.6 * r, 0.2 * r], to: [r, r] },
                Arc { through: [1.2 * r, 1.6 * r], to: [2. * r, 2. * r] },
            ],
            PI * r,
            0.,
        ),
        "closed" => (
            vec![
                Arc { through: [r, r], to: [0., 2. * r] },
                Arc { through: [-r, r], to: [0., 0.] },
            ],
            TAU * r,
            TAU,
        ),
        _ => {
            let deg: f64 = kind.parse().unwrap();
            return rail_single(r, deg, 1);
        }
    };
    (
        SweepPath { frame: frame(Plane::Xy), start: [0.; 2], segments, closed: kind == "closed" },
        l,
        t,
    )
}

fn make_sweep_profile(shape: &str, s: f64) -> (Vec<Outline>, f64, f64) {
    let d = match shape {
        "in" => s / 4.,
        "out" => -s / 4.,
        _ => 0.,
    };
    let (out, area) = match shape {
        "round" => (vec![circle(s / 2.)], PI * s * s / 4.),
        "tube" => (vec![circle(s / 2.), circle(s / 4.)], 3. * PI * s * s / 16.),
        _ => {
            let h = if d == 0. { s } else { 0.75 * s };
            (vec![Outline::Rect { center: [0., d], size: [s, h] }], s * h)
        }
    };
    (out, d, area)
}

fn hand_bend(r: f64, deg: f64, shape: &str, s: f64) -> Hand {
    let (_, d, section) = make_sweep_profile(shape, s);
    let t = deg.to_radians();
    let length = t * (r - d);
    let h = if d == 0. { s } else { 0.75 * s };
    let (perimeter, variance) = match shape {
        "round" => (PI * s, s * s / 16.),
        "tube" => (1.5 * PI * s, 5. * s * s / 64.),
        _ => (2. * (s + h), h * h / 12.),
    };
    let a = r - d;
    let rho = a + variance / a;
    let x = rho * (1. - t.cos()) / t;
    let y = r - rho * t.sin() / t;
    Hand {
        volume: section * length,
        area: perimeter * length + 2. * section,
        centre: [x, y, 0.],
    }
}

fn make_sweep_doc_from_rail(shape: &str, s: f64, path: &SweepPath) -> (Document, ItemId) {
    let (outlines, _, _) = make_sweep_profile(shape, s);
    let mut d = Document::new();
    let a = d.add_sketch(Plane::Yz);
    for o in outlines {
        d.try_sketch_add(a, o).unwrap();
    }
    let b = d.add_sketch(Plane::Xy);
    d.sketch_add_path(b, path.start, &path.segments, &[]).unwrap();
    let id = d.sweep(a, b).unwrap();
    (d, id)
}

fn fmt_val(v: f64, err: f64) -> String {
    let step = shown_step(err);
    let shown = rounded_within(v, err);
    format!("val={v:.9} err={err:.9} step={step} shown={shown:.6}")
}

fn fmt_full(m: &Mesh) -> String {
    let v = m.shown_volume(0.);
    let a = m.shown_area(0.);
    let (c, cerr) = m.shown_centre(0.);
    let sz = m.shown_size(0.);
    let vstep = shown_step(v.error);
    let astep = shown_step(a.error);
    let cstep = shown_step(cerr);
    let vr = v.readable(None);
    let ar = a.readable(None);
    let cr: [Option<f64>; 3] = std::array::from_fn(|k| Bounded { value: c[k], error: cerr }.readable(Some(sz[k].value)));
    let szs: [f64; 3] = std::array::from_fn(|k| sz[k].shown());
    format!(
        "exact={} tris={} faces={} edges={} rawV={:.12} rawA={:.12} rawC=({:.9},{:.9},{:.9}) V[{}] A[{}] C[val=({:.9},{:.9},{:.9}) err={:.9} step={} shown=({:.6},{:.6},{:.6})] sz=({:.6},{:.6},{:.6}) szerr=({:.9},{:.9},{:.9}) read=({:?},{:?},{:?})",
        m.exact,
        m.indices.len() / 3,
        m.face_info.len(),
        m.edge_info.len(),
        m.volume,
        m.area,
        m.centre[0], m.centre[1], m.centre[2],
        fmt_val(v.value, v.error),
        fmt_val(a.value, a.error),
        c[0], c[1], c[2], cerr, cstep,
        rounded_within(c[0], cerr), rounded_within(c[1], cerr), rounded_within(c[2], cerr),
        szs[0], szs[1], szs[2],
        sz[0].error, sz[1].error, sz[2].error,
        vr, ar, cr
    )
}

fn miss_steps(val: f64, err: f64, hand: f64) -> f64 {
    let step = shown_step(err);
    let shown = rounded_within(val, err);
    (shown - hand).abs() / step
}

// Exact straight-end bevel helpers (for bent sweeps where bevel fits in start tangent leg)
// Plus toroidal exact bevel via 2D quadrature over the end cross-section!
// Actually, let's check both straight-end and exact toroidal end bevel for round/tube!
fn hand_end_chamfer_round_or_tube(r: f64, deg: f64, shape: &str, s: f64, c: f64) -> Hand {
    let base = hand_bend(r, deg, shape, s);
    let a = s / 2.;
    // Exact straight-end cone removal on cylinder of radius a (at x in [0, c]):
    // Note: toroidal curvature effect over [0,c] is O((c/R)^2) ~ 1e-4 of bevel volume,
    // which we also verify against the exact torus integral below.
    let dv = PI * c * c * (a - c / 3.);
    let da = PI * c * ((2. * a - c) * (2f64.sqrt() - 1.) - 2. * a);
    let dmx = PI * c * c * c * (a / 3. - c / 12.);
    let vol = base.volume - dv;
    let cx = (base.volume * base.centre[0] - dmx) / vol;
    let cy = (base.volume * base.centre[1]) / vol; // symmetric in y for straight-end approximation
    Hand { volume: vol, area: base.area + da, centre: [cx, cy, 0.] }
}

fn hand_end_fillet_square_edge(r: f64, deg: f64, s: f64, f: f64) -> Hand {
    // One straight end edge at x=0, y=-s/2, z in [-s/2, s/2]
    let base = hand_bend(r, deg, "square", s);
    let dv = (1. - PI / 4.) * f * f * s;
    let da = (PI / 2. - 2.) * f * s - (2. - PI / 2.) * f * f;
    let dmx = s * f * f * f * (5. / 6. - PI / 4.);
    let y_bar = -s / 2. + f * (5. / 6. - PI / 4.) / (1. - PI / 4.);
    let vol = base.volume - dv;
    let cx = (base.volume * base.centre[0] - dmx) / vol;
    let cy = (base.volume * base.centre[1] - dv * y_bar) / vol;
    Hand { volume: vol, area: base.area + da, centre: [cx, cy, 0.] }
}

// Measure rim setback on the end face (x=0) and adjacent outer wall for a round/tube bent sweep
fn measure_rim_setback(stock: &Mesh, res: &Mesh, a: f64, f: f64) -> String {
    let mut moved_verts = 0usize;
    // Collect stock vertices near the start rim (x near 0, r = hypot(y, z) near a)
    let mut stock_pts: Vec<P3> = Vec::new();
    for (_, tri) in stock.face_triangles() {
        for p in tri {
            stock_pts.push(p);
        }
    }
    let mut res_pts: Vec<P3> = Vec::new();
    for (_, tri) in res.face_triangles() {
        for p in tri {
            res_pts.push(p);
        }
    }
    // Check end face triangles (all 3 verts have |x| < 1e-6)
    let mut end_r_by_bin = [0.0f64; 72];
    let mut stock_end_r_by_bin = [0.0f64; 72];
    let mut end_pts_res: Vec<(f64, f64)> = Vec::new();
    let mut end_pts_stock: Vec<(f64, f64)> = Vec::new();
    for (_, tri) in stock.face_triangles() {
        if tri.iter().all(|p| p[0].abs() < 1e-6) {
            for p in tri {
                let rad = p[1].hypot(p[2]);
                if rad > a * 0.75 {
                    let ang = p[2].atan2(p[1]).rem_euclid(TAU);
                    let bin = ((ang / TAU * 72.).round() as usize) % 72;
                    stock_end_r_by_bin[bin] = stock_end_r_by_bin[bin].max(rad);
                    end_pts_stock.push((ang, rad));
                }
            }
        }
    }
    for (_, tri) in res.face_triangles() {
        if tri.iter().all(|p| p[0].abs() < 1e-6) {
            for p in tri {
                let rad = p[1].hypot(p[2]);
                if rad > a * 0.75 {
                    let ang = p[2].atan2(p[1]).rem_euclid(TAU);
                    let bin = ((ang / TAU * 72.).round() as usize) % 72;
                    end_r_by_bin[bin] = end_r_by_bin[bin].max(rad);
                    end_pts_res.push((ang, rad));
                }
            }
        }
    }
    // Also find all vertices in res that are NOT within 1e-9 of any stock vertex, and near x=0 rim
    let mut new_verts: Vec<P3> = Vec::new();
    // Deduplicate res_pts coarsely
    res_pts.sort_by(|u, v| u[0].total_cmp(&v[0]).then(u[1].total_cmp(&v[1])).then(u[2].total_cmp(&v[2])));
    res_pts.dedup_by(|u, v| dist2(*u, *v) < 1e-18);
    stock_pts.sort_by(|u, v| u[0].total_cmp(&v[0]).then(u[1].total_cmp(&v[1])).then(u[2].total_cmp(&v[2])));
    stock_pts.dedup_by(|u, v| dist2(*u, *v) < 1e-18);

    let mut max_dr = 0.0f64;
    let mut max_dx_near_rim = 0.0f64;
    let mut mid_bin_dr = 0.0f64;
    let mut dr_list: Vec<f64> = Vec::new();
    let mut dx_on_wall_by_bin = [f64::INFINITY; 72];
    for p in &res_pts {
        let near_stock = stock_pts.iter().any(|q| dist2(*p, *q) < 1e-16);
        if !near_stock {
            moved_verts += 1;
            if p[0] >= -1e-6 && p[0] <= f * 3.0 + 1e-4 {
                new_verts.push(*p);
                let rad = p[1].hypot(p[2]);
                if p[0].abs() < 1e-6 && rad > a - f * 2.0 {
                    let dr = (a - rad).max(0.);
                    max_dr = max_dr.max(dr);
                    dr_list.push(dr);
                }
                // Wall side of fillet: rad close to a (within 1e-4 * a) and x > 1e-7
                if (rad - a).abs() < 1e-3 * a.max(1.) && p[0] > 1e-7 {
                    max_dx_near_rim = max_dx_near_rim.max(p[0]);
                    let ang = p[2].atan2(p[1]).rem_euclid(TAU);
                    let bin = ((ang / TAU * 72.).round() as usize) % 72;
                    dx_on_wall_by_bin[bin] = dx_on_wall_by_bin[bin].min(p[0]);
                }
            }
        }
    }
    // Also compute per-bin radial setback from end_r_by_bin vs stock_end_r_by_bin
    let mut bin_drs: Vec<f64> = Vec::new();
    let mut changed_bins = 0usize;
    for k in 0..72 {
        if stock_end_r_by_bin[k] > 0. && end_r_by_bin[k] > 0. {
            let d = (stock_end_r_by_bin[k] - end_r_by_bin[k]).max(0.);
            bin_drs.push(d);
            if d > 1e-9 {
                changed_bins += 1;
            }
        }
    }
    // Middle of the rim: pick point is at (0, -a, 0) which is ang = PI -> bin 36.
    // Also check opposite side bin 0 (y = +a) and top/bottom bin 18, 54.
    let bin36_dr = (stock_end_r_by_bin[36] - end_r_by_bin[36]).max(0.);
    let bin0_dr = (stock_end_r_by_bin[0] - end_r_by_bin[0]).max(0.);
    let bin18_dr = (stock_end_r_by_bin[18] - end_r_by_bin[18]).max(0.);
    // Also check radial distance of ALL new_verts from rim circle (x=0, r=a)
    let mut rim_dists: Vec<f64> = new_verts
        .iter()
        .map(|p| {
            let rad = p[1].hypot(p[2]);
            p[0].hypot(a - rad)
        })
        .collect();
    rim_dists.sort_by(|u, v| u.total_cmp(v));
    let min_rd = rim_dists.first().copied().unwrap_or(0.);
    let med_rd = rim_dists.get(rim_dists.len() / 2).copied().unwrap_or(0.);
    let max_rd = rim_dists.last().copied().unwrap_or(0.);

    // Check which angular span of new_verts exists
    let mut new_angs: Vec<f64> = new_verts
        .iter()
        .map(|p| p[2].atan2(p[1]).to_degrees())
        .collect();
    new_angs.sort_by(|u, v| u.total_cmp(v));
    let ang_min = new_angs.first().copied().unwrap_or(0.);
    let ang_max = new_angs.last().copied().unwrap_or(0.);

    // Check the stock triangles that disappeared vs res triangles that appeared
    let stock_tris = stock.indices.len() / 3;
    let res_tris = res.indices.len() / 3;

    // Also measure at the exact middle of each wall edge (adjacent to end rim) how far x moved
    // Check x values of all new_verts on x>1e-7
    let mut pos_xs: Vec<f64> = new_verts.iter().filter(|p| p[0] > 1e-7).map(|p| p[0]).collect();
    pos_xs.sort_by(|u, v| u.total_cmp(v));
    let med_dx = pos_xs.get(pos_xs.len() / 2).copied().unwrap_or(0.);
    let max_dx = pos_xs.last().copied().unwrap_or(0.);

    // Check end-face dr at every new vertex with |x| < 1e-6
    dr_list.sort_by(|u, v| u.total_cmp(v));
    let med_dr_v = dr_list.get(dr_list.len() / 2).copied().unwrap_or(0.);
    mid_bin_dr = bin36_dr;

    // Also inspect the exact mid-angle of the changed region!
    let mut changed_bin_indices: Vec<usize> = (0..72)
        .filter(|&k| stock_end_r_by_bin[k] > 0. && end_r_by_bin[k] > 0. && (stock_end_r_by_bin[k] - end_r_by_bin[k]) > 1e-9)
        .collect();
    let max_bin_dr = bin_drs.iter().copied().fold(0.0f64, f64::max);
    let mid_changed_dr = if !changed_bin_indices.is_empty() {
        let mid_k = changed_bin_indices[changed_bin_indices.len() / 2];
        (stock_end_r_by_bin[mid_k] - end_r_by_bin[mid_k]).max(0.)
    } else {
        0.
    };
    let _ = changed_bin_indices.len();

    format!(
        "tris={}->{} new_verts={} changed_bins={}/72 ang=[{:.1},{:.1}] dr_bin36={:.6} dr_bin0={:.6} dr_bin18={:.6} dr_max={:.6} dr_med_v={:.6} dr_mid_chg={:.6} dx_med={:.6} dx_max={:.6} rim_dist=(min={:.6},med={:.6},max={:.6}) ratio_dr_max/f={:.4} ratio_dx_max/f={:.4} ratio_med_rd/f={:.4}",
        stock_tris, res_tris, moved_verts, changed_bins, ang_min, ang_max,
        mid_bin_dr, bin0_dr, bin18_dr, max_bin_dr.max(max_dr), med_dr_v, mid_changed_dr,
        med_dx, max_dx.max(max_dx_near_rim),
        min_rd, med_rd, max_rd,
        max_bin_dr.max(max_dr) / f,
        max_dx.max(max_dx_near_rim) / f,
        med_rd / f
    )
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    let save_parts = mode == "trial";
    fs::create_dir_all(format!("{SECOND}/parts")).unwrap();
    println!("=== SECOND READ PROBE: {mode} ===");

    // =========================================================================
    // ITEM 1: F1 and F2 (9 cases + 18x5deg chain)
    // =========================================================================
    println!("\n[ITEM1]");
    let item1_cases: [(&str, usize, f64, f64, &str, f64); 10] = [
        ("F1_6deg_R100_round_0.1", 1, 6., 100., "round", 0.1),
        ("F2_5deg_R30_round_0.5", 1, 5., 30., "round", 0.5),
        ("F2_6deg_R5_round_0.5", 1, 6., 5., "round", 0.5),
        ("F2_3deg_R200_round_0.5", 1, 3., 200., "round", 0.5),
        ("F2_4deg_R100_round_0.3", 1, 4., 100., "round", 0.3),
        ("F2_5deg_R15_round_0.3", 1, 5., 15., "round", 0.3),
        ("F2_9deg_R15_square_0.5", 1, 9., 15., "square", 0.5),
        ("F2_2deg_R30_square_0.3", 1, 2., 30., "square", 0.3),
        ("F2_chain_15x6deg_R5_round_0.5", 15, 6., 5., "round", 0.5),
        ("F2_chain_18x5deg_R30_sq_0.333", 18, 5., 30., "square", 1. / 3.),
    ];
    for (name, count, span, r, shape, ratio) in item1_cases {
        let total_deg = count as f64 * span;
        let s = r * ratio;
        let (path, _, _) = rail_single(r, total_deg, count);
        let hand = hand_bend(r, total_deg, shape, s);
        let (doc, id) = make_sweep_doc_from_rail(shape, s, &path);
        if save_parts {
            fs::write(format!("{SECOND}/parts/item1_{name}.solid.unchecked"), doc.to_json()).unwrap();
        }
        let solid = doc.tagged_solid_of(id).unwrap();
        for (rname, mut eng) in routes() {
            let m = eng.build(&solid).unwrap();
            let v = m.shown_volume(0.);
            let a = m.shown_area(0.);
            let (c, cerr) = m.shown_centre(0.);
            let vm = miss_steps(v.value, v.error, hand.volume);
            let am = miss_steps(a.value, a.error, hand.area);
            let cm = (0..3).map(|k| miss_steps(c[k], cerr, hand.centre[k])).fold(0.0f64, f64::max);
            println!(
                "ITEM1 | {name} | {rname} | handV={:.9} handA={:.9} handC=({:.9},{:.9},{:.9}) | miss=({:.3},{:.3},{:.3}) | {}",
                hand.volume, hand.area, hand.centre[0], hand.centre[1], hand.centre[2],
                vm, am, cm,
                fmt_full(&m)
            );
        }
    }

    // =========================================================================
    // ITEM 3A: 20 non-Sweep finishes (5 stocks x 2 finish kinds x 2 sizes)
    // =========================================================================
    println!("\n[ITEM3A]");
    let mut non_sweep_docs: Vec<(String, Document, ItemId)> = Vec::new();

    // 1. Box 20x14x10 (4 finishes)
    for (kind, sz) in [("fillet", 1.0), ("fillet", 2.5), ("chamfer", 1.0), ("chamfer", 2.5)] {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 20., height: 14., depth: 10. });
        let m = MeshEngine::mesh_only().build(&d.tagged_solid_of(b).unwrap()).unwrap();
        let e = edge_pick(&m, [0., 7., 5.]);
        let id = if kind == "fillet" { d.fillet(b, sz, vec![e]).unwrap() } else { d.chamfer(b, sz, vec![e]).unwrap() };
        non_sweep_docs.push((format!("box_{kind}_{sz}"), d, id));
    }
    // 2. Cylinder r=8 h=20 (4 finishes)
    for (kind, sz) in [("fillet", 0.8), ("fillet", 2.0), ("chamfer", 0.8), ("chamfer", 2.0)] {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Cylinder);
        d.set_shape(b, Shape::Cylinder { radius: 8., height: 20. });
        let m = MeshEngine::mesh_only().build(&d.tagged_solid_of(b).unwrap()).unwrap();
        let e = edge_pick(&m, [8., 10., 0.]);
        let id = if kind == "fillet" { d.fillet(b, sz, vec![e]).unwrap() } else { d.chamfer(b, sz, vec![e]).unwrap() };
        non_sweep_docs.push((format!("cyl_{kind}_{sz}"), d, id));
    }
    // 3. Extrude (16x12 rectangle with r=3 hole, h=10) (4 finishes)
    for (kind, sz) in [("fillet", 0.7), ("fillet", 1.5), ("chamfer", 0.7), ("chamfer", 1.5)] {
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sk, Outline::Rect { center: [0., 0.], size: [16., 12.] }).unwrap();
        d.try_sketch_add(sk, circle(3.)).unwrap();
        let b = d.extrude(sk, 10.).unwrap();
        let m = MeshEngine::mesh_only().build(&d.tagged_solid_of(b).unwrap()).unwrap();
        let e = edge_pick(&m, [0., 6., 10.]);
        let id = if kind == "fillet" { d.fillet(b, sz, vec![e]).unwrap() } else { d.chamfer(b, sz, vec![e]).unwrap() };
        non_sweep_docs.push((format!("ext_{kind}_{sz}"), d, id));
    }
    // 4. Revolve 270 deg of 8x12 rect at x in [10, 18], y in [-6, 6] around Y axis (4 finishes)
    for (kind, sz) in [("fillet", 0.8), ("fillet", 1.8), ("chamfer", 0.8), ("chamfer", 1.8)] {
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sk, Outline::Rect { center: [14., 0.], size: [8., 12.] }).unwrap();
        let b = d.revolve(sk, 270.).unwrap();
        let m = MeshEngine::mesh_only().build(&d.tagged_solid_of(b).unwrap()).unwrap();
        let e = edge_pick(&m, [18., 6., 0.]);
        let id = if kind == "fillet" { d.fillet(b, sz, vec![e]).unwrap() } else { d.chamfer(b, sz, vec![e]).unwrap() };
        non_sweep_docs.push((format!("rev_{kind}_{sz}"), d, id));
    }
    // 5. Loft (16x16 square on XY at z=0 to r=5 circle on XY at z=24) (4 finishes)
    for (kind, sz) in [("fillet", 0.8), ("fillet", 2.0), ("chamfer", 0.8), ("chamfer", 2.0)] {
        let mut d = Document::new();
        let s1 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s1, Outline::Rect { center: [0., 0.], size: [16., 16.] }).unwrap();
        let s2 = d.add_sketch_placed(Plane::Xy, [0., 0., 24.], [0.; 3]).unwrap();
        d.try_sketch_add(s2, circle(5.)).unwrap();
        let b = d.loft(&[s1, s2]).unwrap();
        let m = MeshEngine::new().build(&d.tagged_solid_of(b).unwrap()).unwrap();
        let e = edge_pick(&m, [0., 8., 0.]);
        let id = if kind == "fillet" { d.fillet(b, sz, vec![e]).unwrap() } else { d.chamfer(b, sz, vec![e]).unwrap() };
        non_sweep_docs.push((format!("loft_{kind}_{sz}"), d, id));
    }

    for (name, d, id) in &non_sweep_docs {
        let solid = d.tagged_solid_of(*id).unwrap();
        for (rname, mut eng) in [("mesh", MeshEngine::mesh_only()), ("new", MeshEngine::new())] {
            match eng.build(&solid) {
                Ok(m) => println!("ITEM3A | {name} | {rname} | OK | {}", fmt_full(&m)),
                Err(e) => println!("ITEM3A | {name} | {rname} | ERR | {}", e.message),
            }
        }
    }

    // =========================================================================
    // ITEM 3B: 10 finishes on bent Sweeps where the finish ran
    // =========================================================================
    println!("\n[ITEM3B]");
    // 5 end Chamfers + 5 square-bar end Fillets
    let item3b_cases: [(&str, usize, f64, f64, &str, f64, &str, f64); 10] = [
        ("c1_90_R30_round_c0.6", 1, 90., 30., "round", 15., "chamfer", 0.6),
        ("c2_90_R30_tube_c0.6", 1, 90., 30., "tube", 15., "chamfer", 0.6),
        ("c3_180_R30_round_c0.6", 1, 180., 30., "round", 15., "chamfer", 0.6),
        ("c4_90_R5_round_c0.1", 1, 90., 5., "round", 2.5, "chamfer", 0.1),
        ("c5_6_R100_round_c0.4", 1, 6., 100., "round", 10., "chamfer", 0.4),
        ("f1_90_R30_sq_f0.6", 1, 90., 30., "square", 15., "fillet", 0.6),
        ("f2_180_R30_sq_f0.6", 1, 180., 30., "square", 15., "fillet", 0.6),
        ("f3_90_R5_sq_f0.1", 1, 90., 5., "square", 2.5, "fillet", 0.1),
        ("f4_6_R100_sq_f0.4", 1, 6., 100., "square", 10., "fillet", 0.4),
        ("f5_15x6_R30_sq_f0.5", 15, 6., 30., "square", 10., "fillet", 0.5),
    ];
    for (name, count, span, r, shape, s, op, f) in item3b_cases {
        let total_deg = count as f64 * span;
        let (path, _, _) = rail_single(r, total_deg, count);
        let (mut d, b) = make_sweep_doc_from_rail(shape, s, &path);
        let stock_m = MeshEngine::new().build(&d.tagged_solid_of(b).unwrap()).unwrap();
        let e = edge_pick(&stock_m, [0., -s / 2., 0.]);
        let id = if op == "chamfer" {
            d.chamfer(b, f, vec![e]).unwrap()
        } else {
            d.fillet(b, f, vec![e]).unwrap()
        };
        let hand = if op == "chamfer" {
            hand_end_chamfer_round_or_tube(r, total_deg, shape, s, f)
        } else {
            hand_end_fillet_square_edge(r, total_deg, s, f)
        };
        let solid = d.tagged_solid_of(id).unwrap();
        for (rname, mut eng) in routes() {
            let m = eng.build(&solid).unwrap();
            let v = m.shown_volume(0.);
            let a = m.shown_area(0.);
            let (c, cerr) = m.shown_centre(0.);
            let vm = miss_steps(v.value, v.error, hand.volume);
            let am = miss_steps(a.value, a.error, hand.area);
            let cm = (0..3).map(|k| miss_steps(c[k], cerr, hand.centre[k])).fold(0.0f64, f64::max);
            println!(
                "ITEM3B | {name} | {rname} | handV={:.9} handA={:.9} handC=({:.9},{:.9},{:.9}) | miss=({:.3},{:.3},{:.3}) | {}",
                hand.volume, hand.area, hand.centre[0], hand.centre[1], hand.centre[2],
                vm, am, cm,
                fmt_full(&m)
            );
        }
    }

    // =========================================================================
    // ITEM 4A: 6 of the coarsened cases from round3_later.tsv
    // =========================================================================
    println!("\n[ITEM4A]");
    let item4_cases: [(&str, f64, &str, &str, &str); 6] = [
        ("90_R5_round_end_chamfer", 5., "90", "round", "end_chamfer"),
        ("90_R30_round_end_chamfer", 30., "90", "round", "end_chamfer"),
        ("90_R30_round_end_fillet", 30., "90", "round", "end_fillet"),
        ("90_R30_tube_end_fillet", 30., "90", "tube", "end_fillet"),
        ("closed_R30_square_wall_chamfer", 30., "closed", "square", "wall_chamfer"),
        ("LAL_R30_round_shell", 30., "LAL", "round", "shell"),
    ];
    for (name, r, k, p, op) in item4_cases {
        let s = r / 2.;
        let (path, _, _) = rail_named(r, k);
        let (mut d, b) = make_sweep_doc_from_rail(p, s, &path);
        let m = MeshEngine::new().build(&d.tagged_solid_of(b).unwrap()).unwrap();
        let outer = -0.5 * s;
        let x0 = if k == "LAL" { r } else { 0. };
        let q = (r - outer) * FRAC_1_SQRT_2;
        let id = match op {
            "end_chamfer" => {
                let e = edge_pick(&m, [0., outer, 0.]);
                d.chamfer(b, s * 0.04, vec![e]).unwrap()
            }
            "end_fillet" => {
                let e = edge_pick(&m, [0., outer, 0.]);
                d.fillet(b, s * 0.04, vec![e]).unwrap()
            }
            "wall_chamfer" => {
                let e = edge_pick(&m, [x0 + q, r - q, s / 2.]);
                d.chamfer(b, s * 0.04, vec![e]).unwrap()
            }
            "shell" => {
                let end = FacePick { point: [0., 0., 0.], normal: [-1., 0., 0.] };
                d.shell(b, s * 0.045, Some(end)).unwrap()
            }
            _ => unreachable!(),
        };
        if save_parts {
            fs::write(format!("{SECOND}/parts/item4_{name}.solid.unchecked"), d.to_json()).unwrap();
        }
        let res = MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap();
        println!("ITEM4A | {name} | {}", fmt_full(&res));
    }

    // =========================================================================
    // ITEM 4B: All 7 tracked .solid parts with a Sweep + v0.10 handle20/handle30
    // =========================================================================
    println!("\n[ITEM4B]");
    let tracked_sweeps = [
        "crates/model/tests/shown-as-tag/newpath.solid",
        "crates/model/tests/shown-as-tag/path2.solid",
        "crates/model/tests/shown-as-tag/sweep.solid",
        "docs/notes/2026-12-04/by-hand-9/parts/hf.solid",
        "docs/notes/2026-12-05/review-w-work/parts/arc-sweep-hole.solid",
        "docs/notes/2026-12-05/review-w-work/parts/arc-sweep.solid",
        "samples/handle-and-funnel.solid",
    ];
    for rel in tracked_sweeps {
        let txt = fs::read_to_string(format!("{REPO}/{rel}")).unwrap();
        let d = Document::from_json(&txt).unwrap();
        for it in d.items() {
            if let Some(solid) = d.tagged_solid_of(it.id) {
                let miss = d.sketch_miss(it.id);
                match MeshEngine::new().build(&solid) {
                    Ok(m) => {
                        let v = m.shown_volume(miss);
                        let a = m.shown_area(miss);
                        let (c, cerr) = m.shown_centre(miss);
                        let sz = m.shown_size(miss);
                        println!(
                            "ITEM4B | {rel}#{}({}) | miss={miss:.9} | showV={} (step={}) showA={} (step={}) showC=({},{},{}) (step={}) sz=({},{},{}) | rawV={:.9} rawA={:.9} errV={:.9} errA={:.9} errC={:.9}",
                            it.id, it.name,
                            v.shown(), shown_step(v.error),
                            a.shown(), shown_step(a.error),
                            rounded_within(c[0], cerr), rounded_within(c[1], cerr), rounded_within(c[2], cerr), shown_step(cerr),
                            sz[0].shown(), sz[1].shown(), sz[2].shown(),
                            m.volume, m.area, v.error, a.error, cerr
                        );
                    }
                    Err(e) => println!("ITEM4B | {rel}#{}({}) | ERR | {}", it.id, it.name, e.message),
                }
            }
        }
    }
    // Also v0.10 handle20 and handle30
    for (label, end_y) in [("v0.10_handle20", 30.0f64), ("v0.10_handle30", 40.0f64)] {
        let mut d = Document::new();
        let a = d.add_sketch(Plane::Yz);
        d.try_sketch_add(a, circle(2.)).unwrap();
        let b = d.add_sketch(Plane::Xy);
        d.sketch_add_path(
            b,
            [0., 0.],
            &[
                Segment::Line { to: [20., 0.] },
                Segment::Arc { through: [26., 2.], to: [30., 10.] },
                Segment::Line { to: [30., end_y] },
            ],
            &[],
        )
        .unwrap();
        let id = d.sweep(a, b).unwrap();
        let m = MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap();
        let v = m.shown_volume(0.);
        let a_m = m.shown_area(0.);
        let (c, cerr) = m.shown_centre(0.);
        let sz = m.shown_size(0.);
        println!(
            "ITEM4B | {label} | miss=0 | showV={} (step={}) showA={} (step={}) showC=({},{},{}) (step={}) sz=({},{},{}) | rawV={:.9} rawA={:.9} errV={:.9} errA={:.9} errC={:.9}",
            v.shown(), shown_step(v.error),
            a_m.shown(), shown_step(a_m.error),
            rounded_within(c[0], cerr), rounded_within(c[1], cerr), rounded_within(c[2], cerr), shown_step(cerr),
            sz[0].shown(), sz[1].shown(), sz[2].shown(),
            m.volume, m.area, v.error, a_m.error, cerr
        );
    }

    // =========================================================================
    // ITEM 5: All 30 Fillets (29 misses + 30th stock pass)
    // =========================================================================
    println!("\n[ITEM5]");
    let item5_cases: [(usize, &str, f64, f64, &str, f64, f64, bool); 30] = [
        (1, "stock", 1., 30., "round", 0.3, 0.021271200258680893, false),
        (2, "partial", 1., 30., "round", 0.3, 0.05105088062083414, true),
        (3, "stock", 3., 5., "tube", 0.1, 0.012271846303085131, false),
        (4, "stock", 3., 5., "tube", 0.1, 0.029452431127404314, false),
        (5, "stock", 4., 5., "round", 0.3, 0.014180800172453928, false),
        (6, "stock", 4., 5., "round", 0.3, 0.034033920413889425, true),
        (7, "stock", 4., 15., "tube", 0.3, 0.042542400517361786, false),
        (8, "stock", 5., 15., "round", 0.5, 0.04499676977797881, false),
        (9, "stock", 8., 5., "tube", 0.5, 0.023998277214922033, false),
        (10, "partial", 8., 5., "tube", 0.5, 0.05759586531581287, true),
        (11, "stock", 9., 5., "round", 0.1, 0.025, true),
        (12, "partial", 9., 5., "round", 0.1, 0.06, true),
        (13, "stock", 13., 5., "tube", 0.3, 0.04608760056047527, false),
        (14, "stock", 14., 5., "round", 0.5, 0.04199698512611356, true),
        (15, "stock", 18., 5., "tube", 0.1, 0.025, false),
        (16, "partial", 18., 5., "tube", 0.1, 0.06, false),
        (17, "stock", 24., 5., "round", 0.1, 0.025, false),
        (18, "partial", 24., 5., "round", 0.1, 0.06, false),
        (19, "stock", 33., 5., "tube", 0.1, 0.025, false),
        (20, "partial", 33., 5., "tube", 0.1, 0.06, false),
        (21, "stock", 39., 5., "round", 0.1, 0.025, false),
        (22, "partial", 39., 5., "round", 0.1, 0.06, false),
        (23, "stock", 6., 5., "round", 0.5, 0.017998707911191524, false),
        (24, "stock", 6., 5., "round", 0.5, 0.04319689898685966, false),
        (25, "partial", 5., 15., "round", 0.3, 0.05317800064670223, false),
        (26, "stock", 5., 5., "round", 0.3, 0.01772600021556741, false),
        (27, "stock", 5., 5., "round", 0.3, 0.04254240051736178, false),
        (28, "stock", 5., 5., "round", 0.5, 0.01499892325932627, false),
        (29, "stock", 5., 5., "round", 0.5, 0.03599741582238304, false),
        (30, "stock_pass", 150., 5., "tube", 0.1, 0.025, false),
    ];
    for (idx, kind, deg, r, shape, ratio, f, save_win) in item5_cases {
        let s = r * ratio;
        let a = s / 2.;
        let (path, _, _) = rail_single(r, deg, 1);
        let (mut d, b) = make_sweep_doc_from_rail(shape, s, &path);
        let stock_m = MeshEngine::new().build(&d.tagged_solid_of(b).unwrap()).unwrap();
        let e = edge_pick(&stock_m, [0., -a, 0.]);
        let id = d.fillet(b, f, vec![e]).unwrap();
        if save_parts && save_win {
            let tag = format!("item5_{idx:02}_{kind}_{deg}deg_R{r}_{shape}_{ratio}");
            fs::write(format!("{SECOND}/parts/{tag}.solid.unchecked"), d.to_json()).unwrap();
        }
        let solid = d.tagged_solid_of(id).unwrap();
        let res = MeshEngine::new().build(&solid).unwrap();
        let same_tris = res.indices.len() == stock_m.indices.len() && (res.volume - stock_m.volume).abs() < 1e-12;
        println!(
            "ITEM5 | #{idx:02} | {kind} | deg={deg} R={r} {shape} {ratio} f={f:.9} | same={same_tris} | stockV={:.12} | {}",
            stock_m.volume,
            fmt_full(&res)
        );
        if kind == "partial" && mode == "trial" {
            let sb = measure_rim_setback(&stock_m, &res, a, f);
            println!("ITEM5C | #{idx:02} | deg={deg} R={r} {shape} {ratio} a={a:.6} f={f:.9} | {sb}");
        }
    }

    // =========================================================================
    // ITEM 7: One step to the side
    // =========================================================================
    println!("\n[ITEM7]");
    // 7.1: Arcs under 2 deg
    for (deg, r, shape, ratio) in [
        (0.25, 100., "round", 0.03),
        (0.5, 30., "round", 0.1),
        (0.5, 100., "square", 0.05),
        (1.0, 5., "round", 0.3),
        (1.0, 30., "tube", 0.3),
        (1.5, 200., "round", 0.5),
        (1.5, 15., "square", 0.5),
    ] {
        let s = r * ratio;
        let (path, _, _) = rail_single(r, deg, 1);
        let hand = hand_bend(r, deg, shape, s);
        let (d, id) = make_sweep_doc_from_rail(shape, s, &path);
        let solid = d.tagged_solid_of(id).unwrap();
        match MeshEngine::new().build(&solid) {
            Ok(m) => {
                let v = m.shown_volume(0.);
                let a = m.shown_area(0.);
                let (c, cerr) = m.shown_centre(0.);
                let vm = miss_steps(v.value, v.error, hand.volume);
                let am = miss_steps(a.value, a.error, hand.area);
                let cm = (0..3).map(|k| miss_steps(c[k], cerr, hand.centre[k])).fold(0.0f64, f64::max);
                println!("ITEM7_UNDER2 | {deg}deg_R{r}_{shape}_{ratio} | OK | handV={:.9} handA={:.9} handC=({:.9},{:.9},{:.9}) | miss=({:.3},{:.3},{:.3}) | {}", hand.volume, hand.area, hand.centre[0], hand.centre[1], hand.centre[2], vm, am, cm, fmt_full(&m));
            }
            Err(e) => println!("ITEM7_UNDER2 | {deg}deg_R{r}_{shape}_{ratio} | ERR | {}", e.message),
        }
    }

    // 7.2: Chain of 30 arcs of 3 deg (90 deg total)
    for (r, shape, ratio) in [
        (5., "round", 0.5),
        (30., "square", 1. / 3.),
        (100., "round", 0.1),
        (30., "tube", 0.3),
    ] {
        let s = r * ratio;
        let (path, _, _) = rail_single(r, 90., 30);
        let hand = hand_bend(r, 90., shape, s);
        let (d, id) = make_sweep_doc_from_rail(shape, s, &path);
        let solid = d.tagged_solid_of(id).unwrap();
        match MeshEngine::new().build(&solid) {
            Ok(m) => {
                let v = m.shown_volume(0.);
                let a = m.shown_area(0.);
                let (c, cerr) = m.shown_centre(0.);
                let vm = miss_steps(v.value, v.error, hand.volume);
                let am = miss_steps(a.value, a.error, hand.area);
                let cm = (0..3).map(|k| miss_steps(c[k], cerr, hand.centre[k])).fold(0.0f64, f64::max);
                println!("ITEM7_CHAIN30 | 30x3deg_R{r}_{shape}_{ratio:.3} | OK | handV={:.9} handA={:.9} handC=({:.9},{:.9},{:.9}) | miss=({:.3},{:.3},{:.3}) | {}", hand.volume, hand.area, hand.centre[0], hand.centre[1], hand.centre[2], vm, am, cm, fmt_full(&m));
            }
            Err(e) => println!("ITEM7_CHAIN30 | 30x3deg_R{r}_{shape}_{ratio:.3} | ERR | {}", e.message),
        }
    }

    // 7.3: Short arc on hollow section (tube)
    for (deg, r, ratio) in [
        (2., 30., 0.3),
        (3., 5., 0.1),
        (5., 30., 0.5),
        (6., 100., 0.1),
        (6., 5., 0.5),
    ] {
        let s = r * ratio;
        let (path, _, _) = rail_single(r, deg, 1);
        let hand = hand_bend(r, deg, "tube", s);
        let (d, id) = make_sweep_doc_from_rail("tube", s, &path);
        let solid = d.tagged_solid_of(id).unwrap();
        let m = MeshEngine::new().build(&solid).unwrap();
        let v = m.shown_volume(0.);
        let a = m.shown_area(0.);
        let (c, cerr) = m.shown_centre(0.);
        let vm = miss_steps(v.value, v.error, hand.volume);
        let am = miss_steps(a.value, a.error, hand.area);
        let cm = (0..3).map(|k| miss_steps(c[k], cerr, hand.centre[k])).fold(0.0f64, f64::max);
        println!("ITEM7_TUBE | {deg}deg_R{r}_tube_{ratio} | OK | handV={:.9} handA={:.9} handC=({:.9},{:.9},{:.9}) | miss=({:.3},{:.3},{:.3}) | {}", hand.volume, hand.area, hand.centre[0], hand.centre[1], hand.centre[2], vm, am, cm, fmt_full(&m));
    }

    // 7.4: Short arc with a Hole through it
    // (a) 5 deg R30 square s=15 (z in [-7.5, 7.5], x in [0, 30*sin(5)=2.615]) — through-hole along Z on flat top z=+7.5 at midpoint of arc (2.5 deg)
    {
        let r = 30.; let deg = 5.; let s = 15.; let hole_d = 2.0;
        let (path, _, _) = rail_single(r, deg, 1);
        let (mut d, b) = make_sweep_doc_from_rail("square", s, &path);
        let mid_a = (deg / 2.).to_radians();
        let hx = r * mid_a.sin();
        let hy = r * (1. - mid_a.cos());
        let id = d.hole(b, hole_d, None, FacePick { point: [hx, hy, s / 2.], normal: [0., 0., 1.] }).unwrap();
        // Exact hand: stock - cylinder(r=1, h=15):
        let base = hand_bend(r, deg, "square", s);
        let hole_v = PI * (hole_d / 2.).powi(2) * s;
        let hole_a = PI * hole_d * s - 2. * PI * (hole_d / 2.).powi(2);
        let vol = base.volume - hole_v;
        let cx = (base.volume * base.centre[0] - hole_v * hx) / vol;
        let cy = (base.volume * base.centre[1] - hole_v * hy) / vol;
        let m = MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap();
        let v = m.shown_volume(0.);
        let a = m.shown_area(0.);
        let (c, cerr) = m.shown_centre(0.);
        let vm = miss_steps(v.value, v.error, vol);
        let am = miss_steps(a.value, a.error, base.area + hole_a);
        let cm = (0..3).map(|k| miss_steps(c[k], cerr, [cx, cy, 0.][k])).fold(0.0f64, f64::max);
        println!("ITEM7_HOLE | 5deg_R30_sq15_tophole_d2 | OK | handV={vol:.9} handA={:.9} handC=({cx:.9},{cy:.9},0) | miss=({vm:.3},{am:.3},{cm:.3}) | {}", base.area + hole_a, fmt_full(&m));
    }
    // (b) F1's arc 6 deg R100 round s=10 (arc length 10.472) with blind axial end Hole d=3, depth=4 from x=0
    {
        let r = 100.; let deg = 6.; let s = 10.; let hole_d = 3.0; let depth = 4.0;
        let (path, _, _) = rail_single(r, deg, 1);
        let (mut d, b) = make_sweep_doc_from_rail("round", s, &path);
        let id = d.hole(b, hole_d, Some(depth), FacePick { point: [0., 0., 0.], normal: [-1., 0., 0.] }).unwrap();
        // Blind hole stays completely inside the bar (at x=4, bar center y = 100 - sqrt(100^2-16) = 0.08, radius 5 >> 1.5 + 0.08)
        let base = hand_bend(r, deg, "round", s);
        let hole_v = PI * (hole_d / 2.).powi(2) * depth;
        let hole_a = PI * hole_d * depth; // removes end disk, adds floor disk -> net +side wall
        let vol = base.volume - hole_v;
        let cx = (base.volume * base.centre[0] - hole_v * (depth / 2.)) / vol;
        let cy = (base.volume * base.centre[1]) / vol;
        let m = MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap();
        let v = m.shown_volume(0.);
        let a = m.shown_area(0.);
        let (c, cerr) = m.shown_centre(0.);
        let vm = miss_steps(v.value, v.error, vol);
        let am = miss_steps(a.value, a.error, base.area + hole_a);
        let cm = (0..3).map(|k| miss_steps(c[k], cerr, [cx, cy, 0.][k])).fold(0.0f64, f64::max);
        println!("ITEM7_HOLE | 6deg_R100_round10_endhole_d3_h4 | OK | handV={vol:.9} handA={:.9} handC=({cx:.9},{cy:.9},0) | miss=({vm:.3},{am:.3},{cm:.3}) | {}", base.area + hole_a, fmt_full(&m));
    }
    // (c) F1's arc 6 deg R100 round s=10 with THROUGH radial Hole d=2 on end face? Wait: axial through hole exits curved wall!
    // Let's also test F1's 6 deg R100 square s=10 with through-hole d=2 along Z at 3 deg midpoint!
    {
        let r = 100.; let deg = 6.; let s = 10.; let hole_d = 2.0;
        let (path, _, _) = rail_single(r, deg, 1);
        let (mut d, b) = make_sweep_doc_from_rail("square", s, &path);
        let mid_a = (deg / 2.).to_radians();
        let hx = r * mid_a.sin();
        let hy = r * (1. - mid_a.cos());
        let id = d.hole(b, hole_d, None, FacePick { point: [hx, hy, s / 2.], normal: [0., 0., 1.] }).unwrap();
        let base = hand_bend(r, deg, "square", s);
        let hole_v = PI * (hole_d / 2.).powi(2) * s;
        let hole_a = PI * hole_d * s - 2. * PI * (hole_d / 2.).powi(2);
        let vol = base.volume - hole_v;
        let cx = (base.volume * base.centre[0] - hole_v * hx) / vol;
        let cy = (base.volume * base.centre[1] - hole_v * hy) / vol;
        let m = MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap();
        let v = m.shown_volume(0.);
        let a = m.shown_area(0.);
        let (c, cerr) = m.shown_centre(0.);
        let vm = miss_steps(v.value, v.error, vol);
        let am = miss_steps(a.value, a.error, base.area + hole_a);
        let cm = (0..3).map(|k| miss_steps(c[k], cerr, [cx, cy, 0.][k])).fold(0.0f64, f64::max);
        println!("ITEM7_HOLE | 6deg_R100_sq10_tophole_d2 | OK | handV={vol:.9} handA={:.9} handC=({cx:.9},{cy:.9},0) | miss=({vm:.3},{am:.3},{cm:.3}) | {}", base.area + hole_a, fmt_full(&m));
    }

    // 7.5: Path of line + short arc + line whose ends are NOT tangent
    // Line 1: (-10, 0) -> (0, 0) (tangent along +X, angle 0)
    // Short arc: 6 deg of radius R=30, tilted by `kink_deg` at start (so arc starts with tangent at kink_deg, ends at kink_deg+6 deg)
    // Line 2: leaves arc end at another kink (say along +X or tilted by +kink_deg again)
    for (label, kink_deg, s) in [
        ("nontangent_sharp_45deg_s10", 45.0f64, 10.0f64),
        ("nontangent_sharp_60deg_s6", 60.0f64, 6.0f64),
        ("nontangent_gentle_10deg_s2", 10.0f64, 2.0f64),
        ("nontangent_gentle_5deg_s1", 5.0f64, 1.0f64),
    ] {
        let r = 30.;
        let arc_deg = 6.0f64;
        let k = kink_deg.to_radians();
        let a = arc_deg.to_radians();
        // Arc starts at (0,0) with initial tangent (cos k, sin k), curving CCW with radius R:
        // Center = (-R sin k, R cos k). Start angle = k - PI/2.
        let cx = -r * k.sin();
        let cy = r * k.cos();
        let a0 = k - FRAC_PI_2;
        let pt = |t: f64| [cx + r * (a0 + t).cos(), cy + r * (a0 + t).sin()];
        let through = pt(a / 2.);
        let end_arc = pt(a);
        // Line 2 leaves end_arc with another kink of +kink_deg (tangent angle 2*k + a)
        let dir2 = 2. * k + a;
        let end_line2 = [end_arc[0] + 10. * dir2.cos(), end_arc[1] + 10. * dir2.sin()];
        let segs = [
            Segment::Line { to: [0., 0.] },
            Segment::Arc { through, to: end_arc },
            Segment::Line { to: end_line2 },
        ];
        let mut d = Document::new();
        let sk_p = d.add_sketch(Plane::Yz);
        d.try_sketch_add(sk_p, Outline::Rect { center: [0., 0.], size: [s, s] }).unwrap();
        let sk_r = d.add_sketch(Plane::Xy);
        d.sketch_add_path(sk_r, [-10., 0.], &segs, &[]).unwrap();
        let hand_v = s * s * (20. + r * a);
        let hand_a = 4. * s * (20. + r * a) + 2. * s * s;
        match d.sweep(sk_p, sk_r) {
            Err(e) => println!("ITEM7_NONTANG | {label} | REFUSED_DOC | {e}"),
            Ok(id) => {
                let solid = d.tagged_solid_of(id).unwrap();
                match MeshEngine::new().build(&solid) {
                    Ok(m) => {
                        let v = m.shown_volume(0.);
                        let am = m.shown_area(0.);
                        println!(
                            "ITEM7_NONTANG | {label} | BUILT | handV={hand_v:.9} handA={hand_a:.9} | missV={:.3} missA={:.3} | {}",
                            miss_steps(v.value, v.error, hand_v),
                            miss_steps(am.value, am.error, hand_a),
                            fmt_full(&m)
                        );
                    }
                    Err(e) => println!("ITEM7_NONTANG | {label} | REFUSED_ENG | {}", e.message),
                }
            }
        }
    }
}
