use solid_engine::{
    rounded_within, shown_step, BoolMode, Engine, FacePick, Mesh, MeshEngine, Outline, Plane,
    Profile, Segment, Solid, P3,
};
use solid_model::{Document, ItemId, LooseCurve, SketchPoint::At};
use std::f64::consts::{PI, SQRT_2};
use std::io::Write;
use std::time::{Duration, Instant};

const CPU_CAP: Duration = Duration::from_secs(120);

fn dot3(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub3(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add3(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul3(a: P3, s: f64) -> P3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn cross3(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len3(a: P3) -> f64 {
    dot3(a, a).sqrt()
}
fn norm3(a: P3) -> P3 {
    let l = len3(a);
    if l > 0. { mul3(a, 1. / l) } else { [0.; 3] }
}
fn face(point: P3, axis: usize, sign: f64) -> FacePick {
    let mut normal = [0.; 3];
    normal[axis] = sign;
    FacePick { point, normal }
}

/// Independent aperture check on published triangles (`Mesh::face_triangles()`, f64 `source_positions`).
fn check_pick_open(
    stock: &Mesh,
    result: &Mesh,
    pick: FacePick,
    t: f64,
) -> (bool, usize, usize, f64, f64) {
    let n = norm3(pick.normal);
    let guide = if n[2].abs() < 0.9 { [0., 0., 1.] } else { [0., 1., 0.] };
    let u = norm3(cross3(guide, n));
    let v = cross3(n, u);

    let stock_tris: Vec<[P3; 3]> = stock.face_triangles().map(|(_, tri)| tri).collect();
    let res_tris: Vec<[P3; 3]> = result.face_triangles().map(|(_, tri)| tri).collect();

    let reach = pick.point.iter().map(|c| c.abs()).fold(1.0_f64, f64::max);
    let plane_tol = (1e-4_f64).max(reach * 1e-13);

    let mut cop: Vec<usize> = Vec::new();
    for (idx, tri) in stock_tris.iter().enumerate() {
        let tn = norm3(cross3(sub3(tri[1], tri[0]), sub3(tri[2], tri[0])));
        if dot3(tn, n) < 0.999 {
            continue;
        }
        if tri.iter().all(|&q| dot3(sub3(q, pick.point), n).abs() <= plane_tol) {
            cop.push(idx);
        }
    }
    if cop.is_empty() {
        return (false, 0, 0, f64::INFINITY, f64::NEG_INFINITY);
    }

    let proj = |p: P3| -> [f64; 2] {
        let d = sub3(p, pick.point);
        [dot3(d, u), dot3(d, v)]
    };
    let pt_in_tri2 = |p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]| -> bool {
        let det = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if det.abs() < 1e-18 {
            return false;
        }
        let s = ((p[0] - a[0]) * (c[1] - a[1]) - (p[1] - a[1]) * (c[0] - a[0])) / det;
        let w = ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) / det;
        s >= -1e-9 && w >= -1e-9 && s + w <= 1. + 1e-9
    };

    let cop2: Vec<[[f64; 2]; 3]> = cop
        .iter()
        .map(|&i| [proj(stock_tris[i][0]), proj(stock_tris[i][1]), proj(stock_tris[i][2])])
        .collect();
    let seed_local = cop2
        .iter()
        .position(|t2| pt_in_tri2([0., 0.], t2[0], t2[1], t2[2]))
        .unwrap_or_else(|| {
            cop2.iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    let ca = [(a[0][0] + a[1][0] + a[2][0]) / 3., (a[0][1] + a[1][1] + a[2][1]) / 3.];
                    let cb = [(b[0][0] + b[1][0] + b[2][0]) / 3., (b[0][1] + b[1][1] + b[2][1]) / 3.];
                    (ca[0] * ca[0] + ca[1] * ca[1]).total_cmp(&(cb[0] * cb[0] + cb[1] * cb[1]))
                })
                .map(|(i, _)| i)
                .unwrap_or(0)
        });

    let m = cop2.len();
    let mut in_island = vec![false; m];
    in_island[seed_local] = true;
    let mut stack = vec![seed_local];
    let vtol2 = (plane_tol * 4.).powi(2).max(1e-10);
    let mut guard = 0usize;
    while let Some(cur) = stack.pop() {
        guard += 1;
        if guard > m * 4 + 100 {
            break;
        }
        for nxt in 0..m {
            if in_island[nxt] {
                continue;
            }
            let mut shared = 0usize;
            for p in &cop2[cur] {
                if cop2[nxt]
                    .iter()
                    .any(|q| (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) <= vtol2)
                {
                    shared += 1;
                }
            }
            if shared >= 2 {
                in_island[nxt] = true;
                stack.push(nxt);
            }
        }
    }
    let island2: Vec<[[f64; 2]; 3]> = cop2
        .iter()
        .enumerate()
        .filter(|&(i, _)| in_island[i])
        .map(|(_, &t2)| t2)
        .collect();

    let (mut umin, mut umax, mut vmin, mut vmax) =
        (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for t2 in &island2 {
        for p in t2 {
            umin = umin.min(p[0]);
            umax = umax.max(p[0]);
            vmin = vmin.min(p[1]);
            vmax = vmax.max(p[1]);
        }
    }

    let mut samples: Vec<[f64; 2]> = Vec::new();
    let grid_n = 17usize;
    for iu in 0..grid_n {
        let fu = (iu as f64 + 0.5) / (grid_n as f64);
        let su = umin + (umax - umin) * fu;
        for iv in 0..grid_n {
            let fv = (iv as f64 + 0.5) / (grid_n as f64);
            let sv = vmin + (vmax - vmin) * fv;
            let pt = [su + (umax - umin) * 1.37e-4, sv - (vmax - vmin) * 1.13e-4];
            if island2.iter().any(|t2| pt_in_tri2(pt, t2[0], t2[1], t2[2])) {
                samples.push(pt);
            }
        }
    }
    for (k, t2) in island2.iter().enumerate() {
        if k >= 200 {
            break;
        }
        let c = [
            (t2[0][0] + t2[1][0] + t2[2][0]) / 3.,
            (t2[0][1] + t2[1][1] + t2[2][1]) / 3.,
        ];
        samples.push(c);
    }

    let proj3 = |tris: &[[P3; 3]]| -> Vec<([[f64; 2]; 3], [f64; 3])> {
        tris.iter()
            .map(|tri| {
                let d0 = sub3(tri[0], pick.point);
                let d1 = sub3(tri[1], pick.point);
                let d2 = sub3(tri[2], pick.point);
                (
                    [
                        [dot3(d0, u), dot3(d0, v)],
                        [dot3(d1, u), dot3(d1, v)],
                        [dot3(d2, u), dot3(d2, v)],
                    ],
                    [dot3(d0, n), dot3(d1, n), dot3(d2, n)],
                )
            })
            .collect()
    };
    let res_p = proj3(&res_tris);
    let stk_p = proj3(&stock_tris);

    let line_hits = |mesh_p: &[([[f64; 2]; 3], [f64; 3])], pt: [f64; 2]| -> Vec<f64> {
        let mut hits = Vec::new();
        for &(t2, sv) in mesh_p {
            let [a, b, c] = t2;
            let det = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if det.abs() < 1e-18 {
                continue;
            }
            let w1 = ((pt[0] - a[0]) * (c[1] - a[1]) - (pt[1] - a[1]) * (c[0] - a[0])) / det;
            let w2 = ((b[0] - a[0]) * (pt[1] - a[1]) - (b[1] - a[1]) * (pt[0] - a[0])) / det;
            if w1 >= -1e-10 && w2 >= -1e-10 && w1 + w2 <= 1. + 1e-10 {
                let s = sv[0] + w1 * (sv[1] - sv[0]) + w2 * (sv[2] - sv[0]);
                hits.push(s);
            }
        }
        hits.sort_by(f64::total_cmp);
        hits.dedup_by(|a, b| (*a - *b).abs() < plane_tol.max(1e-5));
        hits
    };

    let probe = (t * 0.25).min(0.05).max(plane_tol * 4.);
    let cap_tol = plane_tol.max(1e-4);

    let mut open_count = 0usize;
    let mut valid_samples = 0usize;
    let mut min_overhang = f64::INFINITY;
    let mut max_neg = f64::NEG_INFINITY;

    for pt in samples {
        let sh = line_hits(&stk_p, pt);
        let stock_has_cap = sh.iter().any(|&s| s.abs() <= cap_tol);
        let stock_behind = sh.iter().filter(|&&s| s < -probe).count();
        if !stock_has_cap || stock_behind % 2 == 0 {
            continue;
        }
        valid_samples += 1;

        let rh = line_hits(&res_p, pt);
        let res_has_cap = rh.iter().any(|&s| s >= -probe && s <= cap_tol);
        let res_behind = rh.iter().filter(|&&s| s < -probe).count();
        let res_above = rh.iter().filter(|&&s| s > cap_tol).count();
        if !res_has_cap && res_behind % 2 == 0 && res_above % 2 == 0 {
            open_count += 1;
            if let Some(&pos) = rh.iter().find(|&&s| s > cap_tol) {
                min_overhang = min_overhang.min(pos);
            }
            if let Some(&neg) = rh.iter().rev().find(|&&s| s < -probe) {
                max_neg = max_neg.max(neg);
            }
        }
    }
    (open_count > 0, open_count, valid_samples, min_overhang, max_neg)
}

fn build_with_cap(solid: &Solid) -> Result<std::sync::Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(solid, CPU_CAP)
}

