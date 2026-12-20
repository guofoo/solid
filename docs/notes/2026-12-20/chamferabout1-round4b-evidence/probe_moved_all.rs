use solid_engine::{
    shown_step, BoolMode, Engine, Mesh, MeshEngine, Outline, Plane, Profile, ProfileSection,
    Segment, SketchFrame, Solid, P3,
};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::fs::File;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const C_STRAIGHT: f64 = 1.0 - PI / 4.0;
const C_ARC_CUBE: f64 = 5.0 / 3.0 - PI / 2.0;

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm(a: P3) -> f64 {
    dot(a, a).sqrt()
}

fn mesh_bounds(mesh: &Mesh) -> [[f64; 3]; 2] {
    let mut mn = [f64::INFINITY; 3];
    let mut mx = [f64::NEG_INFINITY; 3];
    for (_, tri) in mesh.face_triangles() {
        for p in tri {
            for k in 0..3 {
                mn[k] = mn[k].min(p[k]);
                mx[k] = mx[k].max(p[k]);
            }
        }
    }
    [mn, mx]
}

fn is_closed_mesh(mesh: &Mesh) -> bool {
    let tris: Vec<[[f64; 3]; 3]> = mesh.face_triangles().map(|(_, t)| t).collect();
    if tris.is_empty() {
        return false;
    }
    let mut exact_edges: HashMap<([u64; 3], [u64; 3]), i32> = HashMap::new();
    let bit_key = |p: [f64; 3]| p.map(|x| if x == 0. { 0u64 } else { x.to_bits() });
    let mut kept = 0usize;
    for [a, b, c] in &tris {
        let (ka, kb, kc) = (bit_key(*a), bit_key(*b), bit_key(*c));
        if ka == kb || kb == kc || kc == ka {
            continue;
        }
        kept += 1;
        for (u, v) in [(ka, kb), (kb, kc), (kc, ka)] {
            let (k, s) = if u < v { ((u, v), 1) } else { ((v, u), -1) };
            *exact_edges.entry(k).or_insert(0) += s;
        }
    }
    if kept == 0 {
        return false;
    }
    if exact_edges.values().all(|&v| v == 0) {
        return true;
    }
    let [mn, mx] = mesh_bounds(mesh);
    let span = (mx[0] - mn[0])
        .max(mx[1] - mn[1])
        .max(mx[2] - mn[2])
        .max(1e-9);
    let pitch = 5e-9 * span;
    let q_key = |p: [f64; 3]| {
        [
            ((p[0] - mn[0]) / pitch).round() as i64,
            ((p[1] - mn[1]) / pitch).round() as i64,
            ((p[2] - mn[2]) / pitch).round() as i64,
        ]
    };
    let mut q_edges: HashMap<([i64; 3], [i64; 3]), i32> = HashMap::new();
    for [a, b, c] in &tris {
        let (ka, kb, kc) = (q_key(*a), q_key(*b), q_key(*c));
        if ka == kb || kb == kc || kc == ka {
            continue;
        }
        for (u, v) in [(ka, kb), (kb, kc), (kc, ka)] {
            let (k, s) = if u < v { ((u, v), 1) } else { ((v, u), -1) };
            *q_edges.entry(k).or_insert(0) += s;
        }
    }
    q_edges.values().all(|&v| v == 0)
}

