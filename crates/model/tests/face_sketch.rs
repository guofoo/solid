use solid_engine::{Engine, MeshEngine, Outline, Plane, Segment, SketchFrame};
use solid_model::{CombineMode, Document, DrawRelation::Shared, Kind};

fn plate() -> (Document, u64) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xz);
    d.sketch_add(
        s,
        Outline::Rect {
            center: [0.; 2],
            size: [60., 40.],
        },
    )
    .unwrap();
    let plate = d.extrude(s, 10.).unwrap();
    (d, plate)
}
fn attached_sketch(d: &mut Document, base: u64, engine: &mut MeshEngine) -> u64 {
    let mesh = engine.build(&d.tagged_solid_of(base).unwrap()).unwrap();
    let face = mesh.face_at([12., 10., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(face).unwrap();
    let SketchFrame { position, rotation, .. } = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let s = d.add_sketch(plane);
    d.attach_sketch(s, base, name, grid, plane, (position, rotation))
        .unwrap();
    s
}
fn circle(d: &mut Document, base: u64, engine: &mut MeshEngine) -> u64 {
    let s = attached_sketch(d, base, engine);
    d.sketch_add(
        s,
        Outline::Circle {
            center: [12., 0.],
            radius: 8.,
        },
    )
    .unwrap();
    s
}
#[test]
fn a_boss_and_a_blind_pocket_keep_their_height_and_depth_through_plate_edits_and_reopen() {
    for (mode, height) in [(CombineMode::Union, 8.), (CombineMode::Cut, -3.)] {
        let (mut d, base) = plate();
        let mut engine = MeshEngine::new();
        let s = circle(&mut d, base, &mut engine);
        let tool = d.extrude(s, height).unwrap();
        let root = d.combine_on_face(mode, base, tool).unwrap();
        for thick in [10., 4., 20.] {
            d.set_extrude(base, thick, false);
            let text = d.to_json();
            assert!(text.contains("\"version\": 16"));
            let opened = Document::from_json(&text).unwrap();
            assert_eq!(opened.items(), d.items());
            for doc in [&d, &opened] {
                let mesh = engine.build(&doc.tagged_solid_of(root).unwrap()).unwrap();
                assert!(mesh.exact, "{:?}", mesh.approximation_reason());
                assert!((mesh.volume - (2400. * thick + std::f64::consts::PI * 64. * height)).abs() < 1e-5);
                let check = engine
                    .build(&doc.sketch_plane_query(s).unwrap())
                    .unwrap()
                    .sketch_frame
                    .unwrap();
                assert!((check.position[1] - thick).abs() < 1e-8);
                assert_eq!(doc.to_json(), text);
            }
        }
        assert!(d.check_sketch_support(s, root).is_err());
        let cyclic = d
            .to_json()
            .replace(&format!("\"body\":{base},"), &format!("\"body\":{root},"));
        assert!(Document::from_json(&cyclic).is_err());
        let original = engine.build(&d.tagged_solid_of(root).unwrap()).unwrap();
        let copy = d.duplicate(&[root])[0];
        let Kind::Combine { inputs, .. } = &d.item(copy).unwrap().kind else {
            panic!()
        };
        let Kind::Extrude { sketch, .. } = d.item(inputs[1]).unwrap().kind else {
            panic!()
        };
        assert_eq!(d.sketch_attachment(sketch).unwrap().target, inputs[0]);
        assert!((engine.build(&d.tagged_solid_of(copy).unwrap()).unwrap().volume - original.volume).abs() < 1e-7);
    }
}

#[test]
fn inserting_a_boss_under_a_later_feature_keeps_its_place_and_turns_the_grid_with_the_plate() {
    let (mut d, base) = plate();
    let mut e = MeshEngine::new();
    let s = circle(&mut d, base, &mut e);
    let other = d.add(solid_model::ShapeKind::Box);
    let parent = d.combine(CombineMode::Union, &[base, other]).unwrap();
    let tool = d.extrude(s, 8.).unwrap();
    let wrap = d.combine_on_face(CombineMode::Union, base, tool).unwrap();
    assert_eq!(d.inputs_of(parent)[0].id, wrap);
    d.set_position(base, [10., 20., 30.]);
    d.set_rotation(base, [0., 0., 90.]);
    let f = e
        .build(&d.sketch_plane_query(s).unwrap())
        .unwrap()
        .sketch_frame
        .unwrap();
    assert!(f.position.iter().zip([0., 20., 30.]).all(|(a, b)| (a - b).abs() < 1e-7));
    assert!((solid_engine::placement_matrix(f.position, f.rotation)[0][1] + 1.).abs() < 1e-7);
}

#[test]
fn a_loft_moves_its_first_section_with_its_face_and_leaves_its_other_section_alone() {
    let (mut d, base) = plate();
    let mut e = MeshEngine::new();
    let first = circle(&mut d, base, &mut e);
    let second = d.add_sketch_placed(Plane::Xz, [0., 30., 0.], [0.; 3]).unwrap();
    d.sketch_add(
        second,
        Outline::Circle {
            center: [12., 0.],
            radius: 8.,
        },
    )
    .unwrap();
    let loft = d.loft(&[first, second]).unwrap();
    for h in [10., 20.] {
        d.set_extrude(base, h, false);
        let mesh = e.build(&d.solid_of(loft).unwrap()).unwrap();
        assert!((mesh.volume - std::f64::consts::PI * 64. * (30. - h)).abs() < 1e-5);
    }
}

#[test]
fn the_triangle_preview_follows_a_cap_but_cannot_follow_a_replacement_outline_with_the_same_shape() {
    let (mut d, base) = plate();
    let mut e = MeshEngine::new();
    let sk = circle(&mut d, base, &mut e);
    d.set_extrude(base, 20., false);
    let mut preview = MeshEngine::mesh_only();
    let plane = preview
        .build(&d.sketch_plane_query(sk).unwrap())
        .unwrap()
        .sketch_frame
        .unwrap();
    assert!((plane.position[1] - 20.).abs() < 1e-8);
    let Kind::Extrude { sketch, .. } = d.item(base).unwrap().kind else {
        panic!()
    };
    let Kind::Sketch(ref s) = d.item(sketch).unwrap().kind else {
        panic!()
    };
    let key = s.outlines[0].0;
    let rect = d.sketch_outline(sketch, key).unwrap();
    assert!(d.sketch_remove(sketch, key));
    d.sketch_add(sketch, rect).unwrap();
    for engine in [&mut e, &mut preview] {
        assert!(engine.build(&d.sketch_plane_query(sk).unwrap()).is_err());
    }
}

#[test]
fn a_tool_that_follows_the_parent_cannot_be_spliced_under_that_parent() {
    let (mut d, base) = plate();
    let block = d.add(solid_model::ShapeKind::Box);
    d.set_position(block, [0., -8., 0.]);
    let parent = d.combine(CombineMode::Union, &[base, block]).unwrap();
    let mut e = MeshEngine::new();
    let sk = circle(&mut d, parent, &mut e);
    let tool = d.extrude(sk, 4.).unwrap();
    let saved = d.to_json();
    assert!(d.combine_on_face(CombineMode::Union, base, tool).is_none());
    assert_eq!(d.to_json(), saved);
}

#[test]
fn a_chain_of_attached_bosses_can_be_compared_and_its_oldest_support_can_be_edited() {
    let (mut d, mut stock) = plate();
    let first = stock;
    let mut e = MeshEngine::new();
    let mesh = e.build(&d.tagged_solid_of(stock).unwrap()).unwrap();
    let top = mesh.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(top).unwrap();
    for i in 0..32 {
        let sk = d.add_sketch(plane);
        d.attach_sketch(sk, stock, name.clone(), grid, plane, ([0., 10., 0.], [0.; 3]))
            .unwrap();
        d.sketch_add(
            sk,
            Outline::Circle {
                center: [i as f64 - 9., 0.],
                radius: 0.25,
            },
        )
        .unwrap();
        stock = d.extrude_on_body(CombineMode::Union, stock, sk, 2.).unwrap().0;
    }
    let first_recipe = d.tagged_solid_of(stock).unwrap();
    assert!(first_recipe == d.tagged_solid_of(stock).unwrap());
    d.set_extrude(first, 12., false);
    assert!(first_recipe != d.tagged_solid_of(stock).unwrap());
}

#[test]
fn separate_bodies_copied_together_follow_the_copied_support_in_either_selection_order() {
    for reverse in [false, true] {
        let (mut d, base) = plate();
        let mut e = MeshEngine::new();
        let sk = circle(&mut d, base, &mut e);
        let boss = d.extrude(sk, 8.).unwrap();
        let ids = if reverse { [boss, base] } else { [base, boss] };
        let copies = d.duplicate(&ids);
        let (plate, boss) = if reverse {
            (copies[1], copies[0])
        } else {
            (copies[0], copies[1])
        };
        let Kind::Extrude { sketch, .. } = d.item(boss).unwrap().kind else {
            panic!()
        };
        assert_eq!(d.sketch_attachment(sketch).unwrap().target, plate);
        d.set_extrude(plate, 18., false);
        let plane = e
            .build(&d.sketch_plane_query(sketch).unwrap())
            .unwrap()
            .sketch_frame
            .unwrap();
        assert!((plane.position[1] - 18.).abs() < 1e-8);
    }
}

#[test]
fn removing_a_separate_support_keeps_the_sketch_in_the_file_and_undo_restores_its_plane() {
    let (mut d, base) = plate();
    let mut e = MeshEngine::new();
    let sk = circle(&mut d, base, &mut e);
    let boss = d.extrude(sk, 8.).unwrap();
    d.rename(base, "Stock");
    assert_eq!(d.remove(&[base]), [base]);
    let opened = Document::from_json(&d.to_json()).unwrap();
    let error = e.build(&opened.solid_of(boss).unwrap()).unwrap_err().message;
    assert!(
        error.contains("Sketch 2") && error.contains("Stock") && error.contains("removed") && error.contains("gone"),
        "{error}"
    );
    assert!(d.undo());
    assert!((e.build(&d.solid_of(boss).unwrap()).unwrap().volume - 512. * std::f64::consts::PI).abs() < 1e-5);
}

#[test]
fn inserting_a_cut_in_the_stock_slot_invalidates_the_downstream_cap_and_undo_restores_it() {
    let (mut d, base) = plate();
    let mut e = MeshEngine::new();
    let sk = circle(&mut d, base, &mut e);
    let (boss, _) = d.extrude_on_body(CombineMode::Union, base, sk, 8.).unwrap();
    let trimming = d.add_sketch_placed(Plane::Xz, [0., 7., 0.], [0.; 3]).unwrap();
    d.sketch_add(
        trimming,
        Outline::Rect {
            center: [0.; 2],
            size: [80., 60.],
        },
    )
    .unwrap();
    let tool = d.extrude(trimming, 5.).unwrap();
    let earlier = d.combine_on_face(CombineMode::Cut, base, tool).unwrap();
    assert_eq!(d.sketch_attachment(sk).unwrap().target, earlier);
    assert!(e
        .build(&d.solid_of(boss).unwrap())
        .unwrap_err()
        .message
        .contains("gone"));
    let result = d.build_history(boss, &mut e, &|| false).unwrap();
    let added = d.inputs_of(boss)[1].id;
    assert_eq!(result.rows[&added].waiting_for, Some(sk));
    assert!(result.rows[&sk].reason().unwrap().contains("gone"));
    assert!((result.rows[&boss].mesh.as_ref().unwrap().volume - 16_800.).abs() < 1e-6);
    assert!(d.undo());
    assert_eq!(d.sketch_attachment(sk).unwrap().target, base);
    assert!(e.build(&d.solid_of(boss).unwrap()).unwrap().exact);
}

#[test]
fn deleting_the_supports_corner_fillet_keeps_the_sketch_on_the_surviving_top() {
    let (mut d, base) = plate();
    let blend = d.fillet(base, 2., vec![[30., 5., 20.]]).unwrap();
    let mut e = MeshEngine::new();
    let sk = circle(&mut d, blend, &mut e);
    let (boss, _) = d.extrude_on_body(CombineMode::Union, blend, sk, 8.).unwrap();
    d.delete_features(&[blend]).unwrap();
    assert_eq!(d.sketch_attachment(sk).unwrap().target, base);
    assert!((e.build(&d.solid_of(boss).unwrap()).unwrap().volume - 24000. - 512. * std::f64::consts::PI).abs() < 1e-5);
}

#[test]
fn widening_one_side_of_a_sketch_keeps_the_side_grids_tangential_origin_and_axes() {
    let (mut d, base) = plate();
    let mut e = MeshEngine::new();
    let mesh = e.build(&d.tagged_solid_of(base).unwrap()).unwrap();
    let side = mesh.face_at([30., 7., 2.], [1., 0., 0.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(side).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let s = d.add_sketch(plane);
    d.attach_sketch(s, base, name, grid, plane, (frame.position, frame.rotation))
        .unwrap();
    let Kind::Extrude { sketch, .. } = d.item(base).unwrap().kind else {
        panic!()
    };
    let Kind::Sketch(ref profile) = d.item(sketch).unwrap().kind else {
        panic!()
    };
    let key = profile.outlines[0].0;
    d.sketch_set(
        sketch,
        key,
        Outline::Rect {
            center: [20., -4.],
            size: [100., 54.],
        },
    );
    let current = e
        .build(&d.sketch_plane_query(s).unwrap())
        .unwrap()
        .sketch_frame
        .unwrap();
    for (a, b) in current.position.iter().zip([70., frame.position[1], frame.position[2]]) {
        assert!((a - b).abs() < 1e-7);
    }
    for (a, b) in current.rotation.iter().zip(frame.rotation) {
        assert!((a - b).abs() < 1e-7);
    }
}

#[test]
fn sweeping_on_an_attached_path_uses_the_current_plane_of_the_path() {
    let (mut d, base) = plate();
    let mut e = MeshEngine::new();
    let m = e.build(&d.tagged_solid_of(base).unwrap()).unwrap();
    let top = m.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = m.sketch_support(top).unwrap();
    let f = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let path = d.add_sketch(plane);
    d.attach_sketch(path, base, name, grid, plane, (f.position, f.rotation))
        .unwrap();
    d.sketch_add_path(path, [0.; 2], &[solid_engine::Segment::Line { to: [12., 0.] }], &[])
        .unwrap();
    let profile = d.add_sketch_placed(Plane::Yz, [0., 10., 0.], [0.; 3]).unwrap();
    d.sketch_add(
        profile,
        Outline::Circle {
            center: [0.; 2],
            radius: 2.,
        },
    )
    .unwrap();
    let sweep = d.sweep(profile, path).unwrap();
    for h in [10., 17.] {
        d.set_extrude(base, h, false);
        d.set_position(profile, [0., h, 0.]);
        let mesh = e.build(&d.solid_of(sweep).unwrap()).unwrap();
        assert!((mesh.centre[1] - h).abs() < 1e-6);
        assert!((mesh.volume - 48. * std::f64::consts::PI).abs() < 1e-3);
    }
}

#[test]
fn changing_the_generating_sketch_orientation_or_extrusion_sign_never_previews_the_opposite_cap() {
    let (mut d, base) = plate();
    let Kind::Extrude { sketch: profile, .. } = d.item(base).unwrap().kind else {
        panic!()
    };
    let mut exact = MeshEngine::new();
    let mut preview = MeshEngine::mesh_only();
    let attached = circle(&mut d, base, &mut exact);
    for (old, new, rx) in [(10., -10., 0.), (-10., 10., 0.), (10., 10., 180.), (10., 10., 90.)] {
        d.set_rotation(profile, [0.; 3]);
        d.set_extrude(base, old, false);
        let m = exact.build(&d.tagged_solid_of(base).unwrap()).unwrap();
        let idx = m.face_at([0., old, 0.], [0., old.signum(), 0.]).unwrap() as usize;
        let (name, grid, plane) = m.sketch_support(idx).unwrap();
        let f = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
        d.attach_sketch(attached, base, name, grid, plane, (f.position, f.rotation))
            .unwrap();
        d.set_rotation(profile, [rx, 0., 0.]);
        d.set_extrude(base, new, false);
        let query = d.sketch_plane_query(attached).unwrap();
        let expected = exact.build(&query).unwrap().sketch_frame.unwrap();
        if let Ok(answer) = preview.build(&query) {
            let shown = answer.sketch_frame.unwrap();
            let matrix = |p: SketchFrame| solid_engine::placement_matrix(p.position, p.rotation);
            assert!(
                matrix(shown)
                    .iter()
                    .flatten()
                    .zip(matrix(expected).iter().flatten())
                    .all(|(a, b)| (a - b).abs() < 1e-7),
                "{old} to {new}, turned {rx}: preview {shown:?}, exact {expected:?}"
            );
        }
    }
}

#[test]
fn a_sketch_with_a_missing_face_name_reopens_on_its_saved_plane_with_a_notice() {
    let (mut doc, plate) = plate();
    let sk = circle(&mut doc, plate, &mut MeshEngine::new());
    let boss = doc.extrude(sk, 8.).unwrap();
    let file = doc.to_json();
    let original = file.lines().find(|line| line.contains("\"pick_names\"")).unwrap();
    let file = file.replace(original, r#"      "pick_names": [null],"#);
    let opened = Document::from_json(&file).unwrap();
    assert!(opened.sketch_attachment(sk).is_none());
    assert!(opened.open_notes().iter().any(|m| m.contains("uses its saved plane")));
    let result = MeshEngine::new().build(&opened.tagged_solid_of(boss).unwrap()).unwrap();
    assert!(result.exact && (result.centre[1] - 14.).abs() < 1e-7);
}

#[test]
fn a_row_directed_by_an_edge_of_an_attached_boss_keeps_both_references_after_reopen() {
    let (mut doc, plate) = plate();
    let mut engine = MeshEngine::new();
    let sk = circle(&mut doc, plate, &mut engine);
    let (boss, _) = doc.extrude_on_body(CombineMode::Union, plate, sk, 8.).unwrap();
    let boss_mesh = engine.build(&doc.tagged_solid_of(boss).unwrap()).unwrap();
    let hit = [0., 10., 20.];
    let edge = boss_mesh.edge_at(hit).unwrap();
    let name = boss_mesh.straight_edge_name(edge as usize).unwrap();
    let row = doc.pattern_on_edge(boss, 100., 2, name).unwrap();
    let text = doc.to_json();
    assert!(text.contains("\"version\": 16"));
    let opened = Document::from_json(&text).unwrap();
    for id in [boss, row] {
        let before = engine.build(&doc.tagged_solid_of(id).unwrap()).unwrap();
        let after = engine.build(&opened.tagged_solid_of(id).unwrap()).unwrap();
        assert!(before.exact && after.exact);
        assert_eq!(before.volume, after.volume);
        assert_eq!(before.centre, after.centre);
    }
    // Open the plate supplying the boss's named support. The pattern uses a surviving long edge.
    let Kind::Extrude { sketch: profile, .. } = doc.item(plate).unwrap().kind else { panic!() };
    doc.sketch_remove_curve(profile, 2).unwrap();
    let combined = doc.to_json();
    assert!(combined.contains(r#""version": 17"#) && combined.contains(r#""cap":"#));
    let mut reopened = Document::from_json(&combined).unwrap();
    assert_eq!(reopened.to_json(), combined);
    assert_eq!(reopened.sketch_attachment(sk), opened.sketch_attachment(sk));
    for id in [row, sk] {
        assert_eq!(reopened.item(id).unwrap().pick_names, opened.item(id).unwrap().pick_names);
    }
    reopened.sketch_add_path(profile, [30., 20.], &[Segment::Line { to: [30., -20.] }],
        &[Shared(0, 3), Shared(1, 2)]).unwrap();
    let original = engine.build(&opened.tagged_solid_of(row).unwrap()).unwrap();
    let repaired = engine.build(&reopened.tagged_solid_of(row).unwrap()).unwrap();
    assert!(repaired.exact && (original.volume - repaired.volume).abs() < 1e-6);
    assert_eq!(repaired.centre, original.centre);
    assert!(reopened.to_json().contains(r#""version": 16"#));
}

#[test]
fn opening_and_reclosing_an_attached_profile_keeps_its_cap_and_follows_the_support() {
    let (mut d, stock) = plate();
    let mut engine = MeshEngine::new();
    let sk = attached_sketch(&mut d, stock, &mut engine);
    let cap = d.sketch_add(sk, Outline::Rect { center: [0.; 2], size: [16., 8.] }).unwrap();
    let (boss, _) = d.extrude_on_body(CombineMode::Union, stock, sk, 6.).unwrap();
    let attached = d.to_json();
    assert!(attached.contains(r#""version": 16"#));
    let mut d = Document::from_json(&attached).unwrap();
    d.sketch_remove_curve(sk, 2).unwrap();
    let failure = engine.build(&d.tagged_solid_of(boss).unwrap()).unwrap_err();
    assert!(failure.message.contains("Sketch 2 has no closed outline"), "{failure}");
    let opened = d.to_json();
    assert!(opened.contains(r#""version": 17"#));
    let mut d = Document::from_json(&opened).unwrap();
    assert_eq!(d.sketch_attachment(sk).unwrap().target, stock);
    assert!(d.set_extrude(stock, 20., false));
    d.sketch_add_path(sk, [8., -4.], &[Segment::Line { to: [12., 0.] }, Segment::Line { to: [8., 4.] }],
        &[Shared(0, 2), Shared(2, 3)]).unwrap();
    assert!(d.sketch_outline(sk, cap).is_some());
    let rebuilt = engine.build(&d.tagged_solid_of(boss).unwrap()).unwrap();
    assert!(rebuilt.exact);
    assert!((rebuilt.volume - 48_864.).abs() < 1e-6);
    assert!((rebuilt.max[1] - 26.).abs() < 1e-7);
}

#[test]
fn two_islands_on_a_face_keep_distinct_cap_names_after_one_is_opened_and_repaired() {
    let (mut d, stock) = plate();
    let mut engine = MeshEngine::new();
    let sk = attached_sketch(&mut d, stock, &mut engine);
    for x in [-12., 12.] {
        d.sketch_add(sk, Outline::Rect { center: [x, 0.], size: [8., 8.] }).unwrap();
    }
    let (boss, tool) = d.extrude_on_body(CombineMode::Union, stock, sk, 4.).unwrap();
    let top = |mesh: &solid_engine::Mesh, x| {
        let index = mesh.face_at([x, 14., 0.], [0., 1., 0.]).unwrap();
        mesh.face_name(index as usize).unwrap().clone()
    };
    let original = engine.build(&d.tagged_solid_of(boss).unwrap()).unwrap();
    let names = [top(&original, -12.), top(&original, 12.)];
    assert_ne!(names[0], names[1]);
    d.sketch_remove_curve(sk, 2).unwrap();
    let mut d = Document::from_json(&d.to_json()).unwrap();
    let failure = engine.build(&d.tagged_solid_of(boss).unwrap()).unwrap_err();
    assert!(failure.message.contains("Sketch 2 has no closed outline"), "{failure}");
    let recovered = d.build_history(boss, &mut engine, &|| false).unwrap();
    assert!(recovered.rows[&tool].mesh.is_none());
    assert_eq!(recovered.omitted, [boss].into());
    assert_eq!(recovered.rows[&boss].mesh.as_ref().unwrap().volume, 24_000.);
    d.sketch_add_path(sk, [-8., 4.], &[Segment::Line { to: [-8., -4.] }], &[Shared(0, 3), Shared(1, 2)]).unwrap();
    let repaired = engine.build(&d.tagged_solid_of(boss).unwrap()).unwrap();
    assert!(repaired.exact && (repaired.volume - 24_512.).abs() < 1e-6);
    assert_eq!([top(&repaired, -12.), top(&repaired, 12.)], names);
}

#[test]
fn an_attached_boss_uses_the_surviving_top_when_its_support_fillet_fails() {
    let (mut doc, plate) = plate();
    let finish = doc.fillet(plate, 2., vec![[30., 5., 20.]]).unwrap();
    let mut engine = MeshEngine::new();
    let sketch = circle(&mut doc, finish, &mut engine);
    let (boss, tool) = doc
        .extrude_on_body(CombineMode::Union, finish, sketch, 8.)
        .unwrap();
    assert!(doc.set_fillet(finish, 800.));
    let result = doc.build_history(boss, &mut engine, &|| false).unwrap();
    assert_eq!(result.omitted, [finish].into());
    assert!(result.rows[&tool].reason().is_none());
    let plane = doc
        .drawing_plane_in_history(sketch, &result.omitted)
        .unwrap();
    let frame = engine.build(&plane).unwrap().sketch_frame.unwrap();
    assert!((frame.position[1] - 10.).abs() < 1e-8);
    let volume = result.rows[&boss].mesh.as_ref().unwrap().volume;
    assert!((volume - 24000. - 512. * std::f64::consts::PI).abs() < 1e-5);
}

#[test]
fn a_fixed_sketch_on_one_of_two_parts_drills_or_cuts_only_its_own_stock() {
    use solid_model::{FixedFace, HoleSpec, ShapeKind};
    for hole in [true, false] {
        let (mut d, stock) = plate();
        let other = d.add(ShapeKind::Box);
        d.set_position(other, [0., 0., 0.]); // The cutter intersects both.
        let s = d.add_face_sketch_placed(Plane::Xz, [0.,10.,0.], [0.;3], Some((FixedFace::Triangles, stock))).unwrap();
        let root = if hole {
            d.sketch_add_point(s,[4.,4.], &[]).unwrap();
            let (body, _) = d.sketch_stock(s).unwrap();
            d.hole_at_sketch_points(body, s, HoleSpec::default(), 4., None).unwrap()
        } else {
            d.sketch_add(s, Outline::Circle { center:[4.,4.],radius:2. }).unwrap();
            assert_eq!(d.extrusion_inputs(CombineMode::Cut, &[s], None).unwrap(), Some((s,stock)));
            d.extrude_on_body(CombineMode::Cut, stock, s, -10.).unwrap().0
        };
        assert!(d.item(other).is_some() && d.parent_of(other).is_none());
        let file = d.to_json();
        assert!(file.contains("\"version\": 40"));
        let d = Document::from_json(&file).unwrap();
        assert_eq!(d.sketch_stock(s), Some((stock, false)));
        assert!(d.sketch_plane_query(s).is_none());
        let mesh = MeshEngine::new().build(&d.tagged_solid_of(root).unwrap()).unwrap();
        assert!((mesh.volume - (24000. - 40.*std::f64::consts::PI)).abs() < 1e-4);
    }
}

#[test]
fn a_rib_uses_its_fixed_sketch_stock_among_several_parts() {
    use solid_model::{FixedFace, Kind, ShapeKind};
    let (mut doc, stock) = plate();
    let other = doc.add(ShapeKind::Box);
    let sketch = doc.add_face_sketch_placed(Plane::Xz, [0.,10.,0.], [0.;3],
        Some((FixedFace::Triangles, stock))).unwrap();
    doc.sketch_add_path(sketch, [-10.,0.], &[solid_engine::Segment::Line {to:[10.,0.]}], &[]).unwrap();
    let (kind, _) = doc.rib_candidate_for_selection(&[sketch], 2.).unwrap();
    assert!(matches!(kind, Kind::Rib {source,..} if source == stock));
    let combined = doc.combine(CombineMode::Union, &[stock, other]).unwrap();
    assert_eq!(doc.parent_of(stock), Some(combined));
    let unrelated = doc.add(ShapeKind::Cylinder);
    let (kind, _) = doc.rib_candidate_for_selection(&[sketch], 2.).unwrap();
    assert!(matches!(kind, Kind::Rib {source,..} if source == combined));
    assert!(doc.parent_of(unrelated).is_none());
}

#[test]
fn a_revolve_joins_its_fixed_stock_unless_separate_body_is_checked() {
    use solid_model::{FixedFace, RevolveAxis};
    for separate in [false, true] {
        let (mut d, stock) = plate();
        let s = d.add_face_sketch_placed(Plane::Xz, [0.,10.,0.], [0.;3], Some((FixedFace::Ambiguous, stock))).unwrap();
        d.sketch_add(s, Outline::Circle { center:[8.,0.],radius:2. }).unwrap();
        d.set_separate_body(s,separate);
        let saved = d.to_json();
        let mut d = Document::from_json(&saved).unwrap();
        let id = d.revolve_from_sketch(s, RevolveAxis::Vertical, 360.).unwrap();
        assert_eq!(d.parent_of(stock), (!separate).then_some(id));
        assert_eq!(d.roots().iter().filter(|i| i.is_body()).count(), if separate { 2 } else { 1 });
        assert!(d.undo());
        assert_eq!(d.items(), Document::from_json(&saved).unwrap().items());
    }
}

#[test]
fn replacing_a_version_37_fixed_plane_attaches_its_existing_boss_and_undo_restores_both_parts() {
    let (mut d, stock) = plate();
    let sk = d.add_face_sketch_placed(Plane::Xz, [0.,10.,0.], [0.;3], Some((solid_model::FixedFace::Triangles,stock))).unwrap();
    d.sketch_add(sk, Outline::Circle {center:[8.,0.], radius:3.}).unwrap();
    let boss = d.extrude(sk,3.).unwrap();
    let old = d.to_json().replace("\"version\": 40", "\"version\": 37")
        .replace(&format!("\"fixed_stock\": {{\"body\": {stock}, \"separate\": false}}, "), "");
    let mut d = Document::from_json(&old).unwrap();
    assert!(d.sketch_stock(sk).is_none());
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&d.tagged_solid_of(stock).unwrap()).unwrap();
    let i = mesh.face_at([10.,10.,0.],[0.,1.,0.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(i).unwrap();
    let frame = mesh.resolve_sketch_plane(&name,&grid,plane).unwrap();
    let text = d.attach_sketch(sk,stock,name,grid,plane,(frame.position,frame.rotation)).unwrap();
    assert!(text.contains("Joined"));
    let joined = d.parent_of(boss).unwrap();
    assert_eq!(d.parent_of(stock),Some(joined));
    assert_eq!(d.sketch_stock(sk),Some((stock,false)));
    assert!((engine.build(&d.tagged_solid_of(joined).unwrap()).unwrap().volume - (24000.+27.*std::f64::consts::PI)).abs()<1e-4);
    assert!(d.undo());
    assert_eq!(Document::from_json(&old).unwrap().items(), d.items());
    assert!(!d.is_modified());
}
