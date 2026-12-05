use solid_engine::{Engine, FacePick, Mesh, MeshEngine, Plane3, SketchFrame};
use solid_model::{CombineMode, Document, Shape, ShapeKind};

fn mesh(doc: &Document, engine: &mut MeshEngine, id: u64) -> std::sync::Arc<Mesh> {
    let result = engine.build(&doc.tagged_solid_of(id).unwrap()).unwrap();
    assert!(result.exact);
    result
}

#[test]
fn a_mirror_follows_its_named_end_face_and_retains_the_plane_through_save_and_undo() {
    let mut doc = Document::new();
    let half = doc.add(ShapeKind::Box);
    let mut engine = MeshEngine::new();
    let source = mesh(&doc, &mut engine, half);
    let right = source
        .face_info
        .iter()
        .position(|f| f.normal == Some([1., 0., 0.]))
        .unwrap();
    let mirror = doc
        .mirror_on_face(half, source.face_name(right).unwrap().clone())
        .unwrap();
    let before = mesh(&doc, &mut engine, mirror);
    assert!((before.volume - 48_000.).abs() < 1e-6);
    assert!((before.centre[0] - 20.).abs() < 1e-8);
    let saved = doc.to_json();
    assert!(saved.contains("\"plane\": \"face\""));
    assert!(saved.contains("\"version\": 18,"));
    let old = saved.replace("\"version\": 18,", "\"version\": 15,");
    doc = Document::from_json(&old).unwrap();
    assert_eq!(doc.to_json(), saved);
    doc.set_shape(
        half,
        Shape::Box {
            width: 60.,
            height: 20.,
            depth: 30.,
        },
    );
    let after = mesh(&doc, &mut engine, mirror);
    assert!((after.volume - 72_000.).abs() < 1e-6);
    assert!((after.centre[0] - 30.).abs() < 1e-8);
    assert!(!doc.set_mirror_plane(mirror, Plane3::Yz, f64::NAN, true));
    assert_eq!(doc.item(mirror).unwrap().pick_names.len(), 1);
    assert!(doc.set_mirror_plane(mirror, Plane3::Yz, 0., true));
    assert!(doc.item(mirror).unwrap().pick_names.is_empty());
    assert!(doc.undo());
    assert_eq!(doc.item(mirror).unwrap().pick_names.len(), 1);
}

