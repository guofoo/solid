use solid_engine::{Engine, MeshEngine, Outline, Plane, Segment};
use solid_model::{
    CombineMode, Document, ItemId, PlaneFace, PlaneSupport, ReferencePlane, ShapeKind,
};

fn line(to: [f64; 2]) -> Segment {
    Segment::Line { to }
}

fn bracket(doc: &mut Document) -> ItemId {
    let sketch = doc.add_sketch(Plane::Xy);
    let shape = [
        [60., 0.],
        [60., 6.],
        [6., 6.],
        [6., 60.],
        [0., 60.],
        [0., 0.],
    ]
    .map(line);
    doc.sketch_add_path(sketch, [0., 0.], &shape, &[]).unwrap();
    let result = doc.extrude(sketch, 80.).unwrap();
    doc.set_extrude(result, 80., true);
    result
}

fn face(
    doc: &Document,
    engine: &mut MeshEngine,
    body: ItemId,
    at: [f64; 3],
    normal: [f64; 3],
) -> (PlaneFace, solid_engine::PickName) {
    let mesh = engine.build(&doc.tagged_solid_of(body).unwrap()).unwrap();
    let face = mesh.face_at(at, normal).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    (
        PlaneFace {
            target: body,
            grid,
            plane,
        },
        name,
    )
}

#[test]
fn gussets_stay_ten_from_both_ends_of_a_bracket_when_its_length_changes() {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let stock = bracket(&mut doc);
    let (front, front_name) = face(&doc, &mut engine, stock, [3., 30., 40.], [0., 0., 1.]);
    let (back, back_name) = face(&doc, &mut engine, stock, [3., 30., -40.], [0., 0., -1.]);
    let first = doc
        .add_reference_plane(
            ReferencePlane {
                support: PlaneSupport::Face(front),
                offset: -10.,
            },
            vec![front_name.clone()],
        )
        .unwrap();
    let middle = doc
        .add_reference_plane(
            ReferencePlane {
                support: PlaneSupport::Midway([front, back]),
                offset: 0.,
            },
            vec![front_name.clone(), back_name],
        )
        .unwrap();
    let sketch = doc.add_sketch_on_plane(first).unwrap();
    assert_eq!(doc.sketch_stock(sketch), Some((stock, false)));
    assert!(doc.set_separate_body(sketch, true));
    assert_eq!(doc.sketch_stock(sketch), Some((stock, true)));
    assert!(doc.set_separate_body(sketch, false));
    doc.sketch_add_path(
        sketch,
        [6., 6.],
        &[line([36., 6.]), line([6., 36.]), line([6., 6.])],
        &[],
    )
    .unwrap();
    let (joined, gusset) = doc
        .extrude_on_body(CombineMode::Union, stock, sketch, 6.)
        .unwrap();
    doc.set_extrude(gusset, 6., true);
    let mirrored = doc.mirror_on_plane(joined, middle).unwrap();
    assert!(doc.set_whole_body(mirrored, false));
    for length in [80., 120.] {
        doc.set_extrude(stock, length, true);
        let bytes = doc.to_json();
        let mesh = engine
            .build(&doc.tagged_solid_of(mirrored).unwrap())
            .unwrap();
        assert!(mesh.exact, "{:?}", mesh.approximation_reason());
        assert!((mesh.volume - (684. * length + 2. * 30. * 30. / 2. * 6.)).abs() < 1e-6);
        let at = length / 2. - 10.;
        assert!(mesh.face_at([15., 15., at + 3.], [0., 0., 1.]).is_some());
        assert!(mesh.face_at([15., 15., -at - 3.], [0., 0., -1.]).is_some());
        let gusset = engine.build(&doc.tagged_solid_of(gusset).unwrap()).unwrap();
        assert!((gusset.centre[2] - at).abs() < 1e-8);
        let mid = engine
            .build(&doc.reference_plane_query(middle).unwrap())
            .unwrap();
        assert!(mid.sketch_frame.unwrap().position[2].abs() < 1e-8);
        assert_eq!(
            doc.to_json(),
            bytes,
            "evaluation does not write back a frame"
        );
        let reopened = Document::from_json(&bytes).unwrap();
        assert_eq!(reopened.to_json(), bytes);
        assert!(
            engine
                .build(&reopened.tagged_solid_of(mirrored).unwrap())
                .unwrap()
                .exact
        );
    }
    let mut cyclic = front;
    cyclic.target = mirrored;
    let before = doc.to_json();
    let reason = doc
        .set_reference_plane(
            first,
            ReferencePlane {
                support: PlaneSupport::Face(cyclic),
                offset: -10.,
            },
            vec![front_name],
        )
        .unwrap_err();
    assert!(reason.contains("depends on this plane"));
    assert_eq!(doc.to_json(), before);
    let forged = before.replacen(
        &format!("\"body\": {stock},"),
        &format!("\"body\": {mirrored},"),
        1,
    );
    assert!(Document::from_json(&forged)
        .err()
        .unwrap()
        .contains("cycle"));
}