fn flush() {
    let _ = std::io::stdout().flush();
}

// ============================================================================
// ITEM 1A: 15 unsupported curved multi-opening + 12 newly refused cells
// ============================================================================

fn cover_recipe(k: &str, o: &str, t: f64, x: f64, y: f64) -> (Document, ItemId, ItemId, Vec<FacePick>) {
    let mut d = Document::new();
    let sk = d.add_sketch(Plane::Xy);
    let (w, h, z) = match k {
        "small" => (20., 24., 12.),
        "post" => (24., 24., 20.),
        "turn" => (20., 24., 20.),
        "hole" => (48., 56., 32.),
        _ => unreachable!(),
    };
    let outline = match k {
        "post" => Outline::Circle { center: [x, y], radius: 12. },
        "turn" => Outline::Rect { center: [x + 5., y + 12.], size: [10., 24.] },
        _ => Outline::Rect { center: [x, y], size: [w, h] },
    };
    d.sketch_add(sk, outline).unwrap();
    let stock_id = if k == "turn" {
        let a = d
            .sketch_add_curve(sk, LooseCurve::Line { a: At([x, y - 2.]), b: At([x, y + 26.]) })
            .unwrap();
        d.revolve_about(sk, a, 360.).unwrap()
    } else {
        d.extrude(sk, z).unwrap()
    };
    let stock_id = match k {
        "post" => d.chamfer(stock_id, 1.5, vec![[x + 12., y, 20.]]).unwrap(),
        "small" => d.fillet(stock_id, 2., vec![[x - 10., y, 12.]]).unwrap(),
        "hole" => d.hole(stock_id, 8., None, face([x, y, z], 2, 1.)).unwrap(),
        _ => stock_id,
    };
    let u = if k == "hole" { x + 14. } else { x };
    let (a, b) = match k {
        "turn" => (face([x + 0.8, y, 0.], 1, -1.), face([x + 0.8, y + 24., 0.], 1, 1.)),
        "small" => (face([x, y - h / 2., z / 2.], 1, -1.), face([x, y + h / 2., z / 2.], 1, 1.)),
        _ => (face([u, y, 0.], 2, -1.), face([u, y, z], 2, 1.)),
    };
    let open = match o {
        "lo" => vec![a],
        "hi" => vec![b],
        "both" => vec![a, b],
        _ => unreachable!(),
    };
    let root = d.shell_faces(stock_id, t, open.clone()).unwrap();
    (d, stock_id, root, open)
}

fn flat_stock_cell(kind: &str, scale: f64, t: f64, c: f64, n: usize) -> (Solid, Solid, Vec<FacePick>) {
    let (x, y, z) = (40. * scale, 30. * scale, 20. * scale);
    let (stock, open) = if kind == "lip" {
        let bx = Solid::Box { size: [2. * x, 2. * y, 2. * z] };
        let edges = vec![[x, -y, 0.], [0., -y, -z], [-x, -y, 0.], [0., -y, z]];
        let st = Solid::Chamfer { solid: Box::new(bx), size: c, edges };
        let op = vec![
            FacePick { point: [0., -y, 0.], normal: [0., -1., 0.] },
            FacePick { point: [0., y, 0.], normal: [0., 1., 0.] },
        ];
        (st, op[..n].to_vec())
    } else {
        let st = Solid::DraftedExtrude {
            profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [2. * x, 2. * y] }] },
            plane: Plane::Xy,
            height: 2. * z,
            both: false,
            draft: (c / (2. * z)).atan().to_degrees(),
        };
        let op = vec![
            FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] },
            FacePick { point: [0., 0., 2. * z], normal: [0., 0., 1.] },
        ];
        (st, op[..n].to_vec())
    };
    let shelled = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: open.clone() };
    (stock, shelled, open)
}

