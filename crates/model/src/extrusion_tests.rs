use crate::*;
use solid_engine::{Engine, MeshEngine, Outline};
use std::f64::consts::PI;

#[test]
fn the_cut_preview_is_the_committed_recipe_on_all_six_faces_of_moved_and_turned_stock() {
    for (normal, turn) in [
        ([0., 0., 1.], [0., 0., 0.]),
        ([0., 0., -1.], [0., 180., 0.]),
        ([0., 1., 0.], [-90., 0., 0.]),
        ([0., -1., 0.], [90., 0., 0.]),
        ([1., 0., 0.], [0., 90., 0.]),
        ([-1., 0., 0.], [0., -90., 0.]),
    ] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        doc.set_shape(stock, Shape::Box { width: 32., height: 22., depth: 24. });
        let pose = ([63., -27., 12.], [20., 35., -19.]);
        doc.set_position(stock, pose.0);
        doc.set_rotation(stock, pose.1);
        let half = [16., 11., 12.];
        let face = std::array::from_fn(|i| half[i] * normal[i]);
        let (at, rotate) = solid_engine::compose_placements(pose, (face, turn));
        let sketch = doc.add_sketch_placed(solid_engine::Plane::Xy, at, rotate).unwrap();
        doc.try_sketch_add(sketch, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();

        let initial = doc.to_json();
        let mut engine = MeshEngine::new();
        let validated = doc.draft_extrusion(CombineMode::Cut, stock, sketch).unwrap().build(&mut engine, &|| false).unwrap();
        assert!(validated.mesh().exact, "{normal:?}");
        assert!((validated.mesh().volume - (32. * 22. * 24. - 40. * PI)).abs() < 1e-4, "{normal:?}: {}", validated.mesh().volume);
        assert_eq!(doc.to_json(), initial);
        let preview = validated.mesh().clone();
        let (cut, _) = doc.commit_extrusion(validated).unwrap();
        let rebuilt = engine.build(&doc.solid_of(cut).unwrap()).unwrap();
        assert!(rebuilt.exact);
        assert_eq!(preview.volume, rebuilt.volume);
        assert_eq!(preview.exact_bounds, rebuilt.exact_bounds);
        assert!(doc.undo());
        // Allocated ids are never reused, including after Undo.
        assert_eq!(doc.items(), Document::from_json(&initial).unwrap().items());
    }
}

#[test]
fn a_cut_that_misses_or_has_been_superseded_never_changes_the_document() {
    let mut doc = Document::new();
    let body = doc.add(ShapeKind::Box);
    let sk = doc.add_sketch_placed(solid_engine::Plane::Xy, [1000., 0., 0.], [0.; 3]).unwrap();
    doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
    let before = doc.to_json();
    let mut engine = MeshEngine::new();
    let err = doc.draft_extrusion(CombineMode::Cut, body, sk).unwrap().build(&mut engine, &|| false).err().unwrap();
    assert!(err.message.contains("The cut removes no material"));
    assert_eq!(doc.to_json(), before);

    doc.set_position(sk, [0.; 3]);
    let validated = doc.draft_extrusion(CombineMode::Cut, body, sk).unwrap().build(&mut engine, &|| false).unwrap();
    doc.set_position(sk, [2., 0., 0.]);
    let after = doc.to_json();
    assert!(doc.commit_extrusion(validated).is_err());
    assert_eq!(doc.to_json(), after);
}

#[test]
fn a_face_sketch_cuts_inward_and_joins_outward_on_its_support() {
    use solid_engine::{FaceGrid, Plane};
    for mode in [CombineMode::Cut, CombineMode::Union] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        doc.set_shape(stock, Shape::Box { width: 40., height: 30., depth: 28. });
        doc.set_rotation(stock, [10., -30., 25.]);
        doc.set_position(stock, [20., 9., -13.]);
        let mut engine = MeshEngine::new();
        let mesh = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
        let face = mesh.face_info.iter().position(|f| f.normal == Some([0., 0., 1.])).unwrap();
        let name = mesh.face_name(face).unwrap().clone();
        let sketch = doc.add_sketch(Plane::Xy);
        let grid = FaceGrid { origin: [0., 0., 14.], u: [1., 0., 0.], normal: [0., 0., 1.] };
        doc.attach_sketch(sketch, stock, name, grid, Plane::Xy, (grid.origin, [0.; 3])).unwrap();
        doc.try_sketch_add(sketch, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();

        assert_eq!(doc.extrusion_inputs(mode, &[sketch], None), Ok(Some((sketch, stock))));
        let preview = doc.draft_extrusion(mode, stock, sketch).unwrap().build(&mut engine, &|| false).unwrap();
        let (root, _) = doc.commit_extrusion(preview).unwrap();
        let result = engine.build(&doc.solid_of(root).unwrap()).unwrap();
        let sign = if mode == CombineMode::Cut { -1. } else { 1. };
        assert!(result.exact);
        assert!((result.volume - (mesh.volume + sign * 40. * PI)).abs() < 1e-4, "{}", result.volume);
    }
}