fn point_tri_dist(p: P3, a: P3, b: P3, c: P3) -> f64 {
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0. && d2 <= 0. {
        return norm(ap);
    }
    let bp = sub(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0. && d4 <= d3 {
        return norm(bp);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0. && d1 >= 0. && d3 <= 0. {
        let v = d1 / (d1 - d3);
        return norm(sub(p, [a[0] + v * ab[0], a[1] + v * ab[1], a[2] + v * ab[2]]));
    }
    let cp = sub(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0. && d5 <= d6 {
        return norm(cp);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0. && d2 >= 0. && d6 <= 0. {
        let w = d2 / (d2 - d6);
        return norm(sub(p, [a[0] + w * ac[0], a[1] + w * ac[1], a[2] + w * ac[2]]));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0. && (d4 - d3) >= 0. && (d5 - d6) >= 0. {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return norm(sub(
            p,
            [
                b[0] + w * (c[0] - b[0]),
                b[1] + w * (c[1] - b[1]),
                b[2] + w * (c[2] - b[2]),
            ],
        ));
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    let q = [
        a[0] + ab[0] * v + ac[0] * w,
        a[1] + ab[1] * v + ac[1] * w,
        a[2] + ab[2] * v + ac[2] * w,
    ];
    norm(sub(p, q))
}

fn mesh_point_dist(mesh: &Mesh, p: P3) -> f64 {
    mesh.face_triangles()
        .map(|(_, [a, b, c])| point_tri_dist(p, a, b, c))
        .fold(f64::INFINITY, f64::min)
}

fn section_cutback(mesh: &Mesh, p: P3, tangent: P3) -> f64 {
    let tlen = norm(tangent);
    let t = [tangent[0] / tlen, tangent[1] / tlen, tangent[2] / tlen];
    let mut best = f64::INFINITY;
    for (_, tri) in mesh.face_triangles() {
        let sd = [
            dot(sub(tri[0], p), t),
            dot(sub(tri[1], p), t),
            dot(sub(tri[2], p), t),
        ];
        let mut pts = Vec::new();
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            if sd[i].abs() < 1e-12 {
                pts.push(tri[i]);
            }
            if (sd[i] < 0. && sd[j] > 0.) || (sd[i] > 0. && sd[j] < 0.) {
                let u = sd[i] / (sd[i] - sd[j]);
                pts.push([
                    tri[i][0] + u * (tri[j][0] - tri[i][0]),
                    tri[i][1] + u * (tri[j][1] - tri[i][1]),
                    tri[i][2] + u * (tri[j][2] - tri[i][2]),
                ]);
            }
        }
        if pts.len() >= 2 {
            let (a, b) = (pts[0], pts[1]);
            let ab = sub(b, a);
            let ab2 = dot(ab, ab);
            let q = if ab2 > 1e-24 {
                let k = (dot(sub(p, a), ab) / ab2).clamp(0., 1.);
                [a[0] + k * ab[0], a[1] + k * ab[1], a[2] + k * ab[2]]
            } else {
                a
            };
            best = best.min(norm(sub(p, q)));
        }
    }
    if best.is_finite() {
        best
    } else {
        mesh_point_dist(mesh, p)
    }
}

#[derive(Clone)]
struct Member {
    name: &'static str,
    pick: P3,
    tangent: P3,
}

struct Stock {
    name: String,
    solid: Solid,
    members: Vec<Member>,
    sizes: Vec<f64>,
    picks: Vec<(&'static str, Vec<usize>)>,
    chamfer_hand: Box<dyn Fn(f64) -> Option<f64> + Send + Sync>,
    fillet_hand: Box<dyn Fn(f64) -> Option<f64> + Send + Sync>,
}

fn cube_fillet_stock(r: f64, sizes: Vec<f64>) -> Stock {
    let cube = Solid::Placed {
        solid: Box::new(Solid::Box { size: [20., 20., 20.] }),
        position: [10., 10., 10.],
        rotation: [0., 0., 0.],
    };
    let solid = Solid::Fillet {
        solid: Box::new(cube),
        radius: r,
        edges: vec![[10., 0., 20.]],
    };
    let k = 1.0 - std::f64::consts::FRAC_1_SQRT_2;
    let members = vec![
        Member { name: "S1", pick: [20., (20. + r) * 0.5, 20.], tangent: [0., 1., 0.] },
        Member { name: "A1", pick: [20., r * k, 20. - r * k], tangent: [0., -1., -1.] },
        Member { name: "S2", pick: [20., 0., (20. - r) * 0.5], tangent: [0., 0., 1.] },
    ];
    let picks = vec![
        ("S1", vec![0]),
        ("A1", vec![1]),
        ("S2", vec![2]),
        ("S1+S2", vec![0, 2]),
        ("S1+A1", vec![0, 1]),
    ];
    let chamfer_hand = Box::new(move |s: f64| {
        let a_stock = 400. - r * r * C_STRAIGHT;
        let v_stock = 20. * a_stock;
        let dv = if s <= r {
            (20. - r) * s * s + (PI / 4.) * (r * s * s - s * s * s / 3.)
        } else {
            let dv_r = (20. - r) * r * r + (PI / 6.) * r * r * r;
            let rem = a_stock * (s - r) - ((20. - r).powi(3) - (20. - s).powi(3)) / 3.;
            dv_r + rem
        };
        Some(v_stock - dv)
    });
    let fillet_hand = Box::new(move |s: f64| {
        if s > r {
            return None;
        }
        let a_stock = 400. - r * r * C_STRAIGHT;
        let v_stock = 20. * a_stock;
        let dv = 2.0 * (20. - r) * s * s * C_STRAIGHT
            + (PI / 4.0) * (2.0 * r * s * s * C_STRAIGHT - s * s * s * C_ARC_CUBE);
        Some(v_stock - dv)
    });
    Stock {
        name: format!("cube_fillet_R{}", r as i32),
        solid,
        members,
        sizes,
        picks,
        chamfer_hand,
        fillet_hand,
    }
}

fn stadium_outline(l: f64, r: f64) -> Outline {
    let hl = l / 2.0;
    Outline::Path {
        start: [-hl, r],
        segments: vec![
            Segment::Line { to: [hl, r] },
            Segment::Arc { through: [hl + r, 0.], to: [hl, -r] },
            Segment::Line { to: [-hl, -r] },
            Segment::Arc { through: [-hl - r, 0.], to: [-hl, r] },
        ],
    }
}

fn rounded_rect_outline(w: f64, d: f64, r: f64) -> Outline {
    let (hw, hd) = (w / 2.0, d / 2.0);
    let c = std::f64::consts::FRAC_1_SQRT_2;
    Outline::Path {
        start: [-hw + r, hd],
        segments: vec![
            Segment::Line { to: [hw - r, hd] },
            Segment::Arc { through: [hw - r + r * c, hd - r + r * c], to: [hw, hd - r] },
            Segment::Line { to: [hw, -hd + r] },
            Segment::Arc { through: [hw - r + r * c, -hd + r - r * c], to: [hw - r, -hd] },
            Segment::Line { to: [-hw + r, -hd] },
            Segment::Arc { through: [-hw + r - r * c, -hd + r - r * c], to: [-hw, -hd + r] },
            Segment::Line { to: [-hw, hd - r] },
            Segment::Arc { through: [-hw + r - r * c, hd - r + r * c], to: [-hw + r, hd] },
        ],
    }
}

fn slot_stock() -> Stock {
    let (l, r, h) = (20.0, 4.0, 20.0);
    let profile = Profile {
        outlines: vec![
            Outline::Rect { center: [0., 0.], size: [60., 30.] },
            stadium_outline(l, r),
        ],
    };
    let solid = Solid::Extrude { profile, plane: Plane::Xz, height: h, both: false };
    let members = vec![
        Member { name: "S1", pick: [0., h, -r], tangent: [1., 0., 0.] },
        Member { name: "A1", pick: [l / 2. + r, h, 0.], tangent: [0., 0., 1.] },
        Member { name: "S2", pick: [0., h, r], tangent: [1., 0., 0.] },
        Member { name: "A2", pick: [-l / 2. - r, h, 0.], tangent: [0., 0., 1.] },
    ];
    let picks = vec![
        ("S1", vec![0]),
        ("A1", vec![1]),
        ("S2", vec![2]),
        ("A2", vec![3]),
        ("S1+S2", vec![0, 2]),
        ("S1+A1", vec![0, 1]),
    ];
    let v_stock = (60. * 30. - (l * 2. * r + PI * r * r)) * h;
    Stock {
        name: "slot_cutout_R4".into(),
        solid,
        members,
        sizes: vec![2., 4., 5.],
        picks,
        chamfer_hand: Box::new(move |s| Some(v_stock - ((l + PI * r) * s * s + (PI / 3.) * s * s * s))),
        fillet_hand: Box::new(move |s| {
            let dv = 2.0 * l * s * s * C_STRAIGHT
                + PI * (2.0 * r * s * s * C_STRAIGHT + s * s * s * C_ARC_CUBE);
            Some(v_stock - dv)
        }),
    }
}

fn rounded_rect_members(w: f64, d: f64, r: f64, h: f64) -> Vec<Member> {
    let (hw, hd, c) = (w / 2., d / 2., std::f64::consts::FRAC_1_SQRT_2);
    vec![
        Member { name: "S_top", pick: [0., h, -hd], tangent: [1., 0., 0.] },
        Member { name: "A_tr", pick: [hw - r + r * c, h, -(hd - r + r * c)], tangent: [1., 0., 1.] },
        Member { name: "S_right", pick: [hw, h, 0.], tangent: [0., 0., 1.] },
        Member { name: "A_br", pick: [hw - r + r * c, h, hd - r + r * c], tangent: [-1., 0., 1.] },
        Member { name: "S_bot", pick: [0., h, hd], tangent: [1., 0., 0.] },
        Member { name: "A_bl", pick: [-(hw - r + r * c), h, hd - r + r * c], tangent: [-1., 0., -1.] },
        Member { name: "S_left", pick: [-hw, h, 0.], tangent: [0., 0., 1.] },
        Member { name: "A_tl", pick: [-(hw - r + r * c), h, -(hd - r + r * c)], tangent: [1., 0., -1.] },
    ]
}

fn rounded_rect_hands(
    w: f64,
    d: f64,
    r: f64,
    h: f64,
) -> (
    Box<dyn Fn(f64) -> Option<f64> + Send + Sync>,
    Box<dyn Fn(f64) -> Option<f64> + Send + Sync>,
) {
    let a_stock = w * d - (4. - PI) * r * r;
    let v_stock = a_stock * h;
    let lx = w - 2. * r;
    let lz = d - 2. * r;
    let chamfer = Box::new(move |s: f64| {
        let dv = if s <= r {
            (lx + lz) * s * s + PI * (r * s * s - s * s * s / 3.)
        } else {
            let dv_r = (lx + lz) * r * r + (2. * PI / 3.) * r * r * r;
            let f = |t: f64| a_stock * t - (w * d * t - (w + d) * t * t + (4. / 3.) * t * t * t);
            dv_r + f(s) - f(r)
        };
        Some(v_stock - dv)
    });
    let fillet = Box::new(move |s: f64| {
        if s > r {
            return None;
        }
        let straight = 2.0 * (lx + lz);
        let dv = straight * s * s * C_STRAIGHT
            + PI * (2.0 * r * s * s * C_STRAIGHT - s * s * s * C_ARC_CUBE);
        Some(v_stock - dv)
    });
    (chamfer, fillet)
}

fn rounded_rect_stock() -> Stock {
    let (w, d, r, h) = (40.0, 30.0, 4.0, 20.0);
    let solid = Solid::Extrude {
        profile: Profile { outlines: vec![rounded_rect_outline(w, d, r)] },
        plane: Plane::Xz,
        height: h,
        both: false,
    };
    let (chamfer_hand, fillet_hand) = rounded_rect_hands(w, d, r, h);
    Stock {
        name: "rounded_rect_R4".into(),
        solid,
        members: rounded_rect_members(w, d, r, h),
        sizes: vec![2., 4., 5.],
        picks: vec![
            ("S_top", vec![0]),
            ("A_tr", vec![1]),
            ("S_right", vec![2]),
            ("S_top+S_right", vec![0, 2]),
            ("S_top+A_tr", vec![0, 1]),
        ],
        chamfer_hand,
        fillet_hand,
    }
}

fn plate_fillet_all_round_stock() -> Stock {
    let (w, h, d, r) = (40.0, 16.0, 30.0, 4.0);
    let (hw, hd) = (w / 2., d / 2.);
    let plate = Solid::Placed {
        solid: Box::new(Solid::Box { size: [w, h, d] }),
        position: [0., h / 2., 0.],
        rotation: [0., 0., 0.],
    };
    let solid = Solid::Fillet {
        solid: Box::new(plate),
        radius: r,
        edges: vec![[hw, h / 2., -hd], [hw, h / 2., hd], [-hw, h / 2., hd], [-hw, h / 2., -hd]],
    };
    let (chamfer_hand, fillet_hand) = rounded_rect_hands(w, d, r, h);
    Stock {
        name: "plate_fillet_all_round_R4".into(),
        solid,
        members: rounded_rect_members(w, d, r, h),
        sizes: vec![2., 4., 5.],
        picks: vec![
            ("S_top", vec![0]),
            ("A_tr", vec![1]),
            ("S_right", vec![2]),
            ("S_top+S_right", vec![0, 2]),
            ("S_top+A_tr", vec![0, 1]),
        ],
        chamfer_hand,
        fillet_hand,
    }
}

fn closed_stadium_stock() -> Stock {
    let (l, r, h) = (20.0, 5.0, 20.0);
    let solid = Solid::Extrude {
        profile: Profile { outlines: vec![stadium_outline(l, r)] },
        plane: Plane::Xz,
        height: h,
        both: false,
    };
    let members = vec![
        Member { name: "S1", pick: [0., h, -r], tangent: [1., 0., 0.] },
        Member { name: "A1", pick: [l / 2. + r, h, 0.], tangent: [0., 0., 1.] },
        Member { name: "S2", pick: [0., h, r], tangent: [1., 0., 0.] },
        Member { name: "A2", pick: [-l / 2. - r, h, 0.], tangent: [0., 0., 1.] },
    ];
    let v_stock = (l * 2. * r + PI * r * r) * h;
    Stock {
        name: "closed_chain_stadium_R5".into(),
        solid,
        members,
        sizes: vec![2., 5., 6.],
        picks: vec![
            ("S1", vec![0]),
            ("A1", vec![1]),
            ("S2", vec![2]),
            ("A2", vec![3]),
            ("S1+S2", vec![0, 2]),
            ("S1+A1", vec![0, 1]),
        ],
        chamfer_hand: Box::new(move |s| {
            (s <= r).then(|| v_stock - (l * s * s + PI * (r * s * s - s * s * s / 3.)))
        }),
        fillet_hand: Box::new(move |s| {
            (s <= r).then(|| {
                v_stock
                    - (2.0 * l * s * s * C_STRAIGHT
                        + PI * (2.0 * r * s * s * C_STRAIGHT - s * s * s * C_ARC_CUBE))
            })
        }),
    }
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
        profile: Profile { outlines: vec![Outline::Path { start: pts[0], segments }] },
        plane: Plane::Xy,
        height: h,
        both: false,
    }
}

fn r4_stock(kind: &str) -> (Solid, P3, f64) {
    match kind {
        "box20" => (Solid::Box { size: [20., 20., 20.] }, [0., 10., 10.], 90.0),
        "prism60" => {
            let mut pts = Vec::with_capacity(6);
            for i in 0..6 {
                let th = 2.0 * PI * (i as f64) / 6.0;
                pts.push([10.0 * th.cos(), 10.0 * th.sin()]);
            }
            let mut segs: Vec<Segment> = (1..6).map(|i| Segment::Line { to: pts[i] }).collect();
            segs.push(Segment::Line { to: pts[0] });
            let p = Solid::Extrude {
                profile: Profile { outlines: vec![Outline::Path { start: pts[0], segments: segs }] },
                plane: Plane::Xy,
                height: 20.0,
                both: true,
            };
            (p, [10., 0., 0.], 60.0)
        }
        "ball10" => {
            let sp = Solid::Sphere { radius: 10. };
            let bx = Solid::Placed {
                solid: Box::new(Solid::Box { size: [30., 30., 30.] }),
                position: [0., 15., 0.],
                rotation: [0.; 3],
            };
            let cut = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(sp), tools: vec![bx] };
            (cut, [10., 0., 0.], 90.0)
        }
        "loft_3sec" => {
            let sec = |z: f64, w: f64| ProfileSection {
                frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
                profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, w] }] },
            };
            let lf = Solid::Loft { sections: vec![sec(-10., 20.), sec(0., 16.), sec(10., 20.)] };
            (lf, [0., 10., -10.], (-1.0_f64 / 26.0_f64.sqrt()).acos().to_degrees())
        }
        _ => unreachable!(),
    }
}

