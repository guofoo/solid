//! Engine-level Chamfer size tables (decisions N-412, N-445):
//! Law C: an exact Chamfer on a constant-angle edge cuts `Size` along each adjacent face,
//! matching the hand figure and the mesh build; an edge whose angle varies along its length
//! falls back to the approximate build with the facade's plain-words reason.
use solid_engine::*;
use std::time::Duration;

const VARYING_REASON: &str =
    "an exact chamfer needs an edge whose angle stays the same along its length";
const CURVED_FACE_REASON: &str =
    "an exact chamfer needs both faces to stay straight across the bevel";
const RAIL_SIZE_REASON: &str =
    "an exact chamfer could not keep the requested size along both faces";

fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn len3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

fn unit3(a: [f64; 3]) -> [f64; 3] {
    let l = len3(a).max(1e-30);
    [a[0] / l, a[1] / l, a[2] / l]
}

fn wedge_solid(angle_deg: f64, side: f64, height: f64) -> Solid {
    let rad = angle_deg.to_radians();
    let p0 = [0.0, 0.0];
    let p1 = [side, 0.0];
    let p2 = [side + side * rad.cos(), side * rad.sin()];
    let p3 = [side * rad.cos(), side * rad.sin()];
    let outline = Outline::Path {
        start: p0,
        segments: [p1, p2, p3, p0].into_iter().map(|to| Segment::Line { to }).collect(),
    };
    Solid::Extrude {
        profile: Profile { outlines: vec![outline] },
        plane: Plane::Xz,
        height,
        both: false,
    }
}

fn concave_solid(gap_deg: f64, arm: f64, thick: f64, height: f64) -> Solid {
    let rad = gap_deg.to_radians();
    let p0 = [0.0, 0.0];
    let p1 = [arm * rad.cos(), arm * rad.sin()];
    let p2 = [p1[0] - thick * rad.sin(), p1[1] + thick * rad.cos()];
    let p3 = [-thick, -thick];
    let p4 = [arm, -thick];
    let p5 = [arm, 0.0];
    let outline = Outline::Path {
        start: p0,
        segments: [p1, p2, p3, p4, p5, p0].into_iter().map(|to| Segment::Line { to }).collect(),
    };
    Solid::Extrude {
        profile: Profile { outlines: vec![outline] },
        plane: Plane::Xz,
        height,
        both: false,
    }
}

/// Measure both rail setbacks along the two flat faces meeting at `(0, y, 0)` on the built mesh.
fn mesh_vertical_rails(mesh: &Mesh, angle_deg: f64, convex: bool) -> (f64, f64) {
    let rad = angle_deg.to_radians();
    // Plane::Xz maps 2D (u, v) -> 3D (u, 0, -v)
    let dir1 = [1.0, 0.0, 0.0];
    let dir2 = [rad.cos(), 0.0, -rad.sin()];
    let sign = if convex { -1.0 } else { 1.0 };
    let bis = unit3([sign * (dir1[0] + dir2[0]), 0.0, sign * (dir1[2] + dir2[2])]);
    let mut d1s = Vec::new();
    let mut d2s = Vec::new();
    for tri in mesh.indices.chunks_exact(3) {
        let pts = [
            mesh.positions[tri[0] as usize].map(f64::from),
            mesh.positions[tri[1] as usize].map(f64::from),
            mesh.positions[tri[2] as usize].map(f64::from),
        ];
        let e1 = sub3(pts[1], pts[0]);
        let e2 = sub3(pts[2], pts[0]);
        let n = unit3([
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ]);
        if dot3(n, bis) < 0.999 {
            continue;
        }
        for p in pts {
            let pxz = [p[0], 0.0, p[2]];
            let perp1 = pxz[2].abs();
            let proj2 = dot3(pxz, dir2);
            let perp2 = len3(sub3(pxz, [dir2[0] * proj2, 0.0, dir2[2] * proj2]));
            if perp1 < 1e-4 && pxz[0] > 1e-3 && pxz[0] < 10.0 {
                d1s.push(pxz[0]);
            }
            if perp2 < 1e-4 && proj2 > 1e-3 && proj2 < 10.0 {
                d2s.push(proj2);
            }
        }
    }
    assert!(!d1s.is_empty() && !d2s.is_empty(), "missing rails at {angle_deg}° (convex={convex})");
    let avg = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    (avg(&d1s), avg(&d2s))
}

#[test]
fn flat_faces_convex_and_concave_match_hand_figures_on_exact_and_mesh() {
    let cases: &[(f64, f64)] = &[
        (60.0, 34.641016151),
        (90.0, 40.000000000),
        (120.0, 34.641016151),
        (135.0, 28.284271247),
    ];
    let size = 2.0;
    let height = 20.0;
    let mut exact_eng = MeshEngine::new();
    let mut mesh_eng = MeshEngine::mesh_only();

    for &(angle_deg, hand_dv) in cases {
        for convex in [true, false] {
            let base = if convex {
                wedge_solid(angle_deg, 30.0, height)
            } else {
                concave_solid(angle_deg, 25.0, 12.0, height)
            };
            let ch = Solid::Chamfer {
                solid: Box::new(base.clone()),
                size,
                edges: vec![[0.0, 10.0, 0.0]],
            };
            let e_base = exact_eng.build_within(&base, hang()).unwrap();
            let e_ch = exact_eng.build_within(&ch, hang()).unwrap();
            assert!(e_base.exact && e_ch.exact, "convex={convex} {angle_deg}°: {:?}", e_ch.approximation_reason());
            let e_dv = if convex { e_base.volume - e_ch.volume } else { e_ch.volume - e_base.volume };
            let (d1, d2) = mesh_vertical_rails(&e_ch, angle_deg, convex);
            assert!((d1 - size).abs() < 1e-4, "exact convex={convex} {angle_deg}° rail1={d1:.6}");
            assert!((d2 - size).abs() < 1e-4, "exact convex={convex} {angle_deg}° rail2={d2:.6}");
            assert!((e_dv - hand_dv).abs() < 1e-6, "exact convex={convex} {angle_deg}° dV={e_dv:.9}, want {hand_dv:.9}");

            let m_base = mesh_eng.build(&base).unwrap();
            let m_ch = mesh_eng.build(&ch).unwrap();
            let m_dv = if convex { m_base.volume - m_ch.volume } else { m_ch.volume - m_base.volume };
            assert!((m_dv - hand_dv).abs() < 1e-3, "mesh convex={convex} {angle_deg}° dV={m_dv:.6}, want {hand_dv:.6}");
        }
    }
}

#[test]
fn cone_rims_3_1_and_3_2_match_hand_figures_through_engine() {
    // Frustum r_bot = 20, r_top = 10, h = 20, Size = 2.
    // V0 = 14000 * pi / 3 = 14660.765716752
    // 3.1 bottom rim: dV = 213.949903516, V1 = 14446.815813236
    // 3.2 top rim:    dV = 108.254932147, V1 = 14552.510784605
    let frustum = Solid::Cylinder { radius: 20.0, top_radius: 10.0, height: 20.0 };
    let cases: &[(&str, [f64; 3], f64, f64)] = &[
        ("3.1 bottom rim", [20.0, -10.0, 0.0], 213.949903516, 14446.815813236),
        ("3.2 top rim", [10.0, 10.0, 0.0], 108.254932147, 14552.510784605),
    ];
    let mut eng = MeshEngine::new();
    let base = eng.build_within(&frustum, hang()).unwrap();
    assert!(base.exact);
    for &(label, pick, hand_dv, hand_v1) in cases {
        let ch = Solid::Chamfer { solid: Box::new(frustum.clone()), size: 2.0, edges: vec![pick] };
        let built = eng.build_within(&ch, hang()).unwrap();
        assert!(built.exact, "{label}: {:?}", built.approximation_reason());
        let dv = base.volume - built.volume;
        assert!((dv - hand_dv).abs() < 1e-6, "{label}: dV = {dv:.9}, want {hand_dv:.9}");
        assert!((built.volume - hand_v1).abs() < 1e-6, "{label}: V1 = {:.9}, want {hand_v1:.9}", built.volume);
    }
}

#[test]
fn narrow_60_degree_wedge_3_9_and_engine_envelope_assumptions() {
    let mut eng = MeshEngine::new();

    // 1) Case 3.9: 60° wedge with 3 mm face width, Size = 2 -> now builds exact, V = 70*sqrt(3) = 121.243556530.
    let narrow = wedge_solid(60.0, 3.0, 20.0);
    let ch_3_9 = Solid::Chamfer { solid: Box::new(narrow), size: 2.0, edges: vec![[0.0, 10.0, 0.0]] };
    let built = eng.build_within(&ch_3_9, hang()).unwrap();
    assert!(built.exact, "3.9 should be exact: {:?}", built.approximation_reason());
    assert!((built.volume - 121.243556530).abs() < 1e-6, "3.9 V = {:.9}", built.volume);

    // 2) acceptance::finish_volume on a composite (boolean) 60° edge:
    //    On main, rolling-ball removed 103.923 > s^2 * H = 80 and failed the envelope.
    //    Under Law C, it removes 34.641016 <= 80 and passes exact.
    let wedge = wedge_solid(60.0, 30.0, 20.0);
    let boss = Solid::Placed {
        solid: Box::new(Solid::Box { size: [6.0, 6.0, 6.0] }),
        position: [20.0, 10.0, -10.0],
        rotation: [0.0; 3],
    };
    let composite_base = Solid::Boolean { mode: BoolMode::Union, a: Box::new(wedge), tools: vec![boss] };
    let comp_before = eng.build_within(&composite_base, hang()).unwrap();
    assert!(comp_before.exact);
    let comp_ch = Solid::Chamfer { solid: Box::new(composite_base), size: 2.0, edges: vec![[0.0, 10.0, 0.0]] };
    let comp_after = eng.build_within(&comp_ch, hang()).unwrap();
    assert!(comp_after.exact, "composite 60° chamfer should pass acceptance: {:?}", comp_after.approximation_reason());
    assert!(((comp_before.volume - comp_after.volume) - 34.641016151).abs() < 1e-6);

    // 3) finish_width::shortage when a face IS narrower than Size (1.5 mm < 2 mm) on both 60° and 135°.
    for angle_deg in [60.0_f64, 135.0] {
        let too_narrow = wedge_solid(angle_deg, 1.5, 20.0);
        let ch = Solid::Chamfer { solid: Box::new(too_narrow), size: 2.0, edges: vec![[0.0, 10.0, 0.0]] };
        let err = eng.build_within(&ch, hang()).expect_err("1.5 mm face must refuse 2 mm chamfer");
        assert!(
            err.message.contains("1.5 mm") && err.message.contains("2 mm"),
            "{angle_deg}° width refusal = {}",
            err.message
        );
    }
}

