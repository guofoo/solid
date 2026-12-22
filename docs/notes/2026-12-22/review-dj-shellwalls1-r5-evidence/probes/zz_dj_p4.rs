//! Step 4 probe: Exact route's charge — our own exact bodies, mirror-through-origin, and worst-path stress tests.
use solid_engine::{
    BoolMode, FacePick, MeshEngine, Outline, PatternStep, Plane, Plane3, Profile, Segment, Solid,
};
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

fn my_bodies() -> Vec<(&'static str, Solid)> {
    let pent = path_prof(&[[-35., -20.], [28., -33.], [45., 8.], [11., 39.], [-31., 24.]]);
    let l_prof = path_prof(&[[-100., -120.], [100., -120.], [100., -40.], [0., -40.], [0., 120.], [-100., 120.]]);
    let l_ext = Solid::Extrude { profile: l_prof, plane: Plane::Xy, height: 120., both: true };
    let l_shell = Solid::Shell {
        solid: Box::new(l_ext),
        thickness: 0.1,
        open: vec![FacePick { point: [-50., 0., 60.], normal: [0., 0., 1.] }],
    };
    let tube_prof = Profile {
        outlines: vec![
            Outline::Circle { center: [0., 0.], radius: 40. },
            Outline::Circle { center: [0., 0.], radius: 39. },
        ],
    };
    let rev_prof = Profile { outlines: vec![Outline::Rect { center: [30., 0.], size: [20., 50.] }] };
    vec![
        ("thin_plate", Solid::Box { size: [200., 240., 0.5] }),
        ("skinny_rod", Solid::Box { size: [1., 1., 1000.] }),
        ("pent_prism", Solid::Extrude { profile: pent.clone(), plane: Plane::Xy, height: 55., both: true }),
        ("turned_pent", placed(Solid::Extrude { profile: pent, plane: Plane::Xy, height: 55., both: true }, [0.; 3], [23., 41., 59.])),
        ("chamf_box", Solid::Chamfer { solid: Box::new(Solid::Box { size: [100., 80., 60.] }), size: 2., edges: vec![[50., 40., 0.]] }),
        ("fillet_box", Solid::Fillet { solid: Box::new(Solid::Box { size: [80., 60., 40.] }), radius: 5., edges: vec![[40., 30., 0.]] }),
        ("l_shell", l_shell),
        ("cyl_tube", Solid::Extrude { profile: tube_prof, plane: Plane::Xy, height: 100., both: true }),
        ("frustum", Solid::Cylinder { radius: 45., top_radius: 15., height: 80. }),
        ("rev_ring", Solid::Revolve { profile: rev_prof, plane: Plane::Xy, angle: 360. }),
        ("drilled", Solid::Boolean {
            mode: BoolMode::Difference,
            a: Box::new(Solid::Box { size: [100., 80., 60.] }),
            tools: vec![Solid::Cylinder { radius: 10., top_radius: 10., height: 120. }],
        }),
    ]
}