#[test]
fn a_top_plane_places_an_independent_body_and_only_planes_raise_the_file_version() {
    let mut doc = Document::new();
    let plane = doc
        .add_reference_plane(
            ReferencePlane {
                support: PlaneSupport::Base(Plane::Xz),
                offset: 20.,
            },
            vec![],
        )
        .unwrap();
    let bytes = doc.to_json();
    assert!(bytes.contains("\"version\": 19,"));
    let sketch = doc.add_sketch_on_plane(plane).unwrap();
    assert!(doc.sketch_stock(sketch).is_none());
    doc.sketch_add(
        sketch,
        Outline::Rect {
            center: [0.; 2],
            size: [20., 10.],
        },
    )
    .unwrap();
    let body = doc.extrude(sketch, 5.).unwrap();
    let mut engine = MeshEngine::new();
    let centre = |doc: &Document, engine: &mut MeshEngine| {
        engine
            .build(&doc.tagged_solid_of(body).unwrap())
            .unwrap()
            .centre[1]
    };
    assert!((centre(&doc, &mut engine) - 22.5).abs() < 1e-8);
    assert!(doc.set_plane_offset(plane, 30.));
    assert!((centre(&doc, &mut engine) - 32.5).abs() < 1e-8);
    assert!(doc.undo());
    assert!((centre(&doc, &mut engine) - 22.5).abs() < 1e-8);
    assert!(doc.redo());
    assert!((centre(&doc, &mut engine) - 32.5).abs() < 1e-8);
    assert!(doc.remove(&[plane]).is_empty());
    assert_eq!(doc.remove(&[body, plane]).len(), 2);
    assert!(doc.to_json().contains("\"version\": 10,"));
}

#[test]
fn removing_a_support_names_the_lost_face_and_a_new_named_face_repairs_it() {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let old = doc.add(ShapeKind::Box);
    let replacement = doc.add(ShapeKind::Box);
    let (input, name) = face(&doc, &mut engine, old, [0., 10., 0.], [0., 1., 0.]);
    let plane = doc
        .add_reference_plane(
            ReferencePlane {
                support: PlaneSupport::Face(input),
                offset: 0.,
            },
            vec![name],
        )
        .unwrap();
    doc.remove(&[old]);
    let bytes = doc.to_json();
    doc = Document::from_json(&bytes).unwrap();
    let error = engine
        .build(&doc.reference_plane_query(plane).unwrap())
        .unwrap_err();
    assert!(
        error.message.contains("the top of Box 1 (removed)") && error.message.contains("gone"),
        "{error}"
    );
    let (input, name) = face(&doc, &mut engine, replacement, [0., 10., 0.], [0., 1., 0.]);
    doc.set_reference_plane(
        plane,
        ReferencePlane {
            support: PlaneSupport::Face(input),
            offset: 3.,
        },
        vec![name],
    )
    .unwrap();
    let frame = engine
        .build(&doc.reference_plane_query(plane).unwrap())
        .unwrap()
        .sketch_frame
        .unwrap();
    assert!((frame.position[1] - 23.).abs() < 1e-8);
}

