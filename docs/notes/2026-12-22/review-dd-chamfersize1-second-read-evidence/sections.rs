//! Exact Shells on chamfered bodies keep surviving inside bevels and never publish
//! an exact wall thinner than requested (`shelldrop1`, N-552, N-567).

use solid_engine::*;
use std::f64::consts::{PI, SQRT_2};

fn profile(v: &[[f64; 2]]) -> Profile {
    Profile {
        outlines: vec![Outline::Path {
            start: v[0],
            segments: v[1..].iter().map(|&to| Segment::Line { to }).collect(),
        }],
    }
}

/// Exact recipe of `demos/fixtures/history-plate.solid` (with Union 1 at `[union_x, 0, 0]`).
/// When `union_x == -8.0`, the mirrored second bore lands at `X = +48` outside the plate
/// (`X in [-58, +42]`), matching the demo's "1 of 2 holes cut" state.
fn history_plate(union_x: f64) -> Solid {
    let base = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Rect {
                center: [0.0, 0.0],
                size: [100.0, 60.0],
            }],
        },
        plane: Plane::Xz,
        height: 10.0,
        both: false,
    };
    let boss = Solid::Placed {
        solid: Box::new(Solid::Extrude {
            profile: Profile {
                outlines: vec![Outline::Circle {
                    center: [25.0, 0.0],
                    radius: 12.0,
                }],
            },
            plane: Plane::Xz,
            height: 20.0,
            both: false,
        }),
        position: [0.0, 10.0, 0.0],
        rotation: [0.0; 3],
    };
    let combined = Solid::Placed {
        solid: Box::new(Solid::Boolean {
            mode: BoolMode::Union,
            a: Box::new(base),
            tools: vec![boss],
        }),
        position: [union_x, 0.0, 0.0],
        rotation: [0.0; 3],
    };
    let h1 = Solid::Hole {
        solid: Box::new(combined),
        shape: HoleShape::default(),
        diameter: 6.0,
        depth: None,
        at: FacePick {
            point: [union_x - 40.0, 10.0, 20.0],
            normal: [0.0, 1.0, 0.0],
        },
    };
    let drilled = if union_x == 0.0 {
        Solid::Hole {
            solid: Box::new(h1),
            shape: HoleShape::default(),
            diameter: 6.0,
            depth: None,
            at: FacePick {
                point: [40.0, 10.0, 20.0],
                normal: [0.0, 1.0, 0.0],
            },
        }
    } else {
        h1
    };
    let fillet1 = Solid::Fillet {
        solid: Box::new(drilled),
        radius: 5.0,
        edges: vec![
            [union_x - 50.0, 5.0, 30.0],
            [union_x + 50.0, 5.0, 30.0],
            [union_x + 50.0, 5.0, -30.0],
        ],
    };
    let chamfer1 = Solid::Chamfer {
        solid: Box::new(fillet1),
        size: 1.5,
        edges: vec![[union_x + 13.0, 30.0, 0.0]],
    };
    let fillet2 = Solid::Fillet {
        solid: Box::new(chamfer1),
        radius: 3.0,
        edges: vec![[union_x + 13.0, 10.0, 0.0]],
    };
    Solid::Shell {
        solid: Box::new(fillet2),
        thickness: 2.0,
        open: vec![FacePick {
            point: [union_x - 19.25346, 0.0, 0.0],
            normal: [0.0, -1.0, 0.0],
        }],
    }
}

fn hand_history_plate(two_holes: bool) -> (f64, f64) {
    let plate = |t: f64| -> (f64, f64, f64) {
        let h = 10.0 - t;
        let r = 3.0 + t;
        let f = 5.0 - t;
        let w = 100.0 - 2.0 * t;
        let d = 60.0 - 2.0 * t;
        let section = w * d - 3.0 * (1.0 - PI / 4.0) * f * f - 2.0 * PI * r * r;
        let perimeter = 2.0 * (w + d) - 3.0 * (2.0 - PI / 2.0) * f + 4.0 * PI * r;
        let rad = 12.0 - t;
        let top = 30.0 - t;
        let end = 40.5 - t * SQRT_2 - rad;
        let cap = rad - (top - end);
        let fillet = (225.0 + 2.0 * r * r / 3.0) * r - 30.0 * PI * r * r / 4.0;
        let vol = h * section
            + PI * (fillet
                + (end - 13.0) * rad * rad
                + (top - end) * (rad * rad + rad * cap + cap * cap) / 3.0);
        let area = h * perimeter + section - 225.0 * PI
            + 2.0 * PI * r * (15.0 * PI / 2.0 - r)
            + 2.0 * PI * rad * (end - 13.0)
            + PI * (cap + rad) * SQRT_2 * (top - end)
            + PI * cap * cap;
        (vol, area, section)
    };
    let (v, a, s) = plate(0.0);
    let (u, b, q) = plate(2.0);
    let (mut vol, mut area) = (v - u, a + b + s - q);
    if !two_holes {
        vol -= 110.0 * PI;
        area -= 122.0 * PI;
    }
    (vol, area)
}