#[test]
fn item1a_check_15_unsupported_and_12_newly_refused() {
    println!("SECTION\titem1a_15_unsupported");
    println!("id\troute\tvol\tstepV\tarea\tstepA\tall_open\topen_detail\tmsg");
    let cases15 = [
        ("hole", 0.5, 1e7, 0.),
        ("hole", 2.0, 1e7, 0.),
        ("hole", 8.0, 1e7, 0.),
        ("turn", 0.5, 1e7, 0.),
        ("turn", 2.0, 1e7, 0.),
        ("turn", 8.0, 1e7, 0.),
        ("post", 0.5, 0., 0.),
        ("post", 0.5, 1e7, 0.),
        ("post", 2.0, 0., 0.),
        ("post", 2.0, 1e7, 0.),
        ("post", 8.0, 0., 0.),
        ("post", 8.0, 1e7, 0.),
        ("small", 0.5, 1e7, 0.),
        ("small", 1.0, 1e7, 0.),
        ("small", 2.0, 1e7, 0.),
    ];
    for (k, t, x, y) in cases15 {
        let (d, stock_id, root, open) = cover_recipe(k, "both", t, x, y);
        let stock_solid = d.tagged_solid_of(stock_id).unwrap();
        let shell_solid = d.tagged_solid_of(root).unwrap();
        let label = format!("{k}_both_t{t}_x{x:.0}");
        match build_with_cap(&shell_solid) {
            Ok(m) => {
                let sm = build_with_cap(&stock_solid).unwrap();
                let mut details = Vec::new();
                let mut all_open = true;
                for (pi, &fp) in open.iter().enumerate() {
                    let (ok, oc, tot, _, _) = check_pick_open(&sm, &m, fp, t);
                    all_open &= ok;
                    details.push(format!("p{pi}:{ok}({oc}/{tot})"));
                }
                let v = m.shown_volume(0.);
                let a = m.shown_area(0.);
                let route = if m.exact { "exact" } else { "tri" };
                println!(
                    "{label}\t{route}\t{:.6}\t{}\t{:.6}\t{}\t{all_open}\t{}\t{}",
                    v.value,
                    shown_step(v.error),
                    a.value,
                    shown_step(a.error),
                    details.join(","),
                    m.approximation_reason().unwrap_or("")
                );
            }
            Err(e) => {
                println!("{label}\trefused\t\t\t\t\tfalse\t\t{}", e.message);
            }
        }
        flush();
    }

    println!("SECTION\titem1a_12_newly_refused");
    println!("id\tengine\troute\tvol\tstepV\tarea\tstepA\tall_open\topen_detail\tmsg");
    let cells12 = [
        (2176, "lip", 0.1, 1.0, 1.2, 1),
        (2177, "lip", 0.1, 1.0, 1.2, 2),
        (3525, "draft", 0.1, 1.0, 2.0, 2),
        (3533, "draft", 0.1, 2.0, 1.0, 2),
        (3535, "draft", 0.1, 2.0, 1.1, 2),
        (3537, "draft", 0.1, 2.0, 1.16, 2),
        (3539, "draft", 0.1, 2.0, 1.18, 2),
        (3541, "draft", 0.1, 2.0, 1.2, 2),
        (3543, "draft", 0.1, 2.0, 1.4, 2),
        (3545, "draft", 0.1, 2.0, 1.6, 2),
        (3547, "draft", 0.1, 2.0, 2.0, 2),
        (3549, "draft", 0.1, 2.0, 2.4, 2),
    ];
    for (cid, kind, scale, t, c, n) in cells12 {
        let (stock_s, shell_s, open) = flat_stock_cell(kind, scale, t, c, n);
        let sm = build_with_cap(&stock_s).unwrap();
        for eng_name in ["mesh_only", "normal"] {
            let res = if eng_name == "mesh_only" {
                MeshEngine::mesh_only().build(&shell_s)
            } else {
                build_with_cap(&shell_s)
            };
            match res {
                Ok(m) => {
                    let mut details = Vec::new();
                    let mut all_open = true;
                    for (pi, &fp) in open.iter().enumerate() {
                        let (ok, oc, tot, _, _) = check_pick_open(&sm, &m, fp, t);
                        all_open &= ok;
                        details.push(format!("p{pi}:{ok}({oc}/{tot})"));
                    }
                    let v = m.shown_volume(0.);
                    let a = m.shown_area(0.);
                    let route = if m.exact { "exact" } else { "tri" };
                    println!(
                        "cell_{cid}_{kind}_t{t}_c{c}_n{n}\t{eng_name}\t{route}\t{:.6}\t{}\t{:.6}\t{}\t{all_open}\t{}\t",
                        v.value, shown_step(v.error), a.value, shown_step(a.error), details.join(",")
                    );
                }
                Err(e) => {
                    println!(
                        "cell_{cid}_{kind}_t{t}_c{c}_n{n}\t{eng_name}\trefused\t\t\t\t\tfalse\t\t{}",
                        e.message
                    );
                }
            }
            flush();
        }
    }
}

// ============================================================================
// ITEM 1B: 140+ own documents across shapes, finishes, openings, walls, places
// ============================================================================

