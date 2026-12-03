#[path = "support/temp_place.rs"]
mod temp_place;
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
    assert_eq!(doc.item(mirrored).unwrap().kind.whole_body(), Some(false));
    assert!(doc.set_whole_body(mirrored, true));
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
            .contains("was not deleted: Sketch 1 refers to it"));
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

#[test]
fn an_ambiguous_cap_keeps_its_named_plane_and_face_sketch_through_save_and_reopen() {
    for midway in [false, true] {
        let mut doc = Document::new();
        let sk = doc.add_sketch(Plane::Xz);
        for x in [0., 20.] {
            doc.sketch_add(sk, Outline::Circle { center: [x, 0.], radius: 4. }).unwrap();
        }
        let stock = doc.extrude(sk, 8.).unwrap();
        let mut engine = MeshEngine::new();
        let (top, mut name) = face(&doc, &mut engine, stock, [0., 8., 0.], [0., 1., 0.]);
        name.faces[0].parents.clear(); // The old name says "top" but does not identify an island.
        let (support, names) = if midway {
            let (bottom, other) = face(&doc, &mut engine, stock, [0.; 3], [0., -1., 0.]);
            (PlaneSupport::Midway([bottom, top]), vec![other, name.clone()])
        } else {
            (PlaneSupport::Face(top), vec![name.clone()])
        };
        let plane = doc.add_reference_plane(ReferencePlane { support, offset: 0. }, names).unwrap();
        let attached = doc.add_sketch(top.plane);
        doc.attach_sketch(attached, stock, name, top.grid, top.plane, ([0.; 3], [0.; 3])).unwrap();
        let place = crate::temp_place::TempPlace::new(&format!("ambiguous-plane-{midway}")); let path = place.join(format!("ambiguous-plane-{midway}.solid"));
        std::fs::write(&path, doc.to_json()).unwrap();
        let mut opened = Document::open(&path).unwrap();
        opened.rename(plane, "Between caps");
        opened.save(&path).unwrap();
        let reopened = Document::open(&path).unwrap();
        assert_eq!(opened.to_json(), reopened.to_json());
        assert!(engine.build(&reopened.reference_plane_query(plane).unwrap()).is_err());
        assert!(engine.build(&reopened.sketch_plane_query(attached).unwrap()).is_err());
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn duplicating_a_joined_boss_copies_its_face_plane_but_keeps_external_planes_shared() {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let stock = doc.add(ShapeKind::Box);
    let (top, name) = face(&doc, &mut engine, stock, [0., 10., 0.], [0., 1., 0.]);
    let plane = doc.add_reference_plane(ReferencePlane {
        support: PlaneSupport::Face(top), offset: 0.,
    }, vec![name]).unwrap();
    let sk = doc.add_sketch_on_plane(plane).unwrap();
    doc.sketch_add(sk, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
    let (joined, _) = doc.extrude_on_body(CombineMode::Union, stock, sk, 4.).unwrap();
    let original = engine.build(&doc.tagged_solid_of(joined).unwrap()).unwrap();
    let before = doc.to_json();
    let copy = doc.duplicate(&[joined])[0];
    let inputs = doc.inputs_of(copy);
    let copy_stock = inputs[0].id;
    let copy_sketch = doc.inputs_of(inputs[1].id)[0];
    let copied_plane = copy_sketch.plane_link.unwrap().plane;
    assert_ne!(copied_plane, plane);
    assert_eq!(doc.plane_stock(copied_plane), Some(copy_stock));
    assert_eq!(doc.item(copied_plane).unwrap().pick_names[0].as_ref().unwrap().faces[0].item, copy_stock);
    doc.set_position(copy, [100., 0., -50.]);
    let built = engine.build(&doc.tagged_solid_of(copy).unwrap()).unwrap();
    assert_eq!(built.exact_bounds, original.exact_bounds);
    assert!(!built.combination.unwrap().separate_pieces);
    assert!(built.centre.iter().zip(original.centre).all(|(a,b)| (a-b).abs() < 1e-7));
    assert!(doc.undo() && doc.undo());
    assert_eq!(doc.items(), Document::from_json(&before).unwrap().items());
    assert!(doc.redo());
    assert_eq!(Document::from_json(&doc.to_json()).unwrap().items(), doc.items());

    let outside = doc.add_sketch_on_plane(plane).unwrap();
    let copied_sketch = doc.duplicate(&[outside])[0];
    assert_eq!(doc.item(copied_sketch).unwrap().plane_link.unwrap().plane, plane);
}

#[test]
fn an_independent_body_moves_with_its_position_on_a_datum_or_an_external_face() {
    for support in ["base", "face plane", "direct"] {
        let mut doc = Document::new();
        let mut engine = MeshEngine::new();
        let stock = doc.add(ShapeKind::Box);
        let (top, name) = face(&doc, &mut engine, stock, [0., 10., 0.], [0., 1., 0.]);
        let sk = if support == "direct" {
            let sk = doc.add_sketch(top.plane);
            doc.attach_sketch(sk, stock, name, top.grid, top.plane, ([0.,10.,0.], [0.;3])).unwrap();
            sk
        } else {
            let (support, names) = if support == "base" {
                (PlaneSupport::Base(Plane::Xz), vec![])
            } else { (PlaneSupport::Face(top), vec![name]) };
            let plane = doc.add_reference_plane(ReferencePlane { support, offset: 20. }, names).unwrap();
            doc.add_sketch_on_plane(plane).unwrap()
        };
        doc.set_separate_body(sk, true);
        doc.sketch_add(sk, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
        let body = doc.extrude(sk, 4.).unwrap();
        let centre = engine.build(&doc.tagged_solid_of(body).unwrap()).unwrap().centre;
        for offset in [[100.,0.,0.], [-70.,3.,15.]] {
            doc.set_position(body, offset);
            let reopened = Document::from_json(&doc.to_json()).unwrap();
            let mesh = engine.build(&reopened.tagged_solid_of(body).unwrap()).unwrap();
            for axis in 0..3 {
                let world = mesh.centre[axis] + reopened.item(body).unwrap().position[axis];
                assert!((world - centre[axis] - offset[axis]).abs() < 1e-7, "{support}: {world}");
            }
        }
    }
}

#[test]
fn new_primitives_clear_extrusions_on_offset_planes_after_edits_in_both_directions() {
    for (offset, height) in [(40., 4.), (-40., -4.)] {
        let mut doc = Document::new();
        let plane = doc.add_reference_plane(ReferencePlane {
            support: PlaneSupport::Base(Plane::Yz), offset: 0.,
        }, vec![]).unwrap();
        let sk = doc.add_sketch_on_plane(plane).unwrap();
        doc.sketch_add(sk, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
        let body = doc.extrude(sk, height).unwrap();
        doc.set_plane_offset(plane, offset);
        doc.set_position(body, [30., 0., 0.]);
        let mut engine = MeshEngine::new();
        let mesh = engine.build(&doc.tagged_solid_of(body).unwrap()).unwrap();
        let right = mesh.exact_bounds.unwrap()[1][0] + 30.;
        let next = doc.add(ShapeKind::Box);
        let left = doc.item(next).unwrap().position[0] - 20.;
        assert!((left - right - 20.).abs() < 1e-6, "{offset}, {height}: {left} vs {right}");
    }
}

#[test]
fn new_primitives_clear_a_boss_after_its_support_face_moves() {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let stock = doc.add(ShapeKind::Box);
    let (end, name) = face(&doc, &mut engine, stock, [20., 0., 0.], [1., 0., 0.]);
    let plane = doc.add_reference_plane(ReferencePlane {
        support: PlaneSupport::Face(end), offset: 35.,
    }, vec![name]).unwrap();
    let sk = doc.add_sketch_on_plane(plane).unwrap();
    doc.set_separate_body(sk, true);
    doc.sketch_add(sk, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
    let body = doc.extrude(sk, 14.).unwrap();
    doc.set_position(stock, [60., 10., 0.]);
    let right = engine.build(&doc.tagged_solid_of(body).unwrap()).unwrap().exact_bounds.unwrap()[1][0];
    let next = doc.add(ShapeKind::Cylinder);
    let item = doc.item(next).unwrap();
    assert!(item.position[0] - item.shape().unwrap().half_extents()[0] >= right + 19.999);
}

#[test]
fn removing_a_hole_keeps_surviving_plane_faces_and_sketch_edges_on_the_stock() {
    for delete in [false, true] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        let hole = doc.hole(stock, 4., Some(5.), solid_engine::FacePick {
            point: [8., 10., 5.], normal: [0., 1., 0.],
        }).unwrap();
        let mut engine = MeshEngine::new();
        let (top, name) = face(&doc, &mut engine, hole, [0., 10., 0.], [0., 1., 0.]);
        let (bottom, underside) = face(&doc, &mut engine, hole, [0., -10., 0.], [0., -1., 0.]);
        let plane = doc.add_reference_plane(ReferencePlane {
            support: PlaneSupport::Face(top), offset: 4.,
        }, vec![name.clone()]).unwrap();
        let middle = doc.add_reference_plane(ReferencePlane {
            support: PlaneSupport::Midway([top, bottom]), offset: 0.,
        }, vec![name.clone(), underside]).unwrap();
        let sk = doc.add_sketch(top.plane);
        doc.attach_sketch(sk, hole, name, top.grid, top.plane, ([0.,10.,0.], [0.;3])).unwrap();
        let mesh = engine.build(&doc.sketch_plane_query(sk).unwrap()).unwrap();
        let edge = mesh.sketch_edges.iter().find(|e| e.boundary && matches!(e.curve,
            Some(solid_engine::ProjectedCurve::Line { a, b }) if a[0] == 20. && b[0] == 20.)).unwrap();
        let line = doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
        doc.sketch_add(sk, Outline::Circle { center: [0.;2], radius: 2. }).unwrap();
        let point = doc.sketch_geometry(sk).unwrap().curves[1].1.center().unwrap();
        doc.sketch_constrain(sk, solid_engine::Constraint::DistanceToLine(point, line, 20.)).unwrap();
        if delete { doc.delete_features(&[hole]).unwrap(); } else { assert!(doc.release(hole)); }
        let reopened = Document::from_json(&doc.to_json()).unwrap();
        for (id, y) in [(plane, 24.), (middle, 10.)] {
            assert!(reopened.item(id).unwrap().reference_plane().unwrap().support.faces().iter().all(|f| f.target == stock));
            let mesh = engine.build(&reopened.reference_plane_query(id).unwrap()).unwrap();
            assert!((mesh.sketch_frame.unwrap().position[1] - y).abs() < 1e-8);
        }
        assert_eq!(reopened.sketch_attachment(sk).unwrap().target, stock);
        let mesh = engine.build(&reopened.sketch_plane_query(sk).unwrap()).unwrap();
        assert!(mesh.sketch_geometry.is_some() && mesh.sketch_error.is_none());
        assert!(doc.undo());
        assert_eq!(doc.plane_stock(plane), Some(hole));
    }
}

#[test]
fn deleting_an_intersect_keeps_a_plane_on_the_input_that_generated_its_face() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Box);
    doc.set_position(b, [15., 10., 0.]);
    let part = doc.combine(CombineMode::Intersect, &[a,b]).unwrap();
    let mut engine = MeshEngine::new();
    let (side, name) = face(&doc, &mut engine, part, [-5.,10.,0.], [-1.,0.,0.]);
    assert_eq!(name.faces[0].item, b);
    let plane = doc.add_reference_plane(ReferencePlane {
        support: PlaneSupport::Face(side), offset: 0.,
    }, vec![name]).unwrap();
    doc.delete_features(&[part]).unwrap();
    assert_eq!(doc.plane_stock(plane), Some(b));
    let mesh = engine.build(&doc.reference_plane_query(plane).unwrap()).unwrap();
    assert!((mesh.sketch_frame.unwrap().position[0] + 5.).abs() < 1e-8);
}

#[test]
fn mixed_datum_and_face_sections_build_in_both_loft_orders_and_sweep_roles() {
    use solid_engine::Solid;
    use solid_model::Kind;
    for sweep in [false, true] {
        for face_first in [true, false] {
            let mut doc = Document::new();
            let stock = doc.add(ShapeKind::Box);
            let mut engine = MeshEngine::new();
            let (top, name) = face(&doc, &mut engine, stock, [0.,10.,0.], [0.,1.,0.]);
            let attached = doc.add_sketch(top.plane);
            doc.attach_sketch(attached, stock, name, top.grid, top.plane, ([0.,10.,0.], [0.;3])).unwrap();
            let plane = doc.add_reference_plane(ReferencePlane {
                support: PlaneSupport::Base(if sweep { Plane::Yz } else { Plane::Xz }),
                offset: if sweep { 0. } else { 40. },
            }, vec![]).unwrap();
            let datum = doc.add_sketch_on_plane(plane).unwrap();
            let ids = if face_first { [attached, datum] } else { [datum, attached] };
            let circle = Outline::Circle { center: [0.;2], radius: 2. };
            doc.sketch_add(ids[0], circle.clone()).unwrap();
            let (kind, solid, volume) = if sweep {
                doc.sketch_add_path(ids[1], [0.;2], &[line([12.,0.])], &[]).unwrap();
                (Kind::Sweep { profile: ids[0], path: ids[1] }, Solid::Sweep {
                    profile: Box::new(doc.section(ids[0]).unwrap()), path: Box::new(doc.rail(ids[1]).unwrap()),
                }, 48. * std::f64::consts::PI)
            } else {
                doc.sketch_add(ids[1], circle).unwrap();
                (Kind::Loft { sections: ids.to_vec() }, Solid::Loft {
                    sections: ids.iter().map(|&id| doc.section(id).unwrap()).collect(),
                }, 80. * std::f64::consts::PI)
            };
            // The face section also projects a stock edge and dimensions one of its
            // points. Both the projected geometry and its frame must reach the right slot.
            let mesh = engine.build(&doc.sketch_plane_query(attached).unwrap()).unwrap();
            let edge = mesh.sketch_edges.iter().find(|e| e.boundary && matches!(e.curve,
                Some(solid_engine::ProjectedCurve::Line { a, b }) if a[0] == 20. && b[0] == 20.)).unwrap();
            let point = doc.sketch_geometry(attached).unwrap().points[0].0;
            let line = doc.convert_edges(attached, std::slice::from_ref(edge), true).unwrap()[0];
            doc.sketch_constrain(attached, solid_engine::Constraint::DistanceToLine(point, line, 20.)).unwrap();
            let preview = engine.build(&doc.section_candidate(&ids, solid)).unwrap();
            assert!((preview.volume - volume).abs() < 1., "{sweep}/{face_first}: {}", preview.volume);
            let part = doc.commit_built_section(doc.revision(), &kind).unwrap();
            let reopened = Document::from_json(&doc.to_json()).unwrap();
            let built = engine.build(&reopened.tagged_solid_of(part).unwrap()).unwrap();
            assert!((built.volume - preview.volume).abs() < 1.);
            assert!(doc.undo());
            let entered = if sweep { doc.sweep(ids[0], ids[1]) } else { doc.loft(&ids) }.unwrap();
            assert!(engine.build(&doc.tagged_solid_of(entered).unwrap()).is_ok());
        }
    }
}

#[test]
fn model_loft_validates_the_current_face_plane_in_either_order() {
    for reverse in [false, true] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        let (face, name) = face(&doc, &mut MeshEngine::new(), stock, [0.,10.,0.], [0.,1.,0.]);
        let p = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(face), offset: 0. }, vec![name]).unwrap();
        let q = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset: 40. }, vec![]).unwrap();
        let sections = [p, q].map(|plane| {
            let sk = doc.add_sketch_on_plane(plane).unwrap();
            doc.sketch_add(sk, Outline::Circle { center: [0.;2], radius: 3. }).unwrap();
            sk
        });
        let ids = if reverse { [sections[1], sections[0]] } else { sections };
        let loft = doc.loft(&ids).unwrap();
        assert!(MeshEngine::new().build(&doc.tagged_solid_of(loft).unwrap()).is_ok());
    }
}

