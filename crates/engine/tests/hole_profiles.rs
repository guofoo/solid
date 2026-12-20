use solid_engine::*;
use std::f64::consts::PI;

fn hole(shape: HoleShape, drill: f64, depth: Option<f64>) -> Solid {
    Solid::Hole {
        solid: Box::new(
            Solid::Box {
                size: [80., 24., 60.],
            }
            .tagged(NodeTag::new(1, "Plate")),
        ),
        at: FacePick {
            point: [12., 12., 0.],
            normal: [0., 1., 0.],
        },
        shape,
        diameter: drill,
        depth,
    }
    .tagged(NodeTag::new(2, "Hole"))
}

#[test]
fn blind_and_through_remove_the_shaft_plus_only_the_recess_and_name_each_surface() {
    let mut engine = MeshEngine::new();
    for depth in [None, Some(14.)] {
        for (shape, d, extra, roles) in [
            (HoleShape::Straight, 2.5, 0., vec!["wall"]),
            (
                HoleShape::Counterbore {
                    diameter: 15.,
                    depth: 8.6,
                },
                9.,
                PI * (7.5_f64.powi(2) - 4.5_f64.powi(2)) * 8.6,
                vec!["wall", "counterbore wall", "counterbore floor"],
            ),
            (
                HoleShape::Countersink {
                    diameter: 16.,
                    angle: 90.,
                },
                8.,
                PI * 4. * (64. + 32. + 16.) / 3. - PI * 16. * 4.,
                vec!["wall", "countersink cone"],
            ),
        ] {
            let mesh = engine.build(&hole(shape, d, depth)).unwrap();
            assert!(mesh.exact, "{shape:?}");
            let expected = 80. * 24. * 60. - PI * (d / 2.).powi(2) * depth.unwrap_or(24.) - extra;
            assert!(
                (mesh.volume - expected).abs() < 0.0005,
                "{shape:?}: {} vs {expected}",
                mesh.volume
            );
            let names: Vec<_> = mesh
                .face_names
                .iter()
                .flatten()
                .flat_map(|n| &n.faces)
                .filter(|f| f.item == 2)
                .map(|f| f.role.as_str())
                .collect();
            for role in roles {
                assert!(names.contains(&role), "{shape:?} {names:?} lacks {role}");
            }
        }
    }
}

#[test]
fn a_counterbore_rim_chamfer_survives_a_metric_size_change() {
    let mut engine = MeshEngine::new();
    let rim = |drill, bore, depth, tag| {
        Solid::Chamfer {
            solid: Box::new(hole(
                HoleShape::Counterbore {
                    diameter: bore,
                    depth,
                },
                drill,
                None,
            )),
            size: 0.5,
            edges: vec![[19.5, 12., 0.]],
        }
        .tagged(tag)
    };
    let mut tag = NodeTag::new(3, "Chamfer");
    tag.capture = true;
    let first = engine.build(&rim(9., 15., 8.6, tag.clone())).unwrap();
    assert!(first.exact && first.captured[0].is_some());
    tag.picks = first.captured.clone();
    tag.capture = false;
    let changed = engine.build(&rim(11., 18., 10.8, tag)).unwrap();
    let annulus = PI * (9. * 0.5_f64.powi(2) + 0.5_f64.powi(3) / 3.);
    let expected = 80. * 24. * 60. - PI * (5.5_f64.powi(2) * 24. + (81. - 5.5_f64.powi(2)) * 10.8) - annulus;
    assert!(
        changed.exact && (changed.volume - expected).abs() < 0.0005,
        "{} {expected}",
        changed.volume
    );
}

#[test]
fn mirrors_and_bolt_circles_copy_the_whole_drill_profile() {
    let mut engine = MeshEngine::new();
    for shape in [
        HoleShape::Straight,
        HoleShape::Counterbore {
            diameter: 8.,
            depth: 3.,
        },
        HoleShape::Countersink {
            diameter: 8.,
            angle: 70.,
        },
    ] {
        let diameter = 4.;
        let seed = hole(shape, diameter, Some(12.));
        let removed = PI * 4. * 12.
            + match shape {
                HoleShape::Counterbore { .. } => PI * 12. * 3.,
                HoleShape::Countersink { angle, .. } => {
                    PI * (2. / (angle.to_radians() / 2.).tan()) * ((16. + 8. + 4.) / 3. - 4.)
                }
                _ => 0.,
            };
        for (operation, count) in [
            (
                RepeatOperation::Mirror {
                    plane: Plane3::Yz,
                    offset: 0.,
                    keep: true,
                },
                2.,
            ),
            (
                RepeatOperation::Pattern {
                    step: PatternStep::About {
                        center: [0.; 3],
                        axis: [0., 1., 0.],
                        degrees: 60.,
                    },
                    count: 6,
                },
                6.,
            ),
        ] {
            let repeat = Repeat {
                operation,
                position: [0.; 3],
                rotation: [0.; 3],
                whole_body: false,
                seed: None,
                name: solid_engine::RepeatName { label: "Pattern 1".into(), kind: solid_engine::RepeatKind::Uncounted },
            };
            let m = engine.build(&repeat.solid(seed.clone()).unwrap()).unwrap();
            let expected = 80. * 24. * 60. - count * removed;
            assert!(
                m.exact && (m.volume - expected).abs() < 0.0005,
                "{shape:?} {} {expected}",
                m.volume
            );
        }
    }
}