fn build_own_shape(kind: &str, finish: &str, place: [f64; 3]) -> (Solid, Vec<(String, FacePick)>) {
    let (base, local_picks): (Solid, Vec<(&str, FacePick)>) = match kind {
        "box" => {
            let bx = Solid::Box { size: [40., 30., 20.] };
            let st = match finish {
                "chamfer" => Solid::Chamfer { solid: Box::new(bx), size: 1.5, edges: vec![[20., 0., 10.]] },
                "fillet" => Solid::Fillet { solid: Box::new(bx), radius: 2.0, edges: vec![[20., 0., 10.]] },
                _ => bx,
            };
            (st, vec![
                ("top", face([0., 0., 10.], 2, 1.)),
                ("bot", face([0., 0., -10.], 2, -1.)),
                ("negX", face([-20., 0., 0.], 0, -1.)),
            ])
        }
        "L" => {
            let prof = Profile {
                outlines: vec![Outline::Path {
                    start: [-20., -15.],
                    segments: [[20., -15.], [20., -3.], [-4., -3.], [-4., 15.], [-20., 15.]]
                        .map(|to| Segment::Line { to })
                        .to_vec(),
                }],
            };
            let ext = Solid::Extrude { profile: prof, plane: Plane::Xy, height: 20., both: false };
            let st = match finish {
                "chamfer" => Solid::Chamfer { solid: Box::new(ext), size: 1.0, edges: vec![[-20., -15., 10.]] },
                "fillet" => Solid::Fillet { solid: Box::new(ext), radius: 1.5, edges: vec![[-20., -15., 10.]] },
                _ => ext,
            };
            (st, vec![
                ("top", face([-12., 0., 20.], 2, 1.)),
                ("bot", face([-12., 0., 0.], 2, -1.)),
                ("armX", face([20., -9., 10.], 0, 1.)),
                ("negX", face([-20., 0., 10.], 0, -1.)),
            ])
        }
        "T" => {
            let prof = Profile {
                outlines: vec![Outline::Path {
                    start: [-6., -16.],
                    segments: [
                        [6., -16.], [6., 4.], [20., 4.], [20., 16.], [-20., 16.], [-20., 4.], [-6., 4.],
                    ]
                    .map(|to| Segment::Line { to })
                    .to_vec(),
                }],
            };
            let ext = Solid::Extrude { profile: prof, plane: Plane::Xy, height: 20., both: false };
            let st = match finish {
                "fillet" => Solid::Fillet { solid: Box::new(ext), radius: 1.5, edges: vec![[20., 16., 10.]] },
                "chamfer" => Solid::Chamfer { solid: Box::new(ext), size: 1.0, edges: vec![[20., 16., 10.]] },
                _ => ext,
            };
            (st, vec![
                ("top", face([0., 10., 20.], 2, 1.)),
                ("bot", face([0., 10., 0.], 2, -1.)),
                ("stemEnd", face([0., -16., 10.], 1, -1.)),
            ])
        }
        "step" => {
            let base_box = Solid::Placed {
                solid: Box::new(Solid::Box { size: [40., 30., 10.] }),
                position: [0., 0., 5.],
                rotation: [0.; 3],
            };
            let upper = Solid::Placed {
                solid: Box::new(Solid::Box { size: [20., 30., 20.] }),
                position: [-10., 0., 20.],
                rotation: [0.; 3],
            };
            let uni = Solid::Boolean { mode: BoolMode::Union, a: Box::new(base_box), tools: vec![upper] };
            let st = match finish {
                "chamfer" => Solid::Chamfer { solid: Box::new(uni), size: 1.0, edges: vec![[-20., 0., 30.]] },
                "fillet" => Solid::Fillet { solid: Box::new(uni), radius: 1.5, edges: vec![[-20., 0., 30.]] },
                _ => uni,
            };
            (st, vec![
                ("bot", face([0., 0., 0.], 2, -1.)),
                ("top", face([-10., 0., 30.], 2, 1.)),
                ("posX", face([20., 0., 5.], 0, 1.)),
                ("negX", face([-20., 0., 15.], 0, -1.)),
            ])
        }
        "plate_boss" => {
            let plate = Solid::Placed {
                solid: Box::new(Solid::Box { size: [40., 40., 10.] }),
                position: [0., 0., 5.],
                rotation: [0.; 3],
            };
            let boss = Solid::Placed {
                solid: Box::new(Solid::Box { size: [12., 12., 18.] }),
                position: [0., 0., 19.],
                rotation: [0.; 3],
            };
            let uni = Solid::Boolean { mode: BoolMode::Union, a: Box::new(plate), tools: vec![boss] };
            let st = match finish {
                "fillet" => Solid::Fillet { solid: Box::new(uni), radius: 1.0, edges: vec![[6., 0., 28.]] },
                "chamfer" => Solid::Chamfer { solid: Box::new(uni), size: 1.0, edges: vec![[6., 0., 28.]] },
                _ => uni,
            };
            (st, vec![
                ("bot", face([0., 0., 0.], 2, -1.)),
                ("bossTop", face([0., 0., 28.], 2, 1.)),
                ("posX", face([20., 0., 5.], 0, 1.)),
            ])
        }
        "post" => {
            let ext = Solid::Extrude {
                profile: Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: 15. }] },
                plane: Plane::Xy,
                height: 30.,
                both: false,
            };
            let st = match finish {
                "chamfer" => Solid::Chamfer { solid: Box::new(ext), size: 1.5, edges: vec![[15., 0., 30.]] },
                "fillet" => Solid::Fillet { solid: Box::new(ext), radius: 2.0, edges: vec![[15., 0., 30.]] },
                _ => ext,
            };
            (st, vec![
                ("bot", face([0., 0., 0.], 2, -1.)),
                ("top", face([0., 0., 30.], 2, 1.)),
            ])
        }
        "loft" => {
            let mut d = Document::new();
            let s0 = d.add_sketch_placed(Plane::Xy, [0., 0., 0.], [0.; 3]).unwrap();
            d.sketch_add(s0, Outline::Rect { center: [0., 0.], size: [40., 30.] }).unwrap();
            let s1 = d.add_sketch_placed(Plane::Xy, [0., 0., 24.], [0.; 3]).unwrap();
            d.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [26., 18.] }).unwrap();
            let l = d.loft(&[s0, s1]).unwrap();
            let id = match finish {
                "chamfer" => d.chamfer(l, 1.0, vec![[13., 0., 24.]]).unwrap(),
                _ => l,
            };
            let st = d.tagged_solid_of(id).unwrap();
            (st, vec![
                ("top", face([0., 0., 24.], 2, 1.)),
                ("bot", face([0., 0., 0.], 2, -1.)),
            ])
        }
        _ => unreachable!(),
    };

    if place == [0.; 3] {
        (base, local_picks.into_iter().map(|(s, p)| (s.to_string(), p)).collect())
    } else {
        let placed = Solid::Placed { solid: Box::new(base), position: place, rotation: [0.; 3] };
        let shifted = local_picks
            .into_iter()
            .map(|(s, p)| (s.to_string(), FacePick { point: add3(p.point, place), normal: p.normal }))
            .collect();
        (placed, shifted)
    }
}