#[test]
fn a_body_mirrored_on_a_datum_cannot_be_used_as_a_sweep_path() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let datum = doc.add_reference_plane(ReferencePlane {
        support: PlaneSupport::Base(Plane::Yz), offset: 30.,
    }, vec![]).unwrap();
    let mirror = doc.mirror_on_plane(stock, datum).unwrap();
    assert_eq!(doc.rail(mirror).unwrap_err(), "Choose a path sketch.");
    assert!(doc.section(mirror).is_none());
    assert!(doc.base_plane_sketch_frame(mirror).is_none());
}

#[test]
fn a_rib_on_a_named_end_plane_moves_with_that_end_and_reopens() {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let stock = bracket(&mut doc);
    let (end,name) = face(&doc,&mut engine,stock,[3.,30.,40.],[0.,0.,1.]);
    let plane = doc.add_reference_plane(ReferencePlane {support:PlaneSupport::Face(end),offset:-10.},vec![name]).unwrap();
    let sketch = doc.add_sketch_on_plane(plane).unwrap();
    doc.sketch_add_path(sketch,[6.,36.],&[line([36.,6.])],&[]).unwrap();
    let kind = solid_model::Kind::Rib{source:stock,sketch,thickness:6.,flipped:false};
    assert!(engine.build(&doc.rib_candidate(stock,sketch,6.,false).unwrap()).unwrap().exact);
    let rib = doc.commit_built_section(doc.revision(),&kind).unwrap();
    for length in [80.,120.] {
        doc.set_extrude(stock,length,true);
        let json=doc.to_json();
        assert!(json.contains("\"version\": 25"));
        let reopened=Document::from_json(&json).unwrap();
        assert_eq!(reopened.to_json(),json);
        let body=engine.build(&reopened.tagged_solid_of(rib).unwrap()).unwrap();
        assert!(body.exact && (body.volume-(684.*length+2700.)).abs()<0.0005);
        assert!(body.face_at([15.,15.,length/2.-7.],[0.,0.,1.]).is_some());
    }
}