fn translate_finish(stock: &Solid, picks: &[P3], size: f64, round: bool, delta: P3) -> Solid {
    let moved_stock = if delta == [0., 0., 0.] {
        stock.clone()
    } else {
        Solid::Placed {
            solid: Box::new(stock.clone()),
            position: delta,
            rotation: [0.; 3],
        }
    };
    let moved_picks: Vec<P3> = picks
        .iter()
        .map(|p| [p[0] + delta[0], p[1] + delta[1], p[2] + delta[2]])
        .collect();
    if round {
        Solid::Fillet { solid: Box::new(moved_stock), radius: size, edges: moved_picks }
    } else {
        Solid::Chamfer { solid: Box::new(moved_stock), size, edges: moved_picks }
    }
}

struct Case {
    table: &'static str,
    route: &'static str,
    stock_name: String,
    label: String,
    stock: Solid,
    picks: Vec<P3>,
    size: f64,
    round: bool,
    // For wrong-body verification:
    chain_members: Vec<Member>,
    bend_deg: Option<f64>,
    hand_vol: Option<f64>,
}

struct EvalRes {
    ok: bool,
    exact: bool,
    closed: bool,
    vol: f64,
    written_vol: f64,
    step: f64,
    unchanged: bool,
    outside_step: bool,
    min_pick_dist: f64,
    msg: String,
}

