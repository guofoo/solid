use solid_engine::{
    BoolMode, Engine, FacePick, Mesh, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment,
    SketchFrame, Solid, SweepPath, P3,
};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::fs::File;
use std::io::{BufWriter, Write};

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm(a: P3) -> f64 {
    dot(a, a).sqrt()
}

fn non_manifold_edges(mesh: &Mesh) -> usize {
    let mut edge_cnt: HashMap<([i64; 3], [i64; 3]), i32> = HashMap::new();
    let key = |p: [f64; 3]| {
        [
            (p[0] * 1e5).round() as i64,
            (p[1] * 1e5).round() as i64,
            (p[2] * 1e5).round() as i64,
        ]
    };
    for (_, [a, b, c]) in mesh.face_triangles() {
        let (ka, kb, kc) = (key(a), key(b), key(c));
        for (u, v) in [(ka, kb), (kb, kc), (kc, ka)] {
            if u == v {
                continue;
            }
            let (k, s) = if u < v { ((u, v), 1) } else { ((v, u), -1) };
            *edge_cnt.entry(k).or_insert(0) += s;
        }
    }
    edge_cnt.values().filter(|&&v| v != 0).count()
}

fn point_tri_dist2(p: P3, a: P3, b: P3, c: P3) -> f64 {
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0. && d2 <= 0. {
        return dot(ap, ap);
    }
    let bp = sub(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0. && d4 <= d3 {
        return dot(bp, bp);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0. && d1 >= 0. && d3 <= 0. {
        let v = d1 / (d1 - d3);
        let d = sub(p, [a[0] + v * ab[0], a[1] + v * ab[1], a[2] + v * ab[2]]);
        return dot(d, d);
    }
    let cp = sub(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0. && d5 <= d6 {
        return dot(cp, cp);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0. && d2 >= 0. && d6 <= 0. {
        let w = d2 / (d2 - d6);
        let d = sub(p, [a[0] + w * ac[0], a[1] + w * ac[1], a[2] + w * ac[2]]);
        return dot(d, d);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0. && (d4 - d3) >= 0. && (d5 - d6) >= 0. {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        let d = sub(
            p,
            [
                b[0] + w * (c[0] - b[0]),
                b[1] + w * (c[1] - b[1]),
                b[2] + w * (c[2] - b[2]),
            ],
        );
        return dot(d, d);
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    let q = [
        a[0] + ab[0] * v + ac[0] * w,
        a[1] + ab[1] * v + ac[1] * w,
        a[2] + ab[2] * v + ac[2] * w,
    ];
    let d = sub(p, q);
    dot(d, d)
}

fn mesh_dist(mesh: &Mesh, p: P3) -> f64 {
    let mut best2 = f64::INFINITY;
    for (_, [a, b, c]) in mesh.face_triangles() {
        let d2 = point_tri_dist2(p, a, b, c);
        if d2 < best2 {
            best2 = d2;
        }
    }
    best2.sqrt()
}

/// Snap f32 display edge coordinates back to the stock mesh's exact f64 source_positions
/// so we measure the true f64 noise seen by `finish::chain_still_on_mesh`, not f32 rounding.
fn exact_verts(mesh: &Mesh) -> Vec<P3> {
    let mut seen: HashMap<[u64; 3], P3> = HashMap::new();
    for (_, tri) in mesh.face_triangles() {
        for p in tri {
            seen.insert([p[0].to_bits(), p[1].to_bits(), p[2].to_bits()], p);
        }
    }
    seen.into_values().collect()
}

fn snap_f64(verts: &[P3], p: [f32; 3]) -> P3 {
    let q = [p[0] as f64, p[1] as f64, p[2] as f64];
    let mut best = q;
    let mut best_d2 = f64::INFINITY;
    for &v in verts {
        let d = sub(v, q);
        let d2 = dot(d, d);
        if d2 < best_d2 {
            best_d2 = d2;
            best = v;
        }
    }
    if best_d2 < 1e-8 { best } else { q }
}

/// Sample up to 16 interior segment midpoints along edge `edge_id` of `stock_mesh`
/// (matching `chain_still_on_mesh`'s margin logic) and return (min_dist, max_dist) to `result`.
fn chain_sample_dists(stock: &Mesh, stock_verts: &[P3], edge_id: usize, result: &Mesh, size: f64, round: bool) -> (f64, f64, usize) {
    let mut segs: Vec<(P3, f64)> = Vec::new();
    let mut total = 0.0_f64;
    for (seg, &id) in stock.edges.iter().zip(&stock.edge_of) {
        if id as usize != edge_id {
            continue;
        }
        let a = snap_f64(stock_verts, seg[0]);
        let b = snap_f64(stock_verts, seg[1]);
        let len = norm(sub(b, a));
        if len <= 1e-12 {
            continue;
        }
        let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.5 * (a[2] + b[2])];
        segs.push((mid, total + 0.5 * len));
        total += len;
    }
    if segs.is_empty() {
        return (f64::NAN, f64::NAN, 0);
    }
    let closed = stock.edge_info[edge_id].closed;
    let margin = (0.5 * size).min(0.25 * total);
    let interior: Vec<_> = if closed {
        segs.iter().collect()
    } else {
        let kept: Vec<_> = segs.iter().filter(|(_, s)| *s >= margin && *s <= total - margin).collect();
        if kept.is_empty() {
            let target = 0.5 * total;
            vec![segs.iter().min_by(|a, b| (a.1 - target).abs().total_cmp(&(b.1 - target).abs())).unwrap()]
        } else {
            kept
        }
    };
    let n = interior.len();
    let sample_count = n.min(16);
    let mut mn = f64::INFINITY;
    let mut mx = 0.0_f64;
    for k in 0..sample_count {
        let idx = if sample_count == 1 { 0 } else { k * (n - 1) / (sample_count - 1) };
        let d = mesh_dist(result, interior[idx].0);
        mn = mn.min(d);
        mx = mx.max(d);
    }
    let _ = round;
    (mn, mx, sample_count)
}

fn reg_polygon_prism(n: usize, r: f64, h: f64) -> Solid {
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let th = 2.0 * PI * (i as f64) / (n as f64);
        pts.push([r * th.cos(), r * th.sin()]);
    }
    let mut segments = Vec::with_capacity(n);
    for i in 1..n {
        segments.push(Segment::Line { to: pts[i] });
    }
    segments.push(Segment::Line { to: pts[0] });
    Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path { start: pts[0], segments }],
        },
        plane: Plane::Xy,
        height: h,
        both: false,
    }
}

fn loft_3sec_taper() -> Solid {
    let sec = |z: f64, w: f64| ProfileSection {
        frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, w] }] },
    };
    Solid::Loft {
        sections: vec![sec(0., 20.), sec(10., 16.), sec(20., 12.)],
    }
}

