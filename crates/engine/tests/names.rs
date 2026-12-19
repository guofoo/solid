use solid_engine::{Engine, MeshEngine, NodeTag, Solid};
use std::time::Duration;

/// A build waits for its answer up to the gate's hang seconds (decision N-078), never a
/// deadline of its own.
fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

#[test]
fn the_named_short_top_edge_moves_with_the_end_of_a_lengthened_plate() {
    let mut engine = MeshEngine::new();
    let plate = |width| {
        Solid::Box {
            size: [width, 10., 40.],
        }
        .tagged(NodeTag::new(4, "Plate"))
    };
    let make = |width, tag| {
        Solid::Fillet {
            solid: Box::new(plate(width)),
            radius: 2.,
            edges: vec![[30., 5., 0.]],
        }
        .tagged(tag)
    };
    let mut tag = NodeTag::new(7, "Fillet 1");
    tag.capture = true;
    let first = engine.build(&make(60., tag.clone())).unwrap();
    assert!(first.exact);
    assert_eq!(first.captured.len(), 1);
    tag.picks = first.captured.clone();
    assert!(tag.picks[0].is_some());
    tag.capture = false;
    let after = engine.build(&make(200., tag)).unwrap();
    assert!(after.exact && after.centre[0] < -0.001);
    assert!(after.centre[2].abs() < 1e-8);
}

#[test]
fn a_blind_hole_follows_its_named_top_and_its_resized_rim_keeps_its_chamfer() {
    use solid_engine::FacePick;
    let plate = |w, h| Solid::Box { size: [w, h, 40.] }.tagged(NodeTag::new(1, "Plate"));
    let drill = |w, h, d, tag| {
        Solid::Hole {
            shape: Default::default(),
            solid: Box::new(plate(w, h)),
            diameter: d,
            depth: Some(3.),
            at: FacePick {
                point: [7., 5., 3.],
                normal: [0., 1., 0.],
            },
        }
        .tagged(tag)
    };
    let mut engine = MeshEngine::new();
    let mut tag = NodeTag::new(2, "Hole 1");
    tag.capture = true;
    let original = engine.build(&drill(60., 10., 8., tag.clone())).unwrap();
    assert!(original.captured.first().is_some_and(Option::is_some));
    tag.capture = false;
    tag.picks = original.captured.clone();
    let changed = engine.build(&drill(200., 24., 16., tag.clone())).unwrap();
    assert!((changed.volume - (200. * 24. * 40. - std::f64::consts::PI * 64. * 3.)).abs() < 1e-6);
    let mut bevel = NodeTag::new(3, "Chamfer 1");
    bevel.capture = true;
    let rim = |d, b| {
        Solid::Chamfer {
            solid: Box::new(drill(60., 10., d, tag.clone())),
            size: 0.5,
            edges: vec![[11., 5., 3.]],
        }
        .tagged(b)
    };
    let small = engine.build(&rim(8., bevel.clone())).unwrap();
    assert!(small.captured[0]
        .as_ref()
        .unwrap()
        .faces
        .iter()
        .any(|f| f.item == 2 && f.role == "wall"));
    bevel.capture = false;
    bevel.picks = small.captured.clone();
    assert!(engine.build(&rim(16., bevel)).unwrap().exact);
}

#[test]
fn a_mesh_finish_on_a_union_still_remembers_an_exact_input_edge() {
    use solid_engine::BoolMode;
    let a = Solid::Box {
        size: [60., 10., 40.],
    }
    .tagged(NodeTag::new(1, "Plate"));
    let b = Solid::Cylinder {
        radius: 5.,
        top_radius: 5.,
        height: 10.,
    }
    .tagged(NodeTag::new(2, "Boss"));
    let union = Solid::Boolean {
        mode: BoolMode::Union,
        a: Box::new(a),
        tools: vec![Solid::Placed {
            solid: Box::new(b),
            position: [0., 5., 0.],
            rotation: [0.; 3],
        }],
    }
    .tagged(NodeTag::new(3, "Union 1"));
    let finish = |tag| {
        Solid::Fillet {
            solid: Box::new(union.clone()),
            edges: vec![[30., 5., 0.]],
            // Below one exact display chord the finish still needs the mesh path.
            radius: 0.04,
        }
        .tagged(tag)
    };
    let mut tag = NodeTag::new(4, "Fillet 1");
    tag.capture = true;
    let mut engine = MeshEngine::for_command();
    let m = engine.build(&finish(tag.clone())).unwrap();
    assert!(!m.exact);
    assert!(m.captured.first().is_some_and(Option::is_some));
    tag.capture = false;
    tag.picks = m.captured.clone();
    let rebuilt = MeshEngine::new().build(&finish(tag)).unwrap();
    assert!((rebuilt.volume - m.volume).abs() < 1e-7);
}