#[test]
fn a_failed_rib_passes_its_stock_to_history_and_delete_restores_its_sketch() {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let stock = bracket(&mut doc);
    let sketch = doc.add_sketch(Plane::Xy);
    doc.sketch_add_path(sketch, [6.,36.], &[line([36.,6.])], &[]).unwrap();
    let kind = solid_model::Kind::Rib {source:stock, sketch, thickness:6., flipped:false};
    let rib = doc.commit_built_section(doc.revision(), &kind).unwrap();
    doc.set_rib(rib,6.,true);
    let history = doc.build_history(rib,&mut engine,&|| false).unwrap();
    assert!(history.omitted.contains(&rib));
    let row = &history.rows[&rib];
    assert_eq!(row.failure.as_ref().unwrap().feature_refusal(), Some(solid_engine::FeatureRefusal::RibOpenSide));
    assert!(row.reason().unwrap().contains("open on this side"));
    assert!((row.mesh.as_ref().unwrap().volume - 54720.).abs()<0.0005);
    doc.set_suppressed(rib,true);
    let reopened = Document::from_json(&doc.to_json()).unwrap();
    assert!((engine.build(&reopened.tagged_solid_of(rib).unwrap()).unwrap().volume - 54720.).abs()<0.0005);
    doc.delete_features(&[rib]).unwrap();
    assert!(doc.parent_of(stock).is_none() && doc.parent_of(sketch).is_none());
    assert!(doc.item(stock).is_some() && doc.item(sketch).is_some());
}