/// Minimum perpendicular wall thickness of the boss's inside vertices against
/// the boss's cylinder (`r = 12`), top cap (`y = 30`), and 45-degree bevel (`r + y = 40.5`).
fn min_boss_wall(mesh: &Mesh, boss_cx: f64, t: f64) -> f64 {
    let mut low = f64::INFINITY;
    for (_, tri) in mesh.face_triangles() {
        for p in tri {
            if p[1] <= 18.0 {
                continue;
            }
            let r = (p[0] - boss_cx).hypot(p[2]);
            let y = p[1];
            let d_cyl = 12.0 - r;
            let d_top = 30.0 - y;
            let d_bevel = (40.5 - r - y) / SQRT_2;
            let d = d_cyl.min(d_top).min(d_bevel);
            if d > 0.15 * t {
                low = low.min(d);
            }
        }
    }
    low
}

#[test]
fn history_plate_keeps_inside_bevel_and_full_wall() {
    let mut eng = MeshEngine::new();

    for (label, union_x, two_holes) in [
        ("original", 0.0_f64, true),
        ("union_at_minus_8", -8.0_f64, false),
    ] {
        let solid = history_plate(union_x);
        let mesh = eng
            .build(&solid)
            .unwrap_or_else(|e| panic!("{label}: build failed: {e}"));
        assert!(
            mesh.exact,
            "{label}: expected exact, got {:?}",
            mesh.approximation_reason()
        );
        let (hand_v, hand_a) = hand_history_plate(two_holes);
        let sv = mesh.shown_volume(0.0);
        let sa = mesh.shown_area(0.0);
        assert!(
            (sv.shown() - hand_v).abs() <= shown_step(sv.error) + 1e-9,
            "{label}: volume {} vs hand {hand_v}",
            sv.shown()
        );
        assert!(
            (sa.shown() - hand_a).abs() <= shown_step(sa.error) + 1e-9,
            "{label}: area {} vs hand {hand_a}",
            sa.shown()
        );
        assert!(
            (mesh.volume - hand_v).abs() < 1e-3,
            "{label}: raw volume {} vs hand {hand_v}",
            mesh.volume
        );
        assert!(
            (mesh.area - hand_a).abs() < 1e-3,
            "{label}: raw area {} vs hand {hand_a}",
            mesh.area
        );
        let wall = min_boss_wall(&mesh, 25.0 + union_x, 2.0);
        assert!(
            (wall - 2.0).abs() < 1e-4,
            "{label}: boss wall measured {wall} mm, expected 2.0 mm"
        );
    }
}