#[test]
fn midway_moves_with_either_body_and_refuses_a_face_that_turns_out_of_parallel() {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Box);
    doc.set_position(a, [0., 10., 0.]);
    doc.set_position(b, [0., 10., 50.]);
    let (front, f) = face(&doc, &mut engine, a, [0., 0., 15.], [0., 0., 1.]);
    let (back, g) = face(&doc, &mut engine, b, [0., 0., -15.], [0., 0., -1.]);
    let id = doc
        .add_reference_plane(
            ReferencePlane {
                support: PlaneSupport::Midway([front, back]),
                offset: 0.,
            },
            vec![f, g],
        )
        .unwrap();
    let z = |doc: &Document, engine: &mut MeshEngine| {
        engine
            .build(&doc.reference_plane_query(id).unwrap())
            .unwrap()
            .sketch_frame
            .unwrap()
            .position[2]
    };
    assert!((z(&doc, &mut engine) - 25.).abs() < 1e-8);
    doc.set_position(b, [0., 10., 60.]);
    assert!((z(&doc, &mut engine) - 30.).abs() < 1e-8);
    doc.set_position(a, [0., 10., 10.]);
    assert!((z(&doc, &mut engine) - 35.).abs() < 1e-8);
    doc.set_rotation(b, [10., 0., 0.]);
    let problem = engine
        .build(&doc.reference_plane_query(id).unwrap())
        .unwrap_err();
    assert!(problem.message.contains("no longer parallel"));
}

#[test]
fn deleting_a_plane_and_its_unused_sketch_deletes_both_in_either_pick_order() {
    for plane_first in [false, true] {
        let mut doc = Document::new();
        let plane = doc
            .add_reference_plane(
                ReferencePlane {
                    support: PlaneSupport::Base(Plane::Xz),
                    offset: 0.,
                },
                vec![],
            )
            .unwrap();
        let sketch = doc.add_sketch_on_plane(plane).unwrap();
        assert!(doc
            .delete_features(&[plane])
            .unwrap_err()
            .contains("used by Sketch 1"));
        let picked = if plane_first {
            [plane, sketch]
        } else {
            [sketch, plane]
        };
        doc.delete_features(&picked).unwrap();
        assert!(doc.items().is_empty());
        assert!(doc.undo());
        assert_eq!(doc.item(sketch).unwrap().plane_link.unwrap().plane, plane);
    }
}

#[test]
fn a_plane_and_its_sketch_refresh_when_stock_recovers_within_one_revision() {
    let mut doc = Document::new();
    let base = doc.add(ShapeKind::Box);
    doc.set_position(base, [0.; 3]);
    let finish = doc.fillet(base, 1., vec![[20., 0., 15.]]).unwrap();
    let mut engine = MeshEngine::new();
    let (top, name) = face(&doc, &mut engine, finish, [0., 10., 0.], [0., 1., 0.]);
    let plane = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(top), offset: 2. }, vec![name]).unwrap();
    let sketch = doc.add_sketch_on_plane(plane).unwrap();
    doc.set_fillet(finish, 800.);
    let history = doc.build_history(finish, &mut engine, &|| false).unwrap();
    for id in [plane, sketch] {
        let before = doc.drawing_plane_in_history(id, &Default::default()).unwrap();
        let after = doc.drawing_plane_in_history(id, &history.omitted).unwrap();
        assert_ne!(before, after, "the worker must request a fresh support frame");
        assert_eq!(after, doc.drawing_plane_in_history(id, &history.omitted).unwrap());
        assert!(engine.build(&before).is_err());
        let frame = engine.build(&after).unwrap().sketch_frame.unwrap();
        assert!((frame.position[1] - 12.).abs() < 1e-7);
    }
}

#[test]
fn a_mirror_cannot_be_inserted_below_the_feature_its_plane_depends_on() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.set_position(stock, [0.; 3]);
    let upper = doc.fillet(stock, 1., vec![[20., 0., 15.]]).unwrap();
    let (top, name) = face(&doc, &mut MeshEngine::new(), upper, [0.,10.,0.], [0.,1.,0.]);
    let plane = doc.add_reference_plane(ReferencePlane {
        support: PlaneSupport::Face(top), offset: 2.,
    }, vec![name]).unwrap();
    let before = doc.items().to_vec();
    assert!(doc.wrap_body(stock, |d| d.mirror_on_plane(stock, plane)).is_none());
    assert_eq!(doc.items(), before);
}

