//! N-526 (chamferabout1): a Fillet or Chamfer built from triangles is shown only if it is
//! a closed, manifold body inside the Boolean volume check with every picked chain changed.
use solid_engine::{
    Engine, Mesh, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment, SketchFrame, Solid,
    SweepPath, P3,
};
use std::collections::HashMap;
use std::f64::consts::PI;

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
        mesh.face_triangles()
            .map(|(_, [a, b, c])| point_tri_dist(p, a, b, c))
            .fold(f64::INFINITY, f64::min)
    }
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
    picks: Vec<(&'static str, Vec<usize>)>,
    chamfer_hand: Box<dyn Fn(f64) -> Option<f64>>,
    fillet_hand: Box<dyn Fn(f64) -> Option<f64>>,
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
        radius: r,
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
        radius: r,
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

fn rounded_rect_hands(w: f64, d: f64, r: f64, h: f64) -> (Box<dyn Fn(f64) -> Option<f64>>, Box<dyn Fn(f64) -> Option<f64>>) {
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
        radius: r,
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
        radius: r,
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
        radius: r,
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

/// Fault 1 from review-cb-chamfersize1-report2 (N-517, N-526):
/// A 20 mm cube with a 2 mm corner Fillet on (10, 0, 20), then a 2 mm Chamfer picked on
/// (20, 10, 20). Hand volume is 7906.643063 mm3. Previously `main` showed an open mesh
/// with corner (20, 20, 20) intact and "about 7972.6". Under Law A1 it fails with a sentence.
#[test]
fn fault_1_cube_with_2mm_corner_radius_chamfer_2_fails_with_a_sentence() {
    let stock = cube_fillet_stock(2., vec![1., 2., 3.]);
    let hand_s2 = (stock.chamfer_hand)(2.).unwrap();
    assert!((hand_s2 - 7906.643063).abs() < 1e-5, "hand figure {hand_s2}");

    let fault1 = Solid::Chamfer {
        solid: Box::new(stock.solid.clone()),
        size: 2.,
        edges: vec![[20., 10., 20.]],
    };
    for (route, mut engine) in [("app", MeshEngine::new()), ("mesh_only", MeshEngine::mesh_only())] {
        let err = engine.build(&fault1).expect_err(&format!(
            "Fault 1 must fail under Law A1 on {route} instead of showing an open mesh"
        ));
        assert_eq!(
            err.message,
            "The 2 mm chamfer could not be closed as a solid body.",
            "unexpected sentence on {route}: {}",
            err.message
        );
    }

    // Over-radius Chamfer 3 on the app route preserves the exact kernel's refusal sentence.
    let over = Solid::Chamfer {
        solid: Box::new(stock.solid),
        size: 3.,
        edges: vec![[20., 10., 20.]],
    };
    let err = MeshEngine::new().build(&over).unwrap_err();
    assert!(
        err.message.contains("does not fit") && err.message.contains("3 mm chamfer"),
        "expected exact kernel sentence, got: {}",
        err.message
    );
}

/// Table generated from all eight chain stocks, picks, and sizes (under/at/over) for both
/// Chamfer (126 cells) and Fillet (126 cells) on the triangle route: every shown body is
/// closed and manifold with every chain member changed, every refusal carries a sentence,
/// and all 54 right Chamfer cells and 78 right Fillet cells match their hand figures within doubt.
#[test]
fn every_chain_cell_shows_a_closed_changed_body_or_fails_with_a_sentence() {
    let stocks = vec![
        cube_fillet_stock(1., vec![0.5, 1., 1.5]),
        cube_fillet_stock(2., vec![1., 2., 3.]),
        cube_fillet_stock(3., vec![1.5, 3., 4.]),
        cube_fillet_stock(5., vec![2., 5., 6.]),
        slot_stock(),
        rounded_rect_stock(),
        plate_fillet_all_round_stock(),
        closed_stadium_stock(),
    ];

    let mut mesh_eng = MeshEngine::mesh_only();
    let mut chamfer_right = 0usize;
    let mut chamfer_failed = 0usize;
    let mut fillet_right = 0usize;
    let mut fillet_failed = 0usize;
    let mut fillet_closed_over = 0usize;
    let mut faults = Vec::new();

    for stock in &stocks {
        for &(pick_label, ref pick_idx) in &stock.picks {
            let pick_pts: Vec<P3> = pick_idx.iter().map(|&i| stock.members[i].pick).collect();
            for &size in &stock.sizes {
                for round in [false, true] {
                    let kind = if round { "Fillet" } else { "Chamfer" };
                    let solid = if round {
                        Solid::Fillet {
                            solid: Box::new(stock.solid.clone()),
                            radius: size,
                            edges: pick_pts.clone(),
                        }
                    } else {
                        Solid::Chamfer {
                            solid: Box::new(stock.solid.clone()),
                            size,
                            edges: pick_pts.clone(),
                        }
                    };
                    let hand = if round {
                        (stock.fillet_hand)(size)
                    } else {
                        (stock.chamfer_hand)(size)
                    };
                    let tag = format!("{} {kind} {pick_label} s={size}", stock.name);
                    match mesh_eng.build(&solid) {
                        Ok(mesh) => {
                            let nm = non_manifold_edges(&mesh);
                            if nm != 0 {
                                faults.push(format!("{tag}: shown open/non-manifold mesh (nm={nm})"));
                            }
                            let thresh = if round {
                                (0.10 * size).max(0.03)
                            } else {
                                (0.15 * size).max(0.05)
                            };
                            for m in &stock.members {
                                let d = section_cutback(&mesh, m.pick, m.tangent);
                                if d <= thresh {
                                    faults.push(format!(
                                        "{tag}: member {} unchanged (cutback={d:.4} <= {thresh:.4})",
                                        m.name
                                    ));
                                }
                            }
                            if let Some(hv) = hand {
                                let sv = mesh.shown_volume(0.);
                                let miss = (sv.value - hv).abs();
                                if miss > sv.error {
                                    faults.push(format!(
                                        "{tag}: shown {:.3} outside doubt {:.3} vs hand {hv:.3} (miss={miss:.3})",
                                        sv.value, sv.error
                                    ));
                                }
                                if round {
                                    fillet_right += 1;
                                } else {
                                    chamfer_right += 1;
                                }
                            } else if round && size > stock.radius {
                                // Over-radius Fillets on extruded rounded_rect_R4 (r=5) and
                                // closed_chain_stadium_R5 (r=6) self-trim into closed, changed bodies.
                                fillet_closed_over += 1;
                            } else {
                                faults.push(format!("{tag}: built unexpected body with hand=None"));
                            }
                        }
                        Err(err) => {
                            if err.message.trim().is_empty()
                                || !(err.message.contains("could not be closed")
                                    || err.message.contains("did not change")
                                    || err.message.contains("could not be trusted")
                                    || err.message.contains("could not verify"))
                            {
                                faults.push(format!("{tag}: missing/unexpected sentence: {:?}", err.message));
                            }
                            if round {
                                fillet_failed += 1;
                            } else {
                                chamfer_failed += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
    assert_eq!(chamfer_right, 54, "expected 54 right Chamfer cells");
    assert_eq!(chamfer_failed, 72, "expected 72 refused open Chamfer cells");
    assert_eq!(fillet_right, 78, "expected 78 right Fillet cells");
    assert_eq!(fillet_failed, 37, "expected 37 refused open Fillet cells");
    assert_eq!(fillet_closed_over, 11, "expected 11 closed self-trimmed over-radius Fillet cells");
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

fn mesh_point_dist(mesh: &Mesh, p: P3) -> f64 {
    mesh.face_triangles()
        .map(|(_, [a, b, c])| point_tri_dist(p, a, b, c))
        .fold(f64::INFINITY, f64::min)
}

/// Review CP finding (N-585): tiny Fillets and Chamfers whose expected setback is below
/// 1e-5 mm (down to 1e-7 mm across 60/90/120 deg prisms and 3-section lofts) must build
/// to their hand setback instead of failing with "did not change", while genuinely
/// unchanged and barely-changed edges (loft_3sec_side Fillet 1e-7, bent Sweep Fillets)
/// still fail with "did not change".
#[test]
fn tiny_finishes_build_to_hand_setback_and_unchanged_edges_still_fail() {
    let sec = |z: f64, w: f64| ProfileSection {
        frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, w] }] },
    };
    let loft_hg = Solid::Loft { sections: vec![sec(0., 20.), sec(10., 16.), sec(20., 20.)] };
    let loft_taper = Solid::Loft { sections: vec![sec(0., 20.), sec(10., 16.), sec(20., 12.)] };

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
        ("loft_3sec_cap", loft_hg, [0., 10., 0.], (-1.0_f64 / 26.0_f64.sqrt()).acos().to_degrees()),
        ("loft_3sec_side", loft_taper, [9., 9., 5.], (1.0_f64 / 26.0).acos().to_degrees()),
    ];
    let sizes = [1e-7_f64, 1e-6, 1e-5, 2e-5, 5e-5, 1e-4, 1e-3];

    let mut eng_app = MeshEngine::new();
    let mut eng_mo = MeshEngine::mesh_only();
    let mut built_right = 0usize;
    let mut caught_unchanged = 0usize;
    let mut faults = Vec::new();

    for (name, stock, pick, bend_deg) in &stocks {
        let half = 0.5 * bend_deg.to_radians();
        for round in [false, true] {
            let tool = if round { "Fillet" } else { "Chamfer" };
            for &size in &sizes {
                let hand = if round {
                    size * (1.0 / half.cos() - 1.0)
                } else {
                    size * half.sin()
                };
                let feat = if round {
                    Solid::Fillet { solid: Box::new(stock.clone()), radius: size, edges: vec![*pick] }
                } else {
                    Solid::Chamfer { solid: Box::new(stock.clone()), size, edges: vec![*pick] }
                };
                let expect_unchanged = *name == "loft_3sec_side" && round && size == 1e-7;
                for (route, res) in [("app", eng_app.build(&feat)), ("mesh_only", eng_mo.build(&feat))] {
                    let tag = format!("{name} {tool} s={size:e} [{route}]");
                    if expect_unchanged {
                        match res {
                            Err(e) if e.message.contains("did not change one of the selected edges") => {
                                caught_unchanged += 1;
                            }
                            Err(e) => faults.push(format!("{tag}: wrong error: {}", e.message)),
                            Ok(m) => faults.push(format!(
                                "{tag}: unchanged edge unexpectedly built (d={:.3e})",
                                mesh_point_dist(&m, *pick)
                            )),
                        }
                        continue;
                    }
                    match res {
                        Ok(mesh) => {
                            let nm = non_manifold_edges(&mesh);
                            let d = mesh_point_dist(&mesh, *pick);
                            let ratio = d / hand;
                            let (lo, hi) = if size <= 1e-7 { (0.90, 1.70) } else { (0.99, 1.02) };
                            if nm != 0 {
                                faults.push(format!("{tag}: open mesh (nm={nm})"));
                            } else if !(lo..=hi).contains(&ratio) {
                                faults.push(format!(
                                    "{tag}: setback {d:.3e} vs hand {hand:.3e} (ratio={ratio:.4})"
                                ));
                            } else {
                                built_right += 1;
                            }
                        }
                        Err(e) => faults.push(format!("{tag}: refused right body: {}", e.message)),
                    }
                }
            }
        }
    }

    assert!(faults.is_empty(), "{} tiny-size faults:\n{}", faults.len(), faults.join("\n"));
    assert_eq!(built_right, 138, "expected 69 right cells x 2 routes");
    assert_eq!(caught_unchanged, 2, "expected loft_3sec_side Fillet 1e-7 caught on both routes");

    // Below the noise band (0.05 * expected <= 1e-11 * coord), no false refusal.
    let ultra = Solid::Chamfer {
        solid: Box::new(stocks[1].1.clone()),
        size: 1e-10,
        edges: vec![[10., 20., 20.]],
    };
    let ultra_mesh = eng_mo.build(&ultra).expect("ultra-tiny 1e-10 mm chamfer must not falsely refuse");
    assert_eq!(non_manifold_edges(&ultra_mesh), 0);

    // Unchanged (0.01) and barely-changed (0.05) Fillets on a bent Sweep still fail with "did not change".
    let r = 30.0_f64;
    let prof = ProfileSection {
        frame: SketchFrame { plane: Plane::Xz, position: [r, 0., 0.], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [20., 20.] }] },
    };
    let path = SweepPath {
        frame: SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: [0.; 3] },
        start: [r, 0.],
        segments: vec![Segment::Arc {
            through: [r * (PI / 4.).cos(), r * (PI / 4.).sin()],
            to: [0., r],
        }],
        closed: false,
    };
    let sweep = Solid::Sweep { profile: Box::new(prof), path: Box::new(path) };
    let sm = eng_mo.build(&sweep).unwrap();
    let curved_edge_pick = sm
        .edge_info
        .iter()
        .find(|e| (e.length - 20.0 * PI).abs() < 1.0)
        .expect("curved outer sweep edge")
        .middle;
    for radius in [0.01_f64, 0.05] {
        let feat = Solid::Fillet {
            solid: Box::new(sweep.clone()),
            radius,
            edges: vec![curved_edge_pick],
        };
        let err = eng_mo
            .build(&feat)
            .expect_err(&format!("bent Sweep Fillet {radius} must still fail as unchanged"));
        assert!(
            err.message.contains("did not change one of the selected edges"),
            "unexpected bent Sweep Fillet {radius} sentence: {}",
            err.message
        );
    }
}