#[test]
fn five_vents_cut_through_a_wall_at_every_thickness_and_blind_depth_stays_two() {
    use solid_engine::Plane;
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let put_wall = |doc: &mut Document, t: f64| {
        doc.set_shape(stock, Shape::Box { width: 80., height: 40., depth: t });
        doc.set_position(stock, [0., 0., -t/2.]);
    };
    put_wall(&mut doc, 2.);
    let sk = doc.add_sketch(Plane::Xy);
    for x in [-28., -14., 0., 14., 28.] {
        doc.try_sketch_add(sk, Outline::Rect { center: [x, 0.], size: [8., 2.] }).unwrap();
    }
    let (id, _) = doc.extrude_on_body(CombineMode::Cut, stock, sk, -2.).unwrap();
    let mut engine = MeshEngine::new();
    let volume = |doc: &Document, e: &mut MeshEngine| {
        let m = e.build(&doc.solid_of(id).unwrap()).unwrap();
        assert!(m.exact);
        m.volume
    };
    let blind = doc.to_json();
    assert!(!blind.contains("\"end\""));
    assert!(doc.set_extrusion_end(id, ExtrusionEnd::ThroughAll, None).is_ok());
    for t in [2., 3., 10.] {
        put_wall(&mut doc, t);
        assert!((volume(&doc, &mut engine) - (3200. - 80.) * t).abs() < 1e-6);
    }
    let through = doc.to_json();
    assert!(through.contains("\"version\": 22"));
    assert!(Document::from_json(&through.replace(r#""version": 22"#, r#""version": 21"#)).is_err());
    let mut opened = Document::from_json(&through).unwrap();
    assert_eq!(opened.to_json(), through);
    assert!((volume(&opened, &mut engine) - 31200.).abs() < 1e-6);
    opened.set_extrusion_depth(id, 2.).unwrap();
    assert!((volume(&opened, &mut engine) - (32000. - 80. * 2.)).abs() < 1e-6);
    assert!(opened.undo());
    assert!((volume(&opened, &mut engine) - 31200.).abs() < 1e-6);
    assert!(opened.redo());
    assert!(!opened.to_json().contains("\"end\""));
    assert!((volume(&Document::from_json(&blind).unwrap(), &mut engine) - 6240.).abs() < 1e-6);
}

#[test]
fn through_all_uses_the_cut_direction_unless_both_sides_is_set_and_reports_misses() {
    use solid_engine::Plane;
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.set_shape(stock, Shape::Box { width: 20., height: 20., depth: 20. });
    doc.set_position(stock, [0.; 3]);
    let sk = doc.add_sketch(Plane::Xy);
    let outline = doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
    let (id, tool) = doc.extrude_on_body(CombineMode::Cut, stock, sk, 2.).unwrap();
    doc.set_extrusion_end(id, ExtrusionEnd::ThroughAll, None).unwrap();
    let mut engine = MeshEngine::new();
    let build = |doc: &Document, e: &mut MeshEngine| {
        let m = e.build(&doc.solid_of(id).unwrap()).unwrap();
        assert!(m.exact, "{:?}", m.approximation_reason());
        m
    };
    assert!((build(&doc, &mut engine).volume - (8000. - 40. * PI)).abs() < 1e-4);
    assert!(doc.set_extrude_draft(tool, 5.).unwrap_err().contains("without draft"));
    assert!(doc.set_extrude(tool, 2., true));
    assert!((build(&doc, &mut engine).volume - (8000. - 80. * PI)).abs() < 1e-4);
    assert!(doc.sketch_set(sk, outline, Outline::Circle { center: [50., 0.], radius: 2. }));
    let missed = build(&doc, &mut engine);
    assert!((missed.volume - 8000.).abs() < 1e-7);
    assert_eq!(missed.combination.unwrap().unchanged_tool, Some(0));
}

fn enclosure(doc: &mut Document, height: f64, wall: f64) -> (ItemId, ItemId) {
    let box_id = doc.add(ShapeKind::Box);
    doc.set_shape(box_id, Shape::Box { width: 50., height: 40., depth: height });
    doc.set_position(box_id, [0., 0., height / 2.]);
    let top = solid_engine::FacePick { point: [0., 0., height / 2.], normal: [0., 0., 1.] };
    let face = face_with_normal(&mut MeshEngine::new(), doc, box_id, top.normal);
    let shell = doc.shell(box_id, wall, Some(top)).unwrap();
    doc.set_pick_names(shell, vec![Some(face)]);
    (box_id, shell)
}

fn check_volume(engine: &mut MeshEngine, doc: &Document, id: ItemId, volume: f64) {
    let mesh = engine.build(&doc.solid_of(id).unwrap()).unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    assert!((mesh.volume - volume).abs() < 1e-4, "expected {volume}, got {}", mesh.volume);
}

fn face_with_normal(engine: &mut MeshEngine, doc: &Document, id: ItemId, normal: [f64; 3]) -> solid_engine::PickName {
    let mesh = engine.build(&doc.tagged_solid_of(id).unwrap()).unwrap();
    let i = mesh.face_info.iter().position(|f| f.normal == Some(normal)).unwrap();
    mesh.face_name(i).unwrap().clone()
}

#[test]
fn a_boss_reaches_the_named_rim_as_the_enclosure_grows_and_reports_a_removed_rim() {
    use solid_engine::Plane;
    let mut doc = Document::new();
    let (box_id, shell) = enclosure(&mut doc, 30., 2.);
    let clip = doc.add(ShapeKind::Box);
    doc.set_shape(clip, Shape::Box { width: 52., height: 42., depth: 10. });
    doc.set_position(clip, [0., 0., 41.]);
    let stock = doc.combine(CombineMode::Cut, &[shell, clip]).unwrap();
    assert!(doc.set_suppressed(stock, true));
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., 2.], [0.; 3]).unwrap();
    doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 4. }).unwrap();
    let mut engine = MeshEngine::new();
    let rim = face_with_normal(&mut engine, &doc, stock, [0., 0., 1.]);
    let (boss, tool) = doc.extrude_on_body(CombineMode::Union, stock, sk, 10.).unwrap();
    assert!(doc.set_extrusion_end(boss, ExtrusionEnd::UpToFace, None).is_err());
    assert!(doc.set_extrude(tool, 10., true));
    assert!(doc.set_extrusion_end(boss, ExtrusionEnd::UpToFace, Some(rim.clone())).is_err());
    assert!(doc.set_extrude(tool, 10., false));
    doc.set_extrusion_end(boss, ExtrusionEnd::UpToFace, Some(rim.clone())).unwrap();
    assert!(!doc.set_extrude(tool, 10., true));

    for height in [30., 40.] {
        doc.set_shape(box_id, Shape::Box { width: 50., height: 40., depth: height });
        doc.set_position(shell, [0., 0., height / 2.]);
        let total = 2000. * height - (46. * 36. - 16. * PI) * (height - 2.);
        let saved = doc.to_json();
        check_volume(&mut engine, &doc, boss, total);
        assert_eq!(doc.to_json(), saved);
        let invalid: Vec<_> = saved.lines().filter(|line| !line.contains(r#""pick_names""#)).collect();
        let invalid = invalid.join("\n");
        assert!(Document::from_json(&invalid).err().unwrap().contains("Up to Face target"));
        check_volume(&mut engine, &Document::from_json(&saved).unwrap(), boss, total);
    }
    assert!(doc.set_suppressed(stock, false));
    let err = engine.build(&doc.solid_of(boss).unwrap()).unwrap_err();
    assert!(err.message.contains("is gone"), "{}", err.message);
    assert!(err.message.contains(&rim.description), "{}", err.message);
    let recovery = doc.build_history(boss, &mut engine, &|| false).unwrap();
    assert!(recovery.omitted.contains(&boss));
    assert!((recovery.rows[&boss].mesh.as_ref().unwrap().volume
        - recovery.rows[&stock].mesh.as_ref().unwrap().volume).abs() < 1e-8);
    assert!(recovery.rows[&boss].reason().unwrap().contains(&rim.description));
}

#[test]
fn a_cut_to_a_slanted_flat_face_finishes_every_ray_on_the_named_plane() {
    use solid_engine::Plane;
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.set_shape(stock, Shape::Box { width: 40., height: 40., depth: 20. });
    doc.set_position(stock, [0.; 3]);
    doc.set_rotation(stock, [20., 0., 0.]);
    let sk = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sk, Outline::Rect { center: [0., 0.], size: [8., 6.] }).unwrap();
    let mut engine = MeshEngine::new();
    let face = face_with_normal(&mut engine, &doc, stock, [0., 0., 1.]);
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, sk, 2.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(face)).unwrap();
    check_volume(&mut engine, &doc, cut, 32000. - 48. * 10. / 20_f64.to_radians().cos());
}

