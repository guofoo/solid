#[path = "support/display.rs"]
mod display;
#[path = "support/child.rs"]
mod child;
use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

/// A build waits for its answer up to the gate's hang seconds (decision N-078), never a
/// deadline of its own.
fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

fn block() -> Solid {
    Solid::Box {
        size: [20., 12., 16.],
    }
}
fn cylinder() -> Solid {
    Solid::Cylinder {
        radius: 3.,
        top_radius: 3.,
        height: 20.,
    }
}
fn placed(solid: Solid, position: P3) -> Solid {
    Solid::Placed {
        solid: Box::new(solid),
        position,
        rotation: [0.; 3],
    }
}
fn profile(outline: Outline) -> Profile {
    Profile {
        outlines: vec![outline],
    }
}

#[test]
fn the_ten_trial_bodies_have_the_measures_of_their_analytic_surfaces() {
    let edge = vec![[0., 6., 8.]];
    let corner = 1. - PI / 4.;
    let core_area = 2. * (18. * 10. + 18. * 14. + 10. * 14.);
    let ring = profile(Outline::Rect {
        center: [3.5, 3.],
        size: [3., 6.],
    });
    let l = profile(Outline::Path {
        start: [0., 0.],
        segments: [[8., 0.], [8., 3.], [3., 3.], [3., 7.], [0., 7.]]
            .map(|to| Segment::Line { to })
            .to_vec(),
    });
    let cases = [
        (block(), 3840., 1504.),
        (cylinder(), 180. * PI, 138. * PI),
        (
            Solid::Boolean {
                mode: BoolMode::Difference,
                a: block().into(),
                tools: vec![cylinder()],
            },
            3840. - 108. * PI,
            1504. + 54. * PI,
        ),
        (
            Solid::Boolean {
                mode: BoolMode::Union,
                a: block().into(),
                tools: vec![placed(block(), [10., 0., 0.])],
            },
            5760.,
            2064.,
        ),
        (
            Solid::Extrude {
                profile: l,
                plane: Plane::Xz,
                height: 5.,
                both: false,
            },
            180.,
            222.,
        ),
        (
            Solid::Revolve {
                profile: ring,
                plane: Plane::Xy,
                angle: 360.,
            },
            126. * PI,
            126. * PI,
        ),
        (
            Solid::Fillet {
                solid: block().into(),
                radius: 1.,
                edges: edge.clone(),
            },
            3840. - 20. * corner,
            1504. + 20. * (PI / 2. - 2.) - 2. * corner,
        ),
        (
            Solid::Fillet {
                solid: block().into(),
                radius: 1.,
                edges: vec![],
            },
            2520. + core_area + 42. * PI + 4. * PI / 3.,
            core_area + 84. * PI + 4. * PI,
        ),
        (
            Solid::Chamfer {
                solid: block().into(),
                size: 1.,
                edges: edge,
            },
            3830.,
            1504. + 20. * (2_f64.sqrt() - 2.) - 1.,
        ),
        (
            Solid::Shell {
                solid: block().into(),
                thickness: 1.,
                open: vec![FacePick {
                    point: [0., 6., 0.],
                    normal: [0., 1., 0.],
                }],
            },
            1068.,
            2208.,
        ),
    ];
    let mut engine = MeshEngine::new();
    for (solid, v, a) in cases {
        let mesh = engine.build_within(&solid, hang()).unwrap();
        assert!(mesh.exact, "{solid:?} used fallback");
        assert!(
            (mesh.volume - v).abs() < v * 1e-6 && (mesh.area - a).abs() < a * 1e-6,
            "{solid:?} gave volume {} and area {}, expected {v} and {a}",
            mesh.volume,
            mesh.area
        );
    }
}

#[test]
fn a_hole_crossing_the_plate_edge_removes_only_the_material_inside_the_plate() {
    let mut engine = MeshEngine::new();
    for (x, remaining) in [
        (5., 100. - 2. * PI),
        (4., 100. - 4. * PI + (4. * PI / 3. - 3_f64.sqrt())),
    ] {
        let p = Profile {
            outlines: vec![
                Outline::Rect {
                    center: [0.; 2],
                    size: [10.; 2],
                },
                Outline::Circle {
                    center: [x, 0.],
                    radius: 2.,
                },
            ],
        };
        let solid = Solid::Extrude {
            profile: p,
            plane: Plane::Xy,
            height: 3.,
            both: false,
        };
        let mesh = engine.build(&solid).unwrap();
        assert!(
            mesh.exact && (mesh.volume - 3. * remaining).abs() < 1e-4,
            "{x}: {}, exact {}",
            mesh.volume,
            mesh.exact
        );
        assert!(MeshEngine::mesh_only().build(&solid).is_err());
    }
}