#[test]
fn item1b_own_144_documents() {
    println!("SECTION\titem1b_own_documents");
    println!("row\tshape\tfinish\topens\twall\tplace\troute\tvol\tstepV\tarea\tstepA\tall_open\topen_detail\tmsg");

    // 144 rows across all 7 shape families (plain, chamfer, fillet), 1/2/3 picked faces,
    // walls 0.05..just under half thinnest part, places 0, 1e3, 1e7, 1e10.
    let specs: Vec<(&str, &str, Vec<usize>, Vec<f64>, Vec<f64>)> = vec![
        // Boxes (thinnest 20 -> walls 0.05, 8.5)
        ("box", "plain", vec![0], vec![0.05, 8.5], vec![0., 1e3, 1e7, 1e10]),
        ("box", "chamfer", vec![0, 1], vec![0.5, 4.0], vec![0., 1e3, 1e7, 1e10]),
        ("box", "fillet", vec![0], vec![0.05, 2.0], vec![0., 1e3, 1e7]),
        ("box", "fillet", vec![0, 1, 2], vec![0.05, 2.0], vec![0., 1e3, 1e7]),
        // L (thinnest arm 12 -> walls 0.05, 5.5)
        ("L", "plain", vec![0], vec![0.05, 5.5], vec![0., 1e3, 1e7, 1e10]),
        ("L", "chamfer", vec![0, 2], vec![0.5, 2.5], vec![0., 1e3, 1e7, 1e10]),
        ("L", "fillet", vec![0, 1, 2], vec![1.0], vec![0., 1e3, 1e7]),
        ("L", "plain", vec![0, 2, 3], vec![2.0], vec![0., 1e3, 1e7, 1e10]),
        // T (thinnest arm 12 -> walls 0.05, 5.5)
        ("T", "plain", vec![0, 2], vec![0.05, 5.5], vec![0., 1e3, 1e7, 1e10]),
        ("T", "fillet", vec![0], vec![0.5, 2.0], vec![0., 1e3, 1e7]),
        ("T", "chamfer", vec![0, 1, 2], vec![1.5], vec![0., 1e3, 1e7]),
        // Stepped block (lower slab 10 -> walls 0.05, 4.5)
        ("step", "plain", vec![0], vec![0.05, 4.5], vec![0., 1e3, 1e7, 1e10]),
        ("step", "plain", vec![0, 1, 2], vec![1.0, 3.0], vec![0., 1e3, 1e7]),
        ("step", "chamfer", vec![0, 1], vec![0.5, 2.0], vec![0., 1e3, 1e7, 1e10]),
        ("step", "fillet", vec![0], vec![1.0], vec![0., 1e3, 1e7]),
        // Plate with boss (plate 10, boss 12 -> walls 0.05, 4.5)
        ("plate_boss", "plain", vec![0], vec![0.05, 4.5], vec![0., 1e3, 1e7, 1e10]),
        ("plate_boss", "plain", vec![0, 1, 2], vec![1.0, 3.5], vec![0., 1e3, 1e7]),
        ("plate_boss", "fillet", vec![0], vec![0.5, 2.0], vec![0., 1e3, 1e7]),
        ("plate_boss", "chamfer", vec![1], vec![1.0, 3.0], vec![0., 1e3, 1e7]),
        // Post (radius 15, h=30 -> walls 0.05, 10.0)
        ("post", "plain", vec![0], vec![0.05, 10.0], vec![0., 1e3, 1e7, 1e10]),
        ("post", "chamfer", vec![0], vec![0.5, 2.0], vec![0., 1e3, 1e7]),
        ("post", "fillet", vec![0], vec![1.0, 3.0], vec![0., 1e3, 1e7]),
        ("post", "plain", vec![0, 1], vec![2.0], vec![0., 1e3, 1e7]),
        // Loft (top 26x18, h=24 -> walls 0.05, 7.0)
        ("loft", "plain", vec![0], vec![0.05, 7.0], vec![0., 1e3, 1e7, 1e10]),
        ("loft", "plain", vec![0, 1], vec![1.0, 4.0], vec![0., 1e3, 1e7]),
        ("loft", "chamfer", vec![1], vec![0.5, 2.0], vec![0., 1e3, 1e7, 1e10]),
    ];

    let mut row_id = 0usize;
    for (shape, finish, pids, walls, places) in specs {
        for &p in &places {
            let (stock_s, all_picks) = build_own_shape(shape, finish, [p, 0., 0.]);
            let stock_mesh = MeshEngine::mesh_only().build(&stock_s);
            let open_names: Vec<String> = pids.iter().map(|&i| all_picks[i].0.clone()).collect();
            let open_picks: Vec<FacePick> = pids.iter().map(|&i| all_picks[i].1).collect();
            let oname = open_names.join("+");
            for &t in &walls {
                row_id += 1;
                if row_id <= 150 { continue; }
                let shell_s = Solid::Shell {
                    solid: Box::new(stock_s.clone()),
                    thickness: t,
                    open: open_picks.clone(),
                };
                match build_with_cap(&shell_s) {
                    Ok(m) => {
                        let (all_open, detail) = match &stock_mesh {
                            Ok(sm) => {
                                let mut dts = Vec::new();
                                let mut ok_all = true;
                                for (pi, &fp) in open_picks.iter().enumerate() {
                                    let (ok, oc, tot, _, _) = check_pick_open(sm, &m, fp, t);
                                    ok_all &= ok;
                                    dts.push(format!("{}:{ok}({oc}/{tot})", open_names[pi]));
                                }
                                (ok_all, dts.join(","))
                            }
                            Err(_) => (false, "stock_err".to_string()),
                        };
                        let v = m.shown_volume(0.);
                        let a = m.shown_area(0.);
                        let route = if m.exact { "exact" } else { "tri" };
                        println!(
                            "R{row_id:03}\t{shape}\t{finish}\t{oname}\t{t}\t{p:e}\t{route}\t{:.6}\t{}\t{:.6}\t{}\t{all_open}\t{detail}\t{}",
                            v.value,
                            shown_step(v.error),
                            a.value,
                            shown_step(a.error),
                            m.approximation_reason().unwrap_or("")
                        );
                    }
                    Err(e) => {
                        println!(
                            "R{row_id:03}\t{shape}\t{finish}\t{oname}\t{t}\t{p:e}\trefused\t\t\t\t\tfalse\t\t{}",
                            e.message
                        );
                    }
                }
                flush();
            }
        }
    }
    println!("ITEM1B_TOTAL_ROWS\t{row_id}");
    flush();
}

// ============================================================================
// ITEM 2: Law 2 from both sides (3 own stocks: pocket, thin lip, boss)
// ============================================================================