fn loft_3sec() -> Solid {
    let sec = |z: f64, w: f64| ProfileSection {
        frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, w] }] },
    };
    Solid::Loft {
        sections: vec![sec(0., 20.), sec(10., 16.), sec(20., 20.)],
    }
}

fn bent_sweep(w: f64, h: f64, r: f64, deg: f64) -> Solid {
    let rad = deg.to_radians();
    let mid = 0.5 * rad;
    let prof = ProfileSection {
        frame: SketchFrame { plane: Plane::Xz, position: [r, 0., 0.], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, h] }] },
    };
    let path = SweepPath {
        frame: SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: [0.; 3] },
        start: [r, 0.],
        segments: vec![Segment::Arc {
            through: [r * mid.cos(), r * mid.sin()],
            to: [r * rad.cos(), r * rad.sin()],
        }],
        closed: false,
    };
    Solid::Sweep { profile: Box::new(prof), path: Box::new(path) }
}

fn bent_sweep_l(r: f64, deg: f64) -> Solid {
    let rad = deg.to_radians();
    let mid = 0.5 * rad;
    let prof = ProfileSection {
        frame: SketchFrame { plane: Plane::Xz, position: [r, 0., 0.], rotation: [0.; 3] },
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [-5., -5.],
                segments: vec![
                    Segment::Line { to: [5., -5.] },
                    Segment::Line { to: [5., 0.] },
                    Segment::Line { to: [0., 0.] },
                    Segment::Line { to: [0., 5.] },
                    Segment::Line { to: [-5., 5.] },
                    Segment::Line { to: [-5., -5.] },
                ],
            }],
        },
    };
    let path = SweepPath {
        frame: SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: [0.; 3] },
        start: [r, 0.],
        segments: vec![Segment::Arc {
            through: [r * mid.cos(), r * mid.sin()],
            to: [r * rad.cos(), r * rad.sin()],
        }],
        closed: false,
    };
    Solid::Sweep { profile: Box::new(prof), path: Box::new(path) }
}

