use solid_engine::{Engine, MeshEngine, Outline, Solid, StepFile};
use solid_model::{CombineMode, Document, FacePick, PlaneFace, PlaneSupport, ReferencePlane, ShapeKind};

fn stock() -> String {
    let mut file = StepFile::default();
    file.add(
        "Stock",
        &Solid::Box {
            size: [60., 20., 40.],
        },
        [0.; 3],
        [0.; 3],
    )
    .unwrap();
    String::from_utf8(file.finish().unwrap()).unwrap()
}

#[test]
fn imported_stock_survives_native_save_and_named_sketch_boss_and_pocket() {
    for (mode, height) in [(CombineMode::Union, 8.), (CombineMode::Cut, -3.)] {
        let (mut doc, omitted) = Document::from_step(&stock()).unwrap();
        assert!(omitted.is_empty() && doc.is_modified());
        let id = doc.items()[0].id;
        let mut engine = MeshEngine::new();
        let mesh = engine.build(&doc.tagged_solid_of(id).unwrap()).unwrap();
        let top = mesh.face_at([12., 10., 0.], [0., 1., 0.]).unwrap();
        let (name, grid, plane) = mesh.sketch_support(top as usize).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sketch = doc.add_sketch(plane);
        doc.attach_sketch(
            sketch,
            id,
            name,
            grid,
            plane,
            (frame.position, frame.rotation),
        )
        .unwrap();
        doc.sketch_add(
            sketch,
            Outline::Circle {
                center: [0., 0.],
                radius: 3.,
            },
        )
        .unwrap();
        let tool = doc.extrude(sketch, height).unwrap();
        let root = doc.combine_on_face(mode, id, tool).unwrap();
        let text = doc.to_json();
        let rebuilt = Document::from_json(&text).unwrap();
        assert_eq!(doc.items(), rebuilt.items());
        assert!(!rebuilt.is_modified() && rebuilt.unknown_fields().is_none());
        assert_eq!(rebuilt.to_json(), text);
        let mesh = MeshEngine::new()
            .build(&rebuilt.tagged_solid_of(root).unwrap())
            .unwrap();
        let expected = 48000. + std::f64::consts::PI * 9. * height;
        assert!(
            mesh.exact && (mesh.volume - expected).abs() < expected * 1e-6,
            "{:?} {}",
            mesh.approximation_reason(),
            mesh.volume
        );
    }
}

#[test]
fn imported_sources_alone_require_their_file_version_and_reject_damaged_geometry() {
    let (doc, _) = Document::from_step(&stock()).unwrap();
    let saved = doc.to_json();
    assert!(saved.contains("\"version\": 24,") && saved.contains("MANIFOLD_SOLID_BREP"));
    for invalid in [
        saved.replace("\"version\": 24,", "\"version\": 23,"),
        saved.replace("CLOSED_SHELL", "OPEN_SHELL"),
    ] {
        assert!(Document::from_json(&invalid).is_err());
    }
    let mut native = Document::new();
    native.add(ShapeKind::Box);
    assert!(native.to_json().contains("\"version\": 10,"));
}

#[test]
fn identically_named_coincident_solids_keep_distinct_face_owners_after_reopen() {
    let mut file = StepFile::default();
    for _ in 0..2 {
        file.add("Stock", &Solid::Box { size: [20.; 3] }, [0.; 3], [0.; 3])
            .unwrap();
    }
    let source = String::from_utf8(file.finish().unwrap()).unwrap();
    let (doc, omitted) = Document::from_step(&source).unwrap();
    assert!(omitted.is_empty());
    let reopened = Document::from_json(&doc.to_json()).unwrap();
    assert_eq!(doc.items(), reopened.items());
    let named_tops = |d: &Document| {
        let mut engine = MeshEngine::new();
        d.items()
            .iter()
            .map(|item| {
                assert_eq!(item.name, "Stock");
                let mesh = engine.build(&d.tagged_solid_of(item.id).unwrap()).unwrap();
                let face = mesh.face_at([3., 10., 0.], [0., 1., 0.]).unwrap();
                let (name, _, _) = mesh.sketch_support(face as usize).unwrap();
                assert_eq!(name.faces.len(), 1);
                assert_eq!(name.faces[0].item, item.id);
                name.faces
            })
            .collect::<Vec<_>>()
    };
    let tops = named_tops(&doc);
    assert_eq!(tops.len(), 2);
    assert_ne!(tops[0], tops[1]);
    assert_eq!(tops, named_tops(&reopened));
}