#[test]
fn six_bores_turn_about_the_named_cylinder_even_after_it_moves() {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(
        plate,
        Shape::Box {
            width: 110.,
            height: 10.,
            depth: 90.,
        },
    );
    doc.set_position(plate, [0., 5., 0.]);
    let boss = doc.add(ShapeKind::Cylinder);
    doc.set_shape(
        boss,
        Shape::Cylinder {
            radius: 8.,
            height: 10.,
        },
    );
    doc.set_position(boss, [12., 14., 5.]);
    let stock = doc.combine(CombineMode::Union, &[plate, boss]).unwrap();
    let seed = doc
        .hole(
            stock,
            4.,
            None,
            FacePick {
                point: [32., 10., 5.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    let mut engine = MeshEngine::new();
    let drilled = mesh(&doc, &mut engine, seed);
    let face = drilled
        .face_info
        .iter()
        .enumerate()
        .find_map(|(i, _)| {
            let cylinder = drilled.round_face(i)?;
            ((cylinder.diameter - 16.).abs() < 1e-8).then_some(i)
        })
        .expect("picked boss has a cylindrical axis");
    let row = doc
        .pattern_about_pick(seed, 360., 6, drilled.face_name(face).unwrap().clone())
        .unwrap();
    let saved = doc.to_json();
    assert!(saved.contains("\"version\": 18,"));
    let old = saved.replace("\"version\": 18,", "\"version\": 15,");
    doc = Document::from_json(&old).unwrap();
    assert_eq!(doc.to_json(), saved);
    for x in [12., 16.] {
        doc.set_position(boss, [x, 14., 5.]);
        let result = mesh(&doc, &mut engine, row);
        assert_eq!(result.hole_row.unwrap().entries, 6);
        assert!(
            (result.hole_row.unwrap().entries as f64 * 40. * std::f64::consts::PI + result.volume
                - 99_000.
                - 9. * 64. * std::f64::consts::PI)
                .abs()
                < 1e-5
        );
        for i in 0..6 {
            let a = i as f64 * std::f64::consts::TAU / 6.;
            let rim = [x + (32. - x) * a.cos() + 2., 10., 5. + (32. - x) * a.sin()];
            assert!(result.edge_at(rim).is_some(), "boss {x}, rim {rim:?}");
        }
    }
    doc.set_shape(
        boss,
        Shape::Box {
            width: 16.,
            height: 10.,
            depth: 16.,
        },
    );
    let reason = engine
        .build(&doc.tagged_solid_of(row).unwrap())
        .unwrap_err();
    assert!(
        reason.message.contains("gone") || reason.message.contains("cylindrical axis"),
        "{reason}"
    );
}

#[test]
fn a_straight_edge_can_be_a_circular_axis() {
    let mut doc = Document::new();
    let seed = doc.add(ShapeKind::Box);
    let mut engine = MeshEngine::new();
    let body = mesh(&doc, &mut engine, seed);
    let at = [20., 0., 15.];
    let edge = body.edge_at(at).unwrap();
    let row = doc
        .pattern_about_pick(seed, 360., 2, body.edge_name_at(edge as usize, at).unwrap())
        .unwrap();
    let result = engine.build(&doc.tagged_solid_of(row).unwrap()).unwrap();
    assert!((result.volume - 48_000.).abs() < 1e-5);
    assert!((result.centre[0] - 20.).abs() < 1e-8 && (result.centre[2] - 15.).abs() < 1e-8);
}

#[test]
fn a_named_face_mirrors_holes_and_cuts_inside_the_original_stock() {
    for hole in [true, false] {
        let mut doc = Document::new();
        let plate = doc.add(ShapeKind::Box);
        doc.set_shape(
            plate,
            Shape::Box {
                width: 100.,
                height: 10.,
                depth: 60.,
            },
        );
        doc.set_position(plate, [0., 5., 0.]);
        let boss = doc.add(ShapeKind::Box);
        doc.set_shape(
            boss,
            Shape::Box {
                width: 20.,
                height: 10.,
                depth: 20.,
            },
        );
        doc.set_position(boss, [0., 14., 0.]);
        let stock = doc.combine(CombineMode::Union, &[plate, boss]).unwrap();
        let seed = if hole {
            doc.hole(
                stock,
                4.,
                None,
                FacePick {
                    point: [-25., 10., 15.],
                    normal: [0., 1., 0.],
                },
            )
            .unwrap()
        } else {
            let tool = doc.add(ShapeKind::Cylinder);
            doc.set_shape(
                tool,
                Shape::Cylinder {
                    radius: 2.,
                    height: 20.,
                },
            );
            doc.set_position(tool, [-25., 5., 15.]);
            doc.combine(CombineMode::Cut, &[stock, tool]).unwrap()
        };
        let mut engine = MeshEngine::new();
        let single = mesh(&doc, &mut engine, seed);
        let face = single
            .face_info
            .iter()
            .enumerate()
            .position(|(i, f)| single.face_owner(i) == Some(boss) && f.normal == Some([1., 0., 0.]))
            .unwrap();
        let mirror = doc
            .mirror_on_face(seed, single.face_name(face).unwrap().clone())
            .unwrap();
        assert_eq!(doc.item(mirror).unwrap().kind.whole_body(), Some(false));
        for (boss_x, copy_x) in [(0., 45.), (-2., 41.)] {
            doc.set_position(boss, [boss_x, 14., 0.]);
            let result = mesh(&doc, &mut engine, mirror);
            assert!((result.volume - single.volume + std::f64::consts::PI * 40.).abs() < 1e-6);
            assert!(result.edge_at([-23., 10., 15.]).is_some());
            assert!(result.edge_at([copy_x + 2., 10., 15.]).is_some());
        }
        assert!(doc.set_suppressed(stock, true));
        let error = engine
            .build(&doc.tagged_solid_of(mirror).unwrap())
            .unwrap_err();
        assert!(
            error.message.contains("right of Box 2") && error.message.contains("gone"),
            "{error}"
        );
    }
}

#[test]
fn attachments_outlines_and_named_repeats_keep_their_records_with_density() {
    let mut doc = Document::new();
    let half = doc.add(ShapeKind::Box);
    let mut engine = MeshEngine::new();
    let body = mesh(&doc, &mut engine, half);
    let end = body.face_at([20., 0., 0.], [1., 0., 0.]).unwrap() as usize;
    let (name, grid, plane) = body.sketch_support(end).unwrap();
    let SketchFrame {
        position, rotation, ..
    } = body.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, half, name, grid, plane, (position, rotation))
        .unwrap();
    for minimum in [16, 17] {
        if minimum == 17 {
            let open = doc.add_sketch(solid_engine::Plane::Xy);
            doc.sketch_add(
                open,
                solid_engine::Outline::Rect {
                    center: [0.; 2],
                    size: [12., 10.],
                },
            )
            .unwrap();
            doc.extrude(open, 5.).unwrap();
            doc.sketch_remove_curve(open, 1).unwrap();
        }
        for (density, version) in [(1., minimum), (7.85, 18), (1., minimum)] {
            doc.set_density(half, density);
            let file = doc.to_json();
            assert!(file.contains(&format!("\"version\": {version},")));
            let opened = Document::from_json(&file).unwrap();
            assert_eq!(opened.items(), doc.items());
            assert_eq!(opened.to_json(), file);
        }
    }
    let repeat = doc.mirror_on_face(half, body.face_name(end).unwrap().clone()).unwrap();
    for density in [1., 7.85] {
        doc.set_density(repeat, density);
        let file = doc.to_json();
        assert!(file.contains("\"version\": 18,"));
        let opened = Document::from_json(&file).unwrap();
        assert_eq!(opened.items(), doc.items());
        assert_eq!(opened.to_json(), file);
    }
}

#[test]
fn a_duplicated_picked_pattern_or_mirror_keeps_only_its_own_generators() {
    for mirror in [false, true] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        let mut engine = MeshEngine::new();
        let seed = mesh(&doc, &mut engine, stock);
        let root = if mirror {
            let face = seed.face_at([20., 0., 0.], [1., 0., 0.]).unwrap() as usize;
            doc.mirror_on_face(stock, seed.face_name(face).unwrap().clone()).unwrap()
        } else {
            let point = [0., 10., 15.];
            let edge = seed.edge_at(point).unwrap() as usize;
            doc.pattern_on_edge(stock, 50., 2, seed.straight_edge_name(edge).unwrap()).unwrap()
        };
        let copy = doc.duplicate(&[root])[0];
        let copy_stock = doc.inputs_of(copy)[0].id;
        doc.remove(&[root]);
        let reopened = Document::from_json(&doc.to_json()).unwrap();
        let name = reopened.item(copy).unwrap().pick_names[0].as_ref().unwrap();
        assert!(name.faces.iter().chain(name.ends.iter().flatten()).all(|f| f.item == copy_stock));
        let built = mesh(&reopened, &mut engine, copy);
        assert!((built.volume - 48_000.).abs() < 1e-6);
        let right = reopened.item(copy).unwrap().position[0] + built.exact_bounds.unwrap()[1][0];
        let next = doc.add(ShapeKind::Box);
        assert!(doc.item(next).unwrap().position[0] - 20. >= right + 19.999, "mirror={mirror}");
    }
}

#[test]
fn a_picked_mirrors_signed_offset_follows_the_normal_across_vertical() {
    for offset in [-3., 3.] {
        let mut doc = Document::new();
        let seed = doc.add(ShapeKind::Box);
        doc.set_position(seed,[0.;3]);
        let mut engine = MeshEngine::new();
        let source = mesh(&doc,&mut engine,seed);
        let right = source.face_at([20.,0.,0.],[1.,0.,0.]).unwrap();
        let image = doc.mirror_on_face(seed,source.face_name(right as usize).unwrap().clone()).unwrap();
        assert!(doc.set_mirror(image,Plane3::Yz,offset,false));
        for degrees in [89.99_f64,90.,90.01] {
            doc.set_rotation(seed,[0.,0.,degrees]);
            let result = mesh(&doc,&mut engine,image);
            let (sin,cos) = degrees.to_radians().sin_cos();
            let expected = [cos,sin,0.].map(|n| 2.*(20.+offset)*n);
            for (actual,want) in result.centre.into_iter().zip(expected) {
                assert!((actual-want).abs() < 1e-7,"{degrees}, {offset}, {:?}",result.centre);
            }
        }
    }
}

#[test]
fn a_partial_turn_about_a_cylinder_follows_its_directed_axis_as_it_tilts() {
    let mut doc = Document::new();
    let pin = doc.add(ShapeKind::Cylinder);
    doc.set_position(pin,[0.;3]);
    let seed = doc.hole(pin,2.,None,FacePick { point:[7.,20.,0.], normal:[0.,1.,0.] }).unwrap();
    let mut engine = MeshEngine::new();
    let source = mesh(&doc,&mut engine,seed);
    let wall = source.face_info.iter().enumerate().find_map(|(i,_)| {
        (source.round_face(i)?.diameter > 25.).then_some(i)
    }).unwrap();
    let row = doc.pattern_about_pick(seed,90.,2,source.face_name(wall).unwrap().clone()).unwrap();
    let mut previous: Option<f64> = None;
    for degrees in [-0.01,0.,0.01] {
        doc.set_rotation(seed,[0.,0.,degrees]);
        let result = mesh(&doc,&mut engine,row);
        let centers: Vec<_> = (0..result.face_info.len()).filter_map(|i| result.round_face(i))
            .filter(|f| (f.diameter-2.).abs() < 1e-7).map(|f| f.center).collect();
        let new_z = centers.iter().map(|c| c[2]).find(|z| z.abs() > 6.).expect("the second bore is a quarter turn away");
        if let Some(z) = previous { assert!((new_z-z).abs() < 0.01); }
        previous = Some(new_z);
    }
}

#[test]
fn a_named_copy_survives_reopening_and_duplicate_remaps_the_repeat_as_well_as_the_box() {
    use solid_model::{Axis,PatternKind};
    let mut doc=Document::new();
    let cube=doc.add(ShapeKind::Box);
    let row=doc.pattern(cube, PatternKind::Linear {axis:Axis::X,spacing:80.,count:2}).unwrap();
    let mut engine=MeshEngine::new();
    let body=mesh(&doc,&mut engine,row);
    let edge=body.edge_info.iter().find(|e| e.middle[0] > 60.).unwrap().middle;
    let picked=body.edge_name_at(body.edge_at(edge).unwrap() as usize,edge).unwrap();
    let finish=doc.chamfer(row,1.,vec![edge]).unwrap();
    doc.set_pick_names(finish, vec![Some(picked.clone())]);
    let original=mesh(&doc,&mut engine,finish);
    let mut opened=Document::from_json(&doc.to_json()).unwrap();
    assert_eq!(opened.item(finish).unwrap().pick_names[0],Some(picked));
    let copy=opened.duplicate(&[finish])[0];
    let copied=mesh(&opened,&mut engine,copy);
    assert!((original.volume-copied.volume).abs()<1e-5);
    let copy_row=opened.inputs_of(copy)[0].id;
    let copied_input=mesh(&opened,&mut engine,copy_row);
    let name=opened.item(copy).unwrap().pick_names[0].as_ref().unwrap();
    assert!(copied_input.named_edge_index(name).is_ok());
    assert!(body.named_edge_index(name).is_err());
}

#[test]
fn a_cut_that_exchanges_the_original_box_for_its_duplicate_loses_the_original_pick() {
    let mut doc = Document::new();
    let first = doc.add(ShapeKind::Box);
    doc.set_shape(first, Shape::Box { width: 20., height: 20., depth: 20. });
    doc.set_position(first, [0.;3]);
    let copy = doc.duplicate(&[first])[0];
    doc.set_position(copy, [50., 0., 0.]);
    let both = doc.combine(CombineMode::Union, &[first, copy]).unwrap();
    let cutter = doc.add(ShapeKind::Box);
    doc.set_shape(cutter, Shape::Box { width: 24., height: 24., depth: 24. });
    doc.set_position(cutter, [50., 0., 0.]);
    let cut = doc.combine(CombineMode::Cut, &[both, cutter]).unwrap();
    let mut engine = MeshEngine::new();
    let before = mesh(&doc, &mut engine, cut);
    assert!((before.volume - 8000.).abs() < 1e-6);
    let face = before.face_at([10.,0.,0.], [1.,0.,0.]).unwrap() as usize;
    let pick = before.face_name(face).unwrap();
    assert_eq!(before.face_owner(face), Some(first));
    doc.set_position(cutter, [0.;3]);
    let after = mesh(&doc, &mut engine, cut);
    assert!((after.volume - 8000.).abs() < 1e-6);
    let other = after.face_at([60.,0.,0.], [1.,0.,0.]).unwrap() as usize;
    assert_eq!(after.face_owner(other), Some(copy));
    let message = after.named_face_index(pick).unwrap_err().message;
    assert!(message.contains("gone") && message.contains("saved pick needs a replacement"), "{message}");
}