#[test]
fn varying_angle_edges_build_approximately_with_reason() {
    let mut eng = MeshEngine::new();

    // 3.3: Cylinder (r=20, h=40) cut by 30° tilted plane, Size = 2.
    // Plane passes through origin with normal (+sin30, +cos30, 0), so (0, 0, 20) lies on the ellipse.
    let (s30, c30) = (30.0_f64).to_radians().sin_cos();
    let base_3_3 = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 20.0, top_radius: 20.0, height: 40.0 }),
        tools: vec![Solid::Placed {
            solid: Box::new(Solid::Box { size: [100.0, 40.0, 100.0] }),
            position: [20.0 * s30, 20.0 * c30, 0.0],
            rotation: [0.0, 0.0, -30.0],
        }],
    };
    let ch_3_3 = Solid::Chamfer {
        solid: Box::new(base_3_3.clone()),
        size: 2.0,
        edges: vec![[0.0, 0.0, 20.0]],
    };

    // 3.4: Cone (r=25, top=8, h=34) cut by 15° tilted plane, Size = 2.
    // Plane passes through (0, 2, 0) with normal (+sin15, +cos15, 0); at x=0, y=2, r(2) = 25 - 19/2 = 15.5.
    let (s15, c15) = (15.0_f64).to_radians().sin_cos();
    let base_3_4 = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 25.0, top_radius: 8.0, height: 34.0 }),
        tools: vec![Solid::Placed {
            solid: Box::new(Solid::Box { size: [100.0, 40.0, 100.0] }),
            position: [20.0 * s15, 20.0 * c15 + 2.0, 0.0],
            rotation: [0.0, 0.0, -15.0],
        }],
    };
    let ch_3_4 = Solid::Chamfer {
        solid: Box::new(base_3_4.clone()),
        size: 2.0,
        edges: vec![[0.0, 2.0, 15.5]],
    };

    // 3.5: Twisted square-to-square Loft (30x30 at y=0, rotated 20° at y=25), Size = 2.
    let (s20, c20) = (20.0_f64).to_radians().sin_cos();
    let rot = |p: [f64; 2]| [p[0] * c20 - p[1] * s20, p[0] * s20 + p[1] * c20];
    let poly_outline = |pts: [[f64; 2]; 4]| Outline::Path {
        start: pts[0],
        segments: [pts[1], pts[2], pts[3], pts[0]].into_iter().map(|to| Segment::Line { to }).collect(),
    };
    let base_3_5 = Solid::Loft {
        sections: vec![
            ProfileSection {
                profile: Profile { outlines: vec![poly_outline([[-15.0, -15.0], [15.0, -15.0], [15.0, 15.0], [-15.0, 15.0]])] },
                frame: SketchFrame { plane: Plane::Xz, position: [0.0, 0.0, 0.0], rotation: [0.0; 3] },
            },
            ProfileSection {
                profile: Profile { outlines: vec![poly_outline([rot([-15.0, -15.0]), rot([15.0, -15.0]), rot([15.0, 15.0]), rot([-15.0, 15.0])])] },
                frame: SketchFrame { plane: Plane::Xz, position: [0.0, 25.0, 0.0], rotation: [0.0; 3] },
            },
        ],
    };
    let ch_3_5 = Solid::Chamfer {
        solid: Box::new(base_3_5.clone()),
        size: 2.0,
        edges: vec![[0.0, 0.0, 15.0]],
    };

    // 3.6: Unequal perpendicular cylinders union (r=15 & r=10), Size = 1.5.
    // +X saddle passes through (sqrt(15^2 - 0^2), 10, 0) = (15, 10, 0).
    let base_3_6 = Solid::Boolean {
        mode: BoolMode::Union,
        a: Box::new(Solid::Cylinder { radius: 15.0, top_radius: 15.0, height: 40.0 }),
        tools: vec![Solid::Placed {
            solid: Box::new(Solid::Cylinder { radius: 10.0, top_radius: 10.0, height: 40.0 }),
            position: [0.0; 3],
            rotation: [0.0, 0.0, 90.0],
        }],
    };
    let ch_3_6 = Solid::Chamfer {
        solid: Box::new(base_3_6.clone()),
        size: 1.5,
        edges: vec![[15.0, 10.0, 0.0]],
    };

    // 3.10: Cylinder (r=20, h=80) cut by 50° tilted plane, Size = 2.
    let (s50, c50) = (50.0_f64).to_radians().sin_cos();
    let base_3_10 = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 20.0, top_radius: 20.0, height: 80.0 }),
        tools: vec![Solid::Placed {
            solid: Box::new(Solid::Box { size: [120.0, 60.0, 120.0] }),
            position: [30.0 * s50, 30.0 * c50, 0.0],
            rotation: [0.0, 0.0, -50.0],
        }],
    };
    let ch_3_10 = Solid::Chamfer {
        solid: Box::new(base_3_10.clone()),
        size: 2.0,
        edges: vec![[0.0, 0.0, 20.0]],
    };

    // Hand-integrated Law-C volumes (V0 - dV_tube for convex, V0 + dV_tube for concave):
    //   3.3 cyl-30deg:    25132.741229 - 246.088985 = 24886.652244  (old rolling-ball: 24817.138)
    //   3.4 cone-15deg:   24710.860091 - 171.766617 = 24539.093474  (old rolling-ball: 24638.844)
    //   3.5 twisted-loft: 22047.694656 -  59.549776 = 21988.144880  (loft itself is approximate in engine)
    //   3.6 perp-cyls:    31973.690896 +  69.841491 = 32043.532387  (old rolling-ball: 32011.734)
    //   3.10 cyl-50deg:   50265.482457 - 269.474302 = 49996.008155  (old rolling-ball: 49776.619)
    let cases: &[(&str, &Solid, &Solid, bool, f64)] = &[
        ("3.3 cyl-30deg", &base_3_3, &ch_3_3, true, 24886.652244),
        ("3.4 cone-15deg", &base_3_4, &ch_3_4, true, 24539.093474),
        ("3.5 twisted-loft", &base_3_5, &ch_3_5, false, 21988.144880),
        ("3.6 perp-cyls", &base_3_6, &ch_3_6, true, 32043.532387),
        ("3.10 cyl-50deg", &base_3_10, &ch_3_10, true, 49996.008155),
    ];

    for &(label, base, ch, stock_is_exact, hand_v) in cases {
        let e_base = eng.build_within(base, hang()).unwrap();
        let built = eng.build_within(ch, hang()).unwrap();
        let shown = built.shown_volume(0.0);
        let written = rounded_within(shown.value, shown.error);
        let step = shown_step(shown.error);
        let reason = built.approximation_reason().unwrap_or("");
        assert!(!built.exact, "{label} must NOT be exact");
        assert!(!reason.is_empty(), "{label} must give an approximation reason");
        assert!(shown.error > 0.0, "{label} should report positive volume doubt");
        if stock_is_exact {
            assert!(e_base.exact, "{label} base stock should be exact");
            assert!(reason.contains(VARYING_REASON), "{label} reason = {reason:?}");
            assert!(
                (shown.value - hand_v).abs() <= shown.error,
                "{label}: shown {:.6} differs from hand {hand_v:.6} by {:.6} > doubt {:.6}",
                shown.value,
                (shown.value - hand_v).abs(),
                shown.error
            );
        }
        assert!(
            (written - hand_v).abs() <= step,
            "{label}: written {written} differs from hand {hand_v:.6} by more than step {step}"
        );
    }
}

#[test]
fn box_three_edge_corner_and_mixed_angle_corners_through_engine() {
    let mut eng = MeshEngine::new();

    // 1) Three edges of a 20x20x20 box meeting at (10, 10, 10), Size = 2 -> V = 7886.0 (exact as on main).
    let bx = Solid::Box { size: [20.0, 20.0, 20.0] };
    let ch_box = Solid::Chamfer {
        solid: Box::new(bx),
        size: 2.0,
        edges: vec![[0.0, 10.0, 10.0], [10.0, 0.0, 10.0], [10.0, 10.0, 0.0]],
    };
    let built_box = eng.build_within(&ch_box, hang()).unwrap();
    assert!(built_box.exact, "box 3-edge corner: {:?}", built_box.approximation_reason());
    assert!((built_box.volume - 7886.0).abs() < 1e-9, "box corner V = {:.12}", built_box.volume);

    // 2) Two edges of different angles meeting at (0, 20, 0), both selected, Size = 2.
    let mixed: &[(f64, f64)] = &[
        (60.0, 92.176914536),
        (120.0, 92.176914536),
        (135.0, 86.122510789),
    ];
    for &(angle_deg, hand_dv) in mixed {
        let base = wedge_solid(angle_deg, 30.0, 20.0);
        let ch = Solid::Chamfer {
            solid: Box::new(base.clone()),
            size: 2.0,
            edges: vec![[0.0, 10.0, 0.0], [15.0, 20.0, 0.0]],
        };
        let b0 = eng.build_within(&base, hang()).unwrap();
        let b1 = eng.build_within(&ch, hang()).unwrap();
        assert!(b1.exact, "{angle_deg}°+90° corner: {:?}", b1.approximation_reason());
        let dv = b0.volume - b1.volume;
        assert!((dv - hand_dv).abs() < 1e-6, "{angle_deg}°+90° dV = {dv:.9}, want {hand_dv:.9}");
    }
}