#[test]
fn cylinder_picks_belong_to_two_rims_two_caps_and_one_wall() {
    let mesh = MeshEngine::new().build_within(&cylinder(), hang()).unwrap();
    assert!(mesh.exact);
    assert_eq!(mesh.face_info.len(), 3);
    assert_eq!(
        mesh.face_info.iter().filter(|f| f.normal.is_none()).count(),
        1
    );
    assert_eq!(mesh.edge_info.len(), 2);
    assert_eq!(mesh.face_of.len(), mesh.indices.len() / 3);
    assert_eq!(mesh.edge_of.len(), mesh.edges.len());
    for edge in &mesh.edge_info {
        assert!(edge.closed && (edge.length - 6. * PI).abs() < 1e-5);
    }
    let rounded = MeshEngine::new()
        .build_within(
            &Solid::Fillet {
                solid: block().into(),
                radius: 1.,
                edges: vec![],
            },
            hang(),
        )
        .unwrap();
    assert!(rounded.exact && rounded.edge_info.is_empty());
    assert_eq!(rounded.face_info.len(), 26);
}

#[test]
fn intersecting_drilling_reflecting_and_repeating_keep_their_measures_and_frames() {
    let axis = [[12., 10.], [12., 18.]];
    let cases = [
        (
            Solid::Boolean {
                mode: BoolMode::Intersection,
                a: block().into(),
                tools: vec![placed(block(), [10., 0., 0.])],
            },
            1920.,
            [5., 0., 0.],
        ),
        (
            Solid::Hole {
                shape: Default::default(),
                solid: block().into(),
                diameter: 6.,
                depth: None,
                at: FacePick {
                    point: [0., 6., 0.],
                    normal: [0., 1., 0.],
                },
            },
            3840. - 108. * PI,
            [0.; 3],
        ),
        (
            Solid::Mirror {
                solid: block().into(),
                plane: Plane3::Yz,
                offset: 20.,
                keep: false,
            },
            3840.,
            [40., 0., 0.],
        ),
        (
            Solid::Pattern {
                solid: block().into(),
                step: PatternStep::Linear([25., 0., 0.]),
                count: 3,
            },
            11520.,
            [25., 0., 0.],
        ),
        (
            Solid::RevolveAbout {
                profile: profile(Outline::Rect {
                    center: [15.5, 13.],
                    size: [3., 6.],
                }),
                plane: Plane::Xy,
                axis,
                angle: 360.,
            },
            126. * PI,
            [12., 13., 0.],
        ),
        (
            Solid::Cylinder {
                radius: 4.,
                top_radius: 2.,
                height: 6.,
            },
            56. * PI,
            [0., -9. / 14., 0.],
        ),
    ];
    for (solid, volume, centre) in cases {
        let mesh = MeshEngine::new().build(&solid).unwrap();
        assert!(
            mesh.exact && (mesh.volume - volume).abs() < volume * 1e-6,
            "{solid:?}: {}, exact {}",
            mesh.volume,
            mesh.exact
        );
        for i in 0..3 {
            assert!(
                (mesh.centre[i] - centre[i]).abs() < 1e-5,
                "{solid:?}: {:?}",
                mesh.centre
            );
        }
    }
}

#[test]
fn an_unsupported_input_rebuilds_the_whole_combination_on_the_mesh_backend() {
    let solid = Solid::Boolean {
        mode: BoolMode::Union,
        a: block().into(),
        tools: vec![placed(
            Solid::Torus {
                radius: 5.,
                tube: 1.,
            },
            [25., 0., 0.],
        )],
    };
    let fallback = MeshEngine::new().build(&solid).unwrap();
    let mesh = MeshEngine::mesh_only().build(&solid).unwrap();
    assert!(!fallback.exact && fallback.volume == mesh.volume);
    assert_eq!(fallback.indices, mesh.indices);
}

#[test]
fn the_environment_switch_returns_the_original_faceted_cylinder() {
    const NAME: &str = "the_environment_switch_returns_the_original_faceted_cylinder";
    if std::env::var_os("SOLID_ENGINE").is_some_and(|s| s == "mesh") {
        let m = MeshEngine::new().build(&cylinder()).unwrap();
        let expected = 36. * (2. * PI / 72.).sin() * 9. * 20.;
        assert!(!m.exact && (m.volume - expected).abs() < 1e-8);
        return;
    }
    child::run_test_in_child(NAME, std::process::Command::new(std::env::current_exe().unwrap()).env("SOLID_ENGINE", "mesh"));
}

#[test]
fn the_stored_top_front_pick_still_finishes_the_same_edge_after_widening_the_box() {
    for width in [20., 24.] {
        let solid = Solid::Fillet {
            solid: Solid::Box {
                size: [width, 12., 16.],
            }
            .into(),
            radius: 1.,
            edges: vec![[0., 6., 8.]],
        };
        let mesh = MeshEngine::new().build(&solid).unwrap();
        assert!(mesh.exact && (mesh.volume - width * (12. * 16. - 1. + PI / 4.)).abs() < 1e-5);
        assert_eq!(
            mesh.face_info.iter().filter(|f| f.normal.is_none()).count(),
            1
        );
    }
}