#[test]
fn a_separate_boss_keeps_its_imported_support_when_the_hole_misses() {
    let (mut doc, _) = Document::from_step(&stock()).unwrap();
    let imported = doc.items()[0].id;
    assert!(doc.inputs_of(imported).is_empty());
    let top = FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] };
    let hole = doc.hole(imported, 2., None, top).unwrap();
    let mut engine = MeshEngine::new();
    let plate = engine.build(&doc.tagged_solid_of(hole).unwrap()).unwrap();
    let face = plate.face_at([12., 10., 0.], top.normal).unwrap();
    let (name, grid, plane) = plate.sketch_support(face as usize).unwrap();
    let frame = plate.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, hole, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    doc.set_separate_body(sketch, true);
    doc.sketch_add(sketch, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
    let boss = doc.extrude(sketch, 4.).unwrap();
    let good = engine.build(&doc.tagged_solid_of(boss).unwrap()).unwrap();

    doc.set_hole_pick(hole, FacePick { point: [1000., 10., 0.], ..top });
    let support = doc.build_history(hole, &mut engine, &|| false).unwrap();
    assert!(support.rows[&hole].failure.is_some());
    assert!((support.rows[&hole].mesh.as_ref().unwrap().volume - 48_000.).abs() < 1e-6);
    let result = doc.build_history(boss, &mut engine, &|| false).unwrap();
    assert_eq!(result.omitted, [hole].into());
    assert!(result.failed_items(&doc).next().is_none());
    let rebuilt = result.rows[&boss].mesh.as_ref().unwrap();
    assert!(rebuilt.exact && (rebuilt.volume - 16. * std::f64::consts::PI).abs() < 1e-6);
    assert_eq!(rebuilt.centre, good.centre);
}

#[test]
fn losing_a_mirror_plane_preserves_its_imported_seed_for_the_next_feature() {
    let (mut doc, _) = Document::from_step(&stock()).unwrap();
    let seed = doc.items()[0].id;
    let other = doc.add(ShapeKind::Box);
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(other).unwrap()).unwrap();
    let face = mesh.face_at([20., 0., 0.], [1., 0., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    let datum = doc.add_reference_plane(ReferencePlane {
        support: PlaneSupport::Face(PlaneFace { target: other, grid, plane }), offset: 60.,
    }, vec![name]).unwrap();
    let mirror = doc.mirror_on_plane(seed, datum).unwrap();
    let round = doc.fillet(mirror, 1., vec![]).unwrap();
    let mirrored = engine.build(&doc.tagged_solid_of(mirror).unwrap()).unwrap();
    assert!((mirrored.volume - 96_000.).abs() < 1e-6);
    doc.delete_features(&[other]).unwrap();

    let result = doc.build_history(round, &mut engine, &|| false).unwrap();
    assert_eq!(result.omitted, [mirror].into());
    assert!(result.rows[&mirror].reason().unwrap().contains("gone"));
    let recovered = result.rows[&mirror].mesh.as_ref().unwrap();
    assert!(recovered.exact && (recovered.volume - 48_000.).abs() < 1e-6);
    let finished = result.rows[&round].mesh.as_ref().unwrap();
    assert!(result.rows[&round].failure.is_none() && finished.exact && finished.volume < recovered.volume);
}