#[test]
fn up_to_next_opens_just_the_first_wall_of_an_exact_shell_at_two_and_five() {
    use solid_engine::Plane;
    let mut doc = Document::new();
    let (_, shell) = enclosure(&mut doc, 30., 2.);
    let sk = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sk, Outline::Circle { center: [5., 2.], radius: 3. }).unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, shell, sk, 10.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
    let mut engine = MeshEngine::new();
    for t in [2., 5.] {
        doc.set_shell(shell, t);
        let total = 50. * 40. * 30. - (50. - 2. * t) * (40. - 2. * t) * (30. - t) - 9. * PI * t;
        check_volume(&mut engine, &doc, cut, total);
        check_volume(&mut engine, &Document::from_json(&doc.to_json()).unwrap(), cut, total);
    }
}

#[test]
fn up_to_next_joins_at_first_contact_but_declines_an_incomplete_or_stepped_boundary() {
    use solid_engine::Plane;
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.set_shape(stock, Shape::Box { width: 20., height: 20., depth: 20. });
    doc.set_position(stock, [0.; 3]);
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., -15.], [0.; 3]).unwrap();
    let outline = doc.try_sketch_add(sk, Outline::Rect { center: [0., 0.], size: [4., 4.] }).unwrap();
    let (boss, _) = doc.extrude_on_body(CombineMode::Union, stock, sk, 10.).unwrap();
    assert!(doc.set_extrusion_end(boss, ExtrusionEnd::ThroughAll, None).is_err());
    doc.set_extrusion_end(boss, ExtrusionEnd::UpToNext, None).unwrap();
    let mut engine = MeshEngine::new();
    check_volume(&mut engine, &doc, boss, 8000. + 16. * 5.);
    assert!(doc.sketch_set(sk, outline, Outline::Rect { center: [8.5, 0.], size: [4., 4.] }));
    let failed = engine.build(&doc.solid_of(boss).unwrap()).unwrap_err();
    assert!(failed.message.contains("whole profile"), "{}", failed.message);

    let mut stepped = Document::new();
    let (_, shell) = enclosure(&mut stepped, 30., 2.);
    let sk = stepped.add_sketch(Plane::Xy);
    stepped.try_sketch_add(sk, Outline::Rect { center: [23., 0.], size: [3., 4.] }).unwrap();
    let (cut, _) = stepped.extrude_on_body(CombineMode::Cut, shell, sk, 10.).unwrap();
    stepped.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
    // On the open tray these two thicknesses have a common stop beyond the rim.
    let stock_volume = 50. * 40. * 30. - 46. * 36. * 28.;
    check_volume(&mut engine, &stepped, cut, stock_volume - 1.5 * 4. * (2. + 30.));

    // Put a lid behind the floor but below the rim. Now material is re-entered
    // while the other half of the same cutter is still in the tall side wall.
    assert!(stepped.undo()); // End
    assert!(stepped.undo()); // Cut and its tool
    let lid = stepped.add(ShapeKind::Box);
    stepped.set_shape(lid, Shape::Box { width: 48., height: 38., depth: 2. });
    stepped.set_position(lid, [0., 0., 20.]);
    let stock = stepped.combine(CombineMode::Union, &[shell, lid]).unwrap();
    let (blocked, _) = stepped.extrude_on_body(CombineMode::Cut, stock, sk, 10.).unwrap();
    stepped.set_extrusion_end(blocked, ExtrusionEnd::UpToNext, None).unwrap();
    let failed = engine.build(&stepped.solid_of(blocked).unwrap()).unwrap_err();
    assert!(failed.message.contains("Blind or Up to Face"), "{failed}");
    assert!(failed.message.contains("whole profile"), "{}", failed.message);
}

