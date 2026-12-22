//! Steps 5 & 6 probe (runs identically on both trial and main!).
use solid_engine::{
    rounded_within, shown_step, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Profile,
    Segment, Solid,
};
use solid_model::{
    Axis, CombineMode, Document, ItemId, PatternDirection, PatternKind, Shape, ShapeKind,
};
use std::f64::consts::PI;
use std::time::Duration;

fn placed(s: Solid, at: [f64; 3], rot: [f64; 3]) -> Solid {
    Solid::Placed { solid: Box::new(s), position: at, rotation: rot }
}

fn path_prof(pts: &[[f64; 2]]) -> Profile {
    Profile {
        outlines: vec![Outline::Path {
            start: pts[0],
            segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
        }],
    }
}

fn fmt_mesh(m: &Mesh, miss: f64) -> String {
    let v = m.shown_volume(miss);
    let a = m.shown_area(miss);
    let (c, e) = m.shown_centre(miss);
    format!(
        "exact={} Vraw={:.9} Ve={:.4e} Vs={} Vw={:.6} Araw={:.6} As={} Cs={} Cw=({:.4},{:.4},{:.4})",
        m.exact,
        v.value,
        v.error,
        shown_step(v.error),
        rounded_within(v.value, v.error),
        a.value,
        shown_step(a.error),
        shown_step(e),
        rounded_within(c[0], e),
        rounded_within(c[1], e),
        rounded_within(c[2], e),
    )
}

fn emit_both(tag: &str, solid: &Solid, miss: f64) {
    for (en, engine) in [
        ("new", MeshEngine::new as fn() -> MeshEngine),
        ("mesh", MeshEngine::mesh_only),
    ] {
        match engine().build_within(solid, Duration::from_secs(120)) {
            Ok(m) => println!("{tag} en={en} {}", fmt_mesh(&m, miss)),
            Err(e) => println!("{tag} en={en} REFUSED {}", e.message),
        }
    }
}

#[test]
fn step5_sweep_and_three_rows() {
    let g = 100.;
    let (x, y, h, c) = (40. * g, 30. * g, 20. * g, 20. * g);
    let l = Solid::Extrude {
        profile: path_prof(&[[-x, -y], [x, -y], [x, -y + c], [0., -y + c], [0., y], [-x, y]]),
        plane: Plane::Xy,
        height: 2. * h,
        both: true,
    };
    let lshell = Solid::Shell {
        solid: Box::new(l.clone()),
        thickness: 0.057,
        open: vec![FacePick { point: [-x / 2., 0., h], normal: [0., 0., 1.] }],
    };
    // Hand volumes:
    // cube(s) = s^3; slab(s) = s * 0.6s * 0.25s = 0.15 s^3; cyl(s) = pi * (s/2)^2 * s = pi/4 s^3
    // L8m: area = (8000*2000 + 4000*4000) = 32,000,000, height = 4000 -> V = 1.28e11
    // Lshell8m (open top +z, wall t=0.057):
    //   outer perimeter = 8000 + 2000 + 4000 + 4000 + 4000 + 6000 = 28000
    //   outer base area = 32e6; inner base area = (8000-2t)(2000-2t) + (4000-2t)(4000-2t) - no:
    //   inner L: [-4000+t, 4000-t] x [-3000+t, -1000-t] union [-4000+t, 0-t] x [-1000-t, 3000-t]
    //   = (8000-2t)(2000-2t) + (4000-2t)(4000) = 32e6 - 28000*t + 4*t^2
    //   V_cavity = inner_area * (4000 - t); V_shell = 32e6 * 4000 - V_cavity = 8207857.044724002
    let mut bodies: Vec<(String, Solid, f64)> = vec![];
    for s in [1000., 2000., 4000., 7000., 10000.] {
        bodies.push((format!("cube{s}"), Solid::Box { size: [s; 3] }, s * s * s));
        bodies.push((format!("slab{s}"), Solid::Box { size: [s, 0.6 * s, 0.25 * s] }, 0.15 * s * s * s));
        bodies.push((format!("cyl{s}"), Solid::Cylinder { radius: s / 2., top_radius: s / 2., height: s }, PI * 0.25 * s * s * s));
    }
    let t = 0.057_f64;
    let inner_a = (8000. - 2. * t) * (2000. - 2. * t) + (4000. - 2. * t) * 4000.;
    let lshell_v = 32e6 * 4000. - inner_a * (4000. - t);
    bodies.push(("Lshell8m".into(), lshell, lshell_v));
    bodies.push(("L8m".into(), l, 1.28e11));

    let places: [(&str, [f64; 3], [f64; 3]); 8] = [
        ("x100mm", [100., 0., 0.], [0.; 3]),
        ("x1m", [1000., 0., 0.], [0.; 3]),
        ("odd12m", [12345.678, -2345.6, 777.7], [0.; 3]),
        ("x50m", [5e4, 0., 0.], [0.; 3]),
        ("x100m", [1e5, 0., 0.], [0.; 3]),
        ("diag100m", [57735., -57735., 57735.], [0.; 3]),
        ("turn12m", [12345.678, -2345.6, 777.7], [0., 0., 30.]),
        ("turnonly", [0.; 3], [10., 20., 30.]),
    ];
    for (name, body, hand_v) in &bodies {
        emit_both(&format!("SWEEP {name} home hand={hand_v:.9}"), body, 0.);
        for (pn, at, turn) in places {
            emit_both(&format!("SWEEP {name} {pn} hand={hand_v:.9}"), &placed(body.clone(), at, turn), 0.);
        }
        for off in [50., 5e3, 5e4] {
            emit_both(
                &format!("SWEEP {name} mirror{off} hand={hand_v:.9}"),
                &Solid::Mirror { solid: Box::new(body.clone()), plane: Plane3::Yz, offset: off, keep: false },
                0.,
            );
        }
    }
    let placed_l = placed(
        Solid::Extrude {
            profile: path_prof(&[[-x, -y], [x, -y], [x, -y + c], [0., -y + c], [0., y], [-x, y]]),
            plane: Plane::Xy,
            height: 2. * h,
            both: true,
        },
        [12345.678, -2345.6, 777.7],
        [0.; 3],
    );
    let de_l = Solid::Shell {
        solid: Box::new(placed_l),
        thickness: 0.057,
        open: vec![FacePick { point: [-x / 2. + 12345.678, -2345.6, h + 777.7], normal: [0., 0., 1.] }],
    };
    emit_both(&format!("SWEEP DE-L shelled-where-placed hand={lshell_v:.9}"), &de_l, 0.);
}

