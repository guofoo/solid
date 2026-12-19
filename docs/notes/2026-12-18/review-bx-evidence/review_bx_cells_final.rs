#![allow(unused_imports, dead_code)]
//! The two grids describe drawings, not a choice of seam or of which end to start at.
use solid_engine::{
    Engine, Mesh, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment, SketchFrame, Solid,
    P2, P3,
};
use std::sync::Arc;
use std::time::Duration;

fn hang() -> Duration {
    Duration::from_secs(
        include_str!("../../../tools/gate/hang-seconds")
            .trim()
            .parse()
            .unwrap(),
    )
}
#[test]
fn review_bx_cells() {
    // Centre (30, 5), unit side directions (4/5, 3/5) and (-3/5, 4/5).
    // First rectangle (20 x 10, half-axes (8, 6) and (-3, 4)):
    //   (30,5) + (-1,-1) -> (25, -5)
    //   (30,5) + (+1,-1) -> (41,  7)
    //   (30,5) + (+1,+1) -> (35, 15)
    //   (30,5) + (-1,+1) -> (19,  3)
    // Second rectangle (30 x 15, half-axes (12, 9) and (-4.5, 6)):
    //   (30,5) + (-1,-1) -> (22.5, -10)
    //   (30,5) + (+1,-1) -> (46.5,   8)
    //   (30,5) + (+1,+1) -> (37.5,  20)
    //   (30,5) + (-1,+1) -> (13.5,   2)
    // Local (u, v) bounds: u in [13.5, 46.5], v in [-10, 20].
    //
    // Hand volume (frustum of similar rectangles, areas 20*10 = 200 and 30*15 = 450, h = 40):
    //   V = (40 / 3) * (200 + sqrt(200 * 450) + 450)
    //     = (40 / 3) * (200 + 300 + 450)
    //     = 38000 / 3 = 12666.666667 mm^3.
    const EXPECTED_VOLUME: f64 = 12666.666667;

    let poly = |pts: [P2; 4]| Outline::Path {
        start: pts[0],
        segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
    };
    let section = |plane: Plane, position: P3, pts: [P2; 4]| ProfileSection {
        frame: SketchFrame {
            plane,
            position,
            rotation: [0.; 3],
        },
        profile: Profile {
            outlines: vec![poly(pts)],
        },
    };

    let first_dirs: [(&str, [P2; 4]); 2] = [
        ("ccw", [[25., -5.], [41., 7.], [35., 15.], [19., 3.]]),
        ("cw", [[35., 15.], [41., 7.], [25., -5.], [19., 3.]]),
    ];
    let second_dirs: [(&str, [P2; 4]); 2] = [
        ("ccw", [[22.5, -10.], [46.5, 8.], [37.5, 20.], [13.5, 2.]]),
        ("cw", [[37.5, 20.], [46.5, 8.], [22.5, -10.], [13.5, 2.]]),
    ];

    // World axes by plane:
    //   Xy: u = +X, v = +Y, n = +Z -> (u, v, h)
    //   Xz: u = +X, v = -Z, n = +Y -> (u, h, -v)
    //   Yz: u = -Z, v = +Y, n = +X -> (h, v, -u)
    let cases: [(Plane, &str, P3, [P3; 2], [P3; 8]); 6] = [
        (
            Plane::Xy,
            "above",
            [0., 0., 40.],
            [[13.5, -10., 0.], [46.5, 20., 40.]],
            [
                [25., -5., 0.],
                [41., 7., 0.],
                [35., 15., 0.],
                [19., 3., 0.],
                [22.5, -10., 40.],
                [46.5, 8., 40.],
                [37.5, 20., 40.],
                [13.5, 2., 40.],
            ],
        ),
        (
            Plane::Xy,
            "below",
            [0., 0., -40.],
            [[13.5, -10., -40.], [46.5, 20., 0.]],
            [
                [25., -5., 0.],
                [41., 7., 0.],
                [35., 15., 0.],
                [19., 3., 0.],
                [22.5, -10., -40.],
                [46.5, 8., -40.],
                [37.5, 20., -40.],
                [13.5, 2., -40.],
            ],
        ),
        (
            Plane::Xz,
            "above",
            [0., 40., 0.],
            [[13.5, 0., -20.], [46.5, 40., 10.]],
            [
                [25., 0., 5.],
                [41., 0., -7.],
                [35., 0., -15.],
                [19., 0., -3.],
                [22.5, 40., 10.],
                [46.5, 40., -8.],
                [37.5, 40., -20.],
                [13.5, 40., -2.],
            ],
        ),
        (
            Plane::Xz,
            "below",
            [0., -40., 0.],
            [[13.5, -40., -20.], [46.5, 0., 10.]],
            [
                [25., 0., 5.],
                [41., 0., -7.],
                [35., 0., -15.],
                [19., 0., -3.],
                [22.5, -40., 10.],
                [46.5, -40., -8.],
                [37.5, -40., -20.],
                [13.5, -40., -2.],
            ],
        ),
        (
            Plane::Yz,
            "above",
            [40., 0., 0.],
            [[0., -10., -46.5], [40., 20., -13.5]],
            [
                [0., -5., -25.],
                [0., 7., -41.],
                [0., 15., -35.],
                [0., 3., -19.],
                [40., -10., -22.5],
                [40., 8., -46.5],
                [40., 20., -37.5],
                [40., 2., -13.5],
            ],
        ),
        (
            Plane::Yz,
            "below",
            [-40., 0., 0.],
            [[-40., -10., -46.5], [0., 20., -13.5]],
            [
                [0., -5., -25.],
                [0., 7., -41.],
                [0., 15., -35.],
                [0., 3., -19.],
                [-40., -10., -22.5],
                [-40., 8., -46.5],
                [-40., 20., -37.5],
                [-40., 2., -13.5],
            ],
        ),
    ];

    let mut engine = MeshEngine::new();
    let mut failed = 0;
    for (plane, side, second_pos, [expect_lo, expect_hi], corners) in cases {
        for (d1, pts1) in first_dirs {
            for (d2, pts2) in second_dirs {
                let cell = format!("{plane:?} {side} first={d1} second={d2}");
                let solid = Solid::Loft {
                    sections: vec![
                        section(plane, [0.; 3], pts1),
                        section(plane, second_pos, pts2),
                    ],
                };
                let mut bad: Vec<String> = vec![];
                match engine.build_within(&solid, hang()) {
                    Err(e) => bad.push(format!("error {e:?}")),
                    Ok(mesh) => {
                        if !mesh.exact { bad.push(format!("not exact {:?}", mesh.approximation_reason())); }
                        if (mesh.volume - EXPECTED_VOLUME).abs() >= 1e-5 { bad.push(format!("volume {}", mesh.volume)); }
                        match mesh.exact_bounds {
                            None => bad.push("no bounds".into()),
                            Some([lo, hi]) => if (0..3).any(|a| (lo[a]-expect_lo[a]).abs() >= 1e-6 || (hi[a]-expect_hi[a]).abs() >= 1e-6) {
                                bad.push(format!("bounds {lo:?}..{hi:?}"));
                            }
                        }
                        let mut missed = 0;
                        for corner in corners {
                            let miss = mesh.positions.iter().map(|p| (0..3).map(|i| (f64::from(p[i]) - corner[i]).powi(2)).sum::<f64>().sqrt()).fold(f64::INFINITY, f64::min);
                            if miss >= 1e-4 { missed += 1; }
                        }
                        if missed > 0 { bad.push(format!("{missed}/8 corners missed")); }
                    }
                }
                if bad.is_empty() { eprintln!("CELL {cell}: ok"); } else { failed += 1; eprintln!("CELL {cell}: FAIL {}", bad.join("; ")); }
            }
        }
    }
    eprintln!("CELLS failed {failed} of 24");
}