#[test]
fn widening_a_box_changes_the_origin_key_but_preserves_each_primitive_face_role() {
    use makepad_csg_graph::{
        self as g,
        edges::{Face, FaceName, Role},
        BrepEngine,
    };
    let kernel = makepad_csg_brep_model::engine::Engine::default();
    let mut graph = g::Graph::new();
    let mut previous = None;
    for width in [20., 24.] {
        let root = graph
            .push(g::Op::Brep {
                op: g::BrepOp::Box {
                    size: [width, 12., 16.],
                },
                inputs: vec![],
            })
            .unwrap();
        let key = graph.node(root).key;
        let (edges, faces) = kernel.entities(g::eval::brep_steps(&graph, root)).unwrap();
        let name = |origin, face| FaceName {
            origin,
            role: Role::Named(face),
        };
        let named = |role| {
            faces
                .iter()
                .find(|f| f.names.contains(&name(key, role)))
                .unwrap()
        };
        let top = named(Face::Top);
        assert!(top.normal.unwrap()[1] > 0.999999);
        let front = named(Face::Front);
        let edge = edges
            .iter()
            .find(|e| e.faces.contains(&top.id) && e.faces.contains(&front.id))
            .unwrap();
        assert!((edge.size - width).abs() < 1e-7);
        if let Some(old) = previous {
            assert_ne!(old, key);
            assert!(!faces
                .iter()
                .any(|f| f.names.contains(&name(old, Face::Top))));
        }
        previous = Some(key);
    }
}

#[test]
fn sweeping_a_normal_line_or_lofting_parallel_copies_preserves_the_exact_section() {
    let section = ProfileSection {
        frame: SketchFrame {
            plane: Plane::Yz,
            position: [11., 0., 0.],
            rotation: [0.; 3],
        },
        profile: profile(Outline::Circle {
            center: [0., 2.],
            radius: 3.,
        }),
    };
    let mut end = section.clone();
    end.frame.position[0] = 31.;
    let rail = SweepPath {
        frame: SketchFrame {
            plane: Plane::Xy,
            position: [11., 5., 0.],
            rotation: [0.; 3],
        },
        start: [0.; 2],
        segments: vec![Segment::Line { to: [20., 0.] }],
        closed: false,
    };
    for solid in [
        Solid::Loft {
            sections: vec![section.clone(), end],
        },
        Solid::Sweep {
            profile: Box::new(section),
            path: Box::new(rail),
        },
    ] {
        let m = MeshEngine::new().build(&solid).unwrap();
        assert!(
            m.exact && (m.volume - 180. * PI).abs() < 1e-5,
            "{solid:?} gave {}",
            m.volume
        );
        for (c, expected) in m.centre.iter().zip([21., 2., 0.]) {
            assert!((c - expected).abs() < 1e-5);
        }
    }
}

#[test]
fn a_superseded_rounding_returns_control_and_the_next_body_builds() {
    use std::cell::Cell;
    let solid = Solid::Fillet {
        solid: block().into(),
        edges: vec![],
        radius: 1.,
    };
    for _ in 0..8 {
        let mut engine = MeshEngine::new();
        let checks = Cell::new(0);
        let result = engine.build_cancellable(&solid, &|| {
            checks.set(checks.get() + 1);
            checks.get() >= 3
        });
        assert_eq!(
            result.err().map(|e| e.message).as_deref(),
            Some("Build cancelled.")
        );
        assert!(engine.build(&block()).unwrap().exact);
    }
}

#[test]
fn extruding_nested_outlines_subtracts_the_hole_and_puts_its_island_back() {
    let section = Profile {
        outlines: vec![
            Outline::Circle {
                center: [0.; 2],
                radius: 3.,
            },
            Outline::Rect {
                center: [0.; 2],
                size: [20.; 2],
            },
            Outline::Circle {
                center: [0.; 2],
                radius: 1.,
            },
        ],
    };
    let solid = Solid::Extrude {
        profile: section,
        plane: Plane::Xz,
        height: 5.,
        both: false,
    };
    let mesh = MeshEngine::new().build(&solid).unwrap();
    assert!(mesh.exact && (mesh.volume - (400. - 8. * PI) * 5.).abs() < 1e-4);
}

#[test]
fn a_ball_pointed_cone_and_nearly_horn_torus_keep_their_true_faces_and_outward_normals() {
    for (solid, volume, faces, rims) in [
        (Solid::Sphere { radius: 3. }, 36. * PI, 1, 0),
        (
            Solid::Cylinder {
                radius: 3.,
                top_radius: 0.,
                height: 6.,
            },
            18. * PI,
            2,
            1,
        ),
        (
            Solid::Torus {
                radius: 5.,
                tube: 4.99,
            },
            10. * PI * PI * 4.99 * 4.99,
            1,
            0,
        ),
    ] {
        let mesh = MeshEngine::new()
            .build_within(&placed(solid, [2., 3., 4.]), hang())
            .unwrap();
        assert!(mesh.exact && (mesh.volume - volume).abs() < 1e-5 * volume);
        assert_eq!((mesh.face_info.len(), mesh.edge_info.len()), (faces, rims));
        for tri in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| mesh.positions[i as usize]);
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let cross = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            for &i in tri {
                assert!(
                    cross
                        .iter()
                        .zip(mesh.normals[i as usize])
                        .map(|(a, b)| a * b)
                        .sum::<f32>()
                        > 0.
                );
            }
        }
    }
}