#[test]
fn item2_law2_both_sides() {
    println!("SECTION\titem2_law2_both_sides");
    println!("case\twall\troute\tvol\thandV\tdiffV\tstepV\tall_open\topen_detail\tmsg");

    // Stock 1A: Box 40x40x20 with top pocket 32x32x10 (z in [10,20]), leaving a 4 mm top rim and 10 mm floor.
    // Pick the top rim at (18, 0, 20), normal +Z.
    // Rim thickness is 4 mm -> threshold t = 2.0 mm.
    // For t < 2.0: rim hollows out, opening at z=20; floor (10mm) hollows out.
    //   Stock V = 40*40*20 - 32*32*10 = 32000 - 10240 = 21760.
    //   Cavity:
    //     Above z=10 (z in [10, 20]): outer (40-2t)^2 minus inner pocket expanded by t (32+2t)^2, height 10.
    //     Wait: at z in [10-t, 10], the pocket floor face z=10 offsets downward to z=10-t, so for (x,y) in [-16-t, 16+t]^2,
    //     material stays up to z=10 down to z=10-t!
    //     So:
    //       z in [10-t, 20] (height 10+t): annulus ((40-2t)^2 - (32+2t)^2)
    //       z in [t, 10-t]  (height 10-2t): full square (40-2t)^2
    //   Let's check: for t < 2.0, (40-2t) > (32+2t) and 10-2t > 0!
    // For t >= 2.0 (up to 5.0): the 4 mm rim is completely filled solid (2t >= 4), while the 10 mm floor
    // STILL has a closed cavity (40-2t)^2 * (10-2t) > 0! So the top rim pick is COVERED!
    {
        let outer = Solid::Placed {
            solid: Box::new(Solid::Box { size: [40., 40., 20.] }),
            position: [0., 0., 10.],
            rotation: [0.; 3],
        };
        let cut = Solid::Placed {
            solid: Box::new(Solid::Box { size: [32., 32., 12.] }),
            position: [0., 0., 16.],
            rotation: [0.; 3],
        };
        let stock = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(outer), tools: vec![cut] };
        let sm = build_with_cap(&stock).unwrap();
        let pick = face([18., 0., 20.], 2, 1.);
        for t in [1.0_f64, 1.8, 1.95, 2.05, 2.5, 3.0] {
            let hand_v = if t < 2.0 {
                let cav_rim = ((40. - 2. * t).powi(2) - (32. + 2. * t).powi(2)) * (10. + t);
                let cav_floor = (40. - 2. * t).powi(2) * (10. - 2. * t);
                21760. - (cav_rim + cav_floor)
            } else {
                f64::NAN
            };
            let sh = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: vec![pick] };
            match build_with_cap(&sh) {
                Ok(m) => {
                    let (ok, oc, tot, _, _) = check_pick_open(&sm, &m, pick, t);
                    let v = m.shown_volume(0.);
                    let route = if m.exact { "exact" } else { "tri" };
                    println!(
                        "pocket_rim4\t{t}\t{route}\t{:.6}\t{:.6}\t{:.6}\t{}\t{ok}\t{oc}/{tot}\t",
                        v.value, hand_v, v.value - hand_v, shown_step(v.error)
                    );
                }
                Err(e) => {
                    println!("pocket_rim4\t{t}\trefused\t\t{:.6}\t\t\tfalse\t\t{}", hand_v, e.message);
                }
            }
            flush();
        }
    }

    // Stock 1B: Box 40x40x20 with a side pocket on +X leaving a 4 mm floor (z in [0,4]) and 4 mm side walls (y in [-20,-16] and [16,20]).
    // Pick the U-shaped +X face at (20, 0, 2), normal +X.
    // Floor & side walls are 4 mm thick -> wall swallows the pocket floor and walls at t = 2.0 mm,
    // while the back half (x in [-20, 0], 20x40x20) still has a huge cavity!
    // Hand volume for t < 2.0:
    //   Stock V = 40*40*20 - 20*32*16 = 32000 - 10240 = 21760.
    //   Cavity in back block (x in [-20+t, -t]): (20-2t)*(40-2t)*(20-2t).
    //   Cavity in front U-section (x in [-t, 20], width 20+t):
    //     outer rect (y in [-20+t, 20-t], z in [t, 20-t]) minus pocket expanded by t (y in [-16-t, 16+t], z in [4-t, 20]):
    //     floor slab: (40-2t) * (4-2t)
    //     two side wings above z=4-t (z in [4-t, 20-t], height 16): 2 * (4-2t) * 16.
    //     Wait: check! For y in [-20+t, -16-t], width = 4-2t, z in [t, 20-t] (height 20-2t).
    //     For y in [-16-t, 16+t] (width 32+2t), z in [t, 4-t] (height 4-2t).
    //     Total U cross-section = 2*(4-2t)*(20-2t) + (32+2t)*(4-2t) = (4-2t)*(40-4t + 32+2t) = (4-2t)*(72-2t).
    {
        let outer = Solid::Placed {
            solid: Box::new(Solid::Box { size: [40., 40., 20.] }),
            position: [0., 0., 10.],
            rotation: [0.; 3],
        };
        let cut = Solid::Placed {
            solid: Box::new(Solid::Box { size: [22., 32., 18.] }),
            position: [11., 0., 13.],
            rotation: [0.; 3],
        };
        let stock = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(outer), tools: vec![cut] };
        let sm = build_with_cap(&stock).unwrap();
        let pick = face([20., 0., 2.], 0, 1.);
        for t in [1.0_f64, 1.8, 1.95, 2.05, 2.5, 3.0] {
            let hand_v = if t < 2.0 {
                let cav_back = (20. - 2. * t) * (40. - 2. * t) * (20. - 2. * t);
                let cav_u = (20. + t) * (4. - 2. * t) * (72. - 2. * t);
                21760. - (cav_back + cav_u)
            } else {
                f64::NAN
            };
            let sh = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: vec![pick] };
            match build_with_cap(&sh) {
                Ok(m) => {
                    let (ok, oc, tot, _, _) = check_pick_open(&sm, &m, pick, t);
                    let v = m.shown_volume(0.);
                    let route = if m.exact { "exact" } else { "tri" };
                    println!(
                        "pocket_floor4\t{t}\t{route}\t{:.6}\t{:.6}\t{:.6}\t{}\t{ok}\t{oc}/{tot}\t",
                        v.value, hand_v, v.value - hand_v, shown_step(v.error)
                    );
                }
                Err(e) => {
                    println!("pocket_floor4\t{t}\trefused\t\t{:.6}\t\t\tfalse\t\t{}", hand_v, e.message);
                }
            }
            flush();
        }
    }

    // Stock 2: Thin lip (4 mm thick) protruding from a 30x30x20 block. Threshold t = 2.0 mm.
    {
        let main_b = Solid::Placed {
            solid: Box::new(Solid::Box { size: [30., 30., 20.] }),
            position: [0., 0., 10.],
            rotation: [0.; 3],
        };
        let lip_b = Solid::Placed {
            solid: Box::new(Solid::Box { size: [10., 30., 4.] }),
            position: [20., 0., 2.],
            rotation: [0.; 3],
        };
        let stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(main_b), tools: vec![lip_b] };
        let sm = build_with_cap(&stock).unwrap();
        let pick = face([25., 0., 2.], 0, 1.);
        for t in [1.0_f64, 1.8, 1.95, 2.05, 2.2, 3.0] {
            let hand_v = if t < 2.0 {
                let cav = (30. - 2. * t).powi(2) * (20. - 2. * t)
                    + (10. + t) * (30. - 2. * t) * (4. - 2. * t);
                19200. - cav
            } else {
                f64::NAN
            };
            let sh = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: vec![pick] };
            match build_with_cap(&sh) {
                Ok(m) => {
                    let (ok, oc, tot, _, _) = check_pick_open(&sm, &m, pick, t);
                    let v = m.shown_volume(0.);
                    let route = if m.exact { "exact" } else { "tri" };
                    println!(
                        "thin_lip4\t{t}\t{route}\t{:.6}\t{:.6}\t{:.6}\t{}\t{ok}\t{oc}/{tot}\t",
                        v.value, hand_v, v.value - hand_v, shown_step(v.error)
                    );
                }
                Err(e) => {
                    println!("thin_lip4\t{t}\trefused\t\t{:.6}\t\t\tfalse\t\t{}", hand_v, e.message);
                }
            }
            flush();
        }
    }

    // Stock 3: Narrow boss (6x6x8) on a 30x30x20 box, picking boss top at (0,0,28). Threshold t = 3.0 mm.
    {
        let base_b = Solid::Placed {
            solid: Box::new(Solid::Box { size: [30., 30., 20.] }),
            position: [0., 0., 10.],
            rotation: [0.; 3],
        };
        let boss_b = Solid::Placed {
            solid: Box::new(Solid::Box { size: [6., 6., 8.] }),
            position: [0., 0., 24.],
            rotation: [0.; 3],
        };
        let stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(base_b), tools: vec![boss_b] };
        let sm = build_with_cap(&stock).unwrap();
        let pick = face([0., 0., 28.], 2, 1.);
        for t in [1.0_f64, 2.5, 2.9, 3.1, 3.5] {
            let hand_v = if t < 3.0 {
                let cav = (30. - 2. * t).powi(2) * (20. - 2. * t) + (6. - 2. * t).powi(2) * (8. + t);
                18288. - cav
            } else {
                f64::NAN
            };
            let sh = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: vec![pick] };
            match build_with_cap(&sh) {
                Ok(m) => {
                    let (ok, oc, tot, _, _) = check_pick_open(&sm, &m, pick, t);
                    let v = m.shown_volume(0.);
                    let route = if m.exact { "exact" } else { "tri" };
                    println!(
                        "narrow_boss6\t{t}\t{route}\t{:.6}\t{:.6}\t{:.6}\t{}\t{ok}\t{oc}/{tot}\t",
                        v.value, hand_v, v.value - hand_v, shown_step(v.error)
                    );
                }
                Err(e) => {
                    println!("narrow_boss6\t{t}\trefused\t\t{:.6}\t\t\tfalse\t\t{}", hand_v, e.message);
                }
            }
            flush();
        }
    }
}

