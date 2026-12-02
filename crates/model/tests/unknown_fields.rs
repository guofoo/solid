use solid_model::{Document, Shape, ShapeKind};

#[test]
fn opening_names_unknown_fields_before_save_drops_them() {
    let mut doc = Document::new();
    let id = doc.add(ShapeKind::Box);
    let text = doc
        .to_json()
        .replace(
            "\"version\": 10",
            "\"version\": 9, \"client_record\": {}, \"pattern_previews\": [{\"archive\": 1}]",
        )
        .replace(
            "\"visible\": true",
            "\"visible\": true, \"supplier\": false",
        )
        .replace("\"width\":", "\"inspection\": [1], \"width\":");
    let mut opened = Document::from_json(&text).unwrap();
    let warning = opened.unknown_fields().unwrap();
    assert!(
        warning.contains("3 unrecognised fields") && warning.contains("Save will not keep them"),
        "{warning}"
    );
    for name in ["client_record", "supplier", "inspection"] {
        assert!(warning.contains(name));
    }
    assert!(!warning.contains("archive") && !opened.is_modified());
    opened.set_shape(
        id,
        Shape::Box {
            width: 75.,
            height: 20.,
            depth: 30.,
        },
    );
    let new = opened.to_json();
    assert!(new.contains("75.0"));
    for name in [
        "client_record",
        "supplier",
        "inspection",
        "pattern_previews",
    ] {
        assert!(!new.contains(name));
    }
    assert!(Document::from_json(&new)
        .unwrap()
        .unknown_fields()
        .is_none());
}

#[test]
fn archive_alone_is_quiet_and_field_examples_are_bounded() {
    let doc = Document::new().to_json();
    let archived = doc.replace("\"items\":", "\"pattern_previews\": {\"a\": 0}, \"items\":");
    assert!(Document::from_json(&archived)
        .unwrap()
        .unknown_fields()
        .is_none());
    let many = doc.replace(
        "\"items\":",
        "\"one\":0,\"two\":0,\"three\":0,\"four\":0,\"five\":0,\"items\":",
    );
    let opened = Document::from_json(&many).unwrap();
    let msg = opened.unknown_fields().unwrap();
    assert!(
        msg.contains("5 unrecognised fields") && msg.contains("one") && !msg.contains("five"),
        "{msg}"
    );
}

#[test]
fn an_old_extrusions_zero_draft_is_known_and_survives_save() {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(solid_engine::Plane::Xy);
    doc.sketch_add(
        sketch,
        solid_engine::Outline::Circle {
            center: [0.; 2],
            radius: 4.,
        },
    )
    .unwrap();
    doc.extrude(sketch, 10.).unwrap();
    let saved = doc.to_json().replace("\"version\": 10", "\"version\": 8");
    assert!(saved.contains("\"version\": 8") && saved.contains("\"draft\": 0.0"));
    let restored = Document::from_json(&saved).unwrap();
    assert_eq!(restored.unknown_fields(), None);
    assert!(restored.to_json().contains("\"draft\": 0.0"));

    // The old version cannot express a nonzero draft. Warn when it would actually be lost.
    let incompatible = saved.replace("\"draft\": 0.0", "\"draft\": 5.0, \"shop_note\": 1");
    let restored = Document::from_json(&incompatible).unwrap();
    let warning = restored.unknown_fields().unwrap();
    assert!(
        warning.contains("2 unrecognised fields")
            && warning.contains("draft")
            && warning.contains("shop_note"),
        "{warning}"
    );
}
