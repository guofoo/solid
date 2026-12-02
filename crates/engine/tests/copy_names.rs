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
            };
            assert!(
                engine
                    .build(&mirror.clone().solid(input).unwrap())
                    .unwrap()
                    .exact
            );
            let swapped = remove(twins.clone(), start);
            let after = engine.build(&swapped).unwrap();
            assert!(after.resolve_sketch_plane(&support, &grid, plane).unwrap_err().message.contains("Pick a flat face"));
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