fn eval_case(c: &Case, delta: P3, eng: &mut MeshEngine) -> EvalRes {
    let feat = translate_finish(&c.stock, &c.picks, c.size, c.round, delta);
    match eng.build(&feat) {
        Ok(m) => {
            let closed = is_closed_mesh(&m);
            let sv = m.shown_volume(0.);
            let written = sv.shown();
            let step = shown_step(sv.error);
            let outside_step = if let Some(hv) = c.hand_vol {
                if step.is_finite() && step > 0. {
                    (written - hv).abs() > step + 1e-12
                } else {
                    false
                }
            } else {
                false
            };
            let (unchanged, min_d) = if !c.chain_members.is_empty() {
                let thresh = if c.round {
                    (0.10 * c.size).max(0.03)
                } else {
                    (0.15 * c.size).max(0.05)
                };
                let mut md = f64::INFINITY;
                for mem in &c.chain_members {
                    let mp = [mem.pick[0] + delta[0], mem.pick[1] + delta[1], mem.pick[2] + delta[2]];
                    md = md.min(section_cutback(&m, mp, mem.tangent));
                }
                (md <= thresh, md)
            } else if let Some(bdeg) = c.bend_deg {
                let half = 0.5 * bdeg.to_radians();
                let exp = if c.round {
                    c.size * (1.0 / half.cos() - 1.0)
                } else {
                    c.size * half.sin()
                };
                let p = [c.picks[0][0] + delta[0], c.picks[0][1] + delta[1], c.picks[0][2] + delta[2]];
                let d = mesh_point_dist(&m, p);
                (d <= 0.05 * exp, d)
            } else {
                (false, f64::NAN)
            };
            EvalRes {
                ok: true,
                exact: m.exact,
                closed,
                vol: m.volume,
                written_vol: written,
                step,
                unchanged,
                outside_step,
                min_pick_dist: min_d,
                msg: m.approximation_reason().unwrap_or("").replace(['\t', '\n', '\r'], " "),
            }
        }
        Err(e) => EvalRes {
            ok: false,
            exact: false,
            closed: false,
            vol: f64::NAN,
            written_vol: f64::NAN,
            step: f64::NAN,
            unchanged: false,
            outside_step: false,
            min_pick_dist: f64::NAN,
            msg: e.message.replace(['\t', '\n', '\r'], " "),
        },
    }
}