fn my_ordinary_part(d: &mut Document, kind: &str) -> ItemId {
    let boxed = |d: &mut Document, s: [f64; 3], at: [f64; 3]| {
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: s[0], height: s[1], depth: s[2] });
        d.set_position(b, at);
        b
    };
    match kind {
        "Bracket_L" => {
            let sk = d.add_sketch(Plane::Xy);
            d.try_sketch_add(sk, Outline::Path {
                start: [-40., -30.],
                segments: vec![
                    Segment::Line { to: [40., -30.] },
                    Segment::Line { to: [40., -15.] },
                    Segment::Line { to: [-25., -15.] },
                    Segment::Line { to: [-25., 30.] },
                    Segment::Line { to: [-40., 30.] },
                ],
            }).unwrap();
            let ex = d.extrude(sk, 30.).unwrap();
            d.set_extrude(ex, 30., true);
            d.hole(ex, 10., None, FacePick { point: [20., -22.5, 15.], normal: [0., 0., 1.] }).unwrap()
        }
        "Flange" => {
            let base = d.add(ShapeKind::Cylinder);
            d.set_shape(base, Shape::Cylinder { radius: 30., height: 20. });
            d.set_position(base, [0., 0., 0.]);
            let boss = d.add(ShapeKind::Cylinder);
            d.set_shape(boss, Shape::Cylinder { radius: 15., height: 40. });
            d.set_position(boss, [0., 20., 0.]);
            d.combine(CombineMode::Union, &[base, boss]).unwrap()
        }
        "Right_Plate" => {
            let sk = d.add_sketch(Plane::Yz);
            d.try_sketch_add(sk, Outline::Rect { center: [0., 0.], size: [120., 80.] }).unwrap();
            let ex = d.extrude(sk, -25.).unwrap();
            ex
        }
        "Chamf_Block" => {
            let b = boxed(d, [90., 70., 45.], [0.; 3]);
            d.chamfer(b, 3., vec![[45., 35., 0.], [-45., 35., 0.]]).unwrap()
        }
        _ => {
            // Thin_Tray
            let b = boxed(d, [150., 100., 40.], [0.; 3]);
            d.shell_faces(b, 1.5, vec![FacePick { point: [0., 50., 0.], normal: [0., 1., 0.] }]).unwrap()
        }
    }
}

