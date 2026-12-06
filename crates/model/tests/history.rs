use solid_engine::{Engine, MeshEngine, PickName, SurfaceName};
use solid_model::{Axis, CombineMode, Document, FacePick, PatternKind, ShapeKind};

fn missing_face() -> FacePick {
    FacePick {
        point: [1000., 10., 0.],
        normal: [0., 1., 0.],
    }
}

#[test]
fn the_partly_cut_mirror_passes_its_plate_to_both_rounds_the_bevel_and_the_shell() {
    let mut doc =
        Document::from_json(include_str!("../../../demos/fixtures/history-plate.solid")).unwrap();
    doc.set_position(5, [-8., 0., 0.]);
    let before = (doc.to_json(), doc.revision(), doc.undo_description());
    let mut engine = MeshEngine::new();
    let history = doc.build_history(13, &mut engine, &|| false).unwrap();
    assert!(history.omitted.is_empty());
    for id in [7, 10, 11, 12, 13] {
        assert!(history.rows[&id].reason().is_none());
        assert!(history.rows[&id].mesh.is_some());
    }
    assert!(history.rows[&9].failure.is_none());
    let mirror = history.rows[&9].mesh.as_ref().unwrap();
    assert!(mirror.hole_counts.iter().any(|c| c.owner == 9 && (c.cut, c.of) == (1, 2)));
    assert!(mirror.left_out.iter().any(|c| c.owner == 9 && c.slot == 1));
    assert_eq!(
        (doc.to_json(), doc.revision(), doc.undo_description()),
        before
    );
    doc.set_suppressed(9, true);
    let control = engine.build(&doc.tagged_solid_of(13).unwrap()).unwrap();
    assert_eq!(
        history.rows[&13].mesh.as_ref().unwrap().volume,
        control.volume
    );
}

#[test]
fn a_missing_named_rim_and_a_repeat_of_a_failed_seed_each_give_their_own_reason() {
    let mut doc = Document::new();
    let base = doc.add(ShapeKind::Box);
    let hole = doc.hole(base, 2., None, missing_face()).unwrap();
    let pattern = doc
        .pattern(
            hole,
            PatternKind::Linear {
                axis: Axis::X,
                spacing: 5.,
                count: 2,
            },
        )
        .unwrap();
    let bevel = doc.chamfer(pattern, 1., vec![[1000., 10., 0.]]).unwrap();
    let face = SurfaceName {
        item: hole,
        role: "side".into(),
        curve: None,
        parents: vec![],
    };
    doc.set_pick_names(
        bevel,
        vec![Some(PickName::new(vec![face], "the rim of Hole 1".into()))],
    );
    let result = doc
        .build_history(bevel, &mut MeshEngine::new(), &|| false)
        .unwrap();
    assert_eq!(result.omitted, [bevel, pattern, hole].into());
    assert!(result.rows[&pattern]
        .reason()
        .unwrap()
        .contains("Hole 1 failed"));
    assert_eq!(
        result.rows[&bevel].reason(),
        Some("Chamfer 1: the rim of Hole 1 is not there because Hole 1 failed")
    );
    assert_eq!(
        result.rows[&bevel].mesh.as_ref().unwrap().volume,
        result.rows[&base].mesh.as_ref().unwrap().volume
    );
}