fn make_class_solid(kind: &str, t: f64, c: f64, open_count: usize) -> Solid {
    let mut edges = vec![];
    let mut open = vec![
        FacePick { point: [-20.0, 0.0, -20.0], normal: [0.0, 0.0, -1.0] },
        FacePick { point: [-20.0, 0.0, 20.0], normal: [0.0, 0.0, 1.0] },
    ];
    let extr = |v: &[[f64; 2]]| Solid::Extrude {
        profile: profile(v),
        plane: Plane::Xy,
        height: 40.0,
        both: true,
    };
    let stock = match kind {
        "boss" | "cyl" | "cone" | "rev" => {
            let r = if kind == "cone" { 20.0 } else { 30.0 };
            let mut a = Solid::Cylinder {
                radius: 30.0,
                top_radius: r,
                height: 60.0,
            };
            if kind == "boss" {
                a = Solid::Boolean {
                    mode: BoolMode::Union,
                    a: Box::new(a),
                    tools: vec![Solid::Placed {
                        solid: Box::new(Solid::Box { size: [120.0, 20.0, 120.0] }),
                        position: [0.0, -20.0, 0.0],
                        rotation: [0.0; 3],
                    }],
                };
            }
            open = vec![
                FacePick { point: [12.0, -30.0, 0.0], normal: [0.0, -1.0, 0.0] },
                FacePick { point: [12.0, 30.0, 0.0], normal: [0.0, 1.0, 0.0] },
            ];
            if kind == "rev" {
                Solid::Revolve {
                    profile: profile(&[
                        [8.0, -30.0],
                        [30.0, -30.0],
                        [30.0, 30.0 - c],
                        [30.0 - c, 30.0],
                        [8.0, 30.0],
                    ]),
                    plane: Plane::Xy,
                    angle: 360.0,
                }
            } else {
                edges.push([r, 30.0, 0.0]);
                a
            }
        }
        "edge" | "top" => {
            if kind == "edge" {
                edges.push([40.0, 30.0, 0.0]);
            } else {
                edges = vec![
                    [40.0, 30.0, 0.0],
                    [-40.0, 30.0, 0.0],
                    [0.0, 30.0, 20.0],
                    [0.0, 30.0, -20.0],
                ];
                open = vec![
                    FacePick { point: [0.0, -30.0, 0.0], normal: [0.0, -1.0, 0.0] },
                    FacePick { point: [0.0, 0.0, 20.0], normal: [0.0, 0.0, 1.0] },
                ];
            }
            Solid::Box { size: [80.0, 60.0, 40.0] }
        }
        "wedge" => {
            edges.push([40.0, -30.0, 0.0]);
            extr(&[[-40.0, -30.0], [40.0, -30.0], [0.0, 30.0]])
        }
        "oct" => extr(&[
            [-40.0 + c, -30.0],
            [40.0 - c, -30.0],
            [40.0, -30.0 + c],
            [40.0, 30.0 - c],
            [40.0 - c, 30.0],
            [-40.0 + c, 30.0],
            [-40.0, 30.0 - c],
            [-40.0, -30.0 + c],
        ]),
        _ => unreachable!(),
    };
    let solid = Box::new(stock);
    let chamfered = if edges.is_empty() {
        *solid
    } else {
        Solid::Chamfer { solid, size: c, edges }
    };
    Solid::Shell {
        solid: Box::new(chamfered),
        thickness: t,
        open: open[..open_count].to_vec(),
    }
}

fn bevel_param(a: f64) -> f64 {
    (1.0 / (a * 0.5).sin() - 1.0) / (a * 0.5).cos()
}