#[test]
fn review_bx_cells_shifted() {
    // Centre (30, 5), unit side directions (4/5, 3/5) and (-3/5, 4/5).
    // First rectangle (20 x 10, half-axes (8, 6) and (-3, 4)):
    //   (30,5) + (-1,-1) -> (25, -5)
    //   (30,5) + (+1,-1) -> (41,  7)
    //   (30,5) + (+1,+1) -> (35, 15)
    //   (30,5) + (-1,+1) -> (19,  3)
    // Second rectangle (30 x 15, half-axes (12, 9) and (-4.5, 6)):
    //   (30,5) + (-1,-1) -> (22.5, -10)
    //   (30,5) + (+1,-1) -> (46.5,   8)
    //   (30,5) + (+1,+1) -> (37.5,  20)
    //   (30,5) + (-1,+1) -> (13.5,   2)
    // Local (u, v) bounds: u in [13.5, 46.5], v in [-10, 20].
    //
    // Hand volume (frustum of similar rectangles, areas 20*10 = 200 and 30*15 = 450, h = 40):
    //   V = (40 / 3) * (200 + sqrt(200 * 450) + 450)
    //     = (40 / 3) * (200 + 300 + 450)
    //     = 38000 / 3 = 12666.666667 mm^3.
    const OFF: P3 = [3., 7., 11.];
    const EXPECTED_VOLUME: f64 = 12666.666667;

    let poly = |pts: [P2; 4]| Outline::Path {
        start: pts[0],
        segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
    };
    let section = |plane: Plane, position: P3, pts: [P2; 4]| ProfileSection {
        frame: SketchFrame {
            plane,
            position,
            rotation: [0.; 3],
        },
        profile: Profile {
            outlines: vec![poly(pts)],
        },
    };

    let first_dirs: [(&str, [P2; 4]); 2] = [
        ("ccw", [[25., -5.], [41., 7.], [35., 15.], [19., 3.]]),
        ("cw", [[35., 15.], [41., 7.], [25., -5.], [19., 3.]]),
    ];
    let second_dirs: [(&str, [P2; 4]); 2] = [
        ("ccw", [[22.5, -10.], [46.5, 8.], [37.5, 20.], [13.5, 2.]]),
        ("cw", [[37.5, 20.], [46.5, 8.], [22.5, -10.], [13.5, 2.]]),
    ];

    // World axes by plane:
    //   Xy: u = +X, v = +Y, n = +Z -> (u, v, h)
    //   Xz: u = +X, v = -Z, n = +Y -> (u, h, -v)
    //   Yz: u = -Z, v = +Y, n = +X -> (h, v, -u)
    let cases: [(Plane, &str, P3, [P3; 2], [P3; 8]); 6] = [
        (
            Plane::Xy,
            "above",
            [0., 0., 40.],
            [[13.5, -10., 0.], [46.5, 20., 40.]],
            [
                [25., -5., 0.],
                [41., 7., 0.],
                [35., 15., 0.],
                [19., 3., 0.],
                [22.5, -10., 40.],
                [46.5, 8., 40.],
                [37.5, 20., 40.],
                [13.5, 2., 40.],
            ],
        ),
        (
            Plane::Xy,
            "below",
            [0., 0., -40.],
            [[13.5, -10., -40.], [46.5, 20., 0.]],
            [
                [25., -5., 0.],
                [41., 7., 0.],
                [35., 15., 0.],
                [19., 3., 0.],
                [22.5, -10., -40.],
                [46.5, 8., -40.],
                [37.5, 20., -40.],
                [13.5, 2., -40.],
            ],
        ),
        (
            Plane::Xz,
            "above",
            [0., 40., 0.],
            [[13.5, 0., -20.], [46.5, 40., 10.]],
            [
                [25., 0., 5.],
                [41., 0., -7.],
                [35., 0., -15.],
                [19., 0., -3.],
                [22.5, 40., 10.],
                [46.5, 40., -8.],
                [37.5, 40., -20.],
                [13.5, 40., -2.],
            ],
        ),
        (
            Plane::Xz,
            "below",
            [0., -40., 0.],
            [[13.5, -40., -20.], [46.5, 0., 10.]],
            [
                [25., 0., 5.],
                [41., 0., -7.],
                [35., 0., -15.],
                [19., 0., -3.],
                [22.5, -40., 10.],
                [46.5, -40., -8.],
                [37.5, -40., -20.],
                [13.5, -40., -2.],
            ],
        ),
        (
            Plane::Yz,
            "above",
            [40., 0., 0.],
            [[0., -10., -46.5], [40., 20., -13.5]],
            [
                [0., -5., -25.],
                [0., 7., -41.],
                [0., 15., -35.],
                [0., 3., -19.],
                [40., -10., -22.5],
                [40., 8., -46.5],
                [40., 20., -37.5],
                [40., 2., -13.5],
            ],
        ),
        (
            Plane::Yz,
            "below",
            [-40., 0., 0.],
            [[-40., -10., -46.5], [0., 20., -13.5]],
            [
                [0., -5., -25.],
                [0., 7., -41.],
                [0., 15., -35.],
                [0., 3., -19.],
                [-40., -10., -22.5],
                [-40., 8., -46.5],
                [-40., 20., -37.5],
                [-40., 2., -13.5],
            ],
        ),
    ];

    let mut engine = MeshEngine::new();
    let mut failed = 0;
    for (plane, side, second_pos, [expect_lo, expect_hi], corners) in cases {
        for (d1, pts1) in first_dirs {
            for (d2, pts2) in second_dirs {
                let cell = format!("{plane:?} {side} first={d1} second={d2}");
                let solid = Solid::Loft {
                    sections: vec![
                        section(plane, OFF, pts1),
                        section(plane, std::array::from_fn(|i| second_pos[i] + OFF[i]), pts2),
                    ],
                };
                let mut bad: Vec<String> = vec![];
                match engine.build_within(&solid, hang()) {
                    Err(e) => bad.push(format!("error {e:?}")),
                    Ok(mesh) => {
                        if !mesh.exact { bad.push(format!("not exact {:?}", mesh.approximation_reason())); }
                        if (mesh.volume - EXPECTED_VOLUME).abs() >= 1e-5 { bad.push(format!("volume {}", mesh.volume)); }
                        match mesh.exact_bounds {
                            None => bad.push("no bounds".into()),
                            Some([lo, hi]) => if (0..3).any(|a| (lo[a]-expect_lo[a]-OFF[a]).abs() >= 1e-6 || (hi[a]-expect_hi[a]-OFF[a]).abs() >= 1e-6) {
                                bad.push(format!("bounds {lo:?}..{hi:?}"));
                            }
                        }
                        let mut missed = 0;
                        for corner in corners {
                            let miss = mesh.positions.iter().map(|p| (0..3).map(|i| (f64::from(p[i]) - corner[i] - OFF[i]).powi(2)).sum::<f64>().sqrt()).fold(f64::INFINITY, f64::min);
                            if miss >= 1e-4 { missed += 1; }
                        }
                        if missed > 0 { bad.push(format!("{missed}/8 corners missed")); }
                    }
                }
                if bad.is_empty() { eprintln!("SHIFTED {cell}: ok"); } else { failed += 1; eprintln!("SHIFTED {cell}: FAIL {}", bad.join("; ")); }
            }
        }
    }
    eprintln!("SHIFTEDS failed {failed} of 24");
}
