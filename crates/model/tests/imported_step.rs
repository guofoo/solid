use solid_engine::{Engine, MeshEngine, Outline, Solid, StepFile};
use solid_model::{CombineMode, Document, ShapeKind};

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
fn a_step_product_name_is_the_default_heading_and_a_native_rename_survives_a_new_feature() {
    let (mut doc, _) = Document::from_step(&stock()).unwrap();
    let stock = doc.roots()[0].id;
    assert_eq!(doc.part_name(stock).as_deref(), Some("Stock"));
    assert!(!doc.to_json().contains("part_name"));
    doc.rename_part(stock, "Fixture");
    let round = doc.fillet(stock, 1., vec![]).unwrap();
    let file = doc.to_json();
    let opened = Document::from_json(&file).unwrap();
    assert!(opened.unknown_fields().is_none());
    assert_eq!(opened.part_name(round).as_deref(), Some("Fixture"));
    assert!(doc.rename_part(round, "Stock"));
    assert!(!doc.to_json().contains("part_name"));
}