fn hand_class(kind: &str, t: f64, c_in: f64, n: usize) -> (f64, f64) {
    let q = 2.0 - SQRT_2;
    let h = 40.0;
    let d = h - (2 - n) as f64 * t;
    let a = match kind {
        "wedge" => 1.5_f64.atan(),
        "cone" => PI * 0.5 + (1.0_f64 / 6.0).atan(),
        _ => PI * 0.5,
    };
    // An exact Chamfer of Size `c_in` sets each face back `c_in`, at any angle (`chamfersize1`,
    // decisions N-412, N-630; `main`'s rolling ball set it back `c_in / tan(a / 2)`).
    let c = c_in;
    match kind {
        "edge" | "wedge" | "oct" => {
            let sect = |u: f64| -> (f64, f64) {
                let (base_a, base_l) = if kind == "wedge" {
                    let g = 1.0 - u * (40.0 + 40.0_f64.hypot(60.0)) / 2400.0;
                    (2400.0 * g * g, (80.0 + 2.0 * 40.0_f64.hypot(60.0)) * g)
                } else {
                    let (x, y) = (80.0 - 2.0 * u, 60.0 - 2.0 * u);
                    (x * y, 2.0 * (x + y))
                };
                let count = if kind == "oct" { 4.0 } else { 1.0 };
                let b = (c - u * bevel_param(a)).max(0.0);
                (
                    base_a - count * b * b * a.sin() * 0.5,
                    base_l - count * 2.0 * b * (1.0 - (a * 0.5).sin()),
                )
            };
            let (a0, l0) = sect(0.0);
            let (a1, l1) = sect(t);
            (a0 * h - a1 * d, l0 * h + l1 * d + 2.0 * a0 + (2.0 - 2.0 * n as f64) * a1)
        }
        "top" => {
            if n == 2 {
                let topsec = |u: f64| -> (f64, f64, f64) {
                    let (x, z, hh) = (80.0 - 2.0 * u, 40.0 - u, 60.0 - u);
                    let b = (c - q * u).max(0.0);
                    let big_b = c + (1.0 - q) * u;
                    let (mut v, mut ar) = (0.0, 0.0);
                    for (lo, hi) in [(0.0, b), (b, big_b), (big_b, hh)] {
                        for m in [-1.0_f64, 1.0] {
                            let depth = 0.5 * (lo + hi) + m * (hi - lo) / (2.0 * 3.0_f64.sqrt());
                            let w = x - 2.0 * (b - depth).max(0.0);
                            let dd = z - (b - depth).max(0.0) - (big_b - depth).max(0.0);
                            v += w * dd * (hi - lo) * 0.5;
                            ar += ((2.0 * dd + w) * if depth < b { SQRT_2 } else { 1.0 }
                                + w * if depth < big_b { SQRT_2 } else { -1.0 })
                                * (hi - lo)
                                * 0.5;
                        }
                    }
                    (v, ar + (x - 2.0 * b) * (z - b - big_b), x * z)
                };
                let (v0, a0, x0) = topsec(0.0);
                let (v1, a1, x1) = topsec(t);
                (v0 - v1, a0 + 2.0 * 80.0 * (60.0 - c) + a1 + x0 - x1)
            } else {
                let sect = |u: f64| -> (f64, f64, f64) {
                    let (x, y, z) = (80.0 - 2.0 * u, 40.0 - 2.0 * u, 60.0 - u);
                    let b = (c - u * q).max(0.0);
                    let i = b * b * 0.5;
                    let j = b * b * b / 3.0;
                    let s = b * SQRT_2;
                    let f = SQRT_2 * i;
                    (
                        x * y * z - 2.0 * (x + y) * i + 4.0 * j,
                        2.0 * (x + y) * (z - b + s) - 8.0 * f + (x - 2.0 * b) * (y - 2.0 * b),
                        x * y,
                    )
                };
                let (a0, l0, x0) = sect(0.0);
                let (a1, l1, x1) = sect(t);
                (a0 - a1, l0 + l1 + x0 - x1)
            }
        }
        "cyl" | "cone" | "rev" | "boss" => {
            let sect = |u: f64| -> (f64, f64, f64, f64) {
                let mut top = 30.0 - u * (2 - n) as f64;
                let bottom = if kind != "boss" { -30.0 } else { -10.0 - u };
                let b = if kind == "cone" { 1.0 / 6.0 } else { 0.0 };
                let g = 1.0_f64.hypot(b);
                let r = if kind == "cone" { 20.0 } else { 30.0 };
                let r0 = r + (30.0 - bottom) * b - u * g;
                let r1 = r + (30.0 - top) * b - u * g;
                let mut z = if n == 1 {
                    (c - u * bevel_param(a)).max(0.0)
                } else {
                    c + u * (1.0 / (a * 0.5).cos() - g)
                };
                let mut p = r1 - z;
                let mut seg = z / g;
                if kind == "rev" && p < 8.0 + u {
                    let clip = 8.0 + u - p;
                    top -= clip;
                    seg -= clip;
                    z -= clip;
                    p = 8.0 + u;
                }
                let r2 = r1 + seg * b;
                let mut v = PI * seg * (p * p + r2 * r2 + p * r2) / 3.0;
                let mut s = PI * (r2 + p) * 2.0 * z * (a * 0.5).sin();
                let l = top - seg - bottom;
                v += PI * l * (r0 * r0 + r0 * r2 + r2 * r2) / 3.0;
                s += PI * (r0 + r2) * l * g;
                let mut base = PI * r0 * r0;
                let mut cap = PI * p * p;
                if kind == "rev" {
                    let hole = 8.0 + u;
                    v -= PI * hole * hole * (top - bottom);
                    s += 2.0 * PI * hole * (top - bottom);
                    base -= PI * hole * hole;
                    cap -= PI * hole * hole;
                }
                if kind == "boss" {
                    if u > 0.0 {
                        v += PI * ((900.0 + 2.0 * u * u / 3.0) * u
                            - 30.0 * PI * u * u * 0.5
                            - (30.0 - u).powi(2) * u);
                        s += 2.0 * PI * u * (30.0 * PI * 0.5 - u)
                            - 2.0 * PI * (30.0 - u) * u
                            - PI * (900.0 - (30.0 - u).powi(2));
                    }
                    let side = 120.0 - 2.0 * u;
                    v += side * side * (20.0 - u);
                    s += side * side - base + 4.0 * side * (20.0 - u);
                    base = side * side;
                }
                (v, s, base, cap)
            };
            let (a0, l0, x0, y0) = sect(0.0);
            let (a1, l1, x1, y1) = sect(t);
            (a0 - a1, l0 + l1 + x0 - x1 + y0 + (3.0 - 2.0 * n as f64) * y1)
        }
        _ => unreachable!(),
    }
}

