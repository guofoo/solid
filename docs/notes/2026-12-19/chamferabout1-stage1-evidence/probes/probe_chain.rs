use solid_engine::{
    BoolMode, Engine, Mesh, MeshEngine, Outline, Plane, Profile, Segment, Solid, P3, shown_step,
};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::fs::File;
use std::io::Write;

fn non_manifold_edges(mesh: &Mesh) -> usize {
    let mut edge_cnt: HashMap<([i64;3],[i64;3]), i32> = HashMap::new();
    let key = |p: [f64;3]| [(p[0]*1e5).round() as i64, (p[1]*1e5).round() as i64, (p[2]*1e5).round() as i64];
    for (_, [a,b,c]) in mesh.face_triangles() {
        let ka = key(a); let kb = key(b); let kc = key(c);
        for (u, v) in [(ka, kb), (kb, kc), (kc, ka)] {
            if u == v { continue; }
            let (k, s) = if u < v { ((u, v), 1) } else { ((v, u), -1) };
            *edge_cnt.entry(k).or_insert(0) += s;
        }
    }
    edge_cnt.values().filter(|&&v| v != 0).count()
}

fn show_number(v: f64) -> String {
    if v.abs() < solid_engine::SMALLEST_LENGTH { return "0".into(); }
    let text = if v.abs() < 0.0005 { format!("{v:.6}") } else { format!("{v:.3}") };
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn sub(a: P3, b: P3) -> P3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn dot(a: P3, b: P3) -> f64 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn cross(a: P3, b: P3) -> P3 {
    [a[1]*b[2] - a[2]*b[1], a[2]*b[0] - a[0]*b[2], a[0]*b[1] - a[1]*b[0]]
}
fn norm(a: P3) -> f64 { dot(a, a).sqrt() }

// Closest point on triangle (a,b,c) to p (Ericson, Real-Time Collision Detection)
fn point_tri_dist(p: P3, a: P3, b: P3, c: P3) -> f64 {
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0. && d2 <= 0. { return norm(ap); }

    let bp = sub(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0. && d4 <= d3 { return norm(bp); }

    let vc = d1*d4 - d3*d2;
    if vc <= 0. && d1 >= 0. && d3 <= 0. {
        let v = d1 / (d1 - d3);
        return norm(sub(p, [a[0]+v*ab[0], a[1]+v*ab[1], a[2]+v*ab[2]]));
    }

    let cp = sub(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0. && d5 <= d6 { return norm(cp); }

    let vb = d5*d2 - d1*d6;
    if vb <= 0. && d2 >= 0. && d6 <= 0. {
        let w = d2 / (d2 - d6);
        return norm(sub(p, [a[0]+w*ac[0], a[1]+w*ac[1], a[2]+w*ac[2]]));
    }

    let va = d3*d6 - d5*d4;
    if va <= 0. && (d4 - d3) >= 0. && (d5 - d6) >= 0. {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return norm(sub(p, [b[0]+w*(c[0]-b[0]), b[1]+w*(c[1]-b[1]), b[2]+w*(c[2]-b[2])]));
    }

    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    let q = [a[0] + ab[0]*v + ac[0]*w, a[1] + ab[1]*v + ac[1]*w, a[2] + ab[2]*v + ac[2]*w];
    norm(sub(p, q))
}

fn dist_to_mesh(mesh: &Mesh, p: P3) -> f64 {
    let mut best = f64::INFINITY;
    for (_, [a, b, c]) in mesh.face_triangles() {
        let d = point_tri_dist(p, a, b, c);
        if d < best { best = d; }
    }
    best
}

// Section check: intersect mesh triangles with the plane perpendicular to `tangent` at `p`,
// and find the minimum distance from `p` to the section polygon (plus distances along both face directions).
fn section_cutback(mesh: &Mesh, p: P3, tangent: P3) -> f64 {
    let tlen = norm(tangent);
    let t = [tangent[0]/tlen, tangent[1]/tlen, tangent[2]/tlen];
    let mut best = f64::INFINITY;
    for (_, tri) in mesh.face_triangles() {
        let sd = [dot(sub(tri[0], p), t), dot(sub(tri[1], p), t), dot(sub(tri[2], p), t)];
        let mut pts = Vec::new();
        for (i, j) in [(0,1),(1,2),(2,0)] {
            if sd[i].abs() < 1e-12 { pts.push(tri[i]); }
            if (sd[i] < 0. && sd[j] > 0.) || (sd[i] > 0. && sd[j] < 0.) {
                let u = sd[i] / (sd[i] - sd[j]);
                pts.push([
                    tri[i][0] + u*(tri[j][0]-tri[i][0]),
                    tri[i][1] + u*(tri[j][1]-tri[i][1]),
                    tri[i][2] + u*(tri[j][2]-tri[i][2]),
                ]);
            }
        }
        if pts.len() >= 2 {
            let a = pts[0];
            let b = pts[1];
            let ab = sub(b, a);
            let ab2 = dot(ab, ab);
            let q = if ab2 > 1e-24 {
                let k = (dot(sub(p, a), ab) / ab2).clamp(0., 1.);
                [a[0]+k*ab[0], a[1]+k*ab[1], a[2]+k*ab[2]]
            } else { a };
            let d = norm(sub(p, q));
            if d < best { best = d; }
        }
    }
    if best.is_finite() { best } else { dist_to_mesh(mesh, p) }
}

struct Member {
    name: &'static str,
    pick: P3,
    tangent: P3,
}

struct Stock {
    name: String,
    radius: f64,
    solid: Solid,
    members: Vec<Member>,
    sizes: Vec<f64>,
    picks: Vec<(String, Vec<usize>)>,
    hand_fn: Box<dyn Fn(f64) -> Option<f64>>,
}

fn cube_fillet_stock(r: f64, sizes: Vec<f64>) -> Stock {
    let cube = Solid::Placed {
        solid: Box::new(Solid::Box { size: [20., 20., 20.] }),
        position: [10., 10., 10.],
        rotation: [0., 0., 0.],
    };
    let filleted = Solid::Fillet {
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
        ("S1".into(), vec![0]),
        ("A1".into(), vec![1]),
        ("S2".into(), vec![2]),
        ("S1+S2".into(), vec![0, 2]),
        ("S1+A1".into(), vec![0, 1]),
    ];
    let hand_fn = Box::new(move |s: f64| {
        let a_stock = 400. - r*r*(1. - PI/4.);
        let v_stock = 20. * a_stock;
        let dv = if s <= r {
            (20. - r)*s*s + (PI/4.)*(r*s*s - s*s*s/3.)
        } else {
            let dv_r = (20. - r)*r*r + (PI/6.)*r*r*r;
            let rem_int = a_stock*(s - r) - ((20. - r).powi(3) - (20. - s).powi(3))/3.;
            dv_r + rem_int
        };
        Some(v_stock - dv)
    });
    Stock {
        name: format!("cube_fillet_R{}", r as i32),
        radius: r,
        solid: filleted,
        members,
        sizes,
        picks,
        hand_fn,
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
    let hw = w / 2.0;
    let hd = d / 2.0;
    let c = std::f64::consts::FRAC_1_SQRT_2;
    Outline::Path {
        start: [-hw + r, hd],
        segments: vec![
            Segment::Line { to: [hw - r, hd] },
            Segment::Arc { through: [hw - r + r*c, hd - r + r*c], to: [hw, hd - r] },
            Segment::Line { to: [hw, -hd + r] },
            Segment::Arc { through: [hw - r + r*c, -hd + r - r*c], to: [hw - r, -hd] },
            Segment::Line { to: [-hw + r, -hd] },
            Segment::Arc { through: [-hw + r - r*c, -hd + r - r*c], to: [-hw, -hd + r] },
            Segment::Line { to: [-hw, hd - r] },
            Segment::Arc { through: [-hw + r - r*c, hd - r + r*c], to: [-hw + r, hd] },
        ],
    }
}

fn slot_stock() -> Stock {
    // Plate 60x30 on XZ (y in [0,20]), through-slot L=20, R=4.
    // On Plane::Xz, u = +X, v = -Z, normal = +Y.
    let l = 20.0;
    let r = 4.0;
    let h = 20.0;
    let profile = Profile {
        outlines: vec![
            Outline::Rect { center: [0., 0.], size: [60., 30.] },
            stadium_outline(l, r),
        ],
    };
    let solid = Solid::Extrude { profile, plane: Plane::Xz, height: h, both: false };
    let members = vec![
        Member { name: "S1", pick: [0., h, -r], tangent: [1., 0., 0.] },
        Member { name: "A1", pick: [l/2. + r, h, 0.], tangent: [0., 0., 1.] },
        Member { name: "S2", pick: [0., h, r], tangent: [1., 0., 0.] },
        Member { name: "A2", pick: [-l/2. - r, h, 0.], tangent: [0., 0., 1.] },
    ];
    let picks = vec![
        ("S1".into(), vec![0]),
        ("A1".into(), vec![1]),
        ("S2".into(), vec![2]),
        ("A2".into(), vec![3]),
        ("S1+S2".into(), vec![0, 2]),
        ("S1+A1".into(), vec![0, 1]),
    ];
    let hand_fn = Box::new(move |s: f64| {
        let v_stock = (60.*30. - (l*2.*r + PI*r*r)) * h;
        let dv = (l + PI*r)*s*s + (PI/3.)*s*s*s;
        Some(v_stock - dv)
    });
    Stock {
        name: "slot_cutout_R4".into(),
        radius: r,
        solid,
        members,
        sizes: vec![2., 4., 5.],
        picks,
        hand_fn,
    }
}

fn rounded_rect_stock() -> Stock {
    let w = 40.0;
    let d = 30.0;
    let r = 4.0;
    let h = 20.0;
    let profile = Profile { outlines: vec![rounded_rect_outline(w, d, r)] };
    let solid = Solid::Extrude { profile, plane: Plane::Xz, height: h, both: false };
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let hw = w/2.; let hd = d/2.;
    // On Plane::Xz, (u, v) -> (x=u, z=-v)
    let members = vec![
        Member { name: "S_top",   pick: [0., h, -hd], tangent: [1., 0., 0.] },
        Member { name: "A_tr",    pick: [hw - r + r*c, h, -(hd - r + r*c)], tangent: [1., 0., 1.] },
        Member { name: "S_right", pick: [hw, h, 0.], tangent: [0., 0., 1.] },
        Member { name: "A_br",    pick: [hw - r + r*c, h, hd - r + r*c], tangent: [-1., 0., 1.] },
        Member { name: "S_bot",   pick: [0., h, hd], tangent: [1., 0., 0.] },
        Member { name: "A_bl",    pick: [-(hw - r + r*c), h, hd - r + r*c], tangent: [-1., 0., -1.] },
        Member { name: "S_left",  pick: [-hw, h, 0.], tangent: [0., 0., 1.] },
        Member { name: "A_tl",    pick: [-(hw - r + r*c), h, -(hd - r + r*c)], tangent: [1., 0., -1.] },
    ];
    let picks = vec![
        ("S_top".into(), vec![0]),
        ("A_tr".into(), vec![1]),
        ("S_right".into(), vec![2]),
        ("S_top+S_right".into(), vec![0, 2]),
        ("S_top+A_tr".into(), vec![0, 1]),
    ];
    let hand_fn = Box::new(move |s: f64| {
        let a_stock = w*d - (4. - PI)*r*r;
        let v_stock = a_stock * h;
        let lx = w - 2.*r;
        let lz = d - 2.*r;
        let dv = if s <= r {
            (lx + lz)*s*s + PI*(r*s*s - s*s*s/3.)
        } else {
            let dv_r = (lx + lz)*r*r + (2.*PI/3.)*r*r*r;
            // integral from r to s of (a_stock - (w - 2t)(d - 2t)) dt
            let f = |t: f64| a_stock*t - (w*d*t - (w + d)*t*t + (4./3.)*t*t*t);
            dv_r + f(s) - f(r)
        };
        Some(v_stock - dv)
    });
    Stock {
        name: "rounded_rect_R4".into(),
        radius: r,
        solid,
        members,
        sizes: vec![2., 4., 5.],
        picks,
        hand_fn,
    }
}

fn plate_fillet_all_round_stock() -> Stock {
    let w = 40.0;
    let h = 16.0;
    let d = 30.0;
    let r = 4.0;
    let hw = w/2.; let hd = d/2.;
    let plate = Solid::Placed {
        solid: Box::new(Solid::Box { size: [w, h, d] }),
        position: [0., h/2., 0.],
        rotation: [0., 0., 0.],
    };
    let solid = Solid::Fillet {
        solid: Box::new(plate),
        radius: r,
        edges: vec![[hw, h/2., -hd], [hw, h/2., hd], [-hw, h/2., hd], [-hw, h/2., -hd]],
    };
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let members = vec![
        Member { name: "S_top",   pick: [0., h, -hd], tangent: [1., 0., 0.] },
        Member { name: "A_tr",    pick: [hw - r + r*c, h, -(hd - r + r*c)], tangent: [1., 0., 1.] },
        Member { name: "S_right", pick: [hw, h, 0.], tangent: [0., 0., 1.] },
        Member { name: "A_br",    pick: [hw - r + r*c, h, hd - r + r*c], tangent: [-1., 0., 1.] },
        Member { name: "S_bot",   pick: [0., h, hd], tangent: [1., 0., 0.] },
        Member { name: "A_bl",    pick: [-(hw - r + r*c), h, hd - r + r*c], tangent: [-1., 0., -1.] },
        Member { name: "S_left",  pick: [-hw, h, 0.], tangent: [0., 0., 1.] },
        Member { name: "A_tl",    pick: [-(hw - r + r*c), h, -(hd - r + r*c)], tangent: [1., 0., -1.] },
    ];
    let picks = vec![
        ("S_top".into(), vec![0]),
        ("A_tr".into(), vec![1]),
        ("S_right".into(), vec![2]),
        ("S_top+S_right".into(), vec![0, 2]),
        ("S_top+A_tr".into(), vec![0, 1]),
    ];
    let hand_fn = Box::new(move |s: f64| {
        let a_stock = w*d - (4. - PI)*r*r;
        let v_stock = a_stock * h;
        let lx = w - 2.*r;
        let lz = d - 2.*r;
        let dv = if s <= r {
            (lx + lz)*s*s + PI*(r*s*s - s*s*s/3.)
        } else {
            let dv_r = (lx + lz)*r*r + (2.*PI/3.)*r*r*r;
            let f = |t: f64| a_stock*t - (w*d*t - (w + d)*t*t + (4./3.)*t*t*t);
            dv_r + f(s) - f(r)
        };
        Some(v_stock - dv)
    });
    Stock {
        name: "plate_fillet_all_round_R4".into(),
        radius: r,
        solid,
        members,
        sizes: vec![2., 4., 5.],
        picks,
        hand_fn,
    }
}

fn closed_stadium_boss_stock() -> Stock {
    let l = 20.0;
    let r = 5.0;
    let h = 20.0;
    let profile = Profile { outlines: vec![stadium_outline(l, r)] };
    let solid = Solid::Extrude { profile, plane: Plane::Xz, height: h, both: false };
    let members = vec![
        Member { name: "S1", pick: [0., h, -r], tangent: [1., 0., 0.] },
        Member { name: "A1", pick: [l/2. + r, h, 0.], tangent: [0., 0., 1.] },
        Member { name: "S2", pick: [0., h, r], tangent: [1., 0., 0.] },
        Member { name: "A2", pick: [-l/2. - r, h, 0.], tangent: [0., 0., 1.] },
    ];
    let picks = vec![
        ("S1".into(), vec![0]),
        ("A1".into(), vec![1]),
        ("S2".into(), vec![2]),
        ("A2".into(), vec![3]),
        ("S1+S2".into(), vec![0, 2]),
        ("S1+A1".into(), vec![0, 1]),
    ];
    let hand_fn = Box::new(move |s: f64| {
        if s > r { return None; } // over half-width: cannot fit
        let v_stock = (l*2.*r + PI*r*r) * h;
        let dv = l*s*s + PI*(r*s*s - s*s*s/3.);
        Some(v_stock - dv)
    });
    Stock {
        name: "closed_chain_stadium_R5".into(),
        radius: r,
        solid,
        members,
        sizes: vec![2., 5., 6.],
        picks,
        hand_fn,
    }
}

fn bevelled_members(mesh: &Mesh, members: &[Member], size: f64) -> (Vec<&'static str>, String) {
    let mut hit = Vec::new();
    let mut details = Vec::new();
    let thresh = (0.15 * size).max(0.05);
    for m in members {
        let d = section_cutback(mesh, m.pick, m.tangent);
        let yes = d > thresh;
        if yes { hit.push(m.name); }
        details.push(format!("{}:{:.2}", m.name, d));
    }
    (hit, details.join(";"))
}

fn main() {
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1";
    let mut f = File::create(format!("{out_dir}/stage1_chain.tsv")).unwrap();
    let mut f_opt1 = File::create(format!("{out_dir}/stage1_chain_opt1.tsv")).unwrap();
    writeln!(f, "stock\tradius\tpick\tsize\tsize_rel\texact_status\texact_vol\texact_reason\tmesh_status\tmesh_raw_vol\tmesh_corr_vol\tmesh_err\tmesh_step\twritten\tbevelled_edges\tsection_cutbacks\tnon_manifold_edges\thand_vol\tmiss\tin_est\tin_half_step\tverdict\tsentence").unwrap();
    writeln!(f_opt1, "stock\tradius\tpick\tsize\tsize_rel\topt1_status\topt1_raw_vol\topt1_corr_vol\topt1_err\topt1_step\topt1_written\topt1_bevelled\topt1_nm\thand_vol\topt1_miss\topt1_in_est\topt1_in_half_step\topt1_verdict").unwrap();

    let stocks = vec![
        cube_fillet_stock(1., vec![0.5, 1., 1.5]),
        cube_fillet_stock(2., vec![1., 2., 3.]),
        cube_fillet_stock(3., vec![1.5, 3., 4.]),
        cube_fillet_stock(5., vec![2., 5., 6.]),
        slot_stock(),
        rounded_rect_stock(),
        plate_fillet_all_round_stock(),
        closed_stadium_boss_stock(),
    ];

    let mut exact_eng = MeshEngine::new();
    let mut mesh_eng = MeshEngine::mesh_only();
    let mut total = 0usize;
    let mut counts = std::collections::BTreeMap::<&str, usize>::new();
    let mut wrong_exacts = Vec::new();

    for stock in &stocks {
        let all_picks: Vec<P3> = stock.members.iter().map(|m| m.pick).collect();
        for &(ref pick_label, ref pick_idx) in &stock.picks {
            let pick_pts: Vec<P3> = pick_idx.iter().map(|&i| stock.members[i].pick).collect();
            for &size in &stock.sizes {
                total += 1;
                let size_rel = if size < stock.radius { "under" } else if (size - stock.radius).abs() < 1e-9 { "at" } else { "over" };
                let solid = Solid::Chamfer {
                    solid: Box::new(stock.solid.clone()),
                    size,
                    edges: pick_pts.clone(),
                };
                let hand = (stock.hand_fn)(size);
                let hand_s = hand.map(|v| format!("{v:.6}")).unwrap_or_else(|| "NONE".into());

                // 1. Exact route (as app runs MeshEngine::new())
                let ex_res = exact_eng.build(&solid);
                let (ex_status, ex_vol_s, ex_reason) = match &ex_res {
                    Ok(m) if m.exact => {
                        if let Some(hv) = hand {
                            if (m.volume - hv).abs() > 0.01 {
                                wrong_exacts.push(format!("{} {} s={}: exact={:.6} hand={:.6} diff={:+.6}", stock.name, pick_label, size, m.volume, hv, m.volume - hv));
                            }
                        } else {
                            wrong_exacts.push(format!("{} {} s={}: exact={:.6} hand=NONE (should not fit)", stock.name, pick_label, size, m.volume));
                        }
                        ("exact", format!("{:.6}", m.volume), "none".to_string())
                    }
                    Ok(m) => {
                        let why = m.approximation_reason().unwrap_or("unknown").to_string();
                        ("approx", format!("{:.6}", m.shown_volume(0.).value), why)
                    }
                    Err(e) => ("failed", "NA".into(), e.message.clone()),
                };

                // 2. Triangle route (MeshEngine::mesh_only())
                let tr_res = mesh_eng.build(&solid);
                let (tr_status, raw_s, corr_s, err_s, step_s, written_s, bev_s, sec_s, nm_s, miss_s, in_est_s, in_half_s, verdict, sentence) = match &tr_res {
                    Ok(m) => {
                        let sv = m.shown_volume(0.);
                        let step = shown_step(sv.error);
                        let shown = sv.shown();
                        let written = format!("about {}", show_number(shown));
                        let (bev, sec) = bevelled_members(m, &stock.members, size);
                        let nm = non_manifold_edges(m);
                        let all_bevelled = bev.len() == stock.members.len();
                        let bev_str = if bev.is_empty() { "none".into() } else { bev.join(",") };
                        let (miss_s, in_est, in_half, verdict) = match hand {
                            Some(hv) => {
                                let miss = sv.value - hv;
                                let ie = miss.abs() <= sv.error;
                                let ih = (shown - hv).abs() <= step / 2.0 + 1e-12;
                                let v = if !all_bevelled || nm > 0 {
                                    "other part"
                                } else if ie {
                                    "same part within its doubt"
                                } else {
                                    "same part outside its doubt"
                                };
                                (format!("{miss:+.6}"), format!("{ie}"), format!("{ih}"), v)
                            }
                            None => ("NA".into(), "false".into(), "false".into(), "other part"),
                        };
                        let sent = if ex_status == "approx" {
                            format!("approx-fallback: {}; tangent-extent-unknown", ex_reason)
                        } else if ex_status == "exact" {
                            "mesh-only-forced; tangent-extent-unknown".into()
                        } else {
                            format!("exact-failed: {}; tangent-extent-unknown", ex_reason)
                        };
                        ("ok", format!("{:.6}", m.volume), format!("{:.6}", sv.value), format!("{:.6}", sv.error), format!("{step}"), written, bev_str, sec, format!("{nm}"), miss_s, in_est, in_half, verdict, sent)
                    }
                    Err(e) => {
                        ("failed", "NA".into(), "NA".into(), "NA".into(), "NA".into(), "failed".into(), "none".into(), "NA".into(), "NA".into(), "NA".into(), "NA".into(), "NA".into(), "failed", e.message.clone())
                    }
                };
                *counts.entry(verdict).or_insert(0) += 1;
                writeln!(f, "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    stock.name, stock.radius, pick_label, size, size_rel,
                    ex_status, ex_vol_s, ex_reason,
                    tr_status, raw_s, corr_s, err_s, step_s, written_s,
                    bev_s, sec_s, nm_s, hand_s, miss_s, in_est_s, in_half_s, verdict, sentence).unwrap();

                // 3. Option (i) simulation: triangle route with ALL chain members expanded
                let solid_all = Solid::Chamfer {
                    solid: Box::new(stock.solid.clone()),
                    size,
                    edges: all_picks.clone(),
                };
                let o1 = mesh_eng.build(&solid_all);
                match &o1 {
                    Ok(m) => {
                        let sv = m.shown_volume(0.);
                        let step = shown_step(sv.error);
                        let shown = sv.shown();
                        let written = format!("about {}", show_number(shown));
                        let (bev, _) = bevelled_members(m, &stock.members, size);
                        let nm = non_manifold_edges(m);
                        let all_bevelled = bev.len() == stock.members.len();
                        let bev_str = if bev.is_empty() { "none".into() } else { bev.join(",") };
                        let (miss_s, ie_s, ih_s, v) = match hand {
                            Some(hv) => {
                                let miss = sv.value - hv;
                                let ie = miss.abs() <= sv.error;
                                let ih = (shown - hv).abs() <= step / 2.0 + 1e-12;
                                let v = if !all_bevelled || nm > 0 { "other part" }
                                    else if ie { "same part within its doubt" }
                                    else { "same part outside its doubt" };
                                (format!("{miss:+.6}"), format!("{ie}"), format!("{ih}"), v)
                            }
                            None => ("NA".into(), "false".into(), "false".into(), "other part"),
                        };
                        writeln!(f_opt1, "{}\t{}\t{}\t{}\t{}\tok\t{:.6}\t{:.6}\t{:.6}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                            stock.name, stock.radius, pick_label, size, size_rel,
                            m.volume, sv.value, sv.error, step, written, bev_str, nm, hand_s, miss_s, ie_s, ih_s, v).unwrap();
                    }
                    Err(e) => {
                        writeln!(f_opt1, "{}\t{}\t{}\t{}\t{}\tfailed\tNA\tNA\tNA\tNA\tfailed\tnone\tNA\t{}\tNA\tNA\tNA\tfailed ({})",
                            stock.name, stock.radius, pick_label, size, size_rel, hand_s, e.message).unwrap();
                    }
                }
            }
        }
    }
    println!("CHAIN_TOTAL={total}");
    for (k, v) in &counts {
        println!("  {k}: {v}");
    }
    println!("WRONG_EXACTS={}", wrong_exacts.len());
    for w in &wrong_exacts {
        println!("  WRONG_EXACT: {w}");
    }
}