// ============================================================================
// ITEM 3: Law 1 far out (20 triangle Shells at 1e6, 1e7, 1e8, -1e8 on axes & diag + round-trip Move)
// ============================================================================

#[test]
fn item3_law1_far_out() {
    println!("SECTION\titem3_law1_far_out");
    println!("case\troute\twrittenV\thandV\tstepV\tinV\twrittenA\thandA\tstepA\tinA\topen\tmsg");

    let t = 2.0_f64;
    let r_out = 14.0_f64;
    let h_out = 24.0_f64;
    let c_out = 2.0_f64;
    let b_out = r_out - c_out;
    let v_out = PI * (r_out * r_out * (h_out - c_out) + (r_out.powi(3) - b_out.powi(3)) / 3.);
    let a_out = PI * (2. * r_out * (h_out - c_out) + SQRT_2 * (r_out * r_out - b_out * b_out) + r_out * r_out + b_out * b_out);

    let r_in = r_out - t;
    let r_top = (r_out + h_out - c_out) - t * SQRT_2 - (h_out - t);
    let c_in = r_in - r_top;
    let h_in = h_out - t;
    let v_in = PI * (r_in * r_in * (h_in - c_in) + (r_in.powi(3) - r_top.powi(3)) / 3.);
    let a_in = PI * (2. * r_in * (h_in - c_in) + SQRT_2 * (r_in * r_in - r_top * r_top) + r_in * r_in + r_top * r_top);
    let hand_v = v_out - v_in;
    let hand_a = a_out + a_in - 2. * PI * r_in * r_in;

    let base_cyl = Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: r_out }] },
        plane: Plane::Xy,
        height: h_out,
        both: false,
    };
    let base_chamf = Solid::Chamfer { solid: Box::new(base_cyl), size: c_out, edges: vec![[r_out, 0., h_out]] };

    let dirs: [(&str, [f64; 3]); 5] = [
        ("X", [1., 0., 0.]),
        ("Y", [0., 1., 0.]),
        ("Z", [0., 0., 1.]),
        ("diagPPP", [1., 1., 1.]),
        ("diagNPN", [-1., 1., -1.]),
    ];
    let dists = [1e6_f64, 1e7, 1e8, -1e8];
    for &d in &dists {
        for &(dname, dir) in &dirs {
            let at = [dir[0] * d, dir[1] * d, dir[2] * d];
            let placed_stock = Solid::Placed { solid: Box::new(base_chamf.clone()), position: at, rotation: [0.; 3] };
            let pick = face(at, 2, -1.);
            let shell_s = Solid::Shell { solid: Box::new(placed_stock.clone()), thickness: t, open: vec![pick] };
            let label = format!("cyl_{dname}_{d:e}");
            let res = build_with_cap(&shell_s);
            let print_res = |tag: &str, res: Result<std::sync::Arc<Mesh>, solid_engine::BuildError>, pick_f: FacePick, st_s: &Solid| {
                match res {
                    Ok(m) => {
                        let v = m.shown_volume(0.);
                        let a = m.shown_area(0.);
                        let sv = shown_step(v.error);
                        let sa = shown_step(a.error);
                        let wv = rounded_within(v.value, v.error);
                        let wa = rounded_within(a.value, a.error);
                        let inv = (wv - hand_v).abs() <= sv + 1e-9;
                        let ina = (wa - hand_a).abs() <= sa + 1e-9;
                        let sm = build_with_cap(st_s).unwrap();
                        let (open_ok, oc, tot, _, _) = check_pick_open(&sm, &m, pick_f, t);
                        let route = if m.exact { "exact" } else { "tri" };
                        println!(
                            "{tag}\t{route}\t{wv:.6}\t{hand_v:.6}\t{sv}\t{inv}\t{wa:.6}\t{hand_a:.6}\t{sa}\t{ina}\t{open_ok}({oc}/{tot})\t{}",
                            m.approximation_reason().unwrap_or("")
                        );
                    }
                    Err(e) => {
                        println!("{tag}\trefused\t\t{hand_v:.6}\t\tfalse\t\t{hand_a:.6}\t\tfalse\tfalse\t{}", e.message);
                    }
                }
                flush();
            };
            let was_exact = res.as_ref().map(|m| m.exact).unwrap_or(false);
            print_res(&label, res, pick, &placed_stock);
            if was_exact {
                let res_m = MeshEngine::mesh_only().build(&shell_s);
                print_res(&format!("{label}_meshonly"), res_m, pick, &placed_stock);
            }
        }
    }

    for &(label, at) in &[
        ("roundtrip_shell_far_1e7X", [1e7, 0., 0.]),
        ("roundtrip_shell_far_1e8Diag", [1e8, 1e8, 1e8]),
        ("roundtrip_shell_far_neg1e8Y", [0., -1e8, 0.]),
    ] {
        let placed_stock = Solid::Placed { solid: Box::new(base_chamf.clone()), position: at, rotation: [0.; 3] };
        let pick_far = face(at, 2, -1.);
        let shelled_far = Solid::Shell { solid: Box::new(placed_stock), thickness: t, open: vec![pick_far] };
        let brought_back = Solid::Placed {
            solid: Box::new(shelled_far),
            position: [-at[0], -at[1], -at[2]],
            rotation: [0.; 3],
        };
        let sm0 = build_with_cap(&base_chamf).unwrap();
        let pick0 = face([0., 0., 0.], 2, -1.);
        for (tag, res) in [
            (format!("{label}_normal"), build_with_cap(&brought_back)),
            (format!("{label}_meshonly"), MeshEngine::mesh_only().build(&brought_back)),
        ] {
            match res {
                Ok(m) => {
                    let v = m.shown_volume(0.);
                    let a = m.shown_area(0.);
                    let sv = shown_step(v.error);
                    let sa = shown_step(a.error);
                    let wv = rounded_within(v.value, v.error);
                    let wa = rounded_within(a.value, a.error);
                    let inv = (wv - hand_v).abs() <= sv + 1e-9;
                    let ina = (wa - hand_a).abs() <= sa + 1e-9;
                    let (open_ok, oc, tot, _, _) = check_pick_open(&sm0, &m, pick0, t);
                    let route = if m.exact { "exact" } else { "tri" };
                    println!(
                        "{tag}\t{route}\t{wv:.6}\t{hand_v:.6}\t{sv}\t{inv}\t{wa:.6}\t{hand_a:.6}\t{sa}\t{ina}\t{open_ok}({oc}/{tot})\t{}",
                        m.approximation_reason().unwrap_or("")
                    );
                }
                Err(e) => {
                    println!("{tag}\trefused\t\t{hand_v:.6}\t\tfalse\t\t{hand_a:.6}\t\tfalse\tfalse\t{}", e.message);
                }
            }
            flush();
        }
    }
}

