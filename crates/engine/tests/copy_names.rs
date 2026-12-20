use solid_engine::{
    BoolMode, Engine, MeshEngine, NodeTag, PatternStep, Plane3, Repeat, RepeatOperation, Solid,
};

fn cube() -> Solid {
    Solid::Box { size: [20.; 3] }.tagged(NodeTag::new(4, "Cube"))
}
fn remove(input: Solid, x: f64) -> Solid {
    let tool = Solid::Placed {
        solid: Box::new(Solid::Box { size: [24.; 3] }.tagged(NodeTag::new(7, "Tool"))),
        position: [x, 0., 0.],
        rotation: [0.; 3],
    };
    Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(input),
        tools: vec![tool],
    }
    .tagged(NodeTag::new(8, "Cut"))
}
#[test]
fn cutting_away_either_instance_loses_its_own_face_edge_and_mirror_plane() {
    let mut engine = MeshEngine::new();
    for twins in [
        Solid::Pattern {
            solid: Box::new(cube()),
            step: PatternStep::Linear([50., 0., 0.]),
            count: 2,
        },
        Solid::Mirror {
            solid: Box::new(cube()),
            plane: Plane3::Yz,
            offset: 25.,
            keep: true,
        },
        Solid::Pattern {
            solid: Box::new(cube()),
            step: PatternStep::Circular {
                degrees: [0., 180., 0.],
                center: [25., 0., 0.],
            },
            count: 2,
        },
    ] {
        let twins = twins.tagged(NodeTag::new(6, "Twins"));
        for (start, next) in [(0., 50.), (50., 0.)] {
            let input = remove(twins.clone(), next);
            let before = engine.build(&input).unwrap();
            let p = [start + 10., 0., 0.];
            let f = before.face_at(p, [1., 0., 0.]).unwrap();
            let face = before.face_name(f as usize).unwrap().clone();
            let (support, grid, plane) = before.sketch_support(f as usize).unwrap();
            let hit = [start + 10., 10., 0.];
            let edge = before
                .edge_name_at(before.edge_at(hit).unwrap() as usize, hit)
                .unwrap();
            let mirror = Repeat {
                operation: RepeatOperation::OnFace {
                    name: Box::new(face.clone()),
                    offset: 0.,
                    keep: true,
                },
                position: [0.; 3],
                rotation: [0.; 3],
                whole_body: true,
                seed: None,
                name: solid_engine::RepeatName { label: "Pattern 1".into(), kind: solid_engine::RepeatKind::Uncounted },
            };
            assert!(
                engine
                    .build(&mirror.clone().solid(input).unwrap())
                    .unwrap()
                    .exact
            );
            let swapped = remove(twins.clone(), start);
            let after = engine.build(&swapped).unwrap();
            assert!(after
                .resolve_sketch_plane(&support, &grid, plane)
                .unwrap_err()
                .message
                .contains("Pick a flat face"));
            assert!(
                after.named_face_index(&face).is_err(),
                "removed face found on the other cube: {face:?}"
            );
            assert!(
                after.named_edge_index(&edge).is_err(),
                "removed edge found on the other cube"
            );
            assert!(engine
                .build(&mirror.solid(swapped).unwrap())
                .unwrap_err()
                .message
                .contains("gone"));
        }
    }
}

#[test]
fn a_feature_pattern_gives_each_hole_its_own_wall_rims_and_blind_floor() {
    use solid_engine::FacePick;
    let mut engine = MeshEngine::new();
    for depth in [None, Some(3.)] {
        let at = FacePick {
            point: [-5., 10., 0.],
            normal: [0., 1., 0.],
        };
        let hole = Solid::Hole {
            solid: Box::new(cube()),
            shape: solid_engine::HoleShape::Straight,
            diameter: 2.,
            depth,
            at,
        }
        .tagged(NodeTag::new(11, "Hole"));
        let repeat = Repeat {
            operation: RepeatOperation::Pattern {
                step: PatternStep::Linear([10., 0., 0.]),
                count: 2,
            },
            position: [0.; 3],
            rotation: [0.; 3],
            whole_body: false,
            seed: Some(11),
            name: solid_engine::RepeatName { label: "Pattern 1".into(), kind: solid_engine::RepeatKind::Uncounted },
        };
        let mesh = engine
            .build(
                &repeat
                    .solid_for(hole, Some(12))
                    .unwrap()
                    .tagged(NodeTag::new(12, "Row")),
            )
            .unwrap();
        assert!(mesh.exact);
        for x in [-5., 5.] {
            let rim = [x + 1., 10., 0.];
            let edge = mesh.edge_at(rim).unwrap() as usize;
            let name = mesh.edge_name_at(edge, rim).expect("unique rim");
            assert_eq!(mesh.named_edge_index(&name).unwrap(), edge);
            if depth.is_some() {
                let floor = mesh.face_at([x, 7., 0.], [0., 1., 0.]).unwrap() as usize;
                assert_eq!(
                    mesh.named_face_index(mesh.face_name(floor).expect("unique floor"))
                        .unwrap(),
                    floor
                );
            }
        }
    }
}

#[test]
fn all_coincident_copies_share_the_original_wall_but_no_single_survivor_can_answer_for_it() {
    let mut engine = MeshEngine::new();
    let original = engine.build(&cube()).unwrap();
    let f = original.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = original.sketch_support(f).unwrap();
    let mirror = |offset| {
        Solid::Mirror {
            solid: Box::new(cube()),
            plane: Plane3::Yz,
            offset,
            keep: true,
        }
        .tagged(NodeTag::new(6, "Mirror"))
    };
    let coincident = engine.build(&mirror(0.)).unwrap();
    assert!(coincident.named_face_index(&name).is_ok());
    assert!(coincident.resolve_sketch_plane(&name, &grid, plane).is_ok());
    let disjoint = engine.build(&mirror(25.)).unwrap();
    assert!(disjoint.named_face_index(&name).is_err());
    for x in [0., 50.] {
        let single = engine.build(&remove(mirror(25.), x)).unwrap();
        assert!(single.resolve_sketch_plane(&name, &grid, plane).is_err());
    }
}