#[test]
fn an_unattached_sketch_cuts_the_surface_beneath_it_instead_of_a_distant_wall_above() {
    use solid_engine::Plane;
    let mut doc = Document::new();
    let mut parts = Vec::new();
    for (width, depth, x, z) in [(20., 5., 0., -2.5), (20., 4., 0., 6.), (2., 13., 11., 1.5)] {
        let part = doc.add(ShapeKind::Box);
        doc.set_shape(part, Shape::Box { width, height: 20., depth });
        doc.set_position(part, [x, 0., z]);
        parts.push(part);
    }
    let stock = doc.combine(CombineMode::Union, &parts).unwrap();
    let sk = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sk, Outline::Rect { center: [0., 0.], size: [2., 2.] }).unwrap();
    let mut engine = MeshEngine::new();
    let preview = doc.draft_extrusion(CombineMode::Cut, stock, sk).unwrap().build(&mut engine, &|| false).unwrap();
    let (result, tool) = doc.commit_extrusion(preview).unwrap();
    assert!(matches!(doc.item(tool).unwrap().kind, Kind::Extrude { height: -10., .. }));
    check_volume(&mut engine, &doc, result, 20. * 20. * 9. + 2. * 20. * 13. - 4. * 5.);
}

#[test]
fn a_rolled_back_cut_is_validated_against_the_body_after_a_failed_predecessor_is_omitted() {
    use solid_engine::Plane;
    let mut doc = Document::new();
    let box_id = doc.add(ShapeKind::Box);
    let failed = doc.hole(box_id, 3., None, solid_engine::FacePick {
        point: [0., 500., 0.], normal: [0., 1., 0.],
    }).unwrap();
    let later = doc.hole(failed, 2., None, solid_engine::FacePick {
        point: [0., 10., 0.], normal: [0., 1., 0.],
    }).unwrap();
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 10., 15.], [0.; 3]).unwrap();
    doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
    let mut engine = MeshEngine::new();
    let stock = doc.history_input(later).unwrap();
    assert_eq!(stock, failed);
    assert!(doc.extrusion_inputs(CombineMode::Cut, &[sk, stock], None).is_err());
    assert_eq!(doc.extrusion_inputs(CombineMode::Cut, &[sk, stock], Some(stock)), Ok(Some((sk, stock))));
    let displayed = doc.build_history(stock, &mut engine, &|| false).unwrap();
    assert_eq!(displayed.omitted, [failed].into());
    assert!(doc.draft_extrusion(CombineMode::Cut, failed, sk).unwrap().build(&mut engine, &|| false).is_err());
    let draft = doc.draft_extrusion(CombineMode::Cut, failed, sk).unwrap().with_history(displayed.omitted);
    let valid = draft.build(&mut engine, &|| false).unwrap();
    let volume = valid.mesh().volume;
    assert!(valid.mesh().exact);
    assert!((volume - (24000. - 40. * PI)).abs() < 1e-4);
    let (id, _) = doc.commit_extrusion(valid).unwrap();
    assert_eq!(doc.history_input(later), Ok(id));
    let after = doc.build_history(later, &mut engine, &|| false).unwrap();
    assert_eq!(after.omitted, [failed].into());
    assert_eq!(after.rows[&id].mesh.as_ref().unwrap().volume, volume);
    assert!((after.rows[&later].mesh.as_ref().unwrap().volume - (volume - 20. * PI)).abs() < 1e-4);
    assert_eq!(doc.extrusion_reversed(id), Some(false));
    assert!(doc.set_extrusion_reversed(id, true));
    let reversed = doc.build_history(id, &mut engine, &|| false).unwrap();
    assert_eq!(reversed.omitted, [failed].into());
    assert_eq!(reversed.rows[&id].mesh.as_ref().unwrap().volume, 24000.);
    assert_eq!(reversed.rows[&id].mesh.as_ref().unwrap().combination.unwrap().unchanged_tool, Some(0));
    assert!(doc.undo());
    assert_eq!(doc.history_input(later), Ok(id));
    assert_eq!(doc.extrusion_reversed(id), Some(false));
}