#[test]
fn drafting_a_circle_gives_the_frustum_between_the_two_exact_radii() {
    let h: f64 = 20.;
    let r: f64 = 10.;
    let t = r - h * 5_f64.to_radians().tan();
    for plane in [Plane::Xy, Plane::Xz, Plane::Yz] {
        for height in [h, -h] {
            for both in [true, false] {
                let m = MeshEngine::new()
                    .build(&Solid::DraftedExtrude {
                        profile: profile(Outline::Circle {
                            center: [7., 13.],
                            radius: r,
                        }),
                        plane,
                        height,
                        both,
                        draft: 5.,
                    })
                    .unwrap();
                let volume = PI * h * (r * r + r * t + t * t) / 3.;
                assert!(m.exact && (m.volume - volume).abs() < 1e-4);
                let z = height
                    * ((r * r + 2. * r * t + 3. * t * t) / (4. * (r * r + r * t + t * t))
                        - if both { 0.5 } else { 0. });
                let (u, v, n) = plane_axes(plane);
                for i in 0..3 {
                    assert!((m.centre[i] - (7. * u[i] + 13. * v[i] + z * n[i])).abs() < 1e-5);
                }
            }
        }
    }
}

#[test]
fn lofting_two_similar_rectangles_encloses_a_pyramidal_frustum() {
    let a = ProfileSection {
        frame: SketchFrame {
            plane: Plane::Yz,
            position: [10., 0., 0.],
            rotation: [0.; 3],
        },
        profile: profile(Outline::Rect {
            center: [2., 4.],
            size: [8., 4.],
        }),
    };
    let mut b = a.clone();
    b.frame.position[0] += 6.;
    b.profile = profile(Outline::Rect {
        center: [2., 4.],
        size: [4., 2.],
    });
    let mesh = MeshEngine::new()
        .build(&Solid::Loft {
            sections: vec![a, b],
        })
        .unwrap();
    assert!(mesh.exact && (mesh.volume - 112.).abs() < 1e-5);
    assert_eq!(mesh.face_info.len(), 6);
}

#[test]
fn a_display_job_publishes_its_preview_before_refining_after_quiet() {
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = DisplayWorker::new(move || {
        let _ = tx.send(());
    });
    worker.submit(Job {
        revision: 1,
        bodies: vec![(3, cylinder())],
    });
    rx.recv_timeout(crate::GATE_WAIT).unwrap();
    let (preview, first) = worker.poll().unwrap();
    assert!(!first && !preview.bodies[0].1.as_ref().unwrap().exact);
    worker.submit(Job {
        revision: 2,
        bodies: vec![(4, block())],
    });
    let mut phases = Vec::new();
    while phases.len() < 2 {
        rx.recv_timeout(crate::GATE_WAIT).unwrap();
        while let Some((reply, finalized)) = worker.poll() {
            assert_eq!(reply.revision, 2);
            assert_eq!(reply.bodies[0].1.as_ref().unwrap().exact, finalized);
            phases.push(finalized);
        }
    }
    assert_eq!(phases, [false, true]);
    assert!(start.elapsed() >= Duration::from_millis(200));
}

#[test]
fn opening_a_busy_window_cannot_finish_refinement_before_it_consumes_the_preview() {
    use std::time::Duration;
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = tx.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(1, block())] });
    rx.recv_timeout(crate::GATE_WAIT).unwrap();
    assert!(rx.recv_timeout(Duration::from_millis(300)).is_err());
    assert!(!worker.poll().unwrap().1);
    rx.recv_timeout(crate::GATE_WAIT).unwrap();
    let (reply, done) = worker.poll().unwrap();
    assert!(done);
    display::answer::display(&worker, &reply.bodies[0].1);
    assert!(reply.bodies[0].1.as_ref().unwrap().exact);
}