/// Build an AP214 STEP file for a 20 x 20 x 128 mm prism whose 4 side faces are clamped cubic
/// B-splines (129 control points, 127 uniform knots 0..=126) with a raised-cosine scale bump
/// centred at y = 64 (peak 0.1, support y in [60, 68]). At 17 evenly spaced samples the
/// dihedral angle is 90.000000° everywhere (spread 0), while inside the bump it swings to
/// 96.341°. Hand-integrated volumes: V0 = 51531.451263 mm³, Law-C V1 = 51274.517835 mm³.
fn bumped_prism_step(peak: f64, centre: f64, half: f64) -> String {
    use std::fmt::Write;
    let n = 129usize;
    let mut full_knots = Vec::with_capacity(n + 4);
    full_knots.extend([0.0; 4]);
    for i in 1..126 {
        full_knots.push(i as f64);
    }
    full_knots.extend([126.0; 4]);

    let mut ctrl_y = Vec::with_capacity(n);
    let mut ctrl_s = Vec::with_capacity(n);
    for i in 0..n {
        let g = (full_knots[i + 1] + full_knots[i + 2] + full_knots[i + 3]) / 3.0;
        let y = g * (128.0 / 126.0);
        let d = (y - centre).abs() / (half + 1.0);
        let s = if d < 1.0 {
            1.0 + peak * 0.5 * (1.0 + (std::f64::consts::PI * d).cos())
        } else {
            1.0
        };
        ctrl_y.push(y);
        ctrl_s.push(s);
    }

    let mut out = String::from(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('bumped prism test'),'2;1');\n\
         FILE_NAME('','2026-12-18T00:00:00',(''),(''),'test','test','');\n\
         FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n",
    );
    let mut next = 1usize;
    let mut emit = |body: &str| -> usize {
        let id = next;
        next += 1;
        let _ = writeln!(out, "#{id}={body};");
        id
    };

    // 4 corner control-point columns: (-,-), (+,-), (+,+), (-,+) in (x, z)
    let signs: [[f64; 2]; 4] = [[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]];
    let mut cols: [Vec<usize>; 4] = std::array::from_fn(|_| Vec::with_capacity(n));
    for c in 0..4 {
        for i in 0..n {
            let x = signs[c][0] * ctrl_s[i];
            let y = ctrl_y[i];
            let z = signs[c][1] * ctrl_s[i];
            cols[c].push(emit(&format!("CARTESIAN_POINT('',({x:.15},{y:.15},{z:.15}))")));
        }
    }

    // 8 corner vertices: bottom 0..4 (y = 0), top 4..8 (y = 128)
    let mut bot_v = [0usize; 4];
    let mut top_v = [0usize; 4];
    for c in 0..4 {
        bot_v[c] = emit(&format!("VERTEX_POINT('',#{})", cols[c][0]));
        top_v[c] = emit(&format!("VERTEX_POINT('',#{})", cols[c][n - 1]));
    }

    let mults: String = std::iter::once("4".to_string())
        .chain(std::iter::repeat_n("1".to_string(), 125))
        .chain(std::iter::once("4".to_string()))
        .collect::<Vec<_>>()
        .join(",");
    let uknots: String = (0..=126).map(|k| format!("{k}.")).collect::<Vec<_>>().join(",");
    let id_list = |ids: &[usize]| ids.iter().map(|id| format!("#{id}")).collect::<Vec<_>>().join(",");

    // 4 vertical cubic B-spline edges going bottom -> top
    let mut v_edge = [0usize; 4];
    for c in 0..4 {
        let crv = emit(&format!(
            "B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.F.,({mults}),({uknots}),.UNSPECIFIED.)",
            id_list(&cols[c])
        ));
        v_edge[c] = emit(&format!("EDGE_CURVE('',#{},#{},#{crv},.T.)", bot_v[c], top_v[c]));
    }

    // Bottom (y=0) and top (y=128) line edges around the square
    let dirs_xz: [[f64; 3]; 4] = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]];
    let mut bot_e = [0usize; 4];
    let mut top_e = [0usize; 4];
    for c in 0..4 {
        let nxt = (c + 1) % 4;
        let d = emit(&format!("DIRECTION('',({},{},{}))", dirs_xz[c][0], dirs_xz[c][1], dirs_xz[c][2]));
        let vec_id = emit(&format!("VECTOR('',#{d},1.)"));
        let bl = emit(&format!("LINE('',#{},#{vec_id})", cols[c][0]));
        bot_e[c] = emit(&format!("EDGE_CURVE('',#{},#{},#{bl},.T.)", bot_v[c], bot_v[nxt]));
        let tl = emit(&format!("LINE('',#{},#{vec_id})", cols[c][n - 1]));
        top_e[c] = emit(&format!("EDGE_CURVE('',#{},#{},#{tl},.T.)", top_v[c], top_v[nxt]));
    }

    let mut faces = Vec::with_capacity(6);
    // 4 B-spline side faces: side c runs u from col[(c+1)%4] to col[c], v from y=0 to y=128.
    for c in 0..4 {
        let nxt = (c + 1) % 4;
        let surf = emit(&format!(
            "B_SPLINE_SURFACE_WITH_KNOTS('',1,3,(({}),({})),.UNSPECIFIED.,.F.,.F.,.F.,(2,2),({mults}),(0.,1.),({uknots}),.UNSPECIFIED.)",
            id_list(&cols[nxt]),
            id_list(&cols[c])
        ));
        let oe0 = emit(&format!("ORIENTED_EDGE('',*,*,#{},.F.)", bot_e[c]));
        let oe1 = emit(&format!("ORIENTED_EDGE('',*,*,#{},.T.)", v_edge[c]));
        let oe2 = emit(&format!("ORIENTED_EDGE('',*,*,#{},.T.)", top_e[c]));
        let oe3 = emit(&format!("ORIENTED_EDGE('',*,*,#{},.F.)", v_edge[nxt]));
        let lp = emit(&format!("EDGE_LOOP('',(#{oe0},#{oe1},#{oe2},#{oe3}))"));
        let fb = emit(&format!("FACE_OUTER_BOUND('',#{lp},.T.)"));
        faces.push(emit(&format!("ADVANCED_FACE('',(#{fb}),#{surf},.T.)")));
    }

    // Bottom plane (y = 0, outward normal (0, -1, 0))
    let p_bot = emit("CARTESIAN_POINT('',(0.,0.,0.))");
    let n_bot = emit("DIRECTION('',(0.,-1.,0.))");
    let ref_x = emit("DIRECTION('',(1.,0.,0.))");
    let ax_bot = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_bot},#{n_bot},#{ref_x})"));
    let pl_bot = emit(&format!("PLANE('',#{ax_bot})"));
    let bot_oes: Vec<usize> = (0..4).map(|c| emit(&format!("ORIENTED_EDGE('',*,*,#{},.T.)", bot_e[c]))).collect();
    let bot_lp = emit(&format!("EDGE_LOOP('',({}))", id_list(&bot_oes)));
    let bot_fb = emit(&format!("FACE_OUTER_BOUND('',#{bot_lp},.T.)"));
    faces.push(emit(&format!("ADVANCED_FACE('',(#{bot_fb}),#{pl_bot},.T.)")));

    // Top plane (y = 128, outward normal (0, +1, 0))
    let p_top = emit("CARTESIAN_POINT('',(0.,128.,0.))");
    let n_top = emit("DIRECTION('',(0.,1.,0.))");
    let ax_top = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_top},#{n_top},#{ref_x})"));
    let pl_top = emit(&format!("PLANE('',#{ax_top})"));
    let top_oes: Vec<usize> = (0..4)
        .rev()
        .map(|c| emit(&format!("ORIENTED_EDGE('',*,*,#{},.F.)", top_e[c])))
        .collect();
    let top_lp = emit(&format!("EDGE_LOOP('',({}))", id_list(&top_oes)));
    let top_fb = emit(&format!("FACE_OUTER_BOUND('',#{top_lp},.T.)"));
    faces.push(emit(&format!("ADVANCED_FACE('',(#{top_fb}),#{pl_top},.T.)")));

    let shell = emit(&format!("CLOSED_SHELL('',({}))", id_list(&faces)));
    let solid = emit(&format!("MANIFOLD_SOLID_BREP('BumpedPrism',#{shell})"));
    let u_len = emit("(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.))");
    let u_ang = emit("(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.))");
    let u_sol = emit("(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT())");
    let ctx = emit(&format!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{u_len},#{u_ang},#{u_sol})) REPRESENTATION_CONTEXT('','3D'))"
    ));
    let rep = emit(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{solid}),#{ctx})"));
    let ac = emit("APPLICATION_CONTEXT('mechanical')");
    let pc = emit(&format!("PRODUCT_CONTEXT('',#{ac},'mechanical')"));
    let prod = emit(&format!("PRODUCT('BumpedPrism','BumpedPrism','',(#{pc}))"));
    let pdf = emit(&format!("PRODUCT_DEFINITION_FORMATION('','',#{prod})"));
    let pdc = emit(&format!("PRODUCT_DEFINITION_CONTEXT('part definition',#{ac},'design')"));
    let pd = emit(&format!("PRODUCT_DEFINITION('design','',#{pdf},#{pdc})"));
    let pds = emit(&format!("PRODUCT_DEFINITION_SHAPE('','',#{pd})"));
    let _ = emit(&format!("SHAPE_DEFINITION_REPRESENTATION(#{pds},#{rep})"));
    out.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    out
}