#[test]
fn step4_exact_charge_measurement() {
    let build = |s: &Solid| MeshEngine::new().build_within(s, Duration::from_secs(120));
    let mut total_exact = 0usize;
    let mut max_share_total = 0.0_f64;
    let mut max_share_total_lbl = String::new();
    let mut max_share_move_above_noise = 0.0_f64;
    let mut max_share_move_lbl = String::new();
    let mut exceed_total = vec![];
    let mut exceed_charge = vec![];

    for (name, body) in my_bodies() {
        let Ok(home) = build(&body) else {
            println!("SKIP {name}: home refused");
            continue;
        };
        if !home.exact {
            println!("SKIP {name}: home not exact");
            continue;
        }
        let (v0, ve0) = (home.volume, home.shown_volume(0.).error);
        let (a0, ae0) = (home.area, home.shown_area(0.).error);
        println!("HOME {name}: V={v0:.9} Ve0={ve0:.3e} A={a0:.6} Ae0={ae0:.3e}");

        // Check mirror through the origin (moved_through = 0!)
        for plane in [Plane3::Yz, Plane3::Xz, Plane3::Xy] {
            let m_orig = Solid::Mirror { solid: Box::new(body.clone()), plane, offset: 0., keep: false };
            if let Ok(m) = build(&m_orig) {
                if m.exact {
                    total_exact += 1;
                    let ve = m.shown_volume(0.).error;
                    let ae = m.shown_area(0.).error;
                    let mv = (m.volume - v0).abs();
                    let ma = (m.area - a0).abs();
                    if mv > ve || ma > ae {
                        exceed_total.push(format!("MIRROR0 {name} {plane:?}: missV={mv:.3e} ve={ve:.3e} missA={ma:.3e} ae={ae:.3e}"));
                    }
                    if mv / ve > max_share_total {
                        max_share_total = mv / ve;
                        max_share_total_lbl = format!("MIRROR0 {name} {plane:?}");
                    }
                    if mv > 1e-12 * v0.abs() {
                        println!("MIRROR0 {name} {plane:?}: missV={mv:.3e} ve={ve:.3e} share={:.4} missA={ma:.3e} ae={ae:.3e}", mv / ve);
                    }
                }
            }
        }

        for r in [1e3_f64, 1e5, 1e7, 1e8, 1e9, 1e10] {
            let ang = 37_f64.to_radians();
            let (sa, ca) = ang.sin_cos();
            let cases: Vec<(&str, Solid)> = vec![
                ("place_x", placed(body.clone(), [r, 0., 0.], [0.; 3])),
                ("place_xyz", placed(body.clone(), [r * 1.13, -r * 0.77, r * 0.41], [0.; 3])),
                ("mirror_off", Solid::Mirror { solid: Box::new(body.clone()), plane: Plane3::Yz, offset: r / 2. + 0.37, keep: false }),
                ("place_m0_back", placed(
                    Solid::Mirror { solid: Box::new(placed(body.clone(), [r, 0., 0.], [0.; 3])), plane: Plane3::Yz, offset: 0., keep: false },
                    [r, 0., 0.], [0.; 3]
                )),
                ("turn_at", placed(body.clone(), [r, -0.5 * r, 0.3 * r], [19., 37., 53.])),
                ("out_turn_back", placed(
                    placed(placed(body.clone(), [r, 0., 0.], [0.; 3]), [0.; 3], [0., 0., 37.]),
                    [-r * ca, -r * sa, 0.], [0.; 3]
                )),
                ("out_back", placed(placed(body.clone(), [r, -0.7 * r, 0.4 * r], [0.; 3]), [-r, 0.7 * r, -0.4 * r], [0.; 3])),
                ("mirror_back", Solid::Mirror {
                    solid: Box::new(Solid::Mirror { solid: Box::new(body.clone()), plane: Plane3::Yz, offset: r / 2. + 0.13, keep: false }),
                    plane: Plane3::Yz, offset: r / 2. + 0.13, keep: false
                }),
            ];
            for (how, s) in cases {
                if let Ok(m) = build(&s) {
                    if !m.exact { continue; }
                    total_exact += 1;
                    let ve = m.shown_volume(0.).error;
                    let ae = m.shown_area(0.).error;
                    let charge_v = (ve - ve0).max(0.);
                    let charge_a = (ae - ae0).max(0.);
                    let mv = (m.volume - v0).abs();
                    let ma = (m.area - a0).abs();
                    let share_tot = mv / ve;
                    if share_tot > max_share_total {
                        max_share_total = share_tot;
                        max_share_total_lbl = format!("{name} {how} r={r:e}");
                    }
                    if charge_v > 0. && mv > ve0 {
                        let sh = mv / charge_v;
                        if sh > max_share_move_above_noise {
                            max_share_move_above_noise = sh;
                            max_share_move_lbl = format!("{name} {how} r={r:e} (mv={mv:.3e} cv={charge_v:.3e} ve0={ve0:.3e})");
                        }
                        if mv > charge_v + ve0 {
                            exceed_charge.push(format!("EXCEED {name} {how} r={r:e}: mv={mv:.3e} cv={charge_v:.3e} ve0={ve0:.3e} ve={ve:.3e} share={sh:.3}"));
                        }
                    }
                    if mv > ve || ma > ae {
                        exceed_total.push(format!("EXCEED_TOT {name} {how} r={r:e}: mv={mv:.3e} ve={ve:.3e} ma={ma:.3e} ae={ae:.3e} cv={charge_v:.3e} ca={charge_a:.3e}"));
                    }
                }
            }
        }
    }
    println!("SUMMARY exact_rows={total_exact} max_share_total={max_share_total:.4} ({max_share_total_lbl}) max_share_move_above_noise={max_share_move_above_noise:.4} ({max_share_move_lbl})");
    for e in &exceed_total { println!("!!! {e}"); }
    for e in &exceed_charge { println!("!!! {e}"); }
}