#[test]
fn a_drag_can_pause_without_starting_exact_work_and_a_crossing_hole_never_reports_a_preview_error()
{
    use std::time::Duration;
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = DisplayWorker::new(move || {
        let _ = tx.send(());
    });
    worker.set_dragging(true);
    let notch = Solid::Extrude {
        profile: Profile {
            outlines: vec![
                Outline::Rect {
                    center: [0.; 2],
                    size: [10.; 2],
                },
                Outline::Circle {
                    center: [5., 0.],
                    radius: 2.,
                },
            ],
        },
        plane: Plane::Xy,
        height: 3.,
        both: false,
    };
    worker.submit(Job {
        revision: 1,
        bodies: vec![(1, notch)],
    });
    rx.recv_timeout(crate::GATE_WAIT).unwrap();
    let (preview, final_answer) = worker.poll().unwrap();
    assert!(!final_answer && preview.bodies.is_empty());
    assert!(rx.recv_timeout(Duration::from_millis(300)).is_err());
    worker.set_dragging(false);
    rx.recv_timeout(crate::GATE_WAIT).unwrap();
    let (finalized, final_answer) = worker.poll().unwrap();
    assert!(final_answer && finalized.bodies[0].1.as_ref().unwrap().exact);
}

#[test]
fn an_unsupported_recipe_keeps_the_same_preview_allocation_when_it_becomes_final() {
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = DisplayWorker::new(move || {
        let _ = tx.send(());
    });
    let body = Solid::Boolean {
        mode: BoolMode::Union,
        a: block().into(),
        tools: vec![placed(Solid::Sphere { radius: 2. }, [20., 0., 0.])],
    };
    worker.submit(Job {
        revision: 1,
        bodies: vec![(1, body)],
    });
    rx.recv_timeout(crate::GATE_WAIT).unwrap();
    let (p, done) = worker.poll().unwrap();
    assert!(!done);
    rx.recv_timeout(crate::GATE_WAIT).unwrap();
    let (r, done) = worker.poll().unwrap();
    assert!(done);
    display::answer::display(&worker, &r.bodies[0].1);
    assert!(std::sync::Arc::ptr_eq(
        p.bodies[0].1.as_ref().unwrap(),
        r.bodies[0].1.as_ref().unwrap()
    ));
}

#[test]
fn a_hole_pattern_projects_its_seed_and_drills_each_copy_into_the_original_face() {
    let top = |x| FacePick { point: [x, 5., 0.], normal: [0., 1., 0.] };
    let recipe = |picks| Solid::Holes {
        layout: Default::default(),
        shape: Default::default(),
        solid: Box::new(block()), diameter: 2., depth: None, seed: Some(top(-3.)), picks, ends: vec![],
    };
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&recipe(vec![top(-3.), top(3.)])).unwrap();
    assert!(mesh.exact);
    assert!((mesh.volume - (3840. - 24. * PI)).abs() < 1e-5);
    let off_body = engine.build(&recipe(vec![top(-3.), top(30.)])).unwrap_err();
    assert!(off_body.message.contains("Copy 2 does not land"), "{}", off_body.message);
}

#[test]
fn a_preview_edge_on_a_smooth_cylinder_wall_does_not_jump_to_a_distant_rim() {
    let mesh = MeshEngine::new().build(&cylinder()).unwrap();
    assert!(mesh.exact);
    assert!(mesh.edge_at([3., 0., 0.]).is_none());
    assert!(mesh.edge_at([3., 10., 0.]).is_some());
}

#[test]
fn a_tapered_shells_display_encloses_its_measured_material() {
    let solid = Solid::Shell {
        solid: Box::new(Solid::Cylinder {
            radius: 7.,
            top_radius: 0.1,
            height: 8.,
        }),
        thickness: 0.2,
        open: vec![],
    };
    let mesh = display::final_mesh(solid);
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    let enclosed: f64 = mesh
        .indices
        .chunks_exact(3)
        .map(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.positions[i as usize].map(f64::from));
            (0..3)
                .map(|i| a[i] * (b[(i + 1) % 3] * c[(i + 2) % 3] - b[(i + 2) % 3] * c[(i + 1) % 3]))
                .sum::<f64>()
                / 6.
        })
        .sum();
    assert!(
        (enclosed - mesh.volume).abs() < mesh.area * 0.05,
        "triangles enclose {enclosed}, kernel reports {}",
        mesh.volume
    );
}

#[test]
fn failed_intersections_still_evict_their_cached_inputs() {
    use makepad_csg_graph::{self as g, BrepEngine, BrepOp, Op};
    let engine = makepad_csg_brep_model::engine::Engine::default();
    let mut keys = Vec::new();
    for i in 0..40 {
        let mut graph = g::Graph::new();
        let mut push = |op, inputs| graph.push(Op::Brep { op, inputs }).unwrap();
        let a = push(
            BrepOp::Box {
                size: [10., 2., 1. + i as f64 / 100.],
            },
            vec![],
        );
        let b = push(
            BrepOp::Place {
                at: [100., 0., 0.],
                rotate: [0.; 3],
                scale: [1.; 3],
            },
            vec![a],
        );
        let root = push(
            BrepOp::Boolean {
                mode: g::BoolMode::Intersection,
            },
            vec![a, b],
        );
        keys.extend([graph.node(a).key, graph.node(b).key]);
        assert!(engine
            .display_properties(g::eval::brep_steps(&graph, root), &|| false)
            .is_err());
    }
    let count = keys.iter().filter(|k| engine.built(&[**k])).count();
    assert!(count <= 64, "{count} cached bodies");
}