#[test]
fn bumped_sweep_step_body_falls_back_to_mesh_with_doubt_holding_hand_figure() {
    let step = bumped_prism_step(0.1, 64.0, 3.0);
    let imported = import_step(&step).expect("import bumped prism STEP");
    assert!(imported.omitted.is_empty(), "omitted: {:?}", imported.omitted);
    assert_eq!(imported.bodies.len(), 1);
    let body = imported.bodies.into_iter().next().unwrap().1;
    let base = Solid::Imported(body);

    let mut eng = MeshEngine::new();
    let e_base = eng.build_within(&base, hang()).expect("exact imported bumped prism");
    assert!(e_base.exact, "imported bumped prism base must be exact: {:?}", e_base.approximation_reason());
    assert!(
        (e_base.volume - 51531.451263).abs() < 1e-3,
        "bumped prism base volume = {:.6}, want 51531.451263",
        e_base.volume
    );

    // Pick the (+10, 20, +10) corner edge with Size = 2 mm.
    let ch = Solid::Chamfer {
        solid: Box::new(base),
        size: 2.0,
        edges: vec![[10.0, 20.0, 10.0]],
    };
    let built = eng.build_within(&ch, hang()).expect("chamfer fallback build");
    let reason = built.approximation_reason().unwrap_or("");
    let shown = built.shown_volume(0.0);
    let written = rounded_within(shown.value, shown.error);
    let step_unit = shown_step(shown.error);
    let hand_v1 = 51274.517835; // V0 (51531.451263) - Law-C dV (256.933428)

    assert!(!built.exact, "bumped prism chamfer must NOT be exact");
    assert!(reason.contains(VARYING_REASON), "reason = {reason:?}");
    assert!(shown.error > 0.0, "must report positive volume doubt");
    assert!(
        (shown.value - hand_v1).abs() <= shown.error,
        "shown {:.6} differs from hand {hand_v1:.6} by {:.6} > doubt {:.6}",
        shown.value,
        (shown.value - hand_v1).abs(),
        shown.error
    );
    assert!(
        (written - hand_v1).abs() <= step_unit,
        "written {written} differs from hand {hand_v1:.6} by more than step {step_unit}"
    );
}

#[test]
fn cut_cylinders_fall_back_to_mesh_with_curved_reason_and_doubt_holding_hand_figure() {
    // Decision N-477 (F1, C(c)): a cylinder of radius 20, height 40 cut along its axis by a
    // plane at x = h has constant dihedral angle (120°, 60°, 90°), yet the rolling-ball rails
    // land at 2.131/2.345 mm rather than 2.000 mm because the cylinder curves across the bevel.
    // The facade must refuse it and the engine must fall back to the approximate build whose
    // shown doubt holds the exact hand volume (distance along cylinder taken as arc length).
    let cases: &[(f64, f64, &str)] = &[
        (10.0, 40366.027248, "cyl h=10 (120 deg)"),
        (-10.0, 9758.456636, "cyl h=-10 (60 deg)"),
        (0.0, 25051.541829, "cyl h=0 (90 deg)"),
    ];
    let mut eng = MeshEngine::new();
    for &(h, hand_v, label) in cases {
        let cyl = Solid::Cylinder { radius: 20.0, top_radius: 20.0, height: 40.0 };
        let cutter = Solid::Placed {
            solid: Box::new(Solid::Box { size: [160.0, 100.0, 160.0] }),
            position: [80.0 + h, 0.0, 0.0],
            rotation: [0.0; 3],
        };
        let base = Solid::Boolean {
            mode: BoolMode::Difference,
            a: Box::new(cyl),
            tools: vec![cutter],
        };
        let z_edge = (400.0 - h * h).sqrt();
        let ch = Solid::Chamfer {
            solid: Box::new(base),
            size: 2.0,
            edges: vec![[h, 0.0, z_edge]],
        };
        let built = eng.build_within(&ch, hang()).expect(label);
        let reason = built.approximation_reason().unwrap_or("");
        let shown = built.shown_volume(0.0);
        let written = rounded_within(shown.value, shown.error);
        let step_unit = shown_step(shown.error);

        assert!(!built.exact, "{label}: cut cylinder chamfer must NOT be exact");
        assert!(
            reason.contains(CURVED_FACE_REASON),
            "{label}: expected curved-face reason, got {reason:?}"
        );
        assert!(shown.error > 0.0, "{label}: must report positive doubt");
        assert!(
            (shown.value - hand_v).abs() <= shown.error,
            "{label}: shown {:.6} differs from hand {hand_v:.6} by {:.6} > doubt {:.6}",
            shown.value,
            (shown.value - hand_v).abs(),
            shown.error
        );
        assert!(
            (written - hand_v).abs() <= step_unit,
            "{label}: written {written} differs from hand {hand_v:.6} by more than step {step_unit}"
        );
    }
}

/// Review CB's single-span degree-17 aliased prism as a Part 21 STEP text (F2):
/// a 20x20x128 prism whose (-10, y, +10) edge carries a degree-17 polynomial perturbation
/// that vanishes at all 17 evenly spaced samples `y = 128*k/16`, so the dihedral angle along
/// the opposite (+10, y, +10) edge is 90.000000° at every early sample yet varies between them.
fn aliased_degree17_prism_step(peak: f64) -> String {
    use std::fmt::Write;
    let n = 18usize;
    let ctrl_y: Vec<f64> = (0..n).map(|i| 128.0 * i as f64 / 17.0).collect();
    let extra: [f64; 18] = [
        0.0,
        9.276560300866516,
        -44.16995213141997,
        131.90868386064258,
        -299.7919732816852,
        554.7498706980767,
        -863.429667087901,
        1150.5181942182649,
        -1325.222483686235,
        1325.2224836863556,
        -1150.5181942179483,
        863.4296670881497,
        -554.7498706981563,
        299.79197328120364,
        -131.9086838088852,
        44.16995216592488,
        -9.276560082940755,
        0.0,
    ];
    let mut out = String::from(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('aliased degree-17 prism'),'2;1');\n\
         FILE_NAME('','2026-12-18T00:00:00',(''),(''),'test','test','');\n\
         FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n",
    );
    let mut next = 1usize;
    let mut emit = |body: &str| -> usize {
        let id = next;
        next += 1;
        let _ = writeln!(out, "#{id}={body};");
        id
    };

    let signs: [[f64; 2]; 4] = [[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]];
    let mut cols: [Vec<usize>; 4] = std::array::from_fn(|_| Vec::with_capacity(n));
    for c in 0..4 {
        for i in 0..n {
            let x = signs[c][0];
            let y = ctrl_y[i];
            let z = signs[c][1] + if c == 3 { peak * extra[i] } else { 0.0 };
            cols[c].push(emit(&format!("CARTESIAN_POINT('',({x:.15},{y:.15},{z:.15}))")));
        }
    }

    let mut bot_v = [0usize; 4];
    let mut top_v = [0usize; 4];
    for c in 0..4 {
        bot_v[c] = emit(&format!("VERTEX_POINT('',#{})", cols[c][0]));
        top_v[c] = emit(&format!("VERTEX_POINT('',#{})", cols[c][n - 1]));
    }

    let id_list = |ids: &[usize]| ids.iter().map(|id| format!("#{id}")).collect::<Vec<_>>().join(",");
    let mut v_edge = [0usize; 4];
    for c in 0..4 {
        let crv = emit(&format!(
            "B_SPLINE_CURVE_WITH_KNOTS('',17,({}),.UNSPECIFIED.,.F.,.F.,(18,18),(0.,1.),.UNSPECIFIED.)",
            id_list(&cols[c])
        ));
        v_edge[c] = emit(&format!("EDGE_CURVE('',#{},#{},#{crv},.T.)", bot_v[c], top_v[c]));
    }

    let dirs_xz: [[f64; 3]; 4] = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]];
    let mut bot_e = [0usize; 4];
    let mut top_e = [0usize; 4];
    for c in 0..4 {
        let nxt = (c + 1) % 4;
        let d = emit(&format!("DIRECTION('',({},{},{}))", dirs_xz[c][0], dirs_xz[c][1], dirs_xz[c][2]));
        let vec_id = emit(&format!("VECTOR('',#{d},1.)"));
        let bl = emit(&format!("LINE('',#{},#{vec_id})", cols[c][0]));
        bot_e[c] = emit(&format!("EDGE_CURVE('',#{},#{},#{bl},.T.)", bot_v[c], bot_v[nxt]));
        let tl = emit(&format!("LINE('',#{},#{vec_id})", cols[c][n - 1]));
        top_e[c] = emit(&format!("EDGE_CURVE('',#{},#{},#{tl},.T.)", top_v[c], top_v[nxt]));
    }

    let mut faces = Vec::with_capacity(6);
    for c in 0..4 {
        let nxt = (c + 1) % 4;
        let surf = emit(&format!(
            "B_SPLINE_SURFACE_WITH_KNOTS('',1,17,(({}),({})),.UNSPECIFIED.,.F.,.F.,.F.,(2,2),(18,18),(0.,1.),(0.,1.),.UNSPECIFIED.)",
            id_list(&cols[nxt]),
            id_list(&cols[c])
        ));
        let oe0 = emit(&format!("ORIENTED_EDGE('',*,*,#{},.F.)", bot_e[c]));
        let oe1 = emit(&format!("ORIENTED_EDGE('',*,*,#{},.T.)", v_edge[c]));
        let oe2 = emit(&format!("ORIENTED_EDGE('',*,*,#{},.T.)", top_e[c]));
        let oe3 = emit(&format!("ORIENTED_EDGE('',*,*,#{},.F.)", v_edge[nxt]));
        let lp = emit(&format!("EDGE_LOOP('',(#{oe0},#{oe1},#{oe2},#{oe3}))"));
        let fb = emit(&format!("FACE_OUTER_BOUND('',#{lp},.T.)"));
        faces.push(emit(&format!("ADVANCED_FACE('',(#{fb}),#{surf},.T.)")));
    }

    let p_bot = emit("CARTESIAN_POINT('',(0.,0.,0.))");
    let n_bot = emit("DIRECTION('',(0.,-1.,0.))");
    let ref_x = emit("DIRECTION('',(1.,0.,0.))");
    let ax_bot = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_bot},#{n_bot},#{ref_x})"));
    let pl_bot = emit(&format!("PLANE('',#{ax_bot})"));
    let bot_oes: Vec<usize> = (0..4).map(|c| emit(&format!("ORIENTED_EDGE('',*,*,#{},.T.)", bot_e[c]))).collect();
    let bot_lp = emit(&format!("EDGE_LOOP('',({}))", id_list(&bot_oes)));
    let bot_fb = emit(&format!("FACE_OUTER_BOUND('',#{bot_lp},.T.)"));
    faces.push(emit(&format!("ADVANCED_FACE('',(#{bot_fb}),#{pl_bot},.T.)")));

    let p_top = emit("CARTESIAN_POINT('',(0.,128.,0.))");
    let n_top = emit("DIRECTION('',(0.,1.,0.))");
    let ax_top = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_top},#{n_top},#{ref_x})"));
    let pl_top = emit(&format!("PLANE('',#{ax_top})"));
    let top_oes: Vec<usize> = (0..4).rev().map(|c| emit(&format!("ORIENTED_EDGE('',*,*,#{},.F.)", top_e[c]))).collect();
    let top_lp = emit(&format!("EDGE_LOOP('',({}))", id_list(&top_oes)));
    let top_fb = emit(&format!("FACE_OUTER_BOUND('',#{top_lp},.T.)"));
    faces.push(emit(&format!("ADVANCED_FACE('',(#{top_fb}),#{pl_top},.T.)")));

    let shell = emit(&format!("CLOSED_SHELL('',({}))", id_list(&faces)));
    let solid = emit(&format!("MANIFOLD_SOLID_BREP('AliasedPrism',#{shell})"));
    let u_len = emit("(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.))");
    let u_ang = emit("(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.))");
    let u_sol = emit("(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT())");
    let ctx = emit(&format!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{u_len},#{u_ang},#{u_sol})) REPRESENTATION_CONTEXT('','3D'))"
    ));
    let rep = emit(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{solid}),#{ctx})"));
    let ac = emit("APPLICATION_CONTEXT('mechanical')");
    let pc = emit(&format!("PRODUCT_CONTEXT('',#{ac},'mechanical')"));
    let prod = emit(&format!("PRODUCT('AliasedPrism','AliasedPrism','',(#{pc}))"));
    let pdf = emit(&format!("PRODUCT_DEFINITION_FORMATION('','',#{prod})"));
    let pdc = emit(&format!("PRODUCT_DEFINITION_CONTEXT('part definition',#{ac},'design')"));
    let pd = emit(&format!("PRODUCT_DEFINITION('design','',#{pdf},#{pdc})"));
    let pds = emit(&format!("PRODUCT_DEFINITION_SHAPE('','',#{pd})"));
    let _ = emit(&format!("SHAPE_DEFINITION_REPRESENTATION(#{pds},#{rep})"));
    out.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    out
}