#[test]
fn a_failed_tool_skips_its_whole_cut_or_union_and_a_missing_base_leaves_its_successors_waiting() {
    for mode in [CombineMode::Cut, CombineMode::Union] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        let cylinder = doc.add(ShapeKind::Cylinder);
        let failed = doc.hole(cylinder, 2., None, missing_face()).unwrap();
        let other_tool = doc.add(ShapeKind::Sphere);
        let join = doc.combine(mode, &[stock, other_tool, failed]).unwrap();
        let round = doc.fillet(join, 1., vec![]).unwrap();
        let result = doc
            .build_history(round, &mut MeshEngine::new(), &|| false)
            .unwrap();
        assert_eq!(result.omitted, [join, failed].into());
        assert!(result.rows[&join]
            .reason()
            .unwrap()
            .contains("tool Hole 1 failed"));
        assert_eq!(
            result.rows[&join].mesh.as_ref().unwrap().volume,
            result.rows[&stock].mesh.as_ref().unwrap().volume
        );
        assert!(result.rows[&round].mesh.is_some());
    }
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Cylinder);
    doc.set_position(b, [1000., 0., 0.]);
    let empty = doc.combine(CombineMode::Intersect, &[a, b]).unwrap();
    let round = doc.fillet(empty, 1., vec![]).unwrap();
    let shell = doc.shell(round, 1., None).unwrap();
    let result = doc
        .build_history(shell, &mut MeshEngine::new(), &|| false)
        .unwrap();
    assert!(result.omitted.is_empty());
    for id in [round, shell] {
        assert_eq!(result.rows[&id].waiting_for, Some(empty));
        assert!(result.rows[&id].mesh.is_none());
    }
    assert!(doc
        .build_history(shell, &mut MeshEngine::new(), &|| true)
        .is_none());
}

#[test]
fn inserting_one_feature_between_two_others_survives_undo_redo_and_reopening() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let hole = doc.hole(stock, 2., None, missing_face()).unwrap();
    let fillet = doc.fillet(hole, 1., vec![]).unwrap();
    let old = doc.items().to_owned();
    let inner = doc
        .wrap_body(stock, |d| d.chamfer(stock, 0.5, vec![]))
        .unwrap();
    assert_eq!(doc.history_input(fillet), Ok(hole));
    assert_eq!(doc.history_input(hole), Ok(inner));
    assert_eq!(doc.history_input(inner), Ok(stock));
    assert!(doc
        .history_input(stock)
        .unwrap_err()
        .contains("no body before"));
    let after = doc.items().to_owned();
    assert!(doc.undo());
    assert_eq!(doc.items(), old);
    assert!(doc.redo());
    assert_eq!(doc.items(), after);
    assert_eq!(Document::from_json(&doc.to_json()).unwrap().items(), after);
    let tool = doc.add(ShapeKind::Cylinder);
    let cut = doc.combine(CombineMode::Cut, &[fillet, tool]).unwrap();
    assert_eq!(doc.history_input(cut), Ok(fillet));
    assert!(doc
        .history_input(tool)
        .unwrap_err()
        .contains("inside a tool"));
    // The placement primitive can also serve a sketch already attached to a tool (v0.15).
    // Offering Roll Back here remains a separate, main-line-only decision.
    let wrapped = doc.wrap_body(tool, |d| d.fillet(tool, 1., vec![])).unwrap();
    assert_eq!(
        doc.inputs_of(cut).iter().map(|i| i.id).collect::<Vec<_>>(),
        [fillet, wrapped]
    );
    assert!(doc
        .history_input(wrapped)
        .unwrap_err()
        .contains("inside a tool"));
}

#[test]
fn a_refused_insertion_leaves_no_partial_tool_or_cycle_and_preserves_redo() {
    let mut doc = Document::new();
    let base = doc.add(ShapeKind::Box);
    let top = doc.fillet(base, 1., vec![]).unwrap();
    doc.add(ShapeKind::Sphere);
    doc.undo();
    let before = (doc.to_json(), doc.revision(), doc.redo_description());
    assert!(doc
        .wrap_body(base, |work| work.combine(CombineMode::Union, &[base, top]))
        .is_none());
    assert_eq!(
        (doc.to_json(), doc.revision(), doc.redo_description()),
        before
    );
    for stock in [base, top] {
        assert!(doc
            .wrap_body(stock, |work| {
                work.add(ShapeKind::Cylinder);
                None
            })
            .is_none());
        assert_eq!(
            (doc.to_json(), doc.revision(), doc.redo_description()),
            before
        );
    }
}