#[test]
fn a_recess_cannot_invert_its_radii_or_extend_past_the_pilot() {
    let mut engine = MeshEngine::new();
    for (shape, refusal) in [
        (HoleShape::Counterbore { diameter: 4., depth: 1. }, FeatureRefusal::RecessDiameter),
        (HoleShape::Counterbore { diameter: 6., depth: 8. }, FeatureRefusal::RecessDepth),
        (HoleShape::Countersink { diameter: 6., angle: 180. }, FeatureRefusal::CountersinkAngle),
        (HoleShape::Countersink { diameter: 12., angle: 20. }, FeatureRefusal::RecessDepth),
    ] {
        let solid = hole(shape, 4., Some(5.));
        for error in [
            engine.build(&solid).unwrap_err(),
            MeshEngine::mesh_only().build(&solid).unwrap_err(),
        ] {
            assert_eq!(error.feature_refusal(), Some(refusal));
            assert_eq!(error.message, refusal.message());
        }
        let result = StepFile::default().add("Hole", &solid, [0.; 3], [0.; 3]);
        assert!(matches!(result, Err(StepError::Omitted(StepOmission::Failed(error)))
            if error.feature_refusal() == Some(refusal)));
    }
}

#[test]
fn repeated_recesses_keep_their_surface_role_and_their_copy() {
    let mut engine = MeshEngine::new();
    let repeat = Repeat {
        operation: RepeatOperation::Pattern {
            step: PatternStep::Linear([-24., 0., 0.]),
            count: 2,
        },
        position: [0.; 3],
        rotation: [0.; 3],
        whole_body: false,
        seed: None,
        name: solid_engine::RepeatName { label: "Pattern 1".into(), kind: solid_engine::RepeatKind::Uncounted },
    };
    for (shape, roles) in [
        (HoleShape::Counterbore { diameter: 10., depth: 3. }, &["counterbore wall", "counterbore floor"][..]),
        (HoleShape::Countersink { diameter: 10., angle: 90. }, &["countersink cone"][..]),
    ] {
        for depth in [None, Some(8.)] {
            let row = repeat.clone().solid_for(hole(shape, 4., depth), Some(3)).unwrap();
            let mesh = engine.build(&row.tagged(NodeTag::new(3, "Row"))).unwrap();
            assert!(mesh.exact);
            for &role in roles {
                let mut slots = Vec::new();
                for (index, name) in mesh.face_names.iter().enumerate() {
                    let Some(name) = name else { continue };
                    for surface in name.faces.iter().filter(|s| s.item == 2 && s.role == role) {
                        let instance = surface.parents.iter().find(|p| p.item == 3).expect(role);
                        slots.push(instance.role.as_str());
                        assert_eq!(mesh.named_face_index(name).unwrap(), index);
                    }
                }
                slots.sort_unstable();
                assert_eq!(slots, ["instance 0", "instance 1"], "{role}, depth {depth:?}");
            }
        }
    }
}

#[test]
fn radial_drills_on_a_cylinder_always_identify_the_curved_entry() {
    let mut engine = MeshEngine::new();
    let reason = "a hole on a curved face needs a flat entry for an exact cut";
    for (shape, drill) in [
        (HoleShape::Counterbore { diameter: 8.,depth: 3. },4.),
        (HoleShape::Countersink { diameter: 8.,angle: 90. },4.),
        (HoleShape::Straight,4.), (HoleShape::Straight,3.3), // M4 tap drill
    ] {
        for degrees in [23_f64, 0., -37.] {
            let (s,c)=degrees.to_radians().sin_cos();
            let pick=FacePick { point:[20.*c,0.,20.*s],normal:[c,0.,s] };
            let stock=Box::new(Solid::Cylinder{radius:20.,top_radius:20.,height:40.});
            let single=Solid::Hole { solid:stock.clone(),shape,diameter:drill,depth:Some(7.),at:pick };
            let row=Solid::Holes {layout: Default::default(),solid:stock,shape,diameter:drill,depth:None,seed:Some(pick),picks:vec![pick],ends:vec![]};
            for recipe in [single,row] {
                let mesh=engine.build(&recipe).unwrap();
                assert!(!mesh.exact, "{degrees} degrees: {} (true radial counterbore: 50069.472528)",mesh.volume);
                assert_eq!(mesh.approximation_reason(),Some(reason));
            }
        }
    }
}
