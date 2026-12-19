//! Engine-level Chamfer size tables (decisions N-412, N-445):
//! Law C: an exact Chamfer on a constant-angle edge cuts `Size` along each adjacent face,
//! matching the hand figure and the mesh build; an edge whose angle varies along its length
//! falls back to the approximate build with the facade's plain-words reason.
use solid_engine::*;
use std::time::Duration;

const VARYING_REASON: &str =
    "an exact chamfer needs an edge whose angle stays the same along its length";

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