#[test]
fn step5_my_five_ordinary_parts() {
    for kind in ["Bracket_L", "Flange", "Right_Plate", "Chamf_Block", "Thin_Tray"] {
        for form in ["alone", "linear", "circular", "grid", "union", "cut", "mirror"] {
            let mut d = Document::new();
            let p = my_ordinary_part(&mut d, kind);
            let id = match form {
                "alone" => p,
                "linear" => d.pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 220., count: 3 }).unwrap(),
                "circular" => d.pattern(p, PatternKind::Circular { axis: Axis::Y, center: [300., 0., 0.], angle: 360., count: 4 }).unwrap(),
                "grid" => d.pattern(p, PatternKind::LinearGrid {
                    axis: Some(Axis::X), spacing: 220., count: 2,
                    second: PatternDirection { axis: Axis::Z, spacing: 220., count: 2 },
                }).unwrap(),
                "union" | "cut" => {
                    let b = d.add(ShapeKind::Box);
                    d.set_shape(b, Shape::Box { width: 25., height: 25., depth: 25. });
                    d.set_position(b, if form == "union" { [45., 0., 0.] } else { [0., 0., 0.] });
                    d.combine(if form == "union" { CombineMode::Union } else { CombineMode::Cut }, &[p, b]).unwrap()
                }
                _ => d.mirror(p, Plane3::Yz, 120., true).unwrap(),
            };
            let saved = Document::from_json(&d.to_json()).unwrap();
            let solid = saved.tagged_solid_of(id).unwrap();
            let miss = saved.sketch_miss(id);
            for dist in [0., 100., 1e4, 1e5] {
                let s = if dist == 0. {
                    solid.clone()
                } else {
                    placed(solid.clone(), [dist, -0.5 * dist, 0.25 * dist], [0.; 3])
                };
                emit_both(&format!("ORD5 {kind} {form} d={dist}"), &s, miss);
            }
        }
    }
}

#[test]
fn step6_platform_far_boolean_and_findings_baseline() {
    // 6A: Two extruded squares 0.05 mm apart at sketch limit 1e8, joined and cut
    let x1 = 99_999_910.0_f64; // [99999900, 99999920]
    let x2 = 99_999_930.05_f64; // [99999920.05, 99999940.05] -> 0.05 mm gap!
    for (mode_name, mode) in [("Union", CombineMode::Union), ("Cut", CombineMode::Cut)] {
        let mut d = Document::new();
        let s1 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s1, Outline::Rect { center: [x1, 0.], size: [20., 20.] }).unwrap();
        let e1 = d.extrude(s1, 20.).unwrap();
        let s2 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s2, Outline::Rect { center: [x2, 0.], size: [20., 20.] }).unwrap();
        let e2 = d.extrude(s2, 20.).unwrap();
        let res = d.combine(mode, &[e1, e2]).unwrap();
        let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(res).unwrap();
        emit_both(&format!("S6A_SKETCH_1E8_{mode_name}"), &solid, 0.);
    }

    // 6B: Stock spans origin [0..1e8] (box at 0 union boxA at 1e8 -> boolean_in_stock_frame sees origin=[0,0,0]!),
    //     then joined/cut with boxB 0.05 mm away at 1e8!
    for (mode_name, mode) in [("Union", CombineMode::Union), ("Cut", CombineMode::Cut)] {
        let mut d = Document::new();
        let b0 = d.add(ShapeKind::Box);
        d.set_shape(b0, Shape::Box { width: 20., height: 20., depth: 20. });
        d.set_position(b0, [0., 0., 10.]);
        let s1 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s1, Outline::Rect { center: [x1, 0.], size: [20., 20.] }).unwrap();
        let e1 = d.extrude(s1, 20.).unwrap();
        let stock = d.combine(CombineMode::Union, &[b0, e1]).unwrap();
        let s2 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s2, Outline::Rect { center: [x2, 0.], size: [20., 20.] }).unwrap();
        let e2 = d.extrude(s2, 20.).unwrap();
        let res = d.combine(mode, &[stock, e2]).unwrap();
        let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(res).unwrap();
        emit_both(&format!("S6B_SPAN_1E8_{mode_name}"), &solid, 0.);
    }

    // 6C: Pattern of boxA at 1e8 with spacing 20.05 (0.05 mm gap! Pattern does NOT use boolean_in_stock_frame!)
    {
        let mut d = Document::new();
        let s1 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s1, Outline::Rect { center: [x1, 0.], size: [20., 20.] }).unwrap();
        let e1 = d.extrude(s1, 20.).unwrap();
        let pat = d.pattern(e1, PatternKind::Linear { axis: Axis::X, spacing: 20.05, count: 2 }).unwrap();
        let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(pat).unwrap();
        emit_both("S6C_PAT_1E8_GAP005", &solid, 0.);
    }

    // 6D: Also check our saved Step 1 & 2 finding documents on this tree!
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/out";
    for name in [
        "f2_bool_exact_2.5e9.solid.unchecked",
        "loft3_frac_1e10.solid.unchecked",
        "sweep_tilted_5.5e12.solid.unchecked",
    ] {
        if let Ok(text) = std::fs::read_to_string(format!("{out_dir}/{name}")) {
            let d = Document::from_json(&text).unwrap();
            let id = d.items().last().unwrap().id;
            let solid = d.tagged_solid_of(id).unwrap();
            emit_both(&format!("FINDING_{name}"), &solid, d.sketch_miss(id));
        }
    }
}