#[test]
fn high_degree_aliased_step_prisms_fall_back_to_mesh() {
    // Decision N-477 (F2): single-span degree-17 prisms (`high0.0005`..`high0.01`) whose
    // bump vanishes at all 17 early angle samples must be refused by the post-blend rail
    // measurement and fall back to the approximate build.
    let mut eng = MeshEngine::new();
    for (peak, hand_v) in [
        (0.0005_f64, 50944.000000015),
        (0.001, 50944.000000038),
        (0.003, 50944.000000211),
        (0.01, 50944.000001839),
    ] {
        let step = aliased_degree17_prism_step(peak);
        let imported = import_step(&step).expect("import aliased prism STEP");
        assert!(imported.omitted.is_empty(), "peak={peak} omitted: {:?}", imported.omitted);
        let body = imported.bodies.into_iter().next().unwrap().1;
        let base = Solid::Imported(body);

        let e_base = eng.build_within(&base, hang()).expect("exact aliased base");
        assert!(e_base.exact, "peak={peak}: aliased base must be exact");

        let ch = Solid::Chamfer {
            solid: Box::new(base),
            size: 2.0,
            edges: vec![[10.0, 20.0, 10.0]],
        };
        let built = eng.build_within(&ch, hang()).expect("aliased chamfer fallback");
        let reason = built.approximation_reason().unwrap_or("");
        let shown = built.shown_volume(0.0);
        let written = rounded_within(shown.value, shown.error);
        let step_unit = shown_step(shown.error);

        assert!(!built.exact, "high{peak}: chamfer must NOT be exact");
        assert!(
            reason.contains(RAIL_SIZE_REASON),
            "high{peak}: expected rail-size refusal, got {reason:?}"
        );
        assert!(
            (written - hand_v).abs() <= step_unit,
            "high{peak}: written {written} differs from hand {hand_v:.9} by more than step {step_unit}"
        );
    }
}

/// Part 21 STEP slab `[0..10] x [0..100] x [0..20]` whose `+x` face is Review CB's exact
/// `SURFACE_OF_LINEAR_EXTRUSION` from probe (a) (tight knots 0.5..0.50008 with x-bump 0.0005).
fn probe_a_extrusion_slab_step() -> String {
    use std::fmt::Write;
    let knots = [0.0_f64, 0.5, 0.50002, 0.50004, 0.50006, 0.50008, 1.0];
    let full = [0.0_f64, 0.0, 0.0, 0.0, 0.5, 0.50002, 0.50004, 0.50006, 0.50008, 1.0, 1.0, 1.0, 1.0];
    let mut out = String::from(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('probe a extrusion slab'),'2;1');\n\
         FILE_NAME('','2026-12-18T00:00:00',(''),(''),'test','test','');\n\
         FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n",
    );
    let mut next = 1usize;
    let mut emit = |body: &str| -> usize {
        let id = next;
        next += 1;
        let _ = writeln!(out, "#{id}={body};");
        id
    };
    let id_list = |ids: &[usize]| ids.iter().map(|id| format!("#{id}")).collect::<Vec<_>>().join(",");

    // 9 control points along z = 0 (bottom) and z = 20 (top) for the +x bumped spline wall.
    let mut bot_c = Vec::with_capacity(9);
    let mut top_c = Vec::with_capacity(9);
    for i in 0..9 {
        let x = if i == 4 { 10.0005 } else { 10.0 };
        let y = (full[i + 1] + full[i + 2] + full[i + 3]) * 100.0 / 3.0;
        bot_c.push(emit(&format!("CARTESIAN_POINT('',({x:.15},{y:.15},0.))")));
        top_c.push(emit(&format!("CARTESIAN_POINT('',({x:.15},{y:.15},20.))")));
    }
    let knot_str = knots.iter().map(|k| format!("{k:.10}")).collect::<Vec<_>>().join(",");

    // 4 corners on x = 0 plane: (0,0,0), (0,100,0), (0,0,20), (0,100,20)
    let p_000 = emit("CARTESIAN_POINT('',(0.,0.,0.))");
    let p_010 = emit("CARTESIAN_POINT('',(0.,100.,0.))");
    let p_001 = emit("CARTESIAN_POINT('',(0.,0.,20.))");
    let p_011 = emit("CARTESIAN_POINT('',(0.,100.,20.))");

    // 8 vertices
    let v_000 = emit(&format!("VERTEX_POINT('',#{p_000})"));
    let v_100 = emit(&format!("VERTEX_POINT('',#{})", bot_c[0]));
    let v_110 = emit(&format!("VERTEX_POINT('',#{})", bot_c[8]));
    let v_010 = emit(&format!("VERTEX_POINT('',#{p_010})"));
    let v_001 = emit(&format!("VERTEX_POINT('',#{p_001})"));
    let v_101 = emit(&format!("VERTEX_POINT('',#{})", top_c[0]));
    let v_111 = emit(&format!("VERTEX_POINT('',#{})", top_c[8]));
    let v_011 = emit(&format!("VERTEX_POINT('',#{p_011})"));

    let dx = emit("DIRECTION('',(1.,0.,0.))");
    let dy = emit("DIRECTION('',(0.,1.,0.))");
    let dz = emit("DIRECTION('',(0.,0.,1.))");
    let vx = emit(&format!("VECTOR('',#{dx},1.)"));
    let vy = emit(&format!("VECTOR('',#{dy},1.)"));
    let vz = emit(&format!("VECTOR('',#{dz},1.)"));
    let vz20 = emit(&format!("VECTOR('',#{dz},20.)"));

    let line_edge = |emit: &mut dyn FnMut(&str) -> usize, p: usize, v: usize, va: usize, vb: usize| -> usize {
        let l = emit(&format!("LINE('',#{p},#{v})"));
        emit(&format!("EDGE_CURVE('',#{va},#{vb},#{l},.T.)"))
    };

    // Bottom (z=0) edges: CCW looking from +z
    let e_bot_y0 = line_edge(&mut emit, p_000, vx, v_000, v_100);
    let crv_bot = emit(&format!(
        "B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.F.,(4,1,1,1,1,1,4),({knot_str}),.UNSPECIFIED.)",
        id_list(&bot_c)
    ));
    let e_bot_x1 = emit(&format!("EDGE_CURVE('',#{v_100},#{v_110},#{crv_bot},.T.)"));
    let e_bot_y1 = line_edge(&mut emit, p_010, vx, v_010, v_110);
    let e_bot_x0 = line_edge(&mut emit, p_000, vy, v_000, v_010);

    // Top (z=20) edges
    let e_top_y0 = line_edge(&mut emit, p_001, vx, v_001, v_101);
    let crv_top = emit(&format!(
        "B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.F.,(4,1,1,1,1,1,4),({knot_str}),.UNSPECIFIED.)",
        id_list(&top_c)
    ));
    let e_top_x1 = emit(&format!("EDGE_CURVE('',#{v_101},#{v_111},#{crv_top},.T.)"));
    let e_top_y1 = line_edge(&mut emit, p_011, vx, v_011, v_111);
    let e_top_x0 = line_edge(&mut emit, p_001, vy, v_001, v_011);

    // 4 vertical edges along +z
    let e_z_00 = line_edge(&mut emit, p_000, vz, v_000, v_001);
    let e_z_10 = line_edge(&mut emit, bot_c[0], vz, v_100, v_101);
    let e_z_11 = line_edge(&mut emit, bot_c[8], vz, v_110, v_111);
    let e_z_01 = line_edge(&mut emit, p_010, vz, v_010, v_011);

    let mk_face = |emit: &mut dyn FnMut(&str) -> usize, surf: usize, edges: &[(usize, bool)]| -> usize {
        let oes: Vec<usize> = edges
            .iter()
            .map(|&(e, s)| emit(&format!("ORIENTED_EDGE('',*,*,#{e},.{}.)", if s { "T" } else { "F" })))
            .collect();
        let lp = emit(&format!("EDGE_LOOP('',({}))", id_list(&oes)));
        let fb = emit(&format!("FACE_OUTER_BOUND('',#{lp},.T.)"));
        emit(&format!("ADVANCED_FACE('',(#{fb}),#{surf},.T.)"))
    };

    // +x face: SURFACE_OF_LINEAR_EXTRUSION (du=(0,+100,0), dv=(0,0,+20) => outward +x)
    let s_x1 = emit(&format!("SURFACE_OF_LINEAR_EXTRUSION('',#{crv_bot},#{vz20})"));
    let f_x1 = mk_face(&mut emit, s_x1, &[(e_bot_x1, true), (e_z_11, true), (e_top_x1, false), (e_z_10, false)]);

    // -x face (x=0, normal (-1,0,0))
    let nx = emit("DIRECTION('',(-1.,0.,0.))");
    let ax_x0 = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_000},#{nx},#{dy})"));
    let s_x0 = emit(&format!("PLANE('',#{ax_x0})"));
    let f_x0 = mk_face(&mut emit, s_x0, &[(e_bot_x0, false), (e_z_00, true), (e_top_x0, true), (e_z_01, false)]);

    // -y face (y=0, normal (0,-1,0))
    let ny = emit("DIRECTION('',(0.,-1.,0.))");
    let ax_y0 = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_000},#{ny},#{dx})"));
    let s_y0 = emit(&format!("PLANE('',#{ax_y0})"));
    let f_y0 = mk_face(&mut emit, s_y0, &[(e_bot_y0, true), (e_z_10, true), (e_top_y0, false), (e_z_00, false)]);

    // +y face (y=100, normal (0,+1,0))
    let ax_y1 = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_010},#{dy},#{dx})"));
    let s_y1 = emit(&format!("PLANE('',#{ax_y1})"));
    let f_y1 = mk_face(&mut emit, s_y1, &[(e_bot_y1, false), (e_z_01, true), (e_top_y1, true), (e_z_11, false)]);

    // -z face (z=0, normal (0,0,-1))
    let nz = emit("DIRECTION('',(0.,0.,-1.))");
    let ax_z0 = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_000},#{nz},#{dx})"));
    let s_z0 = emit(&format!("PLANE('',#{ax_z0})"));
    let f_z0 = mk_face(&mut emit, s_z0, &[(e_bot_y0, false), (e_bot_x0, true), (e_bot_y1, true), (e_bot_x1, false)]);

    // +z face (z=20, normal (0,0,+1))
    let ax_z1 = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_001},#{dz},#{dx})"));
    let s_z1 = emit(&format!("PLANE('',#{ax_z1})"));
    let f_z1 = mk_face(&mut emit, s_z1, &[(e_top_y0, true), (e_top_x1, true), (e_top_y1, false), (e_top_x0, false)]);

    let shell = emit(&format!("CLOSED_SHELL('',(#{f_x1},#{f_x0},#{f_y0},#{f_y1},#{f_z0},#{f_z1}))"));
    let solid = emit(&format!("MANIFOLD_SOLID_BREP('ProbeASlab',#{shell})"));
    let u_len = emit("(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.))");
    let u_ang = emit("(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.))");
    let u_sol = emit("(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT())");
    let ctx = emit(&format!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{u_len},#{u_ang},#{u_sol})) REPRESENTATION_CONTEXT('','3D'))"
    ));
    let rep = emit(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{solid}),#{ctx})"));
    let ac = emit("APPLICATION_CONTEXT('mechanical')");
    let pc = emit(&format!("PRODUCT_CONTEXT('',#{ac},'mechanical')"));
    let prod = emit(&format!("PRODUCT('ProbeASlab','ProbeASlab','',(#{pc}))"));
    let pdf = emit(&format!("PRODUCT_DEFINITION_FORMATION('','',#{prod})"));
    let pdc = emit(&format!("PRODUCT_DEFINITION_CONTEXT('part definition',#{ac},'design')"));
    let pd = emit(&format!("PRODUCT_DEFINITION('design','',#{pdf},#{pdc})"));
    let pds = emit(&format!("PRODUCT_DEFINITION_SHAPE('','',#{pd})"));
    let _ = emit(&format!("SHAPE_DEFINITION_REPRESENTATION(#{pds},#{rep})"));
    out.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    out
}