#[test]
fn a_new_end_and_a_diameter_dimension_round_trip_together_at_the_newer_version() {
    use solid_engine::{Constraint::Diameter, Plane};
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 10., 15.], [0.; 3]).unwrap();
    doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
    let curve = doc.item(sk).unwrap().sketch().unwrap().curves[0].0;
    doc.sketch_constrain(sk, Diameter(curve, 4.)).unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, sk, -10.).unwrap();

    let blind = doc.to_json();
    assert!(blind.contains(r#""version": 21"#));
    assert_eq!(Document::from_json(&blind).unwrap().to_json(), blind);
    doc.set_extrusion_end(cut, ExtrusionEnd::ThroughAll, None).unwrap();
    let both = doc.to_json();
    assert!(both.contains(r#""version": 22"#));
    let opened = Document::from_json(&both).unwrap();
    assert_eq!(opened.to_json(), both);
    let mut engine = MeshEngine::new();
    let before = engine.build(&doc.solid_of(cut).unwrap()).unwrap();
    let after = engine.build(&opened.solid_of(cut).unwrap()).unwrap();
    assert!(before.exact && after.exact);
    assert_eq!(before.volume, after.volume);
    assert_eq!(format!("{:.3}", after.volume), format!("{:.3}", 24000. - 120. * PI));
}

#[test]
fn reversing_an_extrusion_preserves_its_depth_and_undo_restores_its_sign() {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(solid_engine::Plane::Xy);
    doc.sketch_add(sketch, solid_engine::Outline::Rect { center: [0.; 2], size: [8., 10.] }).unwrap();
    let boss = doc.extrude(sketch, 3.).unwrap();
    assert!(doc.set_extrusion_reversed(boss, true));
    let height = |doc: &Document| match doc.item(boss).unwrap().kind {
        Kind::Extrude { height, .. } => height,
        _ => unreachable!(),
    };
    assert_eq!(height(&doc), -3.);
    assert!(doc.undo());
    assert_eq!(height(&doc), 3.);
    assert!(doc.redo());
    assert_eq!(height(&Document::from_json(&doc.to_json()).unwrap()), -3.);
    assert!(doc.set_extrusion_reversed(boss, false));
    assert_eq!(height(&doc), 3.);
}

#[test]
fn reversing_a_blind_cut_flips_the_cavity_and_preserves_its_depth() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.set_shape(stock, Shape::Box { width: 20., height: 20., depth: 20. });
    doc.set_position(stock, [0.; 3]);
    let sketch = doc.add_sketch(solid_engine::Plane::Xy);
    doc.try_sketch_add(sketch, Outline::Rect { center: [0.; 2], size: [4., 3.] }).unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, sketch, -3.).unwrap();
    let mut engine = MeshEngine::new();
    let before = engine.build(&doc.solid_of(cut).unwrap()).unwrap();
    assert!(before.exact && before.centre[2] > 0.);
    assert!(doc.set_extrusion_reversed(cut, false));
    let settings = doc.extrusion_settings(cut).unwrap();
    assert_eq!(settings.height, 3.);
    assert_eq!(settings.end, ExtrusionEnd::Blind);
    let after = engine.build(&doc.solid_of(cut).unwrap()).unwrap();
    assert!(after.exact && after.centre[2] < 0.);
    assert!((after.volume - 7964.).abs() < 0.0005, "{}", after.volume);
    assert_eq!(before.volume, after.volume);
}

#[test]
fn editing_depth_keeps_the_side_for_a_joined_boss_cut_and_separate_extrusion() {
    for mode in [Some(CombineMode::Union), Some(CombineMode::Cut), None] {
        let mut doc = Document::new();
        let sketch = doc.add_sketch(solid_engine::Plane::Xy);
        doc.try_sketch_add(sketch, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
        let (feature, tool) = match mode {
            Some(mode) => {
                let stock = doc.add(ShapeKind::Box);
                doc.extrude_on_body(mode, stock, sketch, -10.).unwrap()
            }
            None => {
                let extrusion = doc.extrude(sketch, -10.).unwrap();
                (extrusion, extrusion)
            }
        };
        for (row, depth) in [(feature, 12.), (tool, 14.)] {
            doc.set_extrusion_depth(row, depth).unwrap();
            assert!(matches!(doc.item(tool).unwrap().kind, Kind::Extrude { height, .. } if height == -depth), "{mode:?}");
            let before = doc.to_json();
            let reason = doc.set_extrusion_depth(row, -15.).unwrap_err();
            assert!(reason.contains("Reverse Direction"), "{reason}");
            assert_eq!(doc.to_json(), before);
            assert!(doc.set_extrusion_depth(row, 0.).is_err());
            assert_eq!(doc.to_json(), before);
        }
    }
}

#[test]
fn a_new_cut_reverses_relative_to_the_side_chosen_by_the_command() {
    use solid_engine::{FaceGrid, Plane};

    // A face sketch supplies the inward direction. An unattached profile can
    // instead find immediate material in the positive direction.
    for attached in [true, false] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        doc.set_shape(stock, Shape::Box { width: 20., height: 20., depth: 20. });
        doc.set_position(stock, [0., 0., if attached { -10. } else { 10. }]);
        let sketch = doc.add_sketch(Plane::Xy);
        let mut engine = MeshEngine::new();
        if attached {
            let mesh = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
            let top = mesh.face_at([0., 0., 10.], [0., 0., 1.]).unwrap();
            let grid = FaceGrid { origin: [0., 0., 10.], u: [1., 0., 0.], normal: [0., 0., 1.] };
            doc.attach_sketch(sketch, stock, mesh.face_name(top as usize).unwrap().clone(), grid, Plane::Xy,
                (grid.origin, [0.; 3])).unwrap();
        }
        doc.try_sketch_add(sketch, Outline::Rect { center: [0.; 2], size: [4., 3.] }).unwrap();
        let cut = doc.draft_extrusion(CombineMode::Cut, stock, sketch).unwrap().build(&mut engine, &|| false).unwrap();
        let (result, tool) = doc.commit_extrusion(cut).unwrap();
        let signed = doc.extrusion_settings(result).unwrap().height;
        assert_eq!(signed, if attached { -10. } else { 10. });
        assert_eq!(doc.extrusion_reversed(result), Some(false));
        assert_eq!(doc.extrusion_reversed(tool), Some(false));
        let saved = doc.to_json();
        assert_eq!(saved.contains(r#""negative_default": true"#), attached);
        if attached {
            let wrong_version = saved.replace(r#""version": 28"#, r#""version": 27"#);
            assert!(Document::from_json(&wrong_version).is_err());
        }
        let mut doc = Document::from_json(&saved).unwrap();
        assert_eq!(doc.extrusion_reversed(result), Some(false));
        assert!(doc.set_extrusion_reversed(result, true), "reversing must change the cut's signed height");
        assert_eq!(doc.extrusion_settings(result).unwrap().height, -signed);
        assert_eq!(doc.extrusion_reversed(tool), Some(true));
        let reopened = Document::from_json(&doc.to_json()).unwrap();
        assert_eq!(reopened.extrusion_reversed(result), Some(true));
        assert!(doc.undo());
        assert_eq!(doc.extrusion_reversed(result), Some(false));
        assert!(doc.redo());
        assert_eq!(doc.extrusion_reversed(result), Some(true));
        assert!(doc.set_extrusion_reversed(tool, false));
        assert_eq!(doc.extrusion_settings(result).unwrap().height, signed);
    }
}

fn cut_with_stock_on_both_sides() -> (Document, ItemId, ItemId, ItemId) {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.set_shape(stock, Shape::Box { width: 20., height: 20., depth: 20. });
    doc.set_position(stock, [0., 0., 3.]);
    let sketch = doc.add_sketch(solid_engine::Plane::Xy);
    doc.try_sketch_add(sketch, Outline::Rect { center: [-4., 0.], size: [4., 3.] }).unwrap();
    let (cut, tool) = doc.extrude_on_body(CombineMode::Cut, stock, sketch, 2.).unwrap();
    (doc, stock, cut, tool)
}

#[test]
fn reverse_applies_to_each_automatic_end_and_keeps_both_sides_symmetric() {
    let mut engine = MeshEngine::new();
    let (mut doc, stock, cut, tool) = cut_with_stock_on_both_sides();
    for end in [ExtrusionEnd::ThroughAll, ExtrusionEnd::UpToNext] {
        doc.set_extrusion_end(cut, end, None).unwrap();
        assert_eq!(doc.extrusion_reversed(cut), Some(false));
        check_volume(&mut engine, &doc, cut, 8000. - 12. * 13.);
        assert!(doc.set_extrusion_reversed(cut, true));
        assert_eq!(doc.extrusion_settings(cut).unwrap().end, end);
        check_volume(&mut engine, &doc, cut, 8000. - 12. * 7.);
        assert!(doc.set_extrusion_reversed(cut, false));
    }

    let front = face_with_normal(&mut engine, &doc, stock, [0., 0., 1.]);
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(front)).unwrap();
    check_volume(&mut engine, &doc, cut, 8000. - 12. * 13.);
    assert!(doc.set_extrusion_reversed(cut, true));
    let failed = doc.build_history(cut, &mut engine, &|| false).unwrap();
    assert!(failed.rows[&cut].reason().unwrap().contains("ahead of the whole profile"));
    assert!(failed.omitted.contains(&cut));
    assert!(doc.undo());
    check_volume(&mut engine, &doc, cut, 8000. - 12. * 13.);

    for (end, volume) in [(ExtrusionEnd::Blind, 8000. - 12. * 2.), (ExtrusionEnd::ThroughAll, 8000. - 12. * 20.)] {
        doc.set_extrusion_end(cut, end, None).unwrap();
        assert!(doc.set_extrude(tool, 2., true));
        check_volume(&mut engine, &doc, cut, volume);
        assert!(doc.set_extrusion_reversed(cut, true));
        assert!(doc.extrusion_settings(cut).unwrap().both);
        check_volume(&mut engine, &doc, cut, volume);
        assert!(doc.set_extrusion_reversed(cut, false));
        assert!(doc.set_extrude(tool, 2., false));
    }
}

#[test]
fn reversing_a_seed_rebuilds_the_cut_in_its_mirror_and_pattern() {
    for mirror in [true, false] {
        let (mut doc, _, cut, _) = cut_with_stock_on_both_sides();
        doc.set_extrusion_end(cut, ExtrusionEnd::ThroughAll, None).unwrap();
        let repeated = if mirror {
            doc.mirror_with_mode(cut, Plane3::Yz, 0., true, false).unwrap()
        } else {
            doc.pattern(cut, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }).unwrap()
        };
        let mut engine = MeshEngine::new();
        check_volume(&mut engine, &doc, repeated, 8000. - 24. * 13.);
        assert!(doc.set_extrusion_reversed(cut, true));
        check_volume(&mut engine, &doc, repeated, 8000. - 24. * 7.);
        assert!(doc.undo());
        check_volume(&mut engine, &doc, repeated, 8000. - 24. * 13.);
        assert!(doc.redo());
        let reopened = Document::from_json(&doc.to_json()).unwrap();
        check_volume(&mut engine, &reopened, repeated, 8000. - 24. * 7.);
        assert_eq!(reopened.extrusion_reversed(cut), Some(true));
    }
}

#[test]
fn legacy_files_from_22_through_27_keep_their_signed_geometry_and_switch_state() {
    let (mut doc, _, cut, _) = cut_with_stock_on_both_sides();
    doc.set_extrusion_end(cut, ExtrusionEnd::ThroughAll, None).unwrap();
    assert!(doc.set_extrusion_reversed(cut, true));
    let old = doc.to_json();
    assert!(old.contains(r#""version": 22"#));
    let mut engine = MeshEngine::new();
    for version in 22..=27 {
        let json = old.replace(r#""version": 22"#, &format!(r#""version": {version}"#));
        let parsed = Document::from_json(&json).unwrap();
        assert_eq!(parsed.extrusion_reversed(cut), Some(true));
        assert_eq!(parsed.extrusion_settings(cut).unwrap().height, -2.);
        check_volume(&mut engine, &parsed, cut, 8000. - 12. * 7.);
    }
}

#[test]
fn up_to_next_uses_only_the_wall_met_by_vents_and_an_open_rim_notch() {
    use solid_engine::{FacePick, Plane, Segment};

    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.set_shape(stock, Shape::Box { width: 100., height: 40., depth: 70. });
    doc.set_position(stock, [0.; 3]);
    let corners = [-50., 50.].into_iter().flat_map(|x| [-35., 35.].map(|z| [x, 0., z])).collect();
    let rounded = doc.fillet(stock, 6., corners).unwrap();
    let mut engine = MeshEngine::new();
    let open = [0., 1., 0.];
    let face = face_with_normal(&mut engine, &doc, rounded, open);
    let shell = doc.shell(rounded, 3., Some(FacePick { point: [0., 20., 0.], normal: open })).unwrap();
    doc.set_pick_names(shell, vec![Some(face)]);
    assert!(engine.build(&doc.solid_of(shell).unwrap()).unwrap().exact);

    let vent = doc.add_sketch_placed(Plane::Xy, [0., 0., 35.], [0.; 3]).unwrap();
    for x in [-16., -8., 0., 8., 16.] {
        doc.try_sketch_add(vent, Outline::Rect { center: [x, 0.], size: [2., 15.] }).unwrap();
    }
    let base = doc.hole(shell, 5., None, FacePick { point: [0., -20., -4.], normal: [0., -1., 0.] }).unwrap();
    let (vents, _) = doc.extrude_on_body(CombineMode::Cut, base, vent, -10.).unwrap();
    doc.set_extrusion_end(vents, ExtrusionEnd::UpToNext, None).unwrap();

    let notching = doc.add_sketch_placed(Plane::Yz, [50., 0., 0.], [0.; 3]).unwrap();
    let notch_profile = |shift: f64| Outline::Path {
        start: [shift-5., 26.],
        segments: [[-5., 14.], [-2.5, 11.], [2.5, 11.], [5., 14.], [5., 26.], [-5., 26.]]
            .map(|[u, v]| Segment::Line { to: [u+shift, v] }).into(),
    };
    let outline = doc.try_sketch_add(notching, notch_profile(0.)).unwrap();
    let (notch, _) = doc.extrude_on_body(CombineMode::Cut, vents, notching, -10.).unwrap();
    doc.set_extrusion_end(notch, ExtrusionEnd::UpToNext, None).unwrap();
    for wall in [2_f64, 3.] {
        doc.set_shell(shell, wall);
        let shell_volume = (7000. - (4. - PI) * 36.) * 40.
            - ((100. - 2.*wall) * (70. - 2.*wall) - (4. - PI) * (6. - wall).powi(2)) * (40. - wall)
            - PI * 2.5_f64.powi(2) * wall;
        check_volume(&mut engine, &doc, vents, shell_volume - 150. * wall);
        check_volume(&mut engine, &doc, notch, shell_volume - (150. + 82.5) * wall);
        check_volume(&mut engine, &Document::from_json(&doc.to_json()).unwrap(), notch,
            shell_volume - (150. + 82.5) * wall);
    }

    // Move the same notch over the rounded end. It now crosses an actual fillet.
    assert!(doc.sketch_set(notching, outline, notch_profile(32.)));
    let err = engine.build(&doc.solid_of(notch).unwrap()).unwrap_err();
    assert!(err.message.contains("curved face"), "{err}");
}