#[test]
fn step4_worst_path_recipes() {
    let build = |s: &Solid| MeshEngine::new().build_within(s, Duration::from_secs(120));

    // 4W1: Combine(Difference) of A (moved +p/-p along X) minus B (moved +p/-p along Y), then result moved +p/-p along Z!
    // Outer 200x240x120 minus inner 199.8x239.8x200 => 0.1 mm hollow tube!
    // Hand V = (200*240 - 199.8*239.8) * 120 = 10,555.2 mm3
    let hand_tube = (200. * 240. - 199.8 * 239.8) * 120.;
    for p in [1e5_f64, 1e7, 1e8, 1e9, 1e10] {
        let a = placed(placed(Solid::Box { size: [200., 240., 120.] }, [p, 0., 0.], [0.; 3]), [-p, 0., 0.], [0.; 3]);
        let b = placed(placed(Solid::Box { size: [199.8, 239.8, 200.] }, [0., p, 0.], [0.; 3]), [0., -p, 0.], [0.; 3]);
        let diff = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(a), tools: vec![b] };
        let both = placed(placed(diff, [0., 0., p], [0.; 3]), [0., 0., -p], [0.; 3]);
        match build(&both) {
            Ok(m) => {
                let ve = m.shown_volume(0.).error;
                let mv = (m.volume - hand_tube).abs();
                println!("4W1_DIFF_TOGETHER p={p:e} exact={} mv={mv:.3e} ve={ve:.3e} share={:.4}", m.exact, mv / ve);
            }
            Err(e) => println!("4W1_DIFF_TOGETHER p={p:e} REF: {}", e.message),
        }
    }

    // 4W2: Pattern of a Pattern (linear x linear, linear x circular, linear +p then linear -p)
    let box_v = 200. * 240. * 120.;
    for p in [1e5_f64, 1e7, 1e8, 1e9] {
        let b = Solid::Box { size: [200., 240., 120.] };
        let p1 = Solid::Pattern { solid: Box::new(b.clone()), step: PatternStep::Linear([p, 0., 0.]), count: 2 };
        let p2 = Solid::Pattern { solid: Box::new(p1.clone()), step: PatternStep::Linear([0., p, 0.]), count: 2 };
        if let Ok(m) = build(&p2) {
            let ve = m.shown_volume(0.).error;
            let mv = (m.volume - 4. * box_v).abs();
            println!("4W2_PAT_OF_PAT_XY p={p:e} exact={} mv={mv:.3e} ve={ve:.3e} share={:.4}", m.exact, mv / ve);
        }
        // Circular of Linear:
        let p3 = Solid::Pattern {
            solid: Box::new(p1),
            step: PatternStep::Circular { degrees: [0., 0., 37.], center: [0., 0., 0.] },
            count: 2,
        };
        if let Ok(m) = build(&p3) {
            let ve = m.shown_volume(0.).error;
            let mv = (m.volume - 4. * box_v).abs();
            println!("4W2_PAT_CIRC_OF_LIN p={p:e} exact={} mv={mv:.3e} ve={ve:.3e} share={:.4}", m.exact, mv / ve);
        }
    }

    // 4W3: Combine(Union, far_cube, home_body) -> Combine(Difference, union, far_eraser) for plain Box, thin_plate, Cylinder, Shell!
    for (bname, bsolid, bhand) in [
        ("box", Solid::Box { size: [200., 240., 120.] }, 5760000.),
        ("thin_plate", Solid::Box { size: [200., 240., 0.5] }, 24000.),
        ("cyl", Solid::Cylinder { radius: 30., top_radius: 30., height: 90. }, std::f64::consts::PI * 900. * 90.),
    ] {
        for p in [1e8_f64, 1e9, 2e9, 2.5e9, 1e10] {
            let cube = placed(Solid::Box { size: [0.2; 3] }, [p; 3], [0.; 3]);
            let u = Solid::Boolean { mode: BoolMode::Union, a: Box::new(cube), tools: vec![bsolid.clone()] };
            let er = placed(Solid::Box { size: [(20. + 8e-9 * p).max(20.); 3] }, [p; 3], [0.; 3]);
            let cut = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(u), tools: vec![er] };
            match build(&cut) {
                Ok(m) => {
                    let ve = m.shown_volume(0.).error;
                    let mv = (m.volume - bhand).abs();
                    println!("4W3_FAR_CUTAWAY {bname} p={p:e} exact={} mv={mv:.3e} ve={ve:.3e} share={:.4}", m.exact, mv / ve);
                }
                Err(e) => println!("4W3_FAR_CUTAWAY {bname} p={p:e} REF: {}", e.message),
            }
        }
    }
}