/// Part 21 STEP parabolic cutter `y >= 50 + 40*(z/20 - 1/32)^2`, extruded along `x in [-5, 15]`,
/// `z in [-2, 22]`. Intersecting `probe_a_extrusion_slab_step` with this cutter produces
/// Review CB's exact returning trim `u(t) = 0.5 + 0.4*(t - 1/32)^2, v(t) = t` on the `+x` face.
fn probe_a_parabolic_cutter_step() -> String {
    use std::fmt::Write;
    // Quadratic Bezier over s in [0, 1] mapping z = -2 + 24*s (so t = z/20 = -0.1 + 1.2*s):
    // f(s) = 50 + 40 * (-0.13125 + 1.2*s)^2
    let f = |s: f64| 50.0 + 40.0 * (-0.13125 + 1.2 * s).powi(2);
    let df0 = 80.0 * (-0.13125) * 1.2;
    let y0 = f(0.0);
    let y1 = y0 + 0.5 * df0;
    let y2 = f(1.0);
    let zs = [-2.0_f64, 10.0, 22.0];
    let ys = [y0, y1, y2];

    let mut out = String::from(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('probe a parabolic cutter'),'2;1');\n\
         FILE_NAME('','2026-12-18T00:00:00',(''),(''),'test','test','');\n\
         FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n",
    );
    let mut next = 1usize;
    let mut emit = |body: &str| -> usize {
        let id = next;
        next += 1;
        let _ = writeln!(out, "#{id}={body};");
        id
    };
    let id_list = |ids: &[usize]| ids.iter().map(|id| format!("#{id}")).collect::<Vec<_>>().join(",");

    let mut lx = Vec::with_capacity(3);
    let mut rx = Vec::with_capacity(3);
    for i in 0..3 {
        lx.push(emit(&format!("CARTESIAN_POINT('',(-5.,{:.15},{:.15}))", ys[i], zs[i])));
        rx.push(emit(&format!("CARTESIAN_POINT('',(15.,{:.15},{:.15}))", ys[i], zs[i])));
    }
    let p_l0b = emit("CARTESIAN_POINT('',(-5.,110.,-2.))");
    let p_r0b = emit("CARTESIAN_POINT('',(15.,110.,-2.))");
    let p_l1b = emit("CARTESIAN_POINT('',(-5.,110.,22.))");
    let p_r1b = emit("CARTESIAN_POINT('',(15.,110.,22.))");

    let v_l0 = emit(&format!("VERTEX_POINT('',#{})", lx[0]));
    let v_r0 = emit(&format!("VERTEX_POINT('',#{})", rx[0]));
    let v_l1 = emit(&format!("VERTEX_POINT('',#{})", lx[2]));
    let v_r1 = emit(&format!("VERTEX_POINT('',#{})", rx[2]));
    let v_l0b = emit(&format!("VERTEX_POINT('',#{p_l0b})"));
    let v_r0b = emit(&format!("VERTEX_POINT('',#{p_r0b})"));
    let v_l1b = emit(&format!("VERTEX_POINT('',#{p_l1b})"));
    let v_r1b = emit(&format!("VERTEX_POINT('',#{p_r1b})"));

    let dx = emit("DIRECTION('',(1.,0.,0.))");
    let dy = emit("DIRECTION('',(0.,1.,0.))");
    let dz = emit("DIRECTION('',(0.,0.,1.))");
    let vx = emit(&format!("VECTOR('',#{dx},1.)"));
    let vy = emit(&format!("VECTOR('',#{dy},1.)"));
    let vz = emit(&format!("VECTOR('',#{dz},1.)"));

    let line_edge = |emit: &mut dyn FnMut(&str) -> usize, p: usize, v: usize, va: usize, vb: usize| -> usize {
        let l = emit(&format!("LINE('',#{p},#{v})"));
        emit(&format!("EDGE_CURVE('',#{va},#{vb},#{l},.T.)"))
    };

    let crv_l = emit(&format!(
        "B_SPLINE_CURVE_WITH_KNOTS('',2,({}),.UNSPECIFIED.,.F.,.F.,(3,3),(0.,1.),.UNSPECIFIED.)",
        id_list(&lx)
    ));
    let crv_r = emit(&format!(
        "B_SPLINE_CURVE_WITH_KNOTS('',2,({}),.UNSPECIFIED.,.F.,.F.,(3,3),(0.,1.),.UNSPECIFIED.)",
        id_list(&rx)
    ));
    let e_par_l = emit(&format!("EDGE_CURVE('',#{v_l0},#{v_l1},#{crv_l},.T.)"));
    let e_par_r = emit(&format!("EDGE_CURVE('',#{v_r0},#{v_r1},#{crv_r},.T.)"));
    let e_x_0 = line_edge(&mut emit, lx[0], vx, v_l0, v_r0);
    let e_x_1 = line_edge(&mut emit, lx[2], vx, v_l1, v_r1);
    let e_x_0b = line_edge(&mut emit, p_l0b, vx, v_l0b, v_r0b);
    let e_x_1b = line_edge(&mut emit, p_l1b, vx, v_l1b, v_r1b);
    let e_y_l0 = line_edge(&mut emit, lx[0], vy, v_l0, v_l0b);
    let e_y_r0 = line_edge(&mut emit, rx[0], vy, v_r0, v_r0b);
    let e_y_l1 = line_edge(&mut emit, lx[2], vy, v_l1, v_l1b);
    let e_y_r1 = line_edge(&mut emit, rx[2], vy, v_r1, v_r1b);
    let e_z_lb = line_edge(&mut emit, p_l0b, vz, v_l0b, v_l1b);
    let e_z_rb = line_edge(&mut emit, p_r0b, vz, v_r0b, v_r1b);

    let mk_face = |emit: &mut dyn FnMut(&str) -> usize, surf: usize, edges: &[(usize, bool)]| -> usize {
        let oes: Vec<usize> = edges
            .iter()
            .map(|&(e, s)| emit(&format!("ORIENTED_EDGE('',*,*,#{e},.{}.)", if s { "T" } else { "F" })))
            .collect();
        let lp = emit(&format!("EDGE_LOOP('',({}))", id_list(&oes)));
        let fb = emit(&format!("FACE_OUTER_BOUND('',#{lp},.T.)"));
        emit(&format!("ADVANCED_FACE('',(#{fb}),#{surf},.T.)"))
    };

    // Parabolic front face (normal roughly -y: du=(20,0,0), dv=(0,dy,24) => du x dv = (0, -480, 20*dy))
    let s_par = emit(&format!(
        "B_SPLINE_SURFACE_WITH_KNOTS('',1,2,(({}),({})),.UNSPECIFIED.,.F.,.F.,.F.,(2,2),(3,3),(0.,1.),(0.,1.),.UNSPECIFIED.)",
        id_list(&lx),
        id_list(&rx)
    ));
    let f_par = mk_face(&mut emit, s_par, &[(e_x_0, true), (e_par_r, true), (e_x_1, false), (e_par_l, false)]);

    // Back plane (y=110, normal +y)
    let ax_back = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_l0b},#{dy},#{dx})"));
    let s_back = emit(&format!("PLANE('',#{ax_back})"));
    let f_back = mk_face(&mut emit, s_back, &[(e_x_0b, false), (e_z_lb, true), (e_x_1b, true), (e_z_rb, false)]);

    // Left plane (x=-5, normal -x)
    let nx = emit("DIRECTION('',(-1.,0.,0.))");
    let ax_l = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_l0b},#{nx},#{dy})"));
    let s_l = emit(&format!("PLANE('',#{ax_l})"));
    let f_l = mk_face(&mut emit, s_l, &[(e_par_l, true), (e_y_l1, true), (e_z_lb, false), (e_y_l0, false)]);

    // Right plane (x=15, normal +x)
    let ax_r = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_r0b},#{dx},#{dy})"));
    let s_r = emit(&format!("PLANE('',#{ax_r})"));
    let f_r = mk_face(&mut emit, s_r, &[(e_par_r, false), (e_y_r0, true), (e_z_rb, true), (e_y_r1, false)]);

    // Bottom plane (z=-2, normal -z)
    let nz = emit("DIRECTION('',(0.,0.,-1.))");
    let ax_bot = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_l0b},#{nz},#{dx})"));
    let s_bot = emit(&format!("PLANE('',#{ax_bot})"));
    let f_bot = mk_face(&mut emit, s_bot, &[(e_x_0, false), (e_y_l0, true), (e_x_0b, true), (e_y_r0, false)]);

    // Top plane (z=22, normal +z)
    let ax_top = emit(&format!("AXIS2_PLACEMENT_3D('',#{p_l1b},#{dz},#{dx})"));
    let s_top = emit(&format!("PLANE('',#{ax_top})"));
    let f_top = mk_face(&mut emit, s_top, &[(e_x_1, true), (e_y_r1, true), (e_x_1b, false), (e_y_l1, false)]);

    let shell = emit(&format!("CLOSED_SHELL('',(#{f_par},#{f_back},#{f_l},#{f_r},#{f_bot},#{f_top}))"));
    let solid = emit(&format!("MANIFOLD_SOLID_BREP('ProbeACutter',#{shell})"));
    let u_len = emit("(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.))");
    let u_ang = emit("(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.))");
    let u_sol = emit("(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT())");
    let ctx = emit(&format!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{u_len},#{u_ang},#{u_sol})) REPRESENTATION_CONTEXT('','3D'))"
    ));
    let rep = emit(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{solid}),#{ctx})"));
    let ac = emit("APPLICATION_CONTEXT('mechanical')");
    let pc = emit(&format!("PRODUCT_CONTEXT('',#{ac},'mechanical')"));
    let prod = emit(&format!("PRODUCT('ProbeACutter','ProbeACutter','',(#{pc}))"));
    let pdf = emit(&format!("PRODUCT_DEFINITION_FORMATION('','',#{prod})"));
    let pdc = emit(&format!("PRODUCT_DEFINITION_CONTEXT('part definition',#{ac},'design')"));
    let pd = emit(&format!("PRODUCT_DEFINITION('design','',#{pdf},#{pdc})"));
    let pds = emit(&format!("PRODUCT_DEFINITION_SHAPE('','',#{pd})"));
    let _ = emit(&format!("SHAPE_DEFINITION_REPRESENTATION(#{pds},#{rep})"));
    out.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    out
}

