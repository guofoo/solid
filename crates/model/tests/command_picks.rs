use solid_engine::{Engine, MeshEngine, Solid};
use solid_model::Document;

#[test]
fn a_disappearing_bracket_preview_edge_cannot_start_a_chamfer_or_fillet() {
    let doc = Document::from_json(include_str!("../../../samples/bracket.solid")).unwrap();
    let source = doc.tagged_solid_of(doc.roots()[0].id).unwrap();
    let mut engine = MeshEngine::for_command();
    let exact = MeshEngine::new().build(&source).unwrap();
    let preview = MeshEngine::mesh_only().build(&source).unwrap();
    let point = preview
        .edge_info
        .iter()
        .filter(|edge| edge.length < 0.015)
        .map(|e| e.middle)
        .find(|p| {
            exact.edge_at(*p).is_none()
                && (0..exact.edge_info.len()).all(|i| {
                    let q = exact.point_on_edge(i, *p).unwrap();
                    q.iter().zip(p).map(|(a, b)| (a - b).powi(2)).sum::<f64>() > 17. * 17.
                })
        })
        .unwrap();
    let source = Solid::Placed {
        solid: source.into(),
        position: [0.; 3],
        rotation: [0.; 3],
    };
    for (label, feature) in [
        (
            "Fillet",
            Solid::Fillet {
                solid: source.clone().into(),
                radius: 2.,
                edges: vec![point],
            },
        ),
        (
            "Chamfer",
            Solid::Chamfer {
                solid: source.clone().into(),
                size: 1.,
                edges: vec![point],
            },
        ),
    ] {
        let mut tag = doc.new_feature_tag(label);
        tag.capture = true;
        assert!(engine
            .build(&feature.tagged(tag))
            .err()
            .is_some_and(|e| e.message.contains("Pick") && e.message.contains("again")));
    }
}

#[test]
fn a_point_far_from_every_edge_is_refused_by_both_engines() {
    let recipe = Solid::Chamfer {
        solid: Solid::Box { size: [20.; 3] }.into(),
        size: 1.,
        edges: vec![[55., 0., 0.]],
    };
    for mut engine in [MeshEngine::new(), MeshEngine::mesh_only()] {
        assert!(engine.build(&recipe).unwrap_err().message.contains("again"));
    }
}

#[test]
fn a_new_face_command_cannot_project_a_distant_click_onto_mesh_stock() {
    use solid_engine::{FacePick, NodeTag};
    for stock in [Solid::Box { size: [20.; 3] }, Solid::Sphere { radius: 8. }] {
        let at = FacePick {
            point: [0., 100., 0.],
            normal: [0., 1., 0.],
        };
        for feature in [
            Solid::Hole {
                shape: Default::default(),
                solid: stock.clone().into(),
                diameter: 2.,
                depth: None,
                at,
            },
            Solid::Shell {
                solid: stock.clone().into(),
                thickness: 1.,
                open: vec![at],
            },
            Solid::Shell {
                solid: stock.clone().into(),
                thickness: 1.,
                open: vec![FacePick { point: [10., 0., 0.], normal: [1., 0., 0.] }, at],
            },
        ] {
            let mut tag = NodeTag::new(32, "Finish");
            tag.capture = true;
            let reason = MeshEngine::mesh_only()
                .build(&feature.tagged(tag))
                .unwrap_err()
                .message;
            assert!(reason.contains("Pick it again"), "{reason}");
        }
    }
}

#[test]
fn reopening_a_point_only_hole_does_not_drill_a_distant_parallel_face() {
    use solid_engine::FacePick;
    let h = Solid::Hole {
        shape: Default::default(),
        solid: Solid::Box { size: [20.; 3] }.into(),
        at: FacePick {
            point: [0., 100., 0.],
            normal: [0., 1., 0.],
        },
        diameter: 2.,
        depth: Some(3.),
    };
    for mut engine in [MeshEngine::mesh_only(), MeshEngine::new()] {
        let error = engine
            .build(&h)
            .err()
            .expect("a point-only hole found a plate 90 mm away");
        assert!(error.message.contains("Pick it again"), "{error}");
    }
}

#[test]
fn a_point_only_hole_and_pattern_seed_share_the_same_axial_limit() {
    use solid_engine::FacePick;
    for (gap, allowed) in [
        (-2., true),
        (-2.0001, false),
        (2., true),
        (2.0001, true),
        (10., true),
        (10.0001, false),
    ] {
        let at = FacePick {
            point: [0., 10. - gap, 0.],
            normal: [0., 1., 0.],
        };
        let stock = Solid::Box { size: [20.; 3] };
        for solid in [
            Solid::Hole {
                shape: Default::default(),
                solid: stock.clone().into(),
                at,
                diameter: 1.,
                depth: Some(3.),
            },
            Solid::Holes {
                layout: Default::default(),
                shape: Default::default(),
                solid: stock.into(),
                seed: Some(at),
                picks: vec![at],
                ends: vec![],
                diameter: 1.,
                depth: Some(3.),
            },
        ] {
            for mut engine in [MeshEngine::new(), MeshEngine::mesh_only()] {
                assert_eq!(
                    engine.build(&solid).is_ok(),
                    allowed,
                    "entry displacement {gap}"
                );
            }
        }
    }
}

#[test]
fn a_fresh_face_command_requires_the_picked_orientation_on_both_engines() {
    use solid_engine::{FacePick, NodeTag};
    let mut tag = NodeTag::new(6, "Hole");
    tag.capture = true;
    let h = Solid::Hole {
        shape: Default::default(),
        solid: Solid::Box {
            size: [20., 2., 20.],
        }
        .into(),
        at: FacePick {
            point: [0., -1., 0.],
            normal: [0., 1., 0.],
        },
        diameter: 1.,
        depth: Some(0.5),
    }
    .tagged(tag);
    for mut engine in [MeshEngine::mesh_only(), MeshEngine::for_command()] {
        let err = engine
            .build(&h)
            .err()
            .expect("the visible face points in the opposite direction");
        assert!(err.message.contains("Pick it again"));
    }
}
