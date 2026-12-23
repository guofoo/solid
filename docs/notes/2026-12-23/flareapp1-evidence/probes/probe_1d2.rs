use solid_engine::{
    BoolMode, FacePick, MeshEngine, Outline, Plane, Profile, Segment, Solid,
};
use std::time::Duration;

const FINAL: Duration = Duration::from_secs(120);

fn test_pair(name: &str, stock: Solid, pick: [f64; 3], fillet_r: f64, chamfer_s: f64) {
    let sm = match MeshEngine::new().build_within(&stock, FINAL) {
        Ok(m) => m,
        Err(e) => {
            println!("1d2 | {name:30} | STOCK_ERR: {}", e.message);
            return;
        }
    };
    let edge_idx = sm.edge_at(pick);
    let run_edges = edge_idx.map(|e| sm.tangent_run(&[e as usize])).unwrap_or_default();
    let run_len: f64 = run_edges.iter().map(|&e| sm.edge_info[e].length).sum();
    let pick_len = edge_idx.map(|e| sm.edge_info[e as usize].length).unwrap_or(-1.);
    println!(
        "1d2 | {name:30} | stock_exact={} | pick_len={pick_len:.3} | pre_run=({} edges, {run_len:.3} mm)",
        sm.exact,
        run_edges.len()
    );
    for (tool, size, round) in [("Fillet", fillet_r, true), ("Chamfer", chamfer_s, false)] {
        let finish = if round {
            Solid::Fillet { solid: stock.clone().into(), radius: size, edges: vec![pick] }
        } else {
            Solid::Chamfer { solid: stock.clone().into(), size, edges: vec![pick] }
        };
        match MeshEngine::new().build_within(&finish, FINAL) {
            Ok(m) => {
                let status = if m.exact { "EXACT" } else { "TRIANGLES" };
                let sv = m.shown_volume(0.);
                println!(
                    "      {tool:7}({size}) -> {status:9} | runs={:?} | V={:.3} (±{:.3}) | reason={:?}",
                    m.finish_runs, sv.value, sv.error, m.approximation_reason()
                );
            }
            Err(e) => {
                println!("      {tool:7}({size}) -> REFUSED   | msg={:?}", e.message);
            }
        }
    }
}

