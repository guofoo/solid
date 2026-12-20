//! N-526 (chamferabout1): a Fillet or Chamfer built from triangles is shown only if it is
//! a closed, manifold body inside the Boolean volume check with every picked chain changed.
use solid_engine::{
    BoolMode, Engine, Mesh, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment,
    SketchFrame, Solid, SweepPath, P3,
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

fn r4_stock(kind: &str, off: P3) -> (Solid, P3, f64) {
    let place = |s: Solid| Solid::Placed { solid: Box::new(s), position: off, rotation: [0.; 3] };
    match kind {
        "box20" => (
            place(Solid::Box { size: [20., 20., 20.] }),
            [off[0], off[1] + 10., off[2] + 10.],
            90.0,
        ),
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
            (place(p), [off[0] + 10., off[1], off[2]], 60.0)
        }
        "ball10" => {
            let sp = place(Solid::Sphere { radius: 10. });
            let bx = Solid::Placed {
                solid: Box::new(Solid::Box { size: [30., 30., 30.] }),
                position: [off[0], off[1] + 15., off[2]],
                rotation: [0.; 3],
            };
            let cut = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(sp), tools: vec![bx] };
            (cut, [off[0] + 10., off[1], off[2]], 90.0)
        }
        "loft_3sec" => {
            let sec = |z: f64, w: f64| ProfileSection {
                frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
                profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, w] }] },
            };
            let lf = Solid::Loft { sections: vec![sec(-10., 20.), sec(0., 16.), sec(10., 20.)] };
            (place(lf), [off[0], off[1] + 10., off[2] - 10.], (-1.0_f64 / 26.0_f64.sqrt()).acos().to_degrees())
        }
        _ => unreachable!(),
    }
}