#[test]
fn each_feature_refuses_a_reference_when_only_the_other_instance_survives() {
    use solid_engine::{
        Curve, ExtrusionLimit, FacePick, OnFace, Outline, Plane, Profile, ReferenceSketch,
        SketchGeometry, SketchPlaneUse, SketchSource,
    };
    use std::sync::Arc;
    let mut engine = MeshEngine::new();
    let twins = Solid::Pattern {
        solid: Box::new(cube()),
        step: PatternStep::Linear([50., 0., 0.]),
        count: 2,
    }
    .tagged(NodeTag::new(6, "Row"));
    let first = remove(twins.clone(), 50.);
    let second = remove(twins, 0.);
    let mesh = engine.build(&first).unwrap();
    let at = FacePick {
        point: [10., 0., 0.],
        normal: [1., 0., 0.],
    };
    let f = mesh.face_at(at.point, at.normal).unwrap() as usize;
    let (face, grid, plane) = mesh.sketch_support(f).unwrap();
    let frame = mesh.resolve_sketch_plane(&face, &grid, plane).unwrap();
    let hit = [10., 10., 0.];
    let edge = mesh
        .edge_name_at(mesh.edge_at(hit).unwrap() as usize, hit)
        .unwrap();

    let check = |engine: &mut MeshEngine, recipe: Solid, help: &str| {
        let error = engine
            .build(&recipe)
            .expect_err("the first cube is gone")
            .message;
        assert!(
            error.contains("gone") && error.to_lowercase().contains(help),
            "{error}"
        );
    };
    let source = || Box::new(second.clone());
    for (feature, name) in [
        (
            Solid::Fillet {
                solid: source(),
                edges: vec![hit],
                radius: 1.,
            },
            &edge,
        ),
        (
            Solid::Chamfer {
                solid: source(),
                edges: vec![hit],
                size: 1.,
            },
            &edge,
        ),
        (
            Solid::Hole {
                solid: source(),
                shape: solid_engine::HoleShape::Straight,
                diameter: 2.,
                depth: None,
                at,
            },
            &face,
        ),
        (
            Solid::Shell {
                solid: source(),
                thickness: 1.,
                open: vec![at],
            },
            &face,
        ),
    ] {
        let mut tag = NodeTag::new(9, "Finish");
        tag.picks = vec![Some(name.clone())];
        check(&mut engine, feature.tagged(tag), "pick");
    }
    for operation in [
        RepeatOperation::AlongEdge {
            name: Box::new(edge.clone()),
            spacing: 30.,
            count: 2,
        },
        RepeatOperation::AboutPick {
            name: Box::new(edge.clone()),
            angle: 180.,
            count: 2,
        },
    ] {
        let repeat = Repeat {
            operation,
            position: [0.; 3],
            rotation: [0.; 3],
            whole_body: true,
            seed: None,
            name: solid_engine::RepeatName { label: "Pattern 1".into(), kind: solid_engine::RepeatKind::Uncounted },
        };
        check(
            &mut engine,
            repeat.solid(second.clone()).unwrap(),
            "another",
        );
    }
    let tool = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Circle {
                center: [0.; 2],
                radius: 1.,
            }],
        },
        plane: Plane::Yz,
        height: 10.,
        both: false,
    };
    check(
        &mut engine,
        Solid::ExtrudeUntil {
            stock: source(),
            tool: Box::new(tool),
            mode: BoolMode::Difference,
            end: ExtrusionLimit::Face(Box::new(face.clone())),
        },
        "pick",
    );
    let reference_plane = OnFace {
        source: SketchSource::new(1, 8, Arc::new(second.clone())),
        name: face.clone(),
        grid,
        plane,
        source_placement: ([0.; 3], [0.; 3]),
        id: 10,
        sketch: "Plane 1".into(),
        references: None,
        outline_bounds: None,
        usage: SketchPlaneUse::Reference {
            offset: 3.,
            other: None,
            local: ([0.; 3], [0.; 3]),
            usage: Box::new(SketchPlaneUse::Draw),
        },
    };
    check(
        &mut engine,
        Solid::OnFace(Box::new(reference_plane)),
        "pick",
    );
    let old_edges = mesh.project_edges(&face, frame).unwrap();
    let after = engine.build(&second).unwrap();
    let new_edges = after.project_edges(&face, frame).unwrap();
    let projected = old_edges
        .iter()
        .find(|e| e.name.faces == edge.faces)
        .unwrap();
    for name in [projected.name.clone(), projected.corner(true).unwrap().name] {
        let sketch = ReferenceSketch {
            origin: None,
            geometry: SketchGeometry {
                origin: None,
                points: vec![(1, [0., 0.]), (2, [0., 1.])],
                curves: vec![(1, Curve::Line { a: 1, b: 2 })],
                constraints: vec![],
            },
            curves: vec![(1, Some(1), name)],
            sources: vec![],
            outlines: vec![],
            dimensions: vec![],
            axis: None,
            path: None,
        };
        sketch
            .evaluate(&old_edges)
            .expect("the original cube supplies this reference");
        let error = sketch.evaluate(&new_edges).unwrap_err();
        // A lost curve, whose repair the model names by where the sketch is (delete4, ruling 2).
        assert!(
            error.message.contains("gone") && error.is_lost_curve(),
            "{}", error.message
        );
    }
}