#[test]
fn probe_1d2_candidates() {
    // 1. Short flared edge (0.4 mm) + tangent R5 arc on right (3-edge tangent run, true corners)
    // (-0.2,0) -> (0.2,0) -> R5 arc to (5.2,5) -> (5.2,20) -> (-10.2,20) -> (-10.2,10) -> (-0.2,0)
    let flared_r5 = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [-0.2, 0.],
                segments: vec![
                    Segment::Line { to: [0.2, 0.] },
                    Segment::Arc {
                        through: [0.2 + 5. * (0.5f64).sqrt(), 5. - 5. * (0.5f64).sqrt()],
                        to: [5.2, 5.],
                    },
                    Segment::Line { to: [5.2, 20.] },
                    Segment::Line { to: [-10.2, 20.] },
                    Segment::Line { to: [-10.2, 10.] },
                    Segment::Line { to: [-0.2, 0.] },
                ],
            }],
        },
        plane: Plane::Xy,
        height: 10.,
        both: false,
    };
    test_pair("1_flared0.4_arcR5", flared_r5, [0., 0., 10.], 2.0, 1.0);

    // 2. Short flared edge (0.4 mm) + tangent R8 arc on right, height 10
    let flared_r8 = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [-0.2, 0.],
                segments: vec![
                    Segment::Line { to: [0.2, 0.] },
                    Segment::Arc {
                        through: [0.2 + 8. * (0.5f64).sqrt(), 8. - 8. * (0.5f64).sqrt()],
                        to: [8.2, 8.],
                    },
                    Segment::Line { to: [8.2, 25.] },
                    Segment::Line { to: [-10.2, 25.] },
                    Segment::Line { to: [-10.2, 10.] },
                    Segment::Line { to: [-0.2, 0.] },
                ],
            }],
        },
        plane: Plane::Xy,
        height: 10.,
        both: false,
    };
    test_pair("2_flared0.4_arcR8", flared_r8, [0., 0., 10.], 2.0, 1.0);

    // 3. Flared edge (0.4 mm) on BOTH ends? No, 1 edge. What about R8 arc + 0.4 mm straight + R8 arc?
    // Wait: flared 60 deg on left, R8 arc on right, length 0.5 mm
    let flared60_r8 = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [-0.25, 0.],
                segments: vec![
                    Segment::Line { to: [0.25, 0.] },
                    Segment::Arc {
                        through: [0.25 + 8. * (0.5f64).sqrt(), 8. - 8. * (0.5f64).sqrt()],
                        to: [8.25, 8.],
                    },
                    Segment::Line { to: [8.25, 25.] },
                    Segment::Line { to: [-17.57, 25.] },
                    Segment::Line { to: [-17.57, 10.] },
                    Segment::Line { to: [-0.25, 0.] },
                ],
            }],
        },
        plane: Plane::Xy,
        height: 10.,
        both: false,
    };
    test_pair("3_flared60_0.5_arcR8", flared60_r8, [0., 0., 10.], 2.0, 1.0);

    // 4. Rounded corner box (vertical Fillet R8) with top cut at 15 deg tilt (varying dihedral angle along arc!)
    let box_r8 = Solid::Fillet {
        solid: Solid::Box { size: [40., 20., 40.] }.into(),
        radius: 8.0,
        edges: vec![[20., 0., 20.]],
    };
    let tilted_cut = Solid::Boolean {
        mode: BoolMode::Difference,
        a: box_r8.into(),
        tools: vec![Solid::Placed {
            solid: Solid::Box { size: [100., 20., 100.] }.into(),
            position: [0., 15., 0.],
            rotation: [15., 0., 0.],
        }],
    };
    // Find front-top edge on tilted_cut: at x=0, z=20, plane passes through (0,15,0) with bottom face at y_local=-10
    // In rotated coords, y = 15 - 10*cos(15) + z*tan(15) ... wait rotation X by +15 deg: y' = y*cos - z*sin, z' = y*sin + z*cos
    // Bottom face of cutter is y_local = -10 => y_w = 15 + (-10)*cos(15) - z_local*sin(15), z_w = (-10)*sin(15) + z_local*cos(15)
    // At z_w = 20: z_local = (20 + 10*sin(15))/cos(15), y_w = 15 - 10/cos(15) - 20*tan(15)
    let r15 = 15f64.to_radians();
    let y_front = 15. - 10. / r15.cos() - 20. * r15.tan();
    test_pair("4_tilted_top_vR8", tilted_cut, [0., y_front, 20.], 2.0, 1.0);

    // 5. Slot (R8) with top cut by large horizontal cylinder (curved top face meeting curved+flat side!)
    let slot_r8 = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [-20., -8.],
                segments: vec![
                    Segment::Line { to: [20., -8.] },
                    Segment::Arc { through: [28., 0.], to: [20., 8.] },
                    Segment::Line { to: [-20., 8.] },
                    Segment::Arc { through: [-28., 0.], to: [-20., -8.] },
                ],
            }],
        },
        plane: Plane::Xz,
        height: 20.,
        both: false,
    };
    let slot_cyl_top = Solid::Boolean {
        mode: BoolMode::Difference,
        a: slot_r8.clone().into(),
        tools: vec![Solid::Placed {
            solid: Solid::Cylinder { radius: 40., top_radius: 40., height: 100. }.into(),
            position: [0., 52., 0.],
            rotation: [0., 0., 90.],
        }],
    };
    // Cylinder along X, center (0, 52, 0), r=40: at z=8, y = 52 - sqrt(1600 - 64) = 52 - 39.1918 = 12.8082
    let y_slot = 52. - (1600f64 - 64.).sqrt();
    test_pair("5_slotR8_cyl_top", slot_cyl_top, [0., y_slot, 8.], 2.0, 1.0);

    // 6. Box with R8 vertical fillet + horizontal cylinder cut on top (3-edge tangent run on curved top!)
    let box_r8_cyl = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Solid::Fillet {
            solid: Solid::Box { size: [40., 20., 40.] }.into(),
            radius: 8.0,
            edges: vec![[20., 0., 20.]],
        }
        .into(),
        tools: vec![Solid::Placed {
            solid: Solid::Cylinder { radius: 50., top_radius: 50., height: 100. }.into(),
            position: [0., 56., 0.],
            rotation: [0., 0., 90.],
        }],
    };
    let y_brc = 56. - (2500f64 - 400.).sqrt();
    test_pair("6_boxR8_cyl_top", box_r8_cyl, [0., y_brc, 20.], 2.0, 1.0);

    // 7. Four-point trapezoid (1 edge, true corners) with Fillet 2 and Chamfer 1 (size 1 vs 2)
    let trap_thin = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [-0.2, 0.],
                segments: vec![
                    Segment::Line { to: [0.2, 0.] },
                    Segment::Line { to: [10.2, 10.] },
                    Segment::Line { to: [-10.2, 10.] },
                    Segment::Line { to: [-0.2, 0.] },
                ],
            }],
        },
        plane: Plane::Xy,
        height: 4.,
        both: false,
    };
    test_pair("7_trap0.4_h4", trap_thin, [0., 0., 4.], 2.0, 1.0);

    // 8. Flared plate with Hole (like N-711) but short edge 0.4 mm, h=12
    let flared_hole = Solid::Hole {
        solid: Solid::Extrude {
            profile: Profile {
                outlines: vec![Outline::Path {
                    start: [-0.2, 0.],
                    segments: vec![
                        Segment::Line { to: [0.2, 0.] },
                        Segment::Line { to: [10.2, 10.] },
                        Segment::Line { to: [10.2, 30.] },
                        Segment::Line { to: [-10.2, 30.] },
                        Segment::Line { to: [-10.2, 10.] },
                        Segment::Line { to: [-0.2, 0.] },
                    ],
                }],
            },
            plane: Plane::Xy,
            height: 12.,
            both: false,
        }
        .into(),
        shape: Default::default(),
        diameter: 4.,
        depth: None,
        at: FacePick { point: [0., 20., 12.], normal: [0., 0., 1.] },
    };
    test_pair("8_flared0.4_hole", flared_hole, [0., 0., 12.], 2.0, 1.0);

    // 9. Rounded plate (R8) with a vertical step/boss whose side is flush with a straight edge?
    // Or: Rounded plate (R8) with a Hole cutting right near the tangent arc?
    let slot_r8_hole = Solid::Hole {
        solid: slot_r8.clone().into(),
        shape: Default::default(),
        diameter: 6.,
        depth: None,
        at: FacePick { point: [21., 20., 0.], normal: [0., 1., 0.] },
    };
    test_pair("9_slotR8_hole_at21", slot_r8_hole, [0., 20., 8.], 2.0, 1.0);

    // 10. Extruded rounded-L with R1.5 inner arc + R8 outer arc, height 10, F2 / C1
    let r_l = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [0., 0.],
                segments: vec![
                    Segment::Line { to: [30., 0.] },
                    Segment::Line { to: [30., 10.] },
                    Segment::Line { to: [11.5, 10.] },
                    Segment::Arc {
                        through: [11.5 - 1.5 * (0.5f64).sqrt(), 11.5 - 1.5 * (0.5f64).sqrt()],
                        to: [10., 11.5],
                    },
                    Segment::Line { to: [10., 30.] },
                    Segment::Line { to: [0., 30.] },
                    Segment::Line { to: [0., 0.] },
                ],
            }],
        },
        plane: Plane::Xy,
        height: 10.,
        both: false,
    };
    test_pair("10_L_innerR1.5", r_l, [20., 10., 10.], 2.0, 1.0);

    // 11. Box with R1.5 vertical fillet on front-right edge -> 3-edge tangent run, F2 / C1
    let box_v15 = Solid::Fillet {
        solid: Solid::Box { size: [40., 10., 40.] }.into(),
        radius: 1.5,
        edges: vec![[20., 0., 20.]],
    };
    test_pair("11_box_vR1.5", box_v15, [0., 5., 20.], 2.0, 1.0);

    // 12. Cylinder r=20 cut flat at x=-10 (true corners, 1 edge) with F2 / C1 / F4 / C4
    let cyl_flat = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Solid::Cylinder { radius: 20., top_radius: 20., height: 40. }.into(),
        tools: vec![Solid::Placed {
            solid: Solid::Box { size: [40., 60., 60.] }.into(),
            position: [10., 0., 0.],
            rotation: [0.; 3],
        }],
    };
    test_pair("12_cyl_flat_x-10", cyl_flat, [-10., 0., (400f64 - 100.).sqrt()], 2.0, 1.0);
}