#[test]
fn inserting_between_a_pattern_and_its_seed_cannot_silently_retarget_the_pattern() {
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let h = d.hole(b, 2., None, missing_face()).unwrap();
    let row = d
        .pattern(
            h,
            PatternKind::Linear {
                axis: Axis::X,
                count: 3,
                spacing: 8.,
            },
        )
        .unwrap();
    let before = (d.to_json(), d.revision());
    assert!(d
        .wrap_body(h, |doc| doc.hole(h, 3., None, missing_face()))
        .is_none());
    assert_eq!((d.to_json(), d.revision()), before);
    assert_eq!(d.history_input(row), Ok(h));
}

#[test]
fn a_tool_with_no_solid_skips_only_its_combination_and_suppressing_it_skips_the_tool_entirely() {
    for mode in [CombineMode::Union, CombineMode::Cut] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        let a = doc.add(ShapeKind::Box);
        let b = doc.add(ShapeKind::Cylinder);
        doc.set_position(b, [1000., 0., 0.]);
        let tool = doc.combine(CombineMode::Intersect, &[a, b]).unwrap();
        let join = doc.combine(mode, &[stock, tool]).unwrap();
        let round = doc.fillet(join, 1., vec![]).unwrap();
        let mut engine = MeshEngine::new();
        let result = doc.build_history(round, &mut engine, &|| false).unwrap();
        assert!(result.rows[&tool].mesh.is_none());
        assert!(result.rows[&join].waiting_for.is_none());
        assert!(result.rows[&join]
            .reason()
            .unwrap()
            .contains("its tool Intersect 1 failed"));
        assert_eq!(result.omitted, [join].into());
        assert!(result.rows[&round].reason().is_none());
        let volume = result.rows[&round].mesh.as_ref().unwrap().volume;
        doc.set_suppressed(join, true);
        let suppressed = doc.build_history(round, &mut engine, &|| false).unwrap();
        assert!(!suppressed.rows.contains_key(&tool));
        assert_eq!(suppressed.failed_items(&doc).count(), 0);
        assert_eq!(
            suppressed.rows[&round].mesh.as_ref().unwrap().volume,
            volume
        );

        let calls = std::cell::Cell::new(0);
        let saved = doc.to_json();
        assert!(doc
            .build_history(round, &mut engine, &|| {
                calls.set(calls.get() + 1);
                calls.get() > 12
            })
            .is_none());
        assert_eq!(doc.to_json(), saved);
    }
}

#[test]
fn the_slots_before_a_seed_after_a_repeat_and_inside_a_whole_body_repeat_accept_an_insertion() {
    for mirror in [false, true] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        let hole = doc.hole(stock, 2., None, missing_face()).unwrap();
        let repeat = if mirror {
            doc.mirror_with_mode(hole, solid_engine::Plane3::Yz, 0., true, false)
        } else {
            doc.pattern(
                hole,
                PatternKind::Linear {
                    axis: Axis::X,
                    count: 3,
                    spacing: 8.,
                },
            )
        }
        .unwrap();
        let cap = doc.fillet(repeat, 1., vec![]).unwrap();
        let before = doc
            .wrap_body(stock, |d| d.chamfer(stock, 1., vec![]))
            .unwrap();
        let after = doc
            .wrap_body(repeat, |d| d.fillet(repeat, 1., vec![]))
            .unwrap();
        assert_eq!(doc.history_input(hole), Ok(before));
        assert_eq!(doc.history_input(cap), Ok(after));
        assert_eq!(doc.history_input(repeat), Ok(hole));
        assert!(doc
            .wrap_body(hole, |d| d.chamfer(hole, 1., vec![]))
            .is_none());
        assert!(doc.set_whole_body(repeat, true));
        let inner = doc
            .wrap_body(hole, |d| d.chamfer(hole, 1., vec![]))
            .unwrap();
        assert_eq!(doc.history_input(repeat), Ok(inner));
    }
}