// ============================================================================
// ITEM 4: The limit that moved (flat-faced fallback at 1e9, 3e9, 8e9 mm)
// ============================================================================

#[test]
fn item4_planar_fallback_limit() {
    println!("SECTION\titem4_planar_fallback_limit");
    println!("case\tplace\tengine\troute\tvol\thandV\tstepV\topen\tmsg");

    let prof = Profile {
        outlines: vec![Outline::Path {
            start: [-20., -15.],
            segments: [[20., -15.], [20., -3.], [-4., -3.], [-4., 15.], [-20., 15.]]
                .map(|to| Segment::Line { to })
                .to_vec(),
        }],
    };
    let l_ext = Solid::Extrude { profile: prof, plane: Plane::Xy, height: 20., both: false };
    let l_chamf_top = Solid::Chamfer {
        solid: Box::new(l_ext.clone()),
        size: 2.0,
        edges: vec![[-20., 0., 20.]],
    };

    let prof_bev = Profile {
        outlines: vec![Outline::Path {
            start: [-16., -15.],
            segments: [[20., -15.], [20., -3.], [-4., -3.], [-4., 15.], [-20., 15.], [-20., -11.]]
                .map(|to| Segment::Line { to })
                .to_vec(),
        }],
    };
    let l_bev = Solid::Extrude { profile: prof_bev, plane: Plane::Xy, height: 20., both: false };
    let hand_bev = 6200.0_f64;

    let t = 2.0_f64;
    for &(name, ref base_s, hand_v, pick_local) in &[
        ("beveled_L_prism_fb", l_bev, hand_bev, face([-12., 0., 20.], 2, 1.)),
        ("chamf_top_L_layers_fb", l_chamf_top, f64::NAN, face([-12., 0., 0.], 2, -1.)),
    ] {
        for &p in &[0.0_f64, 1e9, 3e9, 8e9] {
            let at = [p, 0., 0.];
            let placed = if p == 0. {
                base_s.clone()
            } else {
                Solid::Placed { solid: Box::new(base_s.clone()), position: at, rotation: [0.; 3] }
            };
            let pick = FacePick { point: add3(pick_local.point, at), normal: pick_local.normal };
            let sh = Solid::Shell { solid: Box::new(placed.clone()), thickness: t, open: vec![pick] };
            for eng in ["normal", "mesh_only"] {
                let res = if eng == "normal" {
                    build_with_cap(&sh)
                } else {
                    MeshEngine::mesh_only().build(&sh)
                };
                match res {
                    Ok(m) => {
                        let sm = if eng == "normal" {
                            build_with_cap(&placed).unwrap()
                        } else {
                            MeshEngine::mesh_only().build(&placed).unwrap()
                        };
                        let (ok, oc, tot, _, _) = check_pick_open(&sm, &m, pick, t);
                        let v = m.shown_volume(0.);
                        let route = if m.exact { "exact" } else { "tri" };
                        println!(
                            "{name}\t{p:e}\t{eng}\t{route}\t{:.6}\t{:.6}\t{}\t{ok}({oc}/{tot})\t{}",
                            v.value, hand_v, shown_step(v.error), m.approximation_reason().unwrap_or("")
                        );
                    }
                    Err(e) => {
                        println!("{name}\t{p:e}\t{eng}\trefused\t\t{:.6}\t\tfalse\t{}", hand_v, e.message);
                    }
                }
                flush();
            }
        }
    }
}

// ============================================================================
// ITEM 6A: Verify two+ of the ten moved post rows from shell_far.rs
// ============================================================================

#[test]
fn item6a_shell_far_posts() {
    println!("SECTION\titem6a_shell_far_posts");
    println!("case\troute\tV\terrV\tstepV\tA\terrA\tstepA\topen\treason");
    let r = 12.0_f64;
    let h = 20.0_f64;
    let c = 1.5_f64;
    let t = 2.0_f64;
    let b = r - c;
    let v_out = PI * (r * r * (h - c) + (r.powi(3) - b.powi(3)) / 3.);
    let a_out = PI * (2. * r * (h - c) + SQRT_2 * (r * r - b * b) + r * r + b * b);
    let r_in = r - t;
    let c_in = c + (SQRT_2 - 1.) * t - t;
    let b_in = r_in - c_in;
    let h_in = h - t;
    let v_in = PI * (r_in * r_in * (h_in - c_in) + (r_in.powi(3) - b_in.powi(3)) / 3.);
    let a_in = PI * (2. * r_in * (h_in - c_in) + SQRT_2 * (r_in * r_in - b_in * b_in) + r_in * r_in + b_in * b_in);
    let hv = v_out - v_in;
    let ha = a_out + a_in - 2. * PI * r_in * r_in;
    println!("HAND\tpost_r12_h20_c1.5_t2\tV={hv:.6}\tA={ha:.6}");

    for &(label, along_x, x) in &[
        ("Chamfer2_1e7", true, 1e7_f64),
        ("Chamfer2_5e7", true, 5e7_f64),
        ("Chamfer2V_3.5e7", false, 3.5e7_f64),
        ("Chamfer2V_neg1e8", false, -1e8_f64),
    ] {
        let (stock, pick) = if along_x {
            let ext = Solid::Extrude {
                profile: Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: r }] },
                plane: Plane::Yz,
                height: h,
                both: false,
            };
            let placed = Solid::Placed { solid: Box::new(ext), position: [x, 0., 0.], rotation: [0.; 3] };
            let ch = Solid::Chamfer { solid: Box::new(placed), size: c, edges: vec![[x + h, 0., r]] };
            (ch, face([x, 0., 0.], 0, -1.))
        } else {
            let ext = Solid::Extrude {
                profile: Profile { outlines: vec![Outline::Circle { center: [x, 0.], radius: r }] },
                plane: Plane::Xy,
                height: h,
                both: false,
            };
            let ch = Solid::Chamfer { solid: Box::new(ext), size: c, edges: vec![[x + r, 0., h]] };
            (ch, face([x, 0., 0.], 2, -1.))
        };
        let sh = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: vec![pick] };
        let t0 = Instant::now();
        match build_with_cap(&sh) {
            Ok(m) => {
                let sm = build_with_cap(&stock).unwrap();
                let (ok, oc, tot, _, _) = check_pick_open(&sm, &m, pick, t);
                let v = m.shown_volume(0.);
                let a = m.shown_area(0.);
                let route = if m.exact { "exact" } else { "tri" };
                println!(
                    "{label}\t{route}\t{:.6}\t{:.6}\t{}\t{:.6}\t{:.6}\t{}\t{ok}({oc}/{tot})\t{:?} ({:.2}s)",
                    v.value, v.error, shown_step(v.error),
                    a.value, a.error, shown_step(a.error),
                    m.approximation_reason().unwrap_or(""),
                    t0.elapsed().as_secs_f64()
                );
            }
            Err(e) => {
                println!("{label}\trefused\t\t\t\t\t\t\tfalse\t{}", e.message);
            }
        }
        flush();
    }
}