#[test]
fn a_centred_hole_moves_with_its_face_in_the_plane_and_along_the_normal() {
    use solid_engine::FacePick;
    let drill = |x, h, tag| {
        Solid::Hole {
            shape: Default::default(),
            solid: Box::new(Solid::Placed {
                solid: Box::new(
                    Solid::Box {
                        size: [60., h, 40.],
                    }
                    .tagged(NodeTag::new(1, "Plate")),
                ),
                position: [x, 0., 0.],
                rotation: [0.; 3],
            }),
            diameter: 4.,
            depth: Some(3.),
            at: FacePick {
                point: [0., 5., 0.],
                normal: [0., 1., 0.],
            },
        }
        .tagged(tag)
    };
    let mut tag = NodeTag::new(2, "Hole 1");
    tag.capture = true;
    let mut e = MeshEngine::new();
    tag.picks = e
        .build(&drill(0., 10., tag.clone()))
        .unwrap()
        .captured
        .clone();
    tag.capture = false;
    let shifted = e.build(&drill(90., 20., tag)).unwrap();
    assert!((shifted.centre[0] - 90.).abs() < 1e-8);
}

#[test]
fn a_hole_on_a_face_split_by_a_cut_asks_for_a_new_pick() {
    use solid_engine::{BoolMode, FacePick};
    let plate = Solid::Box {
        size: [60., 10., 40.],
    }
    .tagged(NodeTag::new(1, "Plate"));
    let drill = |body, tag| {
        Solid::Hole {
            shape: Default::default(),
            solid: Box::new(body),
            at: FacePick {
                point: [20., 5., 0.],
                normal: [0., 1., 0.],
            },
            diameter: 4.,
            depth: None,
        }
        .tagged(tag)
    };
    let mut engine = MeshEngine::new();
    let mut tag = NodeTag::new(4, "Hole 1");
    tag.capture = true;
    let good = engine.build(&drill(plate.clone(), tag.clone())).unwrap();
    tag.capture = false;
    tag.picks = good.captured.clone();
    let slot = Solid::Box {
        size: [5., 20., 60.],
    }
    .tagged(NodeTag::new(2, "Tool"));
    let split = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(plate),
        tools: vec![slot],
    }
    .tagged(NodeTag::new(3, "Cut 1"));
    let pieces = engine.build(&split).unwrap();
    let face = pieces.face_at([20.,5.,0.],[0.,1.,0.]).unwrap() as usize;
    let mut earlier_piece = pieces.face_name(face).unwrap().clone();
    // An intervening hole formerly supplied a boundary of this piece.
    earlier_piece.ends[0].push(solid_engine::SurfaceName {
        item:17,role:"wall".into(),curve:None,parents:vec![],
    });
    assert!(pieces.named_face_index(&earlier_piece).unwrap_err().message.contains("has split"));
    let recipe = drill(split, tag);
    let err = engine.build(&recipe).unwrap_err();
    assert!(err.message.contains("the top of Plate has split"), "{err}");
    assert!(MeshEngine::mesh_only().build(&recipe).is_ok());
}