fn hand_expected(size: f64, bend_deg: f64, round: bool) -> f64 {
    let half = 0.5 * bend_deg.to_radians();
    if round {
        size * (1.0 / half.cos() - 1.0)
    } else {
        size * half.sin()
    }
}

fn main() {
    let tag = std::env::args().nth(1).unwrap_or_else(|| "head".into());
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3";

    // =========================================================================
    // PART 1A: Tiny-size table from lists
    // =========================================================================
    let sizes = [1e-7_f64, 1e-6, 1e-5, 2e-5, 5e-5, 1e-4, 1e-3];
    let stocks: Vec<(&str, Solid, P3, f64)> = vec![
        ("prism_60deg_bend", reg_polygon_prism(6, 20., 20.), [20., 0., 10.], 60.0),
        (
            "box_90deg_bend",
            Solid::Placed {
                solid: Box::new(Solid::Box { size: [20., 20., 20.] }),
                position: [10., 10., 10.],
                rotation: [0.; 3],
            },
            [10., 20., 20.],
            90.0,
        ),
        ("prism_120deg_bend", reg_polygon_prism(3, 20., 20.), [20., 0., 10.], 120.0),
        ("loft_3sec_cap", loft_3sec(), [0., 10., 0.], (-1.0_f64 / 26.0_f64.sqrt()).acos().to_degrees()),
        ("loft_3sec_side", loft_3sec_taper(), [9., 9., 5.], (1.0_f64 / 26.0).acos().to_degrees()),
    ];

    let tiny_path = format!("{out_dir}/round3_tiny_{tag}.tsv");
    let mut w = BufWriter::new(File::create(&tiny_path).unwrap());
    writeln!(
        w,
        "build\troute\tstock\tbend_deg\ttool\tsize\thand_expected\tstatus\texact\tclosed\tmid_dist\tratio\traw_vol\tshown_vol\tshown_err\tmsg"
    )
    .unwrap();

    let mut eng_app = MeshEngine::new();
    let mut eng_mo = MeshEngine::mesh_only();

    for (stock_name, solid, pick, bend_deg) in &stocks {
        for round in [false, true] {
            let tool = if round { "Fillet" } else { "Chamfer" };
            for &size in &sizes {
                let exp = hand_expected(size, *bend_deg, round);
                let feature = if round {
                    Solid::Fillet { solid: Box::new(solid.clone()), radius: size, edges: vec![*pick] }
                } else {
                    Solid::Chamfer { solid: Box::new(solid.clone()), size, edges: vec![*pick] }
                };
                for (route, res) in [("app", eng_app.build(&feature)), ("mesh_only", eng_mo.build(&feature))] {
                    match res {
                        Ok(mesh) => {
                            let closed = non_manifold_edges(&mesh) == 0;
                            let d = mesh_dist(&mesh, *pick);
                            let ratio = d / exp;
                            let sv = mesh.shown_volume(0.);
                            writeln!(
                                w,
                                "{tag}\t{route}\t{stock_name}\t{bend_deg:.4}\t{tool}\t{size:e}\t{exp:.9e}\tok\t{}\t{closed}\t{d:.9e}\t{ratio:.4}\t{:.6}\t{:.6}\t{:.6}\t",
                                mesh.exact, mesh.volume, sv.value, sv.error
                            )
                            .unwrap();
                        }
                        Err(e) => {
                            let msg = e.message.replace(['\t', '\n', '\r'], " ");
                            writeln!(
                                w,
                                "{tag}\t{route}\t{stock_name}\t{bend_deg:.4}\t{tool}\t{size:e}\t{exp:.9e}\terr\t-\t-\t-\t-\t-\t-\t-\t{msg}"
                            )
                            .unwrap();
                        }
                    }
                }
            }
        }
    }
    w.flush().unwrap();
    eprintln!("Wrote {tiny_path}");

    // =========================================================================
    // PART 1B: Unchanged-edge noise table (bent Sweeps + side-step stocks + chain stocks)
    // =========================================================================
    let noise_path = format!("{out_dir}/round3_noise_{tag}.tsv");
    let mut wn = BufWriter::new(File::create(&noise_path).unwrap());
    writeln!(
        wn,
        "build\tfamily\tstock\tedge_idx\tedge_len\ttool\tsize\tstatus\tclosed\tvol_removed\tmin_sample_dist\tmax_sample_dist\tmid_dist\tmsg"
    )
    .unwrap();

    // 8 Bent Sweep stocks (like Review CP)
    let sweeps: Vec<(&str, Solid)> = vec![
        ("sweep_sq20_r30_90", bent_sweep(20., 20., 30., 90.)),
        ("sweep_sq10_r25_90", bent_sweep(10., 10., 25., 90.)),
        ("sweep_rect20x10_r30_90", bent_sweep(20., 10., 30., 90.)),
        ("sweep_rect10x20_r30_180", bent_sweep(10., 20., 30., 180.)),
        ("sweep_sq16_r40_120", bent_sweep(16., 16., 40., 120.)),
        ("sweep_sq8_r20_180", bent_sweep(8., 8., 20., 180.)),
        ("sweep_L_r30_90", bent_sweep_l(30., 90.)),
        ("sweep_L_r25_180", bent_sweep_l(25., 180.)),
    ];

    for (sname, stock) in &sweeps {
        let sm = eng_mo.build(stock).expect("build sweep stock");
        let sverts = exact_verts(&sm);
        let n_edges = sm.edge_info.len();
        for eid in 0..n_edges {
            let pick = sm.edge_info[eid].middle;
            let elen = sm.edge_info[eid].length;
            for &(round, size) in &[(true, 0.01_f64), (true, 0.05_f64), (false, 0.01_f64)] {
                let tool = if round { "Fillet" } else { "Chamfer" };
                let feat = if round {
                    Solid::Fillet { solid: Box::new(stock.clone()), radius: size, edges: vec![pick] }
                } else {
                    Solid::Chamfer { solid: Box::new(stock.clone()), size, edges: vec![pick] }
                };
                match eng_mo.build(&feat) {
                    Ok(rm) => {
                        let closed = non_manifold_edges(&rm) == 0;
                        let dv = sm.volume - rm.volume;
                        let (mn, mx, _) = chain_sample_dists(&sm, &sverts, eid, &rm, size, round);
                        let md = mesh_dist(&rm, pick);
                        writeln!(
                            wn,
                            "{tag}\tbent_sweep\t{sname}\t{eid}\t{elen:.6}\t{tool}\t{size}\tok\t{closed}\t{dv:.9e}\t{mn:.9e}\t{mx:.9e}\t{md:.9e}\t"
                        )
                        .unwrap();
                    }
                    Err(e) => {
                        let msg = e.message.replace(['\t', '\n', '\r'], " ");
                        writeln!(
                            wn,
                            "{tag}\tbent_sweep\t{sname}\t{eid}\t{elen:.6}\t{tool}\t{size}\terr\t-\t-\t-\t-\t-\t{msg}"
                        )
                        .unwrap();
                    }
                }
            }
        }
    }

    // Side-step stocks at Fillet 0.001 (Review CP found unchanged triangles on loft/draft/shell/concave)
    let l_step = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Box { size: [20., 20., 20.] }),
        tools: vec![Solid::Placed {
            solid: Box::new(Solid::Box { size: [10., 10., 30.] }),
            position: [5., 5., 0.],
            rotation: [0.; 3],
        }],
    };
    let draft_box = Solid::DraftedExtrude {
        profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [20., 20.] }] },
        plane: Plane::Xy,
        height: 20.,
        both: false,
        draft: 5.,
    };
    let shell_box = Solid::Shell {
        solid: Box::new(Solid::Box { size: [20., 20., 20.] }),
        thickness: 2.,
        open: vec![FacePick { point: [0., 0., 10.], normal: [0., 0., 1.] }],
    };
    let cube_f2 = Solid::Fillet {
        solid: Box::new(Solid::Placed {
            solid: Box::new(Solid::Box { size: [20., 20., 20.] }),
            position: [10., 10., 10.],
            rotation: [0.; 3],
        }),
        radius: 2.,
        edges: vec![[10., 0., 20.]],
    };

    let side_cases: Vec<(&str, Solid, Vec<(bool, f64)>)> = vec![
        ("loft_3sec", loft_3sec(), vec![(true, 0.001), (true, 0.01)]),
        ("draft_box_5deg", draft_box, vec![(true, 0.001), (true, 0.01)]),
        ("shell_box_open", shell_box, vec![(true, 0.001), (true, 0.01)]),
        ("concave_L_step", l_step, vec![(true, 0.001), (true, 0.01)]),
        ("cube_fillet_r2", cube_f2, vec![(true, 0.001), (false, 2.0), (true, 2.0), (true, 3.0)]),
    ];
    for (sname, stock, ops) in &side_cases {
        let sm = eng_mo.build(stock).expect("build side stock");
        let sverts = exact_verts(&sm);
        for eid in 0..sm.edge_info.len().min(12) {
            let pick = sm.edge_info[eid].middle;
            let elen = sm.edge_info[eid].length;
            for &(round, size) in ops {
                let tool = if round { "Fillet" } else { "Chamfer" };
                let feat = if round {
                    Solid::Fillet { solid: Box::new(stock.clone()), radius: size, edges: vec![pick] }
                } else {
                    Solid::Chamfer { solid: Box::new(stock.clone()), size, edges: vec![pick] }
                };
                match eng_mo.build(&feat) {
                    Ok(rm) => {
                        let closed = non_manifold_edges(&rm) == 0;
                        let dv = sm.volume - rm.volume;
                        let (mn, mx, _) = chain_sample_dists(&sm, &sverts, eid, &rm, size, round);
                        let md = mesh_dist(&rm, pick);
                        writeln!(
                            wn,
                            "{tag}\tside_step\t{sname}\t{eid}\t{elen:.6}\t{tool}\t{size}\tok\t{closed}\t{dv:.9e}\t{mn:.9e}\t{mx:.9e}\t{md:.9e}\t"
                        )
                        .unwrap();
                    }
                    Err(e) => {
                        let msg = e.message.replace(['\t', '\n', '\r'], " ");
                        writeln!(
                            wn,
                            "{tag}\tside_step\t{sname}\t{eid}\t{elen:.6}\t{tool}\t{size}\terr\t-\t-\t-\t-\t-\t{msg}"
                        )
                        .unwrap();
                    }
                }
            }
        }
    }

    wn.flush().unwrap();
    eprintln!("Wrote {noise_path}");
}