#[test]
fn returning_trim_extrusion_from_probe_a_is_not_exact() {
    // Decision N-477 (F3 & probe (a)): Review CB's exact spline extrusion with tight knots
    // 0.5..0.50008 and a returning parabolic cut `u(t) = 0.5 + 0.4*(t - 1/32)^2, v(t) = t`
    // must never panic (F3 crossing helper is gone) and must not build an exact chamfer.
    let slab_imp = import_step(&probe_a_extrusion_slab_step()).expect("import probe (a) slab");
    assert!(slab_imp.omitted.is_empty(), "slab omitted: {:?}", slab_imp.omitted);
    let cutter_imp = import_step(&probe_a_parabolic_cutter_step()).expect("import probe (a) cutter");
    assert!(cutter_imp.omitted.is_empty(), "cutter omitted: {:?}", cutter_imp.omitted);

    let base = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Imported(slab_imp.bodies.into_iter().next().unwrap().1)),
        tools: vec![Solid::Imported(cutter_imp.bodies.into_iter().next().unwrap().1)],
    };

    let mut eng = MeshEngine::new();
    let e_base = eng.build_within(&base, hang()).expect("exact probe (a) cut solid");
    assert!(e_base.exact, "probe (a) cut base must be exact: {:?}", e_base.approximation_reason());

    // Pick the returning parabolic intersection edge on the +x extrusion face (at z = 10, t = 0.5):
    // y(0.5) = 50 + 40*(0.5 - 1/32)^2 = 58.7890625.
    let y_mid = 50.0 + 40.0 * (0.5 - 1.0 / 32.0_f64).powi(2);
    let ch = Solid::Chamfer {
        solid: Box::new(base),
        size: 1.0,
        edges: vec![[10.0, y_mid, 10.0]],
    };
    match eng.build_within(&ch, hang()) {
        Ok(built) => {
            assert!(!built.exact, "probe (a) returning-trim chamfer must NOT be exact");
            let reason = built.approximation_reason().unwrap_or("");
            assert!(
                reason.contains(CURVED_FACE_REASON) || reason.contains(RAIL_SIZE_REASON),
                "probe (a) expected post-blend rail refusal, got {reason:?}"
            );
        }
        Err(err) => {
            assert!(
                err.message.contains(CURVED_FACE_REASON) || err.message.contains(RAIL_SIZE_REASON),
                "probe (a) expected post-blend rail refusal, got {:?}",
                err.message
            );
        }
    }
}