#[test]
fn a_reference_plane_on_a_shell_floor_carries_its_boss_after_reopen_and_thickening() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box); // 40 x 20 x 30, centred at the origin below
    doc.set_position(stock, [0.; 3]);
    let openings = vec![
        solid_engine::FacePick {
            point: [0., 10., 0.],
            normal: [0., 1., 0.],
        },
        solid_engine::FacePick {
            point: [20., 0., 0.],
            normal: [1., 0., 0.],
        },
    ];
    let shell = doc.shell_faces(stock, 2., openings).unwrap();
    let (floor, name) = face(
        &doc,
        &mut MeshEngine::new(),
        shell,
        [0., -8., 0.],
        [0., 1., 0.],
    );
    assert_eq!(name.faces[0].role, "inner face");
    assert_eq!(name.faces[0].parents[0].role, "bottom");
    let plane = doc
        .add_reference_plane(
            ReferencePlane {
                support: PlaneSupport::Face(floor),
                offset: 0.,
            },
            vec![name],
        )
        .unwrap();
    let sketch = doc.add_sketch_on_plane(plane).unwrap();
    doc.sketch_add(
        sketch,
        Outline::Circle {
            center: [0., 0.],
            radius: 2.,
        },
    )
    .unwrap();
    let (joined, boss) = doc
        .extrude_on_body(CombineMode::Union, shell, sketch, 6.)
        .unwrap();

    for wall in [2., 3.] {
        if wall == 3. {
            assert!(doc.set_shell(shell, wall));
        }
        let json = doc.to_json();
        assert!(json.contains(r#""version": 20,"#));
        doc = Document::from_json(&json).unwrap();
        assert_eq!(doc.to_json(), json);
        assert_eq!(doc.item(sketch).unwrap().plane_link.unwrap().plane, plane);
        let mut engine = MeshEngine::new();
        let floor_y = -10. + wall;
        let frame = engine
            .build(&doc.reference_plane_query(plane).unwrap())
            .unwrap()
            .sketch_frame
            .unwrap();
        assert!((frame.position[1] - floor_y).abs() < 1e-8);
        let tool = engine.build(&doc.tagged_solid_of(boss).unwrap()).unwrap();
        assert!(tool.exact);
        assert!((f64::from(tool.min[1]) - floor_y).abs() < 1e-6);
        assert!((f64::from(tool.max[1]) - floor_y - 6.).abs() < 1e-6);
        let mesh = engine.build(&doc.tagged_solid_of(joined).unwrap()).unwrap();
        let cavity = (40. - wall) * (20. - wall) * (30. - 2. * wall);
        let expected = 24000. - cavity + std::f64::consts::PI * 4. * 6.;
        assert!(
            mesh.exact && (mesh.volume - expected).abs() < 0.0005,
            "{}",
            mesh.volume
        );
    }
}

#[test]
fn a_separate_boss_builds_on_the_surviving_face_of_another_part() {
    for support in 0..3 {
        let mut doc = Document::new();
        let mut engine = MeshEngine::new();
        let stock = doc.add(ShapeKind::Box);
        let good = solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] };
        let hole = doc.hole(stock, 2., None, good).unwrap();
        let (top, name) = face(&doc, &mut engine, hole, [7., 10., 0.], good.normal);
        let sk = if support == 0 {
            let sk = doc.add_sketch(top.plane);
            doc.attach_sketch(sk, hole, name, top.grid, top.plane, ([0.; 3], [0.; 3])).unwrap();
            sk
        } else {
            let (bottom, other) = face(&doc, &mut engine, hole, [7., -10., 0.], [0., -1., 0.]);
            let (definition, names) = if support == 1 {
                (PlaneSupport::Face(top), vec![name])
            } else {
                (PlaneSupport::Midway([bottom, top]), vec![other, name])
            };
            let plane = doc.add_reference_plane(ReferencePlane { support: definition, offset: 0. }, names).unwrap();
            doc.add_sketch_on_plane(plane).unwrap()
        };
        doc.set_separate_body(sk, true);
        doc.sketch_add(sk, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
        let boss = doc.extrude(sk, 4.).unwrap();
        let before = engine.build(&doc.tagged_solid_of(boss).unwrap()).unwrap();
        doc.set_hole_pick(hole, solid_engine::FacePick { point: [1000., 10., 0.], ..good });
        let result = doc.build_history(boss, &mut engine, &|| false).unwrap();
        let mesh = result.rows[&boss].mesh.as_ref().expect("the independent boss still has its support");
        assert_eq!(result.omitted, [hole].into());
        assert!(result.failed_items(&doc).next().is_none(), "the hole is reported on its own part");
        assert!((mesh.volume - 16. * std::f64::consts::PI).abs() < 0.001);
        assert_eq!(mesh.centre, before.centre);
        let plate = doc.build_history(hole, &mut engine, &|| false).unwrap();
        assert_eq!(plate.rows[&hole].mesh.as_ref().unwrap().volume, 24000.);
        assert_eq!(plate.failed_items(&doc).map(|i| i.id).collect::<Vec<_>>(), [hole]);
    }
}