#[test]
fn planar_trimmed_faces_keep_outward_normals_in_every_frame() {
    let rectangle = profile(Outline::Rect {
        center: [4., 3.],
        size: [4., 6.],
    });
    let mut engine = MeshEngine::new();
    let mut check = |solid, planar| {
        let mesh = engine.build(&solid).unwrap();
        assert!(mesh.exact, "{solid:?}");
        assert_eq!(
            mesh.face_info.iter().filter(|f| f.normal.is_some()).count(),
            planar,
            "{solid:?}"
        );
        for (tri, face) in mesh.indices.chunks_exact(3).zip(&mesh.face_of) {
            if let Some(n) = mesh.face_info[*face as usize].normal {
                let shade = mesh.normals[tri[0] as usize];
                assert!((0..3).map(|i| n[i] * f64::from(shade[i])).sum::<f64>() > 0.999);
            }
        }
    };
    for plane in [Plane::Xy, Plane::Xz, Plane::Yz] {
        for height in [-4., 4.] {
            for both in [false, true] {
                check(
                    Solid::Extrude {
                        profile: rectangle.clone(),
                        plane,
                        height,
                        both,
                    },
                    6,
                );
            }
        }
        check(
            Solid::Revolve {
                profile: rectangle.clone(),
                plane,
                angle: 90.,
            },
            4,
        );
    }
    check(
        Solid::Mirror {
            solid: block().into(),
            plane: Plane3::Yz,
            offset: 2.,
            keep: false,
        },
        6,
    );
    check(
        Solid::Placed {
            solid: block().into(),
            position: [1.; 3],
            rotation: [20., 35., 12.],
        },
        6,
    );
}

#[test]
fn a_shell_cavity_cannot_reopen_above_its_collapse_thickness() {
    let mut engine = MeshEngine::new();
    for t in [5.9, 6., 6.1, 8.1, 12., 24.] {
        let solid = Solid::Shell {
            solid: block().into(),
            thickness: t,
            open: vec![],
        };
        let result = engine.build(&solid);
        assert_eq!(
            result.is_ok(),
            t < 6.,
            "thickness {t}, volume {:?}",
            result.as_ref().map(|m| m.volume)
        );
    }
}

#[test]
fn sub_chord_cylinders_do_not_claim_an_exact_lens_at_tangency() {
    let cylinder = Solid::Cylinder {
        radius: 0.01,
        top_radius: 0.01,
        height: 5.,
    };
    for separation in [0.0199, 0.0199999] {
        let result = MeshEngine::new().build(&Solid::Boolean {
            mode: BoolMode::Intersection,
            a: cylinder.clone().into(),
            tools: vec![placed(cylinder.clone(), [separation, 0., 0.])],
        });
        assert!(!result.is_ok_and(|m| m.exact), "separation {separation}");
    }
}

#[test]
fn a_five_metre_cylinder_stays_within_the_same_chord_as_trimmed_faces() {
    let radius = 5000.;
    let mesh = MeshEngine::new()
        .build(&Solid::Cylinder {
            radius,
            top_radius: radius,
            height: 80.,
        })
        .unwrap();
    assert!(mesh.exact);
    for (t, face) in mesh.indices.chunks_exact(3).zip(&mesh.face_of) {
        if mesh.face_info[*face as usize].normal.is_some() {
            continue;
        }
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let [a, b] = [a, b].map(|i| mesh.positions[i as usize].map(f64::from));
            let chord_radius = 0.5 * (a[0] + b[0]).hypot(a[2] + b[2]);
            assert!(
                radius - chord_radius <= 0.05,
                "chord error {}",
                radius - chord_radius
            );
        }
    }
}

#[test]
fn four_sketch_lines_loft_like_the_same_literal_rectangle() {
    let section = |w: f64, h: f64, z| ProfileSection {
        frame: SketchFrame {
            plane: Plane::Xy,
            position: [0., 0., z],
            rotation: [0.; 3],
        },
        profile: profile(Outline::Path {
            start: [w, h],
            segments: vec![
                Segment::Line { to: [w, -h] },
                Segment::Line { to: [-w, -h] },
                Segment::Line { to: [-w, h] },
                Segment::Line { to: [w, h] },
            ],
        }),
    };
    let solid = Solid::Loft {
        sections: vec![section(4., 2., 0.), section(2., 1., 6.)],
    };
    let mesh = MeshEngine::new().build(&solid).unwrap();
    assert!(
        mesh.exact && (mesh.volume - 112.).abs() < 1e-6,
        "exact {}, volume {}",
        mesh.exact,
        mesh.volume
    );
}

