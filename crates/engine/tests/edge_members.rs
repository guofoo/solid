use solid_engine::{Engine, MeshEngine, NodeTag, Repeat, RepeatOperation, Solid};

#[test]
fn a_straight_edge_tangent_to_a_corner_round_measures_and_directs_patterns_by_itself() {
    let solid = Solid::Fillet {
        solid: Box::new(
            Solid::Box {
                size: [50., 20., 40.],
            }
            .tagged(NodeTag::new(1, "Stock")),
        ),
        edges: vec![[25., 0., 20.]],
        radius: 2.,
    }
    .tagged(NodeTag::new(2, "Round"));
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&solid).unwrap();
    assert!(mesh.exact);
    for (p, length) in [([0., 10., 20.], 48.), ([25., 10., 0.], 38.)] {
        let id = mesh.edge_at(p).unwrap() as usize;
        let name = mesh.edge_name_at(id, p).unwrap();
        assert_eq!(mesh.named_edge_index(&name).unwrap(), id);
        assert!(
            (mesh.edge_info[id].length - length).abs() < 1e-7,
            "{}",
            mesh.edge_info[id].length
        );
        assert!(mesh.straight_edge(id).is_some());
        for operation in [
            RepeatOperation::AlongEdge {
                name: Box::new(name.clone()),
                spacing: 70.,
                count: 2,
            },
            RepeatOperation::AboutPick {
                name: Box::new(name),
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
            let built = engine.build(&repeat.solid(solid.clone()).unwrap()).unwrap();
            assert!((built.volume - 2. * mesh.volume).abs() < 1.);
        }
    }
    let d = 2f64.sqrt();
    let arc = mesh.edge_at([23. + d, 10., 18. + d]).unwrap() as usize;
    assert!((mesh.edge_info[arc].length - std::f64::consts::PI).abs() < 1e-6);
    assert!(mesh.straight_edge(arc).is_none());
}

#[test]
fn picking_either_straight_member_finishes_the_same_tangent_chain() {
    let base = Solid::Fillet {
        solid: Box::new(Solid::Box {
            size: [50., 20., 40.],
        }),
        edges: vec![[25., 0., 20.]],
        radius: 2.,
    };
    let mut engine = MeshEngine::new();
    for bevel in [false, true] {
        let volumes = [[0., 10., 20.], [25., 10., 0.]].map(|p| {
            let solid = Box::new(base.clone());
            let edges = vec![p];
            let recipe = if bevel {
                Solid::Chamfer {
                    solid,
                    edges,
                    size: 0.5,
                }
            } else {
                Solid::Fillet {
                    solid,
                    edges,
                    radius: 0.5,
                }
            };
            engine.build(&recipe).unwrap().volume
        });
        assert!((volumes[0] - volumes[1]).abs() < 1e-5, "{volumes:?}");
    }
}