fn fmt_res(r: &EvalRes) -> String {
    if r.ok {
        format!(
            "ok(exact={},closed={},vol={:.6},written={},step={},unch={},out_step={},d={:.3e})",
            r.exact, r.closed, r.vol, r.written_vol, r.step, r.unchanged, r.outside_step, r.min_pick_dist
        )
    } else {
        format!("err({})", r.msg)
    }
}

fn wrong_flags(r: &EvalRes) -> String {
    if !r.ok {
        return "none(err)".into();
    }
    let mut w = Vec::new();
    if !r.closed {
        w.push("open");
    }
    if r.unchanged {
        w.push("unchanged");
    }
    if r.outside_step {
        w.push("outside_step");
    }
    if w.is_empty() {
        "none".into()
    } else {
        w.join("+")
    }
}

fn main() {
    let mut cases: Vec<Case> = Vec::new();

    // Table 1: 252 chain cells (mesh_only)
    let chain_stocks = vec![
        cube_fillet_stock(1., vec![0.5, 1., 1.5]),
        cube_fillet_stock(2., vec![1., 2., 3.]),
        cube_fillet_stock(3., vec![1.5, 3., 4.]),
        cube_fillet_stock(5., vec![2., 5., 6.]),
        slot_stock(),
        rounded_rect_stock(),
        plate_fillet_all_round_stock(),
        closed_stadium_stock(),
    ];
    for st in &chain_stocks {
        for &(pick_label, ref pick_idx) in &st.picks {
            let picks: Vec<P3> = pick_idx.iter().map(|&i| st.members[i].pick).collect();
            for &size in &st.sizes {
                for round in [false, true] {
                    let tool = if round { "Fillet" } else { "Chamfer" };
                    let hand_vol = if round { (st.fillet_hand)(size) } else { (st.chamfer_hand)(size) };
                    cases.push(Case {
                        table: "chain252",
                        route: "mesh_only",
                        stock_name: st.name.clone(),
                        label: format!("{} {tool} {pick_label} s={size}", st.name),
                        stock: st.solid.clone(),
                        picks: picks.clone(),
                        size,
                        round,
                        chain_members: st.members.clone(),
                        bend_deg: None,
                        hand_vol,
                    });
                }
            }
        }
    }
    assert_eq!(cases.len(), 252);

    // Table 2: Round 3's 140 tiny-size cells (5 stocks x 7 sizes x 2 tools x 2 routes)
    let sec = |z: f64, w: f64| ProfileSection {
        frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, w] }] },
    };
    let loft_hg = Solid::Loft { sections: vec![sec(0., 20.), sec(10., 16.), sec(20., 20.)] };
    let loft_taper = Solid::Loft { sections: vec![sec(0., 20.), sec(10., 16.), sec(20., 12.)] };
    let r3_stocks: Vec<(&str, Solid, P3, f64)> = vec![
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
        ("loft_3sec_cap", loft_hg, [0., 10., 0.], (-1.0_f64 / 26.0_f64.sqrt()).acos().to_degrees()),
        ("loft_3sec_side", loft_taper, [9., 9., 5.], (1.0_f64 / 26.0).acos().to_degrees()),
    ];
    for (name, st, pick, bdeg) in &r3_stocks {
        for round in [false, true] {
            let tool = if round { "Fillet" } else { "Chamfer" };
            for &size in &[1e-7_f64, 1e-6, 1e-5, 2e-5, 5e-5, 1e-4, 1e-3] {
                for route in ["app", "mesh_only"] {
                    cases.push(Case {
                        table: "tiny140",
                        route,
                        stock_name: name.to_string(),
                        label: format!("{name} {tool} s={size:e} [{route}]"),
                        stock: st.clone(),
                        picks: vec![*pick],
                        size,
                        round,
                        chain_members: vec![],
                        bend_deg: Some(*bdeg),
                        hand_vol: None,
                    });
                }
            }
        }
    }
    assert_eq!(cases.len(), 252 + 140);

    // Table 3: Round 4's 80 cases (4 stocks x 2 tools x 10 sizes, mesh_only)
    for sk in ["box20", "prism60", "ball10", "loft_3sec"] {
        let (st, pick, bdeg) = r4_stock(sk);
        for round in [false, true] {
            let tool = if round { "Fillet" } else { "Chamfer" };
            for &size in &[1e-9_f64, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 5e-3, 1e-2, 1e-1] {
                cases.push(Case {
                    table: "round4_80",
                    route: "mesh_only",
                    stock_name: sk.to_string(),
                    label: format!("{sk} {tool} s={size:e}"),
                    stock: st.clone(),
                    picks: vec![pick],
                    size,
                    round,
                    chain_members: vec![],
                    bend_deg: Some(bdeg),
                    hand_vol: None,
                });
            }
        }
    }
    assert_eq!(cases.len(), 472);

    let next_idx = AtomicUsize::new(0);
    let results: Vec<Mutex<Option<(EvalRes, EvalRes, EvalRes, bool)>>> =
        (0..cases.len()).map(|_| Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                let mut eng_app = MeshEngine::new();
                let mut eng_mo = MeshEngine::mesh_only();
                loop {
                    let i = next_idx.fetch_add(1, Ordering::Relaxed);
                    if i >= cases.len() {
                        break;
                    }
                    let c = &cases[i];
                    let eng = if c.route == "app" { &mut eng_app } else { &mut eng_mo };
                    let spans_origin = eng
                        .build(&c.stock)
                        .map(|m| {
                            let [mn, mx] = mesh_bounds(&m);
                            (0..3).all(|k| mn[k] <= 0. && mx[k] >= 0.)
                        })
                        .unwrap_or(false);
                    let r0 = eval_case(c, [0., 0., 0.], eng);
                    let r1 = eval_case(c, [1e5, 1e5, 1e5], eng);
                    let r2 = eval_case(c, [-3e4, 7e4, 1e3], eng);
                    *results[i].lock().unwrap() = Some((r0, r1, r2, spans_origin));
                }
            });
        }
    });

    let out_path = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/moved_all_472.tsv";
    let mut f = File::create(out_path).unwrap();
    writeln!(
        f,
        "table\troute\tstock\tlabel\tsize\tround\tspans_origin\tdiff_p1\tdiff_p2\tany_diff\tcause\torigin_wrong\tp1_wrong\tp2_wrong\torigin_ans\tp1_ans\tp2_ans"
    )
    .unwrap();

    let mut total_diff = 0usize;
    let mut by_table: HashMap<&str, (usize, usize)> = HashMap::new();
    let mut by_cause: HashMap<&str, usize> = HashMap::new();
    let mut any_wrong_shown = 0usize;

    for (i, c) in cases.iter().enumerate() {
        let (r0, r1, r2, spans_origin) = results[i].lock().unwrap().take().unwrap();
        let differs = |a: &EvalRes, b: &EvalRes| -> bool {
            if a.ok != b.ok {
                return true;
            }
            if !a.ok {
                return a.msg != b.msg;
            }
            if a.closed != b.closed || a.unchanged != b.unchanged {
                return true;
            }
            let dv = (a.vol - b.vol).abs();
            let tol = 1e-6 * a.vol.abs() + 1e-5;
            dv > tol
        };
        let d1 = differs(&r0, &r1);
        let d2 = differs(&r0, &r2);
        let any_d = d1 || d2;
        let cause = if !any_d {
            "same"
        } else if c.size <= 1e-6 {
            "(ii)_world_cutter_precision"
        } else if spans_origin {
            "(i)_origin_span_vs_near_corner"
        } else {
            "(iii)_other"
        };
        let e = by_table.entry(c.table).or_insert((0, 0));
        e.0 += 1;
        if any_d {
            total_diff += 1;
            e.1 += 1;
            *by_cause.entry(cause).or_insert(0) += 1;
            let w0 = wrong_flags(&r0);
            let w1 = wrong_flags(&r1);
            let w2 = wrong_flags(&r2);
            if (r0.ok && w0 != "none") || (r1.ok && w1 != "none") || (r2.ok && w2 != "none") {
                any_wrong_shown += 1;
            }
            println!(
                "DIFF [{}] {} | cause={} | spans0={} | w=({},{},{}) | orig={} | p1={} | p2={}",
                c.table,
                c.label,
                cause,
                spans_origin,
                w0,
                w1,
                w2,
                fmt_res(&r0),
                fmt_res(&r1),
                fmt_res(&r2)
            );
        }
        writeln!(
            f,
            "{}\t{}\t{}\t{}\t{:e}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            c.table,
            c.route,
            c.stock_name,
            c.label,
            c.size,
            c.round,
            spans_origin,
            d1,
            d2,
            any_d,
            cause,
            wrong_flags(&r0),
            wrong_flags(&r1),
            wrong_flags(&r2),
            fmt_res(&r0),
            fmt_res(&r1),
            fmt_res(&r2),
        )
        .unwrap();
    }

    println!("=== SUMMARY (472 cells) ===");
    println!("total_diff={total_diff}/472, any_wrong_shown_among_diffs={any_wrong_shown}");
    for (t, (tot, df)) in &by_table {
        println!("  table {t}: {df}/{tot} differ");
    }
    for (k, v) in &by_cause {
        println!("  cause {k}: {v}");
    }
}