#[test]
fn editing_a_finish_size_reuses_its_resolved_edge_but_a_changed_input_waits() {
    use solid_engine::{DisplayWorker, Job};
    use std::time::{Duration, Instant};
    let build = |w, r, tag| {
        Solid::Fillet {
            solid: Box::new(
                Solid::Box {
                    size: [w, 10., 40.],
                }
                .tagged(NodeTag::new(1, "Plate")),
            ),
            radius: r,
            edges: vec![[30., 5., 0.]],
        }
        .tagged(tag)
    };
    let mut tag = NodeTag::new(2, "Fillet 1");
    tag.capture = true;
    tag.picks = MeshEngine::new()
        .build(&build(60., 1., tag.clone()))
        .unwrap()
        .captured
        .clone();
    tag.capture = false;
    let worker = DisplayWorker::new(|| {});
    let poll = || {
        let deadline = Instant::now() + crate::GATE_WAIT;
        loop {
            if let Some(reply) = worker.poll() {
                return reply;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    for (rev, w, r, preview) in [
        (1, 200., 1., false),
        (2, 200., 2., true),
        (3, 180., 2., false),
    ] {
        worker.submit(Job {
            revision: rev,
            bodies: vec![(2, build(w, r, tag.clone()))],
        });
        let (reply, last) = poll();
        assert!(!last);
        assert_eq!(!reply.bodies.is_empty(), preview);
        if preview {
            let m = reply.bodies[0].1.as_ref().unwrap();
            assert!(m.centre[0] < 0. && m.centre[2].abs() < 1e-7 && !m.exact);
        }
        let (reply, last) = poll();
        assert!(last && reply.bodies[0].1.as_ref().unwrap().exact);
    }
}

#[test]
fn two_identical_boxes_placed_in_a_combination_keep_their_own_right_faces() {
    use solid_engine::BoolMode;
    let at = |item, x| Solid::Placed {
        solid: Box::new(
            Solid::Box {
                size: [20., 10., 20.],
            }
            .tagged(NodeTag::new(item, format!("Box {item}"))),
        ),
        position: [x, 0., 0.],
        rotation: [0.; 3],
    };
    let pair = Solid::Boolean {
        mode: BoolMode::Union,
        a: Box::new(at(1, -20.)),
        tools: vec![at(2, 20.)],
    }
    .tagged(NodeTag::new(3, "Union 1"));
    let mesh = MeshEngine::new().build(&pair).unwrap();
    for (id, x) in [(1, -10.), (2, 30.)] {
        let face = mesh.face_at([x, 0., 0.], [1., 0., 0.]).unwrap() as usize;
        let n = mesh.face_names[face]
            .as_ref()
            .expect("a distinct instance face");
        assert_eq!((n.faces[0].item, n.faces[0].role.as_str()), (id, "right"));
    }
}

#[test]
fn finishing_surfaces_name_the_blend_its_rails_and_the_blind_hole_floor() {
    use solid_engine::FacePick;
    let plate = Solid::Box {
        size: [40., 20., 30.],
    }
    .tagged(NodeTag::new(1, "Box"));
    let fillet = Solid::Fillet {
        solid: Box::new(plate.clone()),
        edges: vec![[20., 10., 0.]],
        radius: 2.,
    }
    .tagged(NodeTag::new(2, "Fillet 1"));
    let mut engine = MeshEngine::new();
    let blended = engine.build(&fillet).unwrap();
    assert!(blended
        .face_names
        .iter()
        .flatten()
        .any(|n| n.faces[0].item == 2
            && n.faces[0].role == "blend"
            && n.faces[0].parents.len() == 2));
    let hole = Solid::Hole {
        shape: Default::default(),
        solid: Box::new(plate),
        at: FacePick {
            point: [0., 10., 0.],
            normal: [0., 1., 0.],
        },
        diameter: 4.,
        depth: Some(5.),
    }
    .tagged(NodeTag::new(3, "Hole 1"));
    let drilled = engine.build(&hole).unwrap();
    let floor = drilled.face_at([0., 5., 0.], [0., 1., 0.]).unwrap();
    let n = drilled.face_names[floor as usize].as_ref().unwrap();
    assert_eq!((n.faces[0].item, n.faces[0].role.as_str()), (3, "floor"));
}

#[test]
fn the_two_lengths_of_a_notched_plate_edge_are_distinguished_by_their_end_faces() {
    use solid_engine::BoolMode;
    let source = |z| {
        Solid::Boolean {
            mode: BoolMode::Difference,
            a: Box::new(
                Solid::Box {
                    size: [60., 10., 40.],
                }
                .tagged(NodeTag::new(1, "Plate")),
            ),
            tools: vec![Solid::Placed {
                solid: Box::new(
                    Solid::Cylinder {
                        radius: 4.,
                        top_radius: 4.,
                        height: 20.,
                    }
                    .tagged(NodeTag::new(2, "Notch")),
                ),
                position: [30., 0., z],
                rotation: [0.; 3],
            }],
        }
        .tagged(NodeTag::new(3, "Cut 1"))
    };
    let mut e = MeshEngine::new();
    let m = e.build(&source(0.)).unwrap();
    let edge = |z| {
        m.edge_names[m.edge_at([30., 5., z]).unwrap() as usize]
            .as_ref()
            .unwrap()
    };
    assert_eq!(edge(-12.).faces, edge(12.).faces);
    assert_ne!(edge(-12.), edge(12.));
    let mut f = NodeTag::new(4, "Chamfer 1");
    f.capture = true;
    let bevel = |z, t| {
        Solid::Chamfer {
            solid: Box::new(source(z)),
            size: 1.,
            edges: vec![[30., 5., 12.]],
        }
        .tagged(t)
    };
    f.picks = e.build(&bevel(0., f.clone())).unwrap().captured.clone();
    assert!(f.picks[0].is_some());
    f.capture = false;
    assert!(e.build(&bevel(11., f)).is_ok());
}

#[test]
fn placing_a_tagged_round_body_keeps_its_exact_surface_and_owner() {
    for body in [
        Solid::Sphere { radius: 3. },
        Solid::Torus {
            radius: 6.,
            tube: 2.,
        },
        Solid::Cylinder {
            radius: 4.,
            top_radius: 0.,
            height: 7.,
        },
        Solid::Cylinder {
            radius: 4.,
            top_radius: 4.,
            height: 7.,
        },
    ] {
        let placed = Solid::Placed {
            solid: Box::new(body.tagged(NodeTag::new(8, "Turned part"))),
            position: [12., 2., 5.],
            rotation: [0., 40., 0.],
        };
        let mesh = MeshEngine::new().build_within(&placed, hang()).unwrap();
        assert!(mesh.exact, "{placed:?}");
        assert!(mesh
            .face_names
            .iter()
            .flatten()
            .any(|n| n.faces[0].item == 8 && n.faces[0].role == "wall"));
    }
}

#[test]
fn a_tagged_plate_still_refuses_a_shell_beyond_the_cavity_limit() {
    let plate = Solid::Box {
        size: [20., 12., 16.],
    }
    .tagged(NodeTag::new(1, "Plate"));
    let shell = Solid::Shell {
        solid: plate.into(),
        thickness: 8.1,
        open: vec![],
    };
    for mut engine in [MeshEngine::new(), MeshEngine::mesh_only()] {
        let refusal = engine.build(&shell).unwrap_err();
        assert!(
            refusal.message.contains("too thick to leave a cavity"),
            "{}",
            refusal.message
        );
    }
}

#[test]
fn turning_the_plate_in_its_plane_turns_an_off_centre_hole_with_it() {
    use solid_engine::FacePick;
    let drill = |angle, tag| {
        Solid::Hole {
            shape: Default::default(),
            solid: Solid::Placed {
                solid: Solid::Box {
                    size: [60., 10., 40.],
                }
                .tagged(NodeTag::new(1, "Plate"))
                .into(),
                position: [0.; 3],
                rotation: [0., angle, 0.],
            }
            .into(),
            at: FacePick {
                point: [12., 5., 0.],
                normal: [0., 1., 0.],
            },
            diameter: 4.,
            depth: Some(3.),
        }
        .tagged(tag)
    };
    let mut engine = MeshEngine::new();
    let mut tag = NodeTag::new(2, "Hole");
    tag.capture = true;
    let original = engine.build(&drill(0., tag.clone())).unwrap();
    tag.picks = original.captured.clone();
    tag.capture = false;
    let turned = engine.build(&drill(90., tag)).unwrap();
    assert!(turned.exact && original.centre[0] < -0.001);
    assert!(
        turned.centre[0].abs() < 1e-8 && (turned.centre[2] + original.centre[0]).abs() < 1e-8,
        "original {:?}, turned {:?}",
        original.centre,
        turned.centre
    );
}

#[test]
fn each_exact_generator_exposes_only_identifiable_faces_to_a_finishing_command() {
    use solid_engine::{
        Outline, Plane, Plane3, Profile, ProfileSection, Segment, SketchFrame, SweepPath,
    };
    let profile = |outline| Profile {
        outlines: vec![outline],
    };
    let section = ProfileSection {
        frame: SketchFrame {
            plane: Plane::Xz,
            position: [0.; 3],
            rotation: [0.; 3],
        },
        profile: profile(Outline::Rect {
            center: [0.; 2],
            size: [20., 12.],
        }),
    };
    let rail = SweepPath {
        frame: SketchFrame {
            plane: Plane::Xy,
            position: [0.; 3],
            rotation: [0.; 3],
        },
        start: [0.; 2],
        segments: vec![Segment::Line { to: [0., 10.] }],
        closed: false,
    };
    let mut end = section.clone();
    end.frame.position[1] = 10.;
    end.profile = profile(Outline::Rect {
        center: [0.; 2],
        size: [12., 8.],
    });
    let ring = profile(Outline::Rect {
        center: [4., 0.],
        size: [2., 6.],
    });
    let block = || {
        Solid::Box {
            size: [12., 6., 8.],
        }
        .tagged(NodeTag::new(1, "Block"))
    };
    let mut engine = MeshEngine::new();
    for (label, solid, expected) in [
        ("Box", block(), (6, 12)),
        ("Sphere", Solid::Sphere { radius: 5. }, (1, 0)),
        (
            "Torus",
            Solid::Torus {
                radius: 12.,
                tube: 2.,
            },
            (1, 0),
        ),
        (
            "Cone",
            Solid::Cylinder {
                radius: 4.,
                top_radius: 0.,
                height: 10.,
            },
            (2, 1),
        ),
        (
            "Cylinder",
            Solid::Cylinder {
                radius: 4.,
                top_radius: 4.,
                height: 10.,
            },
            (3, 2),
        ),
        (
            "Extrude",
            Solid::Extrude {
                profile: section.profile.clone(),
                plane: Plane::Xz,
                height: 10.,
                both: false,
            },
            (6, 12),
        ),
        (
            "Revolve",
            Solid::Revolve {
                profile: ring.clone(),
                plane: Plane::Xy,
                angle: 180.,
            },
            (6, 12),
        ),
        (
            "Revolve about",
            Solid::RevolveAbout {
                profile: ring,
                plane: Plane::Xy,
                axis: [[1., 0.], [1., 1.]],
                angle: 180.,
            },
            (6, 12),
        ),
        (
            "Draft",
            Solid::DraftedExtrude {
                profile: profile(Outline::Circle {
                    center: [0.; 2],
                    radius: 5.,
                }),
                plane: Plane::Xz,
                height: 10.,
                both: false,
                draft: 3.,
            },
            (3, 2),
        ),
        (
            "Sweep",
            Solid::Sweep {
                profile: section.clone().into(),
                path: rail.into(),
            },
            (6, 12),
        ),
        (
            "Loft",
            Solid::Loft {
                sections: vec![section, end],
            },
            (6, 12),
        ),
        (
            "Mirror",
            Solid::Mirror {
                solid: block().into(),
                plane: Plane3::Yz,
                offset: 12.,
                keep: false,
            },
            (6, 12),
        ),
        (
            "Pattern",
            Solid::Pattern {
                solid: block().into(),
                step: solid_engine::PatternStep::Linear([20., 0., 0.]),
                count: 2,
            },
            (12, 24),
        ),
        (
            "Shell",
            Solid::Shell {
                solid: block().into(),
                thickness: 1.,
                open: vec![],
            },
            (12, 24),
        ),
    ] {
        let mut tag = NodeTag::new(2, label);
        tag.curves = if label == "Draft" {
            vec![(10, "Circle 1".into())]
        } else {
            (1..=4).map(|i| (i, format!("Line {i}"))).collect()
        };
        // A Loft's side names its first section (N-334), as its caps name theirs.
        if label == "Loft" { tag.loft_sections = vec![70, 91]; }
        let m = engine.build(&solid.tagged(tag)).unwrap();
        let faces = (0..m.face_info.len())
            .filter(|&i| m.face_name(i).is_some())
            .count();
        let edges = (0..m.edge_info.len())
            .filter(|&i| m.edge_name(i).is_some())
            .count();
        assert!(m.exact, "{label}");
        assert_eq!((faces, edges), expected, "{label}");
    }
}

#[test]
fn the_open_face_of_a_named_shell_turns_with_its_box() {
    use solid_engine::FacePick;
    let shell = |angle, tag| {
        Solid::Shell {
            solid: Solid::Placed {
                solid: Solid::Box {
                    size: [20., 12., 16.],
                }
                .tagged(NodeTag::new(1, "Box"))
                .into(),
                rotation: [0., 0., angle],
                position: [0.; 3],
            }
            .into(),
            thickness: 1.,
            open: vec![FacePick {
                point: [0., 6., 0.],
                normal: [0., 1., 0.],
            }],
        }
        .tagged(tag)
    };
    let mut engine = MeshEngine::new();
    let mut tag = NodeTag::new(2, "Shell 1");
    tag.capture = true;
    let first = engine.build(&shell(0., tag.clone())).unwrap();
    assert!(first.captured[0].is_some());
    tag.picks = first.captured.clone();
    tag.capture = false;
    let after = engine.build(&shell(90., tag)).unwrap();
    assert!(first.exact && after.exact && (after.volume - 1068.).abs() < 1e-6);
    assert!((after.centre[0] + first.centre[1]).abs() < 1e-7 && after.centre[0] > 0.);
}

#[test]
fn a_command_on_a_mesh_only_input_keeps_the_point_without_an_invented_name() {
    use solid_engine::PatternStep;
    let plate = Solid::Box {
        size: [20., 10., 16.],
    }
    .tagged(NodeTag::new(1, "Box"));
    let row = Solid::Pattern {
        solid: plate.into(),
        step: PatternStep::Linear([25., 0., 0.]),
        count: solid_engine::EXACT_GROUP_LIMIT as u32 + 1,
    };
    let mut tag = NodeTag::new(3, "Fillet 1");
    tag.capture = true;
    let feature = Solid::Fillet {
        solid: row.tagged(NodeTag::new(2, "Row")).into(),
        edges: vec![[10., 5., 0.]],
        radius: 1.,
    }
    .tagged(tag);
    let body = MeshEngine::for_command().build(&feature).unwrap();
    assert!(!body.exact && !body.captured.iter().any(Option::is_some));
    assert!((body.volume - MeshEngine::mesh_only().build(&feature).unwrap().volume).abs() < 1e-8);
}

#[test]
fn either_piece_of_a_split_face_can_be_picked_again_and_saved_individually() {
    use solid_engine::BoolMode;
    let block = |item, size| Solid::Box { size }.tagged(NodeTag::new(item, format!("Box {item}")));
    let stock = Solid::Boolean {
        mode: BoolMode::Difference, a: block(1,[60.,10.,40.]).into(),
        tools: vec![block(2,[5.,20.,60.])],
    }.tagged(NodeTag::new(3,"Cut 1"));
    let mesh = MeshEngine::new().build(&stock).unwrap();
    let pieces: Vec<_> = mesh.face_info.iter().enumerate().filter(|(_,f)|f.normal == Some([0.,1.,0.])).collect();
    assert_eq!(pieces.len(),2);
    for (i,_) in pieces {
        let name = mesh.face_name(i).expect("the chosen half must have a resolvable pick");
        assert_eq!(mesh.named_face_index(name).unwrap(),i);
    }
}

#[test]
fn each_shell_opening_keeps_its_hit_inside_the_named_face_as_the_box_grows() {
    use solid_engine::FacePick;
    let mut engine = MeshEngine::new();
    let block = |size| Solid::Box { size }.tagged(NodeTag::new(1, "Stock"));
    let old = engine.build(&block([20.,12.,16.])).unwrap();
    for axis in 0..3 {
        for sign in [-1.,1.] {
            let mut pick = FacePick { point: [1.,2.,3.], normal: [0.;3] };
            pick.normal[axis] = sign;
            pick.point[axis] = sign * [10.,6.,8.][axis];
            let face = old.face_at(pick.point,pick.normal).unwrap();
            let name = old.face_name(face as usize).unwrap();
            for size in [[40.,12.,16.],[20.,24.,16.],[20.,12.,32.]] {
                let mesh = engine.build(&block(size)).unwrap();
                let hit = mesh.named_face_pick(name,pick,true).unwrap();
                let mut expected = pick.point;
                expected[axis] = sign * size[axis]/2.;
                assert!(hit.point.iter().zip(expected).all(|(a,b)|(a-b).abs()<1e-8), "{hit:?} should open at {expected:?}");
                let shell = Solid::Shell { solid: block(size).into(), thickness: 1., open: vec![hit] };
                assert!(engine.build(&shell).unwrap().exact);
            }
        }
    }
}

#[test]
fn a_picked_face_reports_its_generating_item_and_a_preview_has_no_owner() {
    let stock = Solid::Box {size:[20.,10.,20.]}.tagged(NodeTag::new(17,"Plate"));
    let mesh = MeshEngine::new().build(&stock).unwrap();
    assert_eq!(mesh.face_owner(0),Some(17));
    assert_eq!(mesh.face_owner(mesh.face_info.len()),None);
    assert_eq!(MeshEngine::mesh_only().build(&stock).unwrap().face_owner(0),None);
}

#[test]
fn drill_round_and_bevel_keep_their_piece_through_changes_to_a_corner_finish() {
    use solid_engine::{BoolMode, FacePick};
    let plate = Solid::Box {size:[60.,10.,40.]}.tagged(NodeTag::new(1,"Plate"));
    let split = |stock: Solid| Solid::Boolean {
        mode: BoolMode::Difference, a:stock.into(),
        tools:vec![Solid::Box {size:[5.,20.,60.]}.tagged(NodeTag::new(2,"Slot"))],
    }.tagged(NodeTag::new(3,"Cut"));
    let mut engine=MeshEngine::new();
    let at=FacePick {point:[18.,5.,0.], normal:[0.,1.,0.]};
    let edge=[18.,5.,20.];
    let bare=split(plate.clone());
    for round in [true,false] {
        let corner=vec![[30.,0.,20.]];
        let finish=if round {Solid::Fillet {solid:plate.clone().into(),radius:2.,edges:corner}}
            else {Solid::Chamfer {solid:plate.clone().into(),size:2.,edges:corner}};
        let finished=split(finish.tagged(NodeTag::new(4,"Corner finish")));
        for (original,edited) in [(&bare,&finished),(&finished,&bare)] {
            let before=engine.build(original).unwrap();
            let after=engine.build(edited).unwrap();
            for tool in [0,1,2] {
                let mut tag=NodeTag::new(5,"Upper finish");
                tag.picks=vec![if tool==0 {
                    before.face_name(before.face_at(at.point,at.normal).unwrap() as usize).cloned()
                } else {before.edge_name_at(before.edge_at(edge).unwrap() as usize,edge)}];
                let name=tag.picks[0].as_ref().unwrap();
                if tool==0 {assert_eq!(after.named_face_index(name).unwrap() as u32,after.face_at(at.point,at.normal).unwrap());}
                else {assert_eq!(after.named_edge_index(name).unwrap() as u32,after.edge_at(edge).unwrap());}
                let solid=Box::new(edited.clone());
                let recipe=match tool {
                    0=>Solid::Hole {shape: Default::default(),solid,at,diameter:2.,depth:Some(2.)},
                    1=>Solid::Fillet {solid,edges:vec![edge],radius:0.5},
                    _=>Solid::Chamfer {solid,edges:vec![edge],size:0.5},
                };
                assert!(engine.build(&recipe.tagged(tag)).unwrap().volume < after.volume);
            }
        }
    }
}

#[cfg(test)]
const GATE_WAIT: std::time::Duration = std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

#[test]
fn a_saved_edge_of_an_added_wing_still_names_its_end_after_the_caps_are_joined() {
    use solid_engine::BoolMode;
    let block = |id, width| Solid::Box { size:[width, 10., if id == 1 {12.} else {20.}] }
        .tagged(NodeTag::new(id, format!("Block {id}")));
    let mut engine = MeshEngine::new();
    let wing = block(1,20.);
    let wing_only = engine.build(&wing).unwrap();
    let old = wing_only.edge_name(wing_only.edge_at([10.,5.,0.]).unwrap() as usize).unwrap();
    for width in [40., 58.] {
        // The tool has the smaller item ID. The order of the Boolean is what matters.
        let body = Solid::Boolean {
            mode:BoolMode::Union, a:Box::new(block(9,width)),
            tools:vec![Solid::Placed {solid:Box::new(wing.clone()),position:[width/2.+10.,0.,0.],rotation:[0.;3]}],
        }.tagged(NodeTag::new(12,"Joined"));
        let mesh = engine.build(&body).unwrap();
        let top = mesh.face_at([0.,5.,0.],[0.,1.,0.]).unwrap() as usize;
        assert_eq!(mesh.face_owner(top), Some(9));
        let right = mesh.edge_at([width/2.+20.,5.,0.]).unwrap();
        assert_eq!(mesh.named_edge_index(&old).unwrap(), right as usize);
        let (name,grid,plane) = mesh.sketch_support(top).unwrap();
        let frame = mesh.resolve_sketch_plane(&name,&grid,plane).unwrap();
        let edges = mesh.project_edges(&name,frame).unwrap();
        assert!(edges.iter().any(|e| e.boundary && e.name.faces == old.faces));
    }
}

#[test]
fn a_saved_piece_border_still_resolves_when_an_adjacent_plane_acquires_a_name() {
    use solid_engine::BoolMode;
    let block = |item, size| Solid::Box { size }.tagged(NodeTag::new(item, format!("Block {item}")));
    let joined = Solid::Boolean {
        mode: BoolMode::Union, a: block(1,[60.,10.,40.]).into(),
        tools: vec![Solid::Placed {solid: block(2,[20.,10.,12.]).into(),
            position: [40.,0.,0.], rotation: [0.;3]}],
    };
    let split = Solid::Boolean {
        mode: BoolMode::Difference, a: joined.into(), tools: vec![block(3,[6.,20.,80.])],
    };
    let mesh = MeshEngine::new().build(&split).unwrap();
    assert!(mesh.exact);
    let surface = |item, role: &str| solid_engine::SurfaceName {
        item, role: role.into(), curve: None, parents: vec![],
    };
    for (x, side) in [(-15., "left"), (15., "right")] {
        let i = mesh.face_at([x, 0., 20.], [0., 0., 1.]).unwrap() as usize;
        // In v35 the joined caps were unnamed. Only the stock and slot end
        // identified the front piece. This is the actual old persisted signature.
        let mut saved = solid_engine::PickName::new(vec![surface(1, "front")], String::new());
        saved.ends = vec![vec![surface(1, side), surface(3, side)]];
        assert_eq!(mesh.named_face_index(&saved).unwrap(), i);
        assert_eq!(mesh.face_name(i).unwrap().ends, saved.ends);
    }
}

/// Review J, finding 7: a piece that a cut removes whole is "gone", not "split", and the
/// words say what removed it. A piece that a cut divides still "has split".
#[test]
fn a_piece_that_a_widened_slot_removes_whole_is_gone_not_split() {
    use solid_engine::BoolMode;
    let slot = |item, label, x: f64, width| Solid::Placed {
        solid: Box::new(Solid::Box { size: [width, 20., 60.] }.tagged(NodeTag::new(item, label))),
        position: [x, 0., 0.],
        rotation: [0.; 3],
    };
    // The top divided in three by two slots: -12..-8 and 8..12.
    let plate = |first: Solid, second: Solid| Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Box { size: [60., 10., 40.] }.tagged(NodeTag::new(1, "Box 1"))),
        tools: vec![first, second],
    }.tagged(NodeTag::new(4, "Cut 1"));
    let mut engine = MeshEngine::new();
    let three = engine.build(&plate(slot(2, "Box 2", -10., 4.), slot(3, "Box 3", 10., 4.))).unwrap();
    let middle = three.face_name(three.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize).unwrap().clone();
    assert!(middle.description.starts_with("the top of Box 1, the piece beside"), "{}", middle.description);
    // The first slot widened over the middle piece, to 9: two pieces are left, neither beside
    // what the middle piece was beside.
    let widened = engine.build(&plate(slot(2, "Box 2", -1.5, 21.), slot(3, "Box 3", 10., 4.))).unwrap();
    let err = widened.named_face_index(&middle).unwrap_err();
    assert_eq!(err.message, format!("Face: {} is gone: a cut or a change of size removed all of it. \
        The saved pick needs a replacement.", middle.description));
    assert!(err.is_missing_pick());
    // A third slot through the middle piece divides it: that piece has split.
    let divided = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(plate(slot(2, "Box 2", -10., 4.), slot(3, "Box 3", 10., 4.))),
        tools: vec![slot(5, "Box 4", 0., 2.)],
    }.tagged(NodeTag::new(6, "Cut 2"));
    let divided = engine.build(&divided).unwrap();
    assert!(divided.named_face_index(&middle).unwrap_err().message.contains("has split"));
}