#[test]
fn fillet_tangent_chain_chamfer_under_at_and_over_radius_through_engine() {
    // Decision N-511 (Law C (d1)): Box [0,20]^3 with Fillet R on (10, 0, 20) and Chamfer
    // picked at (20, 10, 20) through `MeshEngine` (expanded to its 3-edge tangent chain:
    // straight + fillet arc + straight). At Size == R the arc's flat-side rail shrinks to a
    // vertex; it must be measured (`chamfer_unmeasured == 0`) and stay exact at hand volume.
    let pi = std::f64::consts::PI;
    let cube = || Solid::Placed {
        solid: Box::new(Solid::Box { size: [20.0, 20.0, 20.0] }),
        position: [10.0, 10.0, 10.0],
        rotation: [0.0; 3],
    };
    let mut eng = MeshEngine::new();

    let cases: &[(f64, &[f64])] = &[
        (1.0, &[0.5, 1.0, 1.5]),
        (2.0, &[1.0, 2.0, 3.0]),
        (3.0, &[1.0, 2.0, 3.0, 4.0]),
        (5.0, &[2.0, 3.0, 5.0, 6.0]),
    ];
    for &(r, sizes) in cases {
        let fil = Solid::Fillet { solid: Box::new(cube()), radius: r, edges: vec![[10.0, 0.0, 20.0]] };
        let v_fil = 8000.0 - 20.0 * r * r * (1.0 - 0.25 * pi);
        for &s in sizes {
            let ch = Solid::Chamfer {
                solid: Box::new(fil.clone()),
                size: s,
                edges: vec![[20.0, 10.0, 20.0]],
            };
            let result = eng.build_within(&ch, hang());
            // Over R, and at R = 2 S = 2, `main` refuses outright: the triangle finish is shown
            // only when it is a closed, changed body (Law A1, N-526), and here it is not, so the
            // refusal is the build's answer. The one other answer allowed is an "about" body
            // with the reason the triangle route gave before Law A1, should it come to build it.
            // Each names its sentences, and no others.
            let answer = || match &result {
                Ok(built) => {
                    assert!(!built.exact, "R={r} S={s}: must not be exact");
                    format!("about: {}", built.approximation_reason().unwrap_or(""))
                }
                Err(e) => format!("failed: {}", e.message),
            };
            if s > r {
                let answer = answer();
                let words = format!("The exact kernel reports that the {s} mm chamfer does not fit: a face it runs onto is narrower than that (a smaller size, or more material beside the edge).");
                assert!(
                    answer == format!("failed: {words}") || answer == format!("about: {words}"),
                    "R={r} S={s} (over R): expected the fit refusal, got {answer:?}"
                );
            } else if (r - 2.0).abs() < 1e-9 && (s - 2.0).abs() < 1e-9 {
                // On main, R=2 S=2 passes ops::chamfer and fails the engine's triangle check;
                // the triangle route then cannot close the cut either.
                let answer = answer();
                assert!(
                    answer == "failed: The 2 mm chamfer could not be closed as a solid body."
                        || answer == "about: the exact surface failed its triangle check",
                    "R=2 S=2: expected main's answer, got {answer:?}"
                );
            } else {
                let built = result.unwrap_or_else(|e| panic!("R={r} S={s}: {e}"));
                let hand = v_fil - s * s * (20.0 - r) - 0.25 * pi * (r * s * s - s * s * s / 3.0);
                assert!(
                    built.exact,
                    "R={r} S={s}: must stay exact (got {:?})",
                    built.approximation_reason()
                );
                assert_eq!(
                    built.chamfer_unmeasured, 0,
                    "R={r} S={s}: shrunk-vertex arc rail must be measured (unmeasured=0)"
                );
                assert!(
                    (built.volume - hand).abs() < 1e-6,
                    "R={r} S={s}: vol={:.9}, hand={hand:.9}",
                    built.volume
                );
            }
        }
    }

    // Two parallel Fillets R=3 -> 5-edge tangent chain at Size = 3, plus both-sides 6-edge pick,
    // plus Pattern and Mirror over fil3_3.
    let fil2 = Solid::Fillet {
        solid: Box::new(cube()),
        radius: 3.0,
        edges: vec![[10.0, 0.0, 20.0], [10.0, 20.0, 20.0]],
    };
    let ch5 = Solid::Chamfer { solid: Box::new(fil2), size: 3.0, edges: vec![[20.0, 10.0, 20.0]] };
    let m5 = eng.build_within(&ch5, hang()).unwrap();
    let hand5 = (8000.0 - 40.0 * 9.0 * (1.0 - 0.25 * pi)) - 0.5 * 9.0 * (14.0 + 34.0) - 0.5 * pi * 18.0;
    assert!(m5.exact && m5.chamfer_unmeasured == 0, "5-edge chain: exact={} unm={}", m5.exact, m5.chamfer_unmeasured);
    assert!((m5.volume - hand5).abs() < 1e-6, "5-edge chain vol={:.9}, hand={hand5:.9}", m5.volume);

    let fil3 = Solid::Fillet { solid: Box::new(cube()), radius: 3.0, edges: vec![[10.0, 0.0, 20.0]] };
    let ch_fil3 = Solid::Chamfer { solid: Box::new(fil3.clone()), size: 3.0, edges: vec![[20.0, 10.0, 20.0]] };
    let hand_fil3 = 7667.0 + 40.5 * pi;
    let pat = Solid::Pattern {
        solid: Box::new(ch_fil3.clone()),
        step: PatternStep::Linear([30.0, 0.0, 0.0]),
        count: 2,
    };
    let m_pat = eng.build_within(&pat, hang()).unwrap();
    assert!(m_pat.exact && m_pat.chamfer_unmeasured == 0);
    assert!((m_pat.volume - 2.0 * hand_fil3).abs() < 1e-6);

    let mir = Solid::Mirror { solid: Box::new(ch_fil3), plane: Plane3::Yz, offset: -5.0, keep: true };
    let m_mir = eng.build_within(&mir, hang()).unwrap();
    assert!(m_mir.exact && m_mir.chamfer_unmeasured == 0);
    assert!((m_mir.volume - 2.0 * hand_fil3).abs() < 1e-6);
}

#[test]
fn split_edge_and_consumed_face_chamfers_stay_exact_through_engine() {
    // Decision N-511 (Law C (d2) and (d3)):
    // (d2) Picking one segment of a vertex-split edge through `MeshEngine` expands to BOTH
    //      collinear pieces; `blend` merges them into one bevel, which must be measured as one
    //      (`chamfer_unmeasured == 0`) and stay exact at hand volume.
    // (d3) When Size == face_width consumes an adjacent face, the missing rail stands
    //      unmeasured (`chamfer_unmeasured == 1`) without refusing the exact Chamfer.
    let pi = std::f64::consts::PI;
    let extrude_xy = |pts: &[[f64; 2]], h: f64| {
        let start = pts[0];
        let mut segs: Vec<Segment> = pts[1..].iter().map(|&to| Segment::Line { to }).collect();
        segs.push(Segment::Line { to: start });
        Solid::Extrude {
            profile: Profile { outlines: vec![Outline::Path { start, segments: segs }] },
            plane: Plane::Xy,
            height: h,
            both: false,
        }
    };
    let mut eng = MeshEngine::new();

    // (d2) Symmetric split at x = 10 (Sizes 1, 2, 5) and split + back edge
    let split_sym = extrude_xy(&[[0.0, 0.0], [10.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]], 20.0);
    for &s in &[1.0_f64, 2.0, 5.0] {
        let ch = Solid::Chamfer { solid: Box::new(split_sym.clone()), size: s, edges: vec![[5.0, 0.0, 20.0]] };
        let m = eng.build_within(&ch, hang()).unwrap();
        let hand = 8000.0 - 10.0 * s * s;
        assert!(m.exact, "split_sym s={s}: {:?}", m.approximation_reason());
        assert_eq!(m.chamfer_unmeasured, 0, "split_sym s={s}: merged bevel must be measured (unmeasured=0)");
        assert!((m.volume - hand).abs() < 1e-6, "split_sym s={s}: vol={:.9}, hand={hand:.9}", m.volume);
    }
    {
        let ch = Solid::Chamfer {
            solid: Box::new(split_sym),
            size: 2.0,
            edges: vec![[5.0, 0.0, 20.0], [10.0, 20.0, 20.0]],
        };
        let m = eng.build_within(&ch, hang()).unwrap();
        assert!(m.exact && m.chamfer_unmeasured == 0);
        assert!((m.volume - 7920.0).abs() < 1e-6);
    }

    // (d2) Asymmetric split at x = 2
    let split_asym = extrude_xy(&[[0.0, 0.0], [2.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]], 20.0);
    let ch_asym = Solid::Chamfer { solid: Box::new(split_asym), size: 2.0, edges: vec![[1.0, 0.0, 20.0]] };
    let m_asym = eng.build_within(&ch_asym, hang()).unwrap();
    assert!(m_asym.exact, "split_asym: {:?}", m_asym.approximation_reason());
    assert_eq!(m_asym.chamfer_unmeasured, 0, "split_asym: merged bevel must be measured (unmeasured=0)");
    assert!((m_asym.volume - 7960.0).abs() < 1e-6);

    // (d3) Consumed-face exact cases at Size == face_width
    let thin = Solid::Placed {
        solid: Box::new(Solid::Box { size: [20.0, 4.0, 20.0] }),
        position: [10.0, 2.0, 10.0],
        rotation: [0.0; 3],
    };
    let m_thin = eng
        .build_within(&Solid::Chamfer { solid: Box::new(thin), size: 4.0, edges: vec![[10.0, 0.0, 20.0]] }, hang())
        .unwrap();
    assert!(m_thin.exact, "thin_box_w4_s4: {:?}", m_thin.approximation_reason());
    assert_eq!(m_thin.chamfer_unmeasured, 1, "thin_box_w4_s4: consumed face must count unmeasured=1");
    assert!((m_thin.volume - 1440.0).abs() < 1e-6);

    let l_stock = extrude_xy(
        &[[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.0, 10.0], [10.0, 20.0], [0.0, 20.0]],
        20.0,
    );
    let m_l = eng
        .build_within(&Solid::Chamfer { solid: Box::new(l_stock), size: 10.0, edges: vec![[10.0, 10.0, 10.0]] }, hang())
        .unwrap();
    assert!(m_l.exact, "L_concave_s10: {:?}", m_l.approximation_reason());
    assert_eq!(m_l.chamfer_unmeasured, 1, "L_concave_s10: consumed faces must count unmeasured=1");
    assert!((m_l.volume - 7000.0).abs() < 1e-6);

    let thin_cyl = Solid::Cylinder { radius: 10.0, top_radius: 10.0, height: 3.0 };
    let m_cyl = eng
        .build_within(&Solid::Chamfer { solid: Box::new(thin_cyl), size: 3.0, edges: vec![[10.0, 1.5, 0.0]] }, hang())
        .unwrap();
    assert!(m_cyl.exact, "cyl_thin_h3_s3: {:?}", m_cyl.approximation_reason());
    assert_eq!(m_cyl.chamfer_unmeasured, 1, "cyl_thin_h3_s3: consumed wall must count unmeasured=1");
    assert!((m_cyl.volume - 219.0 * pi).abs() < 1e-6);
}

#[test]
fn mixed_good_and_bad_edges_in_one_feature_still_refuse_through_engine() {
    // Decision N-511: two good circular rims + one bad axial edge on a cut cylinder in one
    // feature must still be refused by positive curved-face evidence on the bad edge.
    let cyl = Solid::Cylinder { radius: 20.0, top_radius: 20.0, height: 40.0 };
    let cutter = Solid::Placed {
        solid: Box::new(Solid::Box { size: [160.0, 100.0, 160.0] }),
        position: [90.0, 0.0, 0.0],
        rotation: [0.0; 3],
    };
    let shaft = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(cyl), tools: vec![cutter] };
    let z_edge = 300.0_f64.sqrt();
    let ch = Solid::Chamfer {
        solid: Box::new(shaft),
        size: 2.0,
        edges: vec![[10.0, 0.0, z_edge], [-20.0, 20.0, 0.0], [-20.0, -20.0, 0.0]],
    };
    let mut eng = MeshEngine::new();
    let built = eng.build_within(&ch, hang()).unwrap();
    assert!(!built.exact, "good rims + bad axial edge must NOT be exact");
    let reason = built.approximation_reason().unwrap_or("");
    assert!(
        reason.contains(CURVED_FACE_REASON),
        "expected curved-face refusal, got {reason:?}"
    );
}