#[test]
fn hole_tools_fit_beside_the_base_contour_up_to_the_exact_limit() {
    for n in [8, 9, EXACT_GROUP_LIMIT, EXACT_GROUP_LIMIT + 1] {
        let mut outlines = vec![Outline::Rect {
            center: [0.; 2],
            size: [40., 80.],
        }];
        outlines.extend((0..n).map(|i| Outline::Circle {
            center: [-12. + (i % 5) as f64 * 5., -4. + (i / 5) as f64 * 6.],
            radius: 1.,
        }));
        let mesh = MeshEngine::new()
            .build(&Solid::Extrude {
                profile: Profile { outlines },
                plane: Plane::Xy,
                height: 3.,
                both: false,
            })
            .unwrap();
        assert_eq!(mesh.exact, n <= EXACT_GROUP_LIMIT, "{n} hole tools");
        if mesh.exact {
            assert!((mesh.volume - 3. * (3200. - n as f64 * PI)).abs() < 1e-5);
        }
    }
}

#[test]
fn exact_history_depth_and_pattern_count_include_their_last_supported_value() {
    let mut engine = MeshEngine::new();
    let mut solid = block();
    for _ in 0..64 {
        solid = placed(solid, [0.01, 0., 0.]);
    }
    assert!(engine.build(&solid).unwrap().exact);
    assert!(!engine.build(&placed(solid, [0.01, 0., 0.])).unwrap().exact);
    for count in [8, 9, EXACT_GROUP_LIMIT as u32, EXACT_GROUP_LIMIT as u32 + 1] {
        let solid = Solid::Pattern {
            solid: block().into(),
            step: PatternStep::Linear([25., 0., 0.]),
            count,
        };
        assert_eq!(engine.build(&solid).unwrap().exact, count as usize <= EXACT_GROUP_LIMIT);
    }
}

#[test]
fn a_circle_crossing_either_way_fills_and_extrudes_the_same_notch() {
    for x in [4., 5., 6.] {
        let profile = Profile {
            outlines: vec![
                Outline::Rect {
                    center: [0.; 2],
                    size: [10.; 2],
                },
                Outline::Circle {
                    center: [x, 0.],
                    radius: 2.,
                },
            ],
        };
        let offset: f64 = x - 5.;
        let area = 100. - 4. * (offset / 2.).acos() + offset * (4. - offset * offset).sqrt();
        let sketch = sketch_mesh(&profile, Plane::Xy).unwrap();
        assert!((sketch.area - area).abs() < 1e-7, "x {x}: {}", sketch.area);
        let fill: f64 = sketch
            .fill_indices
            .chunks_exact(3)
            .map(|t| {
                let [a, b, c] =
                    [t[0], t[1], t[2]].map(|i| sketch.fill_positions[i as usize].map(f64::from));
                ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2.
            })
            .sum();
        assert!((fill - area).abs() < 0.05, "drawn area {fill}");
        let solid = Solid::Extrude {
            profile,
            plane: Plane::Xy,
            height: 3.,
            both: false,
        };
        let body = MeshEngine::new().build(&solid).unwrap();
        assert!(body.exact && (body.volume - 3. * area).abs() < 1e-5);
    }
}

#[test]
fn a_tiny_cylinder_drawn_as_a_sketch_has_the_same_resolution_limit_as_a_primitive() {
    let body = Solid::Extrude {
        profile: profile(Outline::Circle {
            center: [0.; 2],
            radius: 0.01,
        }),
        plane: Plane::Xy,
        height: 5.,
        both: false,
    };
    assert!(!MeshEngine::new().build(&body).unwrap().exact);
}

#[test]
fn rounding_two_separate_cubes_into_contact_cannot_certify_an_exact_surface() {
    let cube = Solid::Box { size: [10.; 3] };
    let solid = Solid::Boolean {
        mode: BoolMode::Union,
        a: placed(cube.clone(), [75000.; 3]).into(),
        tools: vec![placed(cube, [75010.0001, 75000., 75000.])],
    };
    assert!(!MeshEngine::new().build(&solid).unwrap().exact);
}

#[test]
fn an_intersection_whose_exact_triangles_lose_a_cylinder_uses_the_whole_preview() {
    let cylinder = |radius, height| Solid::Cylinder {
        radius,
        top_radius: radius,
        height,
    };
    let solid = Solid::Boolean {
        mode: BoolMode::Intersection,
        a: cylinder(1., 3.).into(),
        tools: vec![placed(cylinder(0.1, 5.), [0.5394, 0., 0.7192])],
    };
    let mesh = MeshEngine::new().build(&solid).unwrap();
    // A repaired tessellator may return the analytic answer in the future.
    let expected = 0.03 * PI;
    if mesh.exact {
        assert!((mesh.volume - expected).abs() < 1e-7);
    } else {
        assert_eq!(
            mesh.indices,
            MeshEngine::mesh_only().build(&solid).unwrap().indices
        );
    }
    let mut stl = Vec::new();
    write_stl(&[(&mesh, placement_matrix([0.; 3], [0.; 3]))], &mut stl).unwrap();
    let mut enclosed = 0.;
    for facet in stl[84..].chunks_exact(50) {
        let points: [[f64; 3]; 3] = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                let off = 12 + 12 * i + 4 * j;
                f64::from(f32::from_le_bytes(facet[off..off + 4].try_into().unwrap()))
            })
        });
        let [a, b, c] = points;
        enclosed += (0..3)
            .map(|i| a[i] * (b[(i + 1) % 3] * c[(i + 2) % 3] - b[(i + 2) % 3] * c[(i + 1) % 3]))
            .sum::<f64>()
            / 6.;
    }
    assert!(
        (enclosed - expected).abs() < 0.005 * expected,
        "binary STL encloses {enclosed}"
    );
}