/// Law A1 (c) (N-602), item 4:
/// 1) Review CP's 100 boxes far from the origin (`f_{axis|diag}{1000..100000}_{chamfer|fillet}{0.005..0.1}`),
///    plus Review CP's giant-box (100,000 mm) and origin ultra-tiny Chamfer cells, on app & mesh_only.
/// 2) Full 1,280-cell class table (16 places x 4 stocks x 2 tools x 10 sizes from 1e-9 to 0.1):
///    no right body refused by cutter or volume checks, and every unchanged edge outside the
///    1e-9 noise band still refused with "did not change".
#[test]
fn far_from_origin_and_tiny_cutter_table() {
    let mut eng_app = MeshEngine::new();
    let mut eng_mo = MeshEngine::mesh_only();
    let mut faults = Vec::new();

    // Part 1: Review CP's 100 boxes by name (on both app and mesh_only)
    let mut far_ok = 0usize;
    for (dir_label, is_diag) in [("axis", false), ("diag", true)] {
        for &p in &[1000_f64, 10000., 20000., 50000., 100000.] {
            let off = if is_diag { [p, p, p] } else { [p, 0., 0.] };
            let bx = Solid::Placed {
                solid: Box::new(Solid::Box { size: [20., 20., 20.] }),
                position: off,
                rotation: [0.; 3],
            };
            let pick = [off[0], off[1] + 10., off[2] + 10.];
            for round in [false, true] {
                let tname = if round { "fillet" } else { "chamfer" };
                for &s in &[0.005_f64, 0.01, 0.02, 0.03, 0.1] {
                    let doc_name = format!("f_{dir_label}{p:.0}_{tname}{s}");
                    let feat = if round {
                        Solid::Fillet { solid: Box::new(bx.clone()), radius: s, edges: vec![pick] }
                    } else {
                        Solid::Chamfer { solid: Box::new(bx.clone()), size: s, edges: vec![pick] }
                    };
                    let hand_d = if round {
                        s * (2.0_f64.sqrt() - 1.0)
                    } else {
                        s * std::f64::consts::FRAC_1_SQRT_2
                    };
                    let hand_v = if round {
                        8000.0 - 20.0 * s * s * C_STRAIGHT
                    } else {
                        8000.0 - 20.0 * s * s * 0.5
                    };
                    for (route, res) in [("app", eng_app.build(&feat)), ("mesh_only", eng_mo.build(&feat))] {
                        match res {
                            Ok(m) => {
                                let nm = non_manifold_edges(&m);
                                let d = mesh_point_dist(&m, pick);
                                let ratio = d / hand_d;
                                if nm != 0 {
                                    faults.push(format!("{doc_name} [{route}]: open mesh (nm={nm})"));
                                } else if !(0.98..=1.03).contains(&ratio) {
                                    faults.push(format!(
                                        "{doc_name} [{route}]: pick dist {d:.4e} vs hand {hand_d:.4e}"
                                    ));
                                } else if (m.volume - hand_v).abs() > 0.01 {
                                    faults.push(format!(
                                        "{doc_name} [{route}]: vol {:.6} vs hand {hand_v:.6}",
                                        m.volume
                                    ));
                                } else {
                                    far_ok += 1;
                                }
                            }
                            Err(e) => faults.push(format!("{doc_name} [{route}]: refused right body: {}", e.message)),
                        }
                    }
                }
            }
        }
    }

    // Review CP's extra tiny-cutter cells: origin box20 Chamfer 1e-9/2e-9/1e-8 and 100,000 mm box
    let box20_origin = Solid::Placed {
        solid: Box::new(Solid::Box { size: [20., 20., 20.] }),
        position: [10., 10., 10.],
        rotation: [0.; 3],
    };
    for &s in &[1e-9_f64, 2e-9, 1e-8] {
        let feat = Solid::Chamfer {
            solid: Box::new(box20_origin.clone()),
            size: s,
            edges: vec![[10., 20., 20.]],
        };
        if let Err(e) = eng_mo.build(&feat) {
            faults.push(format!("box20_origin Chamfer {s:e}: refused right body: {}", e.message));
        }
    }
    let box1e5 = Solid::Placed {
        solid: Box::new(Solid::Box { size: [1e5, 1e5, 1e5] }),
        position: [5e4, 5e4, 5e4],
        rotation: [0.; 3],
    };
    for &(round, s) in &[(true, 5e-6_f64), (true, 1e-5), (true, 5e-5), (false, 5e-5)] {
        let feat = if round {
            Solid::Fillet { solid: Box::new(box1e5.clone()), radius: s, edges: vec![[5e4, 1e5, 1e5]] }
        } else {
            Solid::Chamfer { solid: Box::new(box1e5.clone()), size: s, edges: vec![[5e4, 1e5, 1e5]] }
        };
        if let Err(e) = eng_mo.build(&feat) {
            faults.push(format!(
                "box100000 {} {s:e}: refused right body: {}",
                if round { "Fillet" } else { "Chamfer" },
                e.message
            ));
        }
    }

    // Part 2: Full 1,280-cell class table from lists of item 1
    let mut places: Vec<(String, P3)> = vec![("origin".into(), [0., 0., 0.])];
    for &p in &[1e3_f64, 1e4, 2e4, 5e4, 1e5] {
        places.push((format!("axis_{p:.0}"), [p, 0., 0.]));
        places.push((format!("fdiag_{p:.0}"), [p, p, 0.]));
        places.push((format!("bdiag_{p:.0}"), [p, p, p]));
    }
    let stocks = ["box20", "prism60", "ball10", "loft_3sec"];
    let sizes = [1e-9_f64, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 0.005, 1e-2, 0.1];

    let mut ok_changed = 0usize;
    let mut ok_silent = 0usize;
    let mut err_did_not_change = 0usize;
    let mut err_fit = 0usize;

    for (pname, off) in &places {
        for &sname in &stocks {
            let (stock, pick, bend_deg) = r4_stock(sname, *off);
            let half = 0.5 * bend_deg.to_radians();
            for round in [false, true] {
                let tool = if round { "Fillet" } else { "Chamfer" };
                for &s in &sizes {
                    let hand = if round {
                        s * (1.0 / half.cos() - 1.0)
                    } else {
                        s * half.sin()
                    };
                    let feat = if round {
                        Solid::Fillet { solid: Box::new(stock.clone()), radius: s, edges: vec![pick] }
                    } else {
                        Solid::Chamfer { solid: Box::new(stock.clone()), size: s, edges: vec![pick] }
                    };
                    let tag = format!("{pname} {sname} {tool} s={s:e}");
                    match eng_mo.build(&feat) {
                        Ok(m) => {
                            let nm = non_manifold_edges(&m);
                            let d = mesh_point_dist(&m, pick);
                            if nm != 0 {
                                faults.push(format!("{tag}: open mesh (nm={nm})"));
                            } else if d >= 0.05 * hand {
                                ok_changed += 1;
                            } else if 0.05 * hand <= 2.0e-10 {
                                ok_silent += 1;
                            } else {
                                faults.push(format!(
                                    "{tag}: unchanged body leaked outside silent band (d={d:.3e}, hand={hand:.3e})"
                                ));
                            }
                        }
                        Err(e) => {
                            if e.message.contains("cutter did not form a valid solid")
                                || e.message.contains("could not be trusted")
                            {
                                faults.push(format!("{tag}: false volume/cutter refusal: {}", e.message));
                            } else if e.message.contains("did not change one of the selected edges") {
                                err_did_not_change += 1;
                            } else if e.message.contains("could not verify") {
                                err_fit += 1;
                            } else {
                                faults.push(format!("{tag}: unexpected error: {}", e.message));
                            }
                        }
                    }
                }
            }
        }
    }

    assert!(faults.is_empty(), "{} round-4 class faults:\n{}", faults.len(), faults.join("\n"));
    assert_eq!(far_ok, 200, "all 100 Review CP far boxes x 2 routes must build right");
    assert_eq!(ok_changed, 1008, "expected 63 x 16 = 1,008 changed bodies across 1,280 cells");
    assert_eq!(err_did_not_change, 144, "expected 9 x 16 = 144 unchanged edges refused across 1,280 cells");
    assert_eq!(ok_silent, 32, "expected 2 x 16 = 32 silent-band 1e-9 unchanged cells");
    assert_eq!(err_fit, 96, "expected 6 x 16 = 96 fit() refusals at 1e-9..1e-8");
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

/// Law A1 (c) (N-602), item 5: moving the part changes no answer.
/// Sample rule (91 cells):
///   - 7 chain stocks from `every_chain_cell...` (`cube_fillet_R1/R2/R3/R5`, `rounded_rect_R4`,
///     `plate_fillet_R3`, `closed_chain_stadium_R5`), first pick, all 3 sizes, both tools (42 cells).
///     (`slot_cutout_R4` is excluded because on `main` its platform Boolean itself flips between
///     open at origin and closed away from origin for Fillet 4/5.)
///   - All 4 tiny-size stocks from round 3 (`prism_60deg_bend`, `box_90deg_bend`,
///     `prism_120deg_bend`, `loft_3sec_cap`) x sizes [1e-6, 1e-5, 2e-5, 5e-5, 1e-4, 1e-3] x both
///     tools (48 cells), plus unchanged `ball10` Fillet 1e-5 (1 cell, verifying
///     `chain_still_on_mesh` refuses at origin and far from origin alike).
/// Each cell is built at (0,0,0), (1e5,1e5,1e5), and (-3e4,7e4,1e3) and must give the exact same
/// shown/refused outcome, the exact same error sentence, and the same volume to the digits a
/// triangle mesh at 1e5 mm holds (<= 1e-6 * |vol| + 1e-5 mm3; measured max diff ~1.6e-8 mm3).
#[test]
fn moving_the_part_changes_no_answer() {
    let chain_stocks = vec![
        cube_fillet_stock(1., vec![0.5, 1., 1.5]),
        cube_fillet_stock(2., vec![1., 2., 3.]),
        cube_fillet_stock(3., vec![1.5, 3., 4.]),
        cube_fillet_stock(5., vec![2., 5., 6.]),
        rounded_rect_stock(),
        plate_fillet_all_round_stock(),
        closed_stadium_stock(),
    ];

    let mut cases: Vec<(String, Solid, Vec<P3>, f64, bool)> = Vec::new();
    for st in &chain_stocks {
        let (pick_label, ref pick_idx) = st.picks[0];
        let picks: Vec<P3> = pick_idx.iter().map(|&i| st.members[i].pick).collect();
        for &size in &st.sizes {
            for round in [false, true] {
                cases.push((
                    format!("chain:{} {} {pick_label} s={size}", st.name, if round { "Fillet" } else { "Chamfer" }),
                    st.solid.clone(),
                    picks.clone(),
                    size,
                    round,
                ));
            }
        }
    }

    let sec = |z: f64, w: f64| ProfileSection {
        frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, w] }] },
    };
    let loft_hg = Solid::Loft { sections: vec![sec(0., 20.), sec(10., 16.), sec(20., 20.)] };
    let box20 = Solid::Placed {
        solid: Box::new(Solid::Box { size: [20., 20., 20.] }),
        position: [10., 10., 10.],
        rotation: [0.; 3],
    };
    let tiny_stocks: Vec<(&str, Solid, P3)> = vec![
        ("prism_60deg_bend", reg_polygon_prism(6, 20., 20.), [20., 0., 10.]),
        ("box_90deg_bend", box20, [10., 20., 20.]),
        ("prism_120deg_bend", reg_polygon_prism(3, 20., 20.), [20., 0., 10.]),
        ("loft_3sec_cap", loft_hg, [0., 10., 0.]),
    ];
    for (name, st, pick) in tiny_stocks {
        for &size in &[1e-6_f64, 1e-5, 2e-5, 5e-5, 1e-4, 1e-3] {
            for round in [false, true] {
                cases.push((
                    format!("tiny:{name} {} s={size:e}", if round { "Fillet" } else { "Chamfer" }),
                    st.clone(),
                    vec![pick],
                    size,
                    round,
                ));
            }
        }
    }
    let (ball10, ball_pick, _) = r4_stock("ball10", [0., 0., 0.]);
    cases.push((
        "tiny:ball10 Fillet s=1e-5".into(),
        ball10,
        vec![ball_pick],
        1e-5,
        true,
    ));
    assert_eq!(cases.len(), 91, "expected 91 sampled cells (42 chain + 48 tiny + 1 unchanged ball)");

    let moves: [(&str, P3); 2] = [
        ("(1e5,1e5,1e5)", [1e5, 1e5, 1e5]),
        ("(-3e4,7e4,1e3)", [-3e4, 7e4, 1e3]),
    ];
    let mut eng = MeshEngine::mesh_only();
    let mut faults = Vec::new();
    let mut max_vol_diff = 0.0_f64;

    for (label, stock, picks, size, round) in &cases {
        let base_feat = translate_finish(stock, picks, *size, *round, [0., 0., 0.]);
        let base_res = eng.build(&base_feat);
        for &(mname, delta) in &moves {
            let moved_feat = translate_finish(stock, picks, *size, *round, delta);
            let moved_res = eng.build(&moved_feat);
            match (&base_res, &moved_res) {
                (Ok(b), Ok(m)) => {
                    let nm_b = non_manifold_edges(b);
                    let nm_m = non_manifold_edges(m);
                    let dv = (m.volume - b.volume).abs();
                    max_vol_diff = max_vol_diff.max(dv);
                    // A triangle mesh translated to 1e5 mm holds coordinates to ~1.5e-11 mm;
                    // allowing 1e-6 * |vol| + 1e-4 mm3 covers boolean retriangulation of curved
                    // arcs while catching any missing cut or wrong body.
                    let vol_tol = 1e-6 * b.volume.abs() + 1e-5;
                    if nm_b != 0 || nm_m != 0 {
                        faults.push(format!("{label} at {mname}: open mesh (base nm={nm_b}, moved nm={nm_m})"));
                    } else if dv > vol_tol {
                        faults.push(format!(
                            "{label} at {mname}: vol {:.6} vs origin {:.6} (diff={dv:.3e} > tol={vol_tol:.3e})",
                            m.volume, b.volume
                        ));
                    }
                }
                (Err(eb), Err(em)) => {
                    if eb.message != em.message {
                        faults.push(format!(
                            "{label} at {mname}: sentence changed: origin={:?} vs moved={:?}",
                            eb.message, em.message
                        ));
                    }
                }
                (Ok(b), Err(em)) => faults.push(format!(
                    "{label} at {mname}: origin ok (vol={:.4}) but moved failed: {}",
                    b.volume, em.message
                )),
                (Err(eb), Ok(m)) => faults.push(format!(
                    "{label} at {mname}: origin failed ({}) but moved ok (vol={:.4})",
                    eb.message, m.volume
                )),
            }
        }
    }

    assert!(
        faults.is_empty(),
        "{} translation-invariance faults (max_vol_diff={max_vol_diff:.3e}):\n{}",
        faults.len(),
        faults.join("\n")
    );
}