fn measure_min_wall(mesh: &Mesh, kind: &str, t: f64, c: f64, n: usize) -> f64 {
    let a = match kind {
        "wedge" => 1.5_f64.atan(),
        "cone" => PI * 0.5 + (1.0_f64 / 6.0).atan(),
        _ => PI * 0.5,
    };
    // Size along each face (`chamfersize1`): the bevel's leg is the Chamfer's Size at any angle.
    let leg = c;
    let (cs, sn) = ((a * 0.5).cos(), (a * 0.5).sin());
    let mut low = f64::INFINITY;
    for (_, tri) in mesh.face_triangles() {
        for p in tri {
            let (x, y, z) = (p[0], p[1], p[2]);
            let dist = match kind {
                "boss" | "cyl" | "cone" | "rev" => {
                    if kind == "boss" && y < -10.0001 {
                        let d = (60.0 - x.abs())
                            .min(60.0 - z.abs())
                            .min((30.0 - x.hypot(z)).max(0.0).hypot(-10.0 - y));
                        if d > 0.15 * t {
                            low = low.min(d);
                        }
                        continue;
                    }
                    let rad = x.hypot(z);
                    let r_ref = if kind == "cone" { 20.0 } else { 30.0 };
                    let u = r_ref - rad;
                    let v = 30.0 - y;
                    let mut a1 = if kind == "cone" {
                        (u + v / 6.0) / 1.0_f64.hypot(1.0 / 6.0)
                    } else {
                        u
                    };
                    if kind == "boss" && y < -10.0 + 2.0 * t && rad > 30.0 - 2.0 * t {
                        a1 = (rad - 30.0).min(0.0).hypot((y + 10.0).min(0.0));
                    }
                    let a2 = if n == 1 { v } else { 1e8 };
                    let gap = if kind == "cone" {
                        cs * (u - leg) + sn * v
                    } else {
                        (u + v - leg) / SQRT_2
                    };
                    let mut d = a1.min(a2).min(gap);
                    if kind == "rev" {
                        d = d.min(rad - 8.0);
                    }
                    d
                }
                "wedge" => {
                    let u = 40.0 - x;
                    let v = 30.0 + y;
                    let mut d = v
                        .min((1.5 * u - v) / 1.5_f64.hypot(1.0))
                        .min((1.5 * (40.0 + x) - v) / 1.5_f64.hypot(1.0))
                        .min(if n == 1 { 20.0 - z } else { 1e8 });
                    if x > 0.0 {
                        d = d.min(cs * (u - leg) + sn * v);
                    }
                    d
                }
                "top" => {
                    let u = (40.0 - x.abs()).min(20.0 - z.abs());
                    let v = 30.0 - y;
                    (40.0 - x.abs())
                        .min(v)
                        .min(20.0 + z)
                        .min(if n == 1 { 20.0 - z } else { 1e8 })
                        .min((u + v - leg) / SQRT_2)
                }
                "edge" | "oct" => {
                    let u = 40.0 - if kind == "oct" { x.abs() } else { x };
                    let v = 30.0 - if kind == "oct" { y.abs() } else { y };
                    (40.0 - x.abs())
                        .min(30.0 - y.abs())
                        .min(if n == 1 { 20.0 - z } else { 1e8 })
                        .min((u + v - leg) / SQRT_2)
                }
                _ => unreachable!(),
            };
            if dist > 0.15 * t {
                low = low.min(dist);
            }
        }
    }
    low
}