#[test]
fn a_construction_guide_is_ignored_and_two_separate_drawing_lines_are_refused() {
    use solid_model::{LooseCurve, SketchPoint::At};
    let mut doc=Document::new();
    let stock=bracket(&mut doc);
    let sk=doc.add_sketch(Plane::Xy);
    doc.sketch_add_curve(sk,LooseCurve::Line{a:At([0.,0.]),b:At([0.,30.])}).unwrap();
    doc.sketch_add_path(sk,[6.,36.],&[line([36.,6.])],&[]).unwrap();
    let rib=doc.rib_candidate(stock,sk,6.,false).unwrap();
    assert!(MeshEngine::new().build(&rib).unwrap().exact);
    doc.sketch_add_path(sk,[8.,8.],&[line([12.,9.])],&[]).unwrap();
    assert!(doc.rib_candidate(stock,sk,6.,false).unwrap_err().contains("one open, unbranched chain"));
}

#[test]
fn repeating_a_rib_on_an_end_plane_keeps_one_stock_and_rebuilds_the_seed_prism() {
    use solid_model::{Axis, Kind, PatternKind};
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let stock = bracket(&mut doc);
    let (end, name) = face(&doc, &mut engine, stock, [3., 30., 40.], [0., 0., 1.]);
    let offset = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(end), offset: -10. }, vec![name]).unwrap();
    let middle = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xy), offset: 0. }, Vec::new()).unwrap();
    let sketch = doc.add_sketch_on_plane(offset).unwrap();
    let lines = doc.sketch_add_path(sketch, [6., 36.], &[line([36., 6.])], &[]).unwrap();
    let rib = doc.commit_built_section(doc.revision(), &Kind::Rib { source: stock, sketch, thickness: 6., flipped: false }).unwrap();

    assert!(doc.to_json().contains(r#""version": 25"#));
    let original = engine.build(&doc.tagged_solid_of(rib).unwrap()).unwrap();
    let rib_cap = original.face_at([15., 15., 33.], [0., 0., 1.]).unwrap();
    assert_eq!(original.face_owner(rib_cap as usize), Some(rib));
    for mirror in [false, true] {
        let mut doc = Document::from_json(&doc.to_json()).unwrap();
        let repeat = if mirror {
            doc.mirror_on_plane(rib, middle).unwrap()
        } else {
            doc.pattern(rib, PatternKind::Linear {axis: Axis::Z, spacing: -20., count: 3}).unwrap()
        };
        assert_eq!(doc.item(repeat).unwrap().kind.whole_body(), Some(false));
        for length in [80., 120.] {
            doc.set_extrude(stock, length, true);
            let saved = doc.to_json();
            assert!(saved.contains(r#""version": 26"#));
            let reopened = Document::from_json(&saved).unwrap();
            let rebuilt = engine.build(&reopened.tagged_solid_of(repeat).unwrap()).unwrap();
            let expected = 684. * length + if mirror { 2. } else { 3. } * 2700.;
            assert!(rebuilt.exact && (rebuilt.volume - expected).abs() < 0.0005, "{} vs {expected}", rebuilt.volume);
            for z in if mirror { vec![length/2.-7., -length/2.+13.] } else { vec![length/2.-7., length/2.-27., length/2.-47.] } {
                assert!(rebuilt.face_at([15., 15., z], [0., 0., 1.]).is_some(), "{z}");
                let index = rebuilt.face_at([21., 21., z - 3.], [1., 1., 0.]).unwrap() as usize;
                let (pick, _, _) = rebuilt.sketch_support(index).expect("a named slope on each rib");
                assert_eq!(rebuilt.named_face_index(&pick).unwrap(), index);
                assert!(pick.faces.iter().any(|face| face.item == rib && face.curve == Some(lines[0])
                    && face.parents.iter().any(|p| p.item == repeat && p.role.starts_with("instance "))),
                    "rib {rib}, repeat {repeat}, at {z}: {pick:?}");
            }
        }
    }
}

#[test]
fn add_shape_clears_the_exact_end_of_a_rotated_rib_and_its_pattern() {
    use solid_engine::{BoolMode,Solid};
    use solid_model::{Axis,Kind,PatternKind};
    for (side, patterned) in [(1.,false),(-1.,false),(1.,true)] {
        let mut doc=Document::new();
        let stock=bracket(&mut doc);
        let sk=doc.add_sketch(Plane::Xy);
        doc.set_position(sk,[0.,0.,side*40.]);
        doc.sketch_add_path(sk,[6.,36.],&[line([36.,6.])],&[]).unwrap();
        let rib=doc.commit_built_section(doc.revision(), &Kind::Rib {source:stock, sketch:sk,thickness:60.,flipped:false}).unwrap();
        let root=if patterned { doc.pattern(rib,PatternKind::Linear{axis:Axis::Z,spacing:80.,count:2}).unwrap() } else {rib};
        doc.set_rotation(root,[0.,side*90.,0.]);
        let new=doc.add(ShapeKind::Box);
        let placed=|id| {
            let item=doc.item(id).unwrap();
            Solid::Placed {solid:Box::new(doc.tagged_solid_of(id).unwrap()),position:item.position,rotation:item.rotation}
        };
        let mut engine=MeshEngine::new();
        let (a,b)=(placed(root),placed(new));
        let (ma,mb)=(engine.build(&a).unwrap(),engine.build(&b).unwrap());
        let combined=engine.build(&Solid::Boolean {mode:BoolMode::Union,a:Box::new(a),tools:vec![b]}).unwrap();
        let overlap=ma.volume+mb.volume-combined.volume;
        assert!(ma.exact && mb.exact && combined.exact && overlap.abs()<0.0005,"overlap {overlap:.3} mm3");
        let gap=mb.exact_bounds.unwrap()[0][0]-ma.exact_bounds.unwrap()[1][0];
        assert!((gap-20.).abs()<0.0005,"gap {gap}");
    }
}

#[test]
fn a_rib_with_a_converted_construction_edge_rebuilds_on_its_face() {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let stock = bracket(&mut doc);
    let (end, name) = face(&doc, &mut engine, stock, [3., 30., 40.], [0., 0., 1.]);
    let support = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
    let frame = support.resolve_sketch_plane(&name, &end.grid, end.plane).unwrap();
    let edges = support.project_edges(&name, frame).unwrap();
    let sketch = doc.add_sketch(frame.plane);
    doc.attach_sketch(sketch, stock, name, end.grid, frame.plane, (frame.position, frame.rotation)).unwrap();
    doc.sketch_add_path(sketch, [6., 36.], &[line([36., 6.])], &[]).unwrap();
    // A separate hand-drawn construction line also stays outside the rib chain.
    use solid_model::{LooseCurve, SketchPoint::At};
    doc.sketch_add_curve(sketch, LooseCurve::Line { a: At([1., 1.]), b: At([2., 2.]) }).unwrap();
    for converted in [false, true] {
        if converted {
            let guide = edges.iter().find(|e| e.boundary && matches!(e.curve, Some(solid_engine::ProjectedCurve::Line { .. }))).unwrap();
            doc.convert_edges(sketch, std::slice::from_ref(guide), true).unwrap();
        }
        let candidate = doc.rib_candidate(stock, sketch, 6., false).unwrap();
        let mesh = engine.build(&candidate).unwrap();
        assert!(mesh.exact && (mesh.volume - 57_420.).abs() < 0.0005);
    }
    let kind = solid_model::Kind::Rib { source: stock, sketch, thickness: 6., flipped: false };
    let rib = doc.commit_built_section(doc.revision(), &kind).unwrap();
    for length in [80., 120.] {
        doc.set_extrude(stock, length, true);
        let reopened = Document::from_json(&doc.to_json()).unwrap();
        let mesh = engine.build(&reopened.tagged_solid_of(rib).unwrap()).unwrap();
        assert!(mesh.exact && (mesh.volume - (684. * length + 2700.)).abs() < 0.0005);
        assert!(mesh.face_at([15., 15., length * 0.5 + 3.], [0., 0., 1.]).is_some());
    }
}

#[test]
fn sketches_follow_each_rib_slope_and_the_exposed_supports_after_resize() {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let stock = bracket(&mut doc);
    let (end, name) = face(&doc, &mut engine, stock, [3., 30., 40.], [0., 0., 1.]);
    let support = engine.build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
    let frame = support
        .resolve_sketch_plane(&name, &end.grid, end.plane)
        .unwrap();
    let edges = support.project_edges(&name, frame).unwrap();
    let sketch = doc.add_sketch(frame.plane);
    doc.attach_sketch(
        sketch,
        stock,
        name,
        end.grid,
        end.plane,
        (frame.position, frame.rotation),
    )
    .unwrap();
    let lines = doc
        .sketch_add_path(sketch, [6., 36.], &[line([20., 26.]), line([36., 6.])], &[])
        .unwrap();
    let guide = edges
        .iter()
        .find(|e| e.boundary && matches!(e.curve, Some(solid_engine::ProjectedCurve::Line { .. })))
        .unwrap();
    doc.convert_edges(sketch, std::slice::from_ref(guide), true)
        .unwrap();
    let joint = doc
        .sketch_geometry(sketch)
        .unwrap()
        .points
        .into_iter()
        .find(|(_, p)| *p == [20., 26.])
        .unwrap()
        .0;
    let kind = solid_model::Kind::Rib {
        source: stock,
        sketch,
        thickness: 6.,
        flipped: false,
    };
    let rib = doc.commit_built_section(doc.revision(), &kind).unwrap();
    let mut followers = Vec::new();
    for (length, middle_y) in [(80., 26.), (120., 30.)] {
        doc.set_extrude(stock, length, true);
        if middle_y != 26. {
            doc.sketch_move_point(sketch, joint, [20., middle_y])
                .unwrap();
            doc = Document::from_json(&doc.to_json()).unwrap();
        }
        let body = engine.build(&doc.tagged_solid_of(rib).unwrap()).unwrap();
        let z = length / 2.;
        let area = 450. + 15. * (20. + middle_y - 42.);
        assert!(body.exact && (body.volume - (684. * length + 6. * area)).abs() < 0.0005);
        let faces = [
            ([13., (36. + middle_y) / 2., z], [36. - middle_y, 14., 0.]),
            ([28., (6. + middle_y) / 2., z], [middle_y - 6., 16., 0.]),
            ([6., 15., z + 1.], [-1., 0., 0.]),
            ([15., 6., z + 1.], [0., -1., 0.]),
            ([15., 15., z + 3.], [0., 0., 1.]),
            ([15., 15., z - 3.], [0., 0., -1.]),
        ];
        for (i, (point, direction)) in faces.into_iter().enumerate() {
            let index = body.face_at(point, direction).unwrap() as usize;
            let (name, grid, plane) = body
                .sketch_support(index)
                .unwrap_or_else(|| panic!("rib face {i} at {point:?} has no sketch support"));
            assert_eq!(name.faces[0].item, rib);
            if i < 2 {
                assert_eq!(name.faces[0].curve, Some(lines[i]));
            }
            if (2..4).contains(&i) {
                assert!(name.faces[0]
                    .parents
                    .iter()
                    .any(|p| p.item == stock && p.curve.is_some()));
            }
            if length == 80. {
                let local = body.resolve_sketch_plane(&name, &grid, plane).unwrap();
                let follower = doc.add_sketch(Plane::Yz);
                doc.attach_sketch(
                    follower,
                    rib,
                    name.clone(),
                    grid,
                    plane,
                    (local.position, local.rotation),
                )
                .unwrap();
                followers.push((name.faces, follower));
            } else {
                let (identity, follower) = &followers[i];
                assert_eq!(&name.faces, identity);
                let query = doc.sketch_plane_query(*follower).unwrap();
                let frame = engine.build(&query).unwrap().sketch_frame.unwrap();
                let n = frame.axes().2;
                let len = direction.iter().map(|d| d * d).sum::<f64>().sqrt();
                assert!((0..3).all(|k| (n[k] - direction[k] / len).abs() < 1e-7));
                let distance: f64 = (0..3).map(|k| (point[k] - frame.position[k]) * n[k]).sum();
                assert!(distance.abs() < 1e-7);
            }
        }
        assert_ne!(followers[2].0, followers[3].0);
    }
}

#[test]
fn a_single_flat_rib_slope_keeps_both_collinear_sketch_lines_as_its_generators() {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let stock = bracket(&mut doc);
    let sketch = doc.add_sketch(Plane::Xy);
    let curves = doc
        .sketch_add_path(sketch, [36., 6.], &[line([21., 21.]), line([6., 36.])], &[])
        .unwrap();
    let kind = solid_model::Kind::Rib {
        source: stock,
        sketch,
        thickness: 6.,
        flipped: false,
    };
    let rib = doc.commit_built_section(doc.revision(), &kind).unwrap();
    for thickness in [6., 4.] {
        doc.set_rib(rib, thickness, false);
        let mesh = engine.build(&doc.tagged_solid_of(rib).unwrap()).unwrap();
        assert!(mesh.exact && (mesh.volume - (54_720. + 450. * thickness)).abs() < 0.0005);
        let slope = mesh.face_at([21., 21., 0.], [1., 1., 0.]).unwrap();
        let (name, _, _) = mesh.sketch_support(slope as usize).unwrap();
        let lines: Vec<_> = name.faces[0]
            .parents
            .iter()
            .map(|p| {
                assert_eq!(p.item, rib);
                p.curve.unwrap()
            })
            .collect();
        assert_eq!(lines, curves);
    }
}

#[test]
fn fixed_dimension_features_place_a_new_shape_before_the_display_worker_finishes() {
    let mut doc = Document::from_json(include_str!("../../../samples/flange.solid")).unwrap();
    let root = doc.roots()[0].id;
    let added = doc.add_with_meshes(ShapeKind::Box, |_, id| Err(id));
    assert!(added.is_ok(), "Add unnecessarily waited for the display of root {root}");
    let added = added.unwrap();
    let mut engine = MeshEngine::new();
    let stock = engine.build(&doc.tagged_solid_of(root).unwrap()).unwrap();
    let item = doc.item(added).unwrap();
    assert!(item.position[0] - 20. >= stock.exact_bounds.unwrap()[1][0] + 20. - 1e-8);
}

#[test]
fn replacing_a_rib_pattern_cannot_move_a_slope_pick_to_the_new_copy() {
    use solid_model::{Axis, Kind, PatternKind};
    let mut doc = Document::new();
    let stock = bracket(&mut doc);
    let sketch = doc.add_sketch(Plane::Xy);
    let lines = doc.sketch_add_path(sketch, [6., 36.], &[line([36., 6.])], &[]).unwrap();
    let rib = doc.commit_built_section(doc.revision(), &Kind::Rib {
        source: stock, sketch, thickness: 6., flipped: false,
    }).unwrap();
    let pattern = |d: &mut Document, spacing| d.pattern(rib, PatternKind::Linear {
        axis: Axis::Z, spacing, count: 2,
    }).unwrap();
    let mut engine = MeshEngine::new();
    let old_row = pattern(&mut doc, 12.);
    let before = engine.build(&doc.tagged_solid_of(old_row).unwrap()).unwrap();
    let index = before.face_at([21., 21., 12.], [1., 1., 0.]).unwrap() as usize;
    let (mut pick, _, _) = before.sketch_support(index).unwrap();
    pick.curve_labels.clear();
    // The pick is on the row's second rib, and is named as that copy.
    assert_eq!(doc.pick_description(&pick), format!("the side of Rib 1, copy 2 of Linear Pattern 1 along {}",
        doc.sketch_curve_name(sketch, lines[0]).unwrap()));

    doc.delete_features(&[old_row]).unwrap();
    let new_row = pattern(&mut doc, 24.);
    assert_ne!(old_row, new_row);
    let reopened = Document::from_json(&doc.to_json()).unwrap();
    let after = engine.build(&reopened.tagged_solid_of(new_row).unwrap()).unwrap();
    let index = after.face_at([21., 21., 24.], [1., 1., 0.]).unwrap() as usize;
    let (current, _, _) = after.sketch_support(index).unwrap();
    assert_eq!(after.named_face_index(&current).unwrap(), index);
    assert!(after.named_face_index(&pick).is_err(), "the old pick followed the new row");
}