#[test]
fn a_short_open_tray_accepts_the_same_face_pick_at_any_normal_magnitude() {
    let mut engine = MeshEngine::new();
    for normal in [[0., 1., 0.], [0., 0.5, 0.]] {
        let shell = Solid::Shell {
            solid: Box::new(Solid::Box { size: [20., 4., 20.] }),
            thickness: 3.,
            open: vec![FacePick { point: [0., 2., 0.], normal }],
        };
        let mesh = engine.build(&shell).unwrap();
        assert!((mesh.volume - (1600. - 196.)).abs() < 1e-6);
    }
}

#[cfg(test)]
const GATE_WAIT: std::time::Duration = std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

#[test]
fn an_annular_turn_preserves_its_cylinders_and_sector_volume_or_explains_the_preview() {
    for height in [400., 4., 4000.] {
        for radius in [2e-6, 1e-6, 1e-5, 1e-4, 1e-3, 0.05] {
            for angle in [180., 90., 360.] {
                let outline = Outline::Path {
                    start: [radius, 0.],
                    segments: [[10., 0.], [10., height], [radius, height]].map(|to| Segment::Line { to }).to_vec(),
                };
                let solid = Solid::Revolve { profile: Profile { outlines: vec![outline] }, plane: Plane::Xy, angle };
                let mesh = display::final_mesh(solid);
                let case = format!("R{radius}, h{height}, {angle} degrees");
                if angle < 360. && radius == 2e-6 {
                    assert_eq!(mesh.approximation_reason(), Some("the profile is too close to the axis for an exact partial revolve"), "{case}");
                }
                if (angle == 360. && !(height == 4000. && radius == 2e-6))
                    || (height <= 400. && (radius <= 1e-6 || radius >= 1e-4)) {
                    assert!(mesh.exact, "{case}: {:?}", mesh.approximation_reason());
                }
                if !mesh.exact {
                    assert!(mesh.approximation_reason().is_some(), "{case}");
                    continue;
                }
                let inner = if radius <= 1e-6 { 0. } else { radius };
                let volume = angle.to_radians() * height * (100. - inner * inner) / 2.;
                assert!((mesh.volume - volume).abs() < volume * 1e-9, "{case}: {} vs {volume}", mesh.volume);
                let mut diameters: Vec<_> = (0..mesh.face_info.len()).filter_map(|i| mesh.round_face(i).map(|g| g.diameter)).collect();
                diameters.sort_by(f64::total_cmp);
                let expected = if inner == 0. { vec![20.] } else { vec![2.*inner, 20.] };
                assert_eq!(diameters.len(), expected.len(), "{case}: {diameters:?}");
                for (d, want) in diameters.iter().zip(expected) { assert!((d - want).abs() < want * 1e-9, "{case}"); }
                assert_eq!(mesh.face_info.len(), 2 + diameters.len() + 2 * usize::from(angle < 360.), "{case}");
            }
        }
    }
}

#[test]
fn a_copy_inside_a_closed_cavity_is_loose_and_a_copy_enclosing_stock_is_attached() {
    let cube = |side, x| placed(Solid::Box { size: [side; 3] }, [x, 0., 0.]);
    let hollow = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(cube(20., 0.)), tools: vec![cube(12., 0.)] };
    let stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(hollow), tools: vec![cube(4., 40.)] };
    for (tools, loose, volume) in [
        (vec![cube(2., 0.)], true, 6344.),
        (vec![cube(2., 8.)], false, 6336.),
        (vec![cube(8., 40.)], false, 6784.),
        // The outer cube attaches through the later tool. Tool order cannot strand it.
        (vec![cube(4., 48.), cube(4., 44.)], false, 6464.),
    ] {
        let union = Solid::Boolean { mode: BoolMode::Union, a: Box::new(stock.clone()), tools };
        let located = Solid::Placed { solid: Box::new(union), position: [57., -9., 10.], rotation: [0., 0., 90.] };
        let final_mesh = display::final_mesh(located.clone());
        assert!(final_mesh.exact, "{:?}", final_mesh.approximation_reason());
        for mesh in [final_mesh, MeshEngine::mesh_only().build(&located).unwrap()] {
            assert!((mesh.volume - volume).abs() < 1e-6, "{} vs {volume}", mesh.volume);
            assert_eq!(mesh.combination.unwrap().separate_pieces, loose, "volume {volume}, exact={}", mesh.exact);
        }
    }
}