#[test]
fn generated_bevel_shell_table_holds_hand_figures_and_wall_thickness() {
    let kinds = ["boss", "cyl", "cone", "rev", "edge", "top", "wedge", "oct"];
    let walls = [0.5_f64, 1.0, 2.0, 5.0];
    let ratios = [0.58_f64, 0.59, 0.6, 0.7, 0.8, 1.0, 1.2];
    let openings = [1usize, 2];

    let mut exact_in_band = 0usize;
    let mut exact_total = 0usize;
    let mut exact_kinds = std::collections::BTreeSet::new();
    let mut failures = Vec::new();

    for &kind in &kinds {
        let mut eng = MeshEngine::new();
        for &t in &walls {
            for &r in &ratios {
                let c = t * r;
                for &n in &openings {
                    if matches!(kind, "boss" | "cyl" | "cone" | "rev") && t < 1.0 && n == 1 {
                        continue;
                    }
                    let solid = make_class_solid(kind, t, c, n);
                    eng.begin_batch();
                    let Ok(mesh) = eng.build(&solid) else {
                        continue;
                    };
                    if !mesh.exact {
                        continue;
                    }
                    exact_total += 1;
                    if r <= 1.0 {
                        exact_in_band += 1;
                        exact_kinds.insert(kind);
                    }
                    let (hand_v, hand_a) = hand_class(kind, t, c, n);
                    let sv = mesh.shown_volume(0.0);
                    let sa = mesh.shown_area(0.0);
                    let step_v = shown_step(sv.error);
                    let step_a = shown_step(sa.error);
                    if (sv.shown() - hand_v).abs() > step_v + 1e-9
                        || (sa.shown() - hand_a).abs() > step_a + 1e-9
                    {
                        failures.push(format!(
                            "{kind} t={t} r={r} n={n}: exact volume {}/{} vs hand {hand_v:.3}/{hand_a:.3}",
                            sv.shown(),
                            sa.shown()
                        ));
                    }
                    let wall = measure_min_wall(&mesh, kind, t, c, n);
                    if wall < t - 1e-4 {
                        failures.push(format!(
                            "{kind} t={t} r={r} n={n}: exact wall thin {wall:.6} < {t}"
                        ));
                    }
                }
            }
        }
    }

    assert!(failures.is_empty(), "failures:\n{}", failures.join("\n"));
    assert_eq!(
        exact_kinds.len(),
        kinds.len(),
        "expected every beveled kind to recover exact in the 0.58..=1.0 band, got {exact_kinds:?}"
    );
    assert!(
        exact_in_band >= 110,
        "expected >= 110 exact recovered bevel shells in 0.58..=1.0 band, got {exact_in_band} (total exact {exact_total})"
    );
}

#[test]
fn thin_kernel_shells_are_refused_and_never_published_as_exact() {
    // Rows where the kernel produces a single finite region with a thin corner wall
    // (the 21 rows K alone would leave exact and thin): the facade wall check must
    // refuse them with a measured wall sentence so none come out exact.
    let thin_rows = [
        ("boss", 1.0, 0.8, 1),
        ("cone", 0.5, 0.7, 1),
        ("cone", 1.0, 0.58, 1),
        ("cyl", 0.5, 0.8, 1),
        ("rev", 0.5, 0.8, 1),
    ];
    let mut eng = MeshEngine::new();
    for &(kind, t, r, n) in &thin_rows {
        let solid = make_class_solid(kind, t, t * r, n);
        eng.begin_batch();
        let mesh = eng
            .build(&solid)
            .unwrap_or_else(|e| panic!("{kind} t={t} r={r} n={n}: {e}"));
        // At Size along each face (`chamfersize1`) the bevel is not `main`'s, and a row whose
        // corner wall `main`'s rolling ball left thin can be whole: such a row may be exact,
        // and then its wall is measured at no thinner than asked. A row that is not exact is
        // refused with the measured wall's sentence.
        if mesh.exact {
            let wall = measure_min_wall(&mesh, kind, t, t * r, n);
            println!("{kind} t={t} r={r} n={n}: exact at Size, wall {wall:.6}, volume {}", mesh.volume);
            assert!(
                wall >= t - 1e-4,
                "{kind} t={t} r={r} n={n}: thin shell must not be published as exact (wall {wall:.6}, volume={})",
                mesh.volume
            );
            continue;
        }
        let reason = mesh.approximation_reason().unwrap_or("");
        assert!(
            reason.contains("thinner than"),
            "{kind} t={t} r={r} n={n}: expected measured wall refusal, got '{reason}'"
        );
    }
}
#[test] fn dd_sections(){
 for (k,t,c) in [("wedge",1.,1.2),("cone",1.,0.58),("cone",0.5,0.35)]{
  let s=make_class_solid(k,t,c,1);
  let m=MeshEngine::new().build_within(&s,std::time::Duration::from_secs(120)).unwrap();
  println!("SAMPLE {k} {t} {c} {} {:?} {:?} {} {:?} {:?}",m.exact,m.shown_volume(0.),m.shown_area(0.),measure_min_wall(&m,k,t,c,1),hand_class(k,t,c,1),m.approximation_reason());
 }
}