#[test]
fn history_answers_for_extrusions_on_offset_base_planes() {
    use solid_engine::{Outline, Plane};
    use solid_model::{PlaneSupport, ReferencePlane};
    for plane in [Plane::Xz, Plane::Yz] {
        let mut doc = Document::new();
        let datum = doc.add_reference_plane(ReferencePlane {
            support: PlaneSupport::Base(plane), offset: 20.,
        }, vec![]).unwrap();
        let sketch = doc.add_sketch_on_plane(datum).unwrap();
        doc.sketch_add(sketch, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let stock = doc.extrude(sketch, 10.).unwrap();
        let hole = doc.hole(stock, 2., None, missing_face()).unwrap();
        let fillet = doc.fillet(hole, 1., vec![]).unwrap();
        let history = doc.build_history(fillet, &mut MeshEngine::new(), &|| false)
            .expect("a current history request needs a terminal reply");
        assert_eq!(history.omitted, [hole].into());
        assert!(history.rows[&fillet].reason().is_none());
        assert!((history.rows[&hole].mesh.as_ref().unwrap().volume - 250. * std::f64::consts::PI).abs() < 0.001);
        assert!(history.rows[&fillet].mesh.is_some());
    }
}

#[test]
fn a_lost_mirror_plane_leaves_only_the_body_the_mirror_kept() {
    use solid_model::{PlaneFace, PlaneSupport, ReferencePlane};
    for keep in [true, false] {
        let mut doc = Document::new();
        let seed = doc.add(ShapeKind::Box);
        let other = doc.add(ShapeKind::Box);
        let mut engine = MeshEngine::new();
        let mesh = engine.build(&doc.tagged_solid_of(other).unwrap()).unwrap();
        let face = mesh.face_at([20., 0., 0.], [1., 0., 0.]).unwrap();
        let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
        let datum = doc.add_reference_plane(ReferencePlane {
            support: PlaneSupport::Face(PlaneFace { target: other, grid, plane }), offset: 5.,
        }, vec![name]).unwrap();
        let mirror = doc.mirror_on_plane(seed, datum).unwrap();
        doc.set_mirror(mirror, solid_engine::Plane3::Yz, 0., keep);
        let later = doc.fillet(mirror, 1., vec![]).unwrap();
        doc.delete_features(&[other]).unwrap();
        let history = doc.build_history(later, &mut engine, &|| false).unwrap();
        assert!(history.rows[&mirror].reason().unwrap().contains("gone"));
        if keep {
            assert_eq!(history.rows[&mirror].mesh.as_ref().unwrap().volume, 24000.);
            assert_eq!(history.omitted, [mirror].into());
            assert!(history.rows[&later].reason().is_none());
        } else {
            assert!(history.rows[&mirror].mesh.is_none());
            assert_eq!(history.rows[&later].waiting_for, Some(mirror));
        }
    }
}

#[test]
fn a_suppressed_repeat_of_a_failed_hole_is_never_an_export_omission() {
    for mirror in [true, false] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        let hole = doc.hole(stock, 2., None, missing_face()).unwrap();
        let repeat = if mirror {
            doc.mirror_with_mode(hole, solid_engine::Plane3::Yz, 10., true, false)
        } else {
            doc.pattern(hole, PatternKind::Linear { axis: Axis::X, count: 2, spacing: 10. })
        }.unwrap();
        doc.set_suppressed(repeat, true);
        let mut engine = MeshEngine::new();
        let result = doc.build_history(repeat, &mut engine, &|| false).unwrap();
        assert_eq!(result.failed_items(&doc).map(|i| i.id).collect::<Vec<_>>(), [hole]);
        assert_eq!(result.omitted, [hole].into());
        assert!(result.rows[&repeat].reason().is_none());
        assert_eq!(result.rows[&repeat].mesh.as_ref().unwrap().volume, 24000.);
        doc.set_suppressed(repeat, false);
        let active = doc.build_history(repeat, &mut engine, &|| false).unwrap();
        assert_eq!(active.failed_items(&doc).map(|i| i.id).collect::<Vec<_>>(), [hole, repeat]);
    }
}
