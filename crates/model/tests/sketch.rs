use solid_engine::{Engine, MeshEngine, Outline, Plane, Segment, Solid};
use solid_model::*;
use std::f64::consts::PI;

fn bracket(width: f64) -> Outline {
    Outline::Path {
        start: [0., 0.],
        segments: [[width, 0.], [width, 20.], [20., 20.], [20., 40.], [0., 40.]]
            .into_iter()
            .map(|to| Segment::Line { to })
            .collect(),
    }
}
fn circle() -> Outline {
    Outline::Circle { center: [10., 10.], radius: 4. }
}
fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < expected * 0.01, "{actual} vs {expected}");
}
fn ids(items: Vec<&Item>) -> Vec<ItemId> {
    items.iter().map(|i| i.id).collect()
}

#[test]
fn editing_the_first_sketch_rebuilds_the_cut_in_the_demo_part() {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let sketch = doc.add_sketch(Plane::Xz);
    let l = doc.sketch_add(sketch, bracket(60.)).unwrap();
    let plate = doc.extrude(sketch, 10.).unwrap();
    assert_eq!(doc.volume_of(plate), Some(16_000.));
    near(engine.build(&doc.solid_of(plate).unwrap()).unwrap().volume, 16_000.);
    let hole = doc.add_sketch(Plane::Xz);
    doc.sketch_add(hole, circle()).unwrap();
    doc.begin_group();
    let tool = doc.extrude(hole, 10.).unwrap();
    let cut = doc.combine(CombineMode::Cut, &[plate, tool]).unwrap();
    doc.end_group();
    let removed = PI * 16. * 10.;
    assert!((doc.volume_of(tool).unwrap() - removed).abs() < 1e-9);
    near(engine.build(&doc.solid_of(cut).unwrap()).unwrap().volume, 16_000. - removed);
    assert!(doc.undo());
    assert_eq!(ids(doc.roots()), [plate, hole]);
    assert!(doc.redo());
    assert!(doc.sketch_set(sketch, l, bracket(80.)));
    near(engine.build(&doc.solid_of(cut).unwrap()).unwrap().volume, 20_000. - removed);
    doc.set_position(hole, [100., 0., 0.]);
    near(engine.build(&doc.solid_of(cut).unwrap()).unwrap().volume, 20_000.);
}

#[test]
fn features_keep_the_sketch_placement_as_their_single_input() {
    for revolve in [false, true] {
        let mut doc = Document::new();
        let s = doc.add_sketch(Plane::Xy);
        assert_eq!(ids(doc.roots()), [s]);
        assert_eq!(doc.item(s).unwrap().name, "Sketch 1");
        assert!(!doc.item(s).unwrap().is_body());
        assert!(doc.solid_of(s).is_none());
        doc.sketch_add(s, circle()).unwrap();
        doc.set_position(s, [120., 1., 2.]);
        doc.set_rotation(s, [0., 90., 0.]);
        let first = doc.add(ShapeKind::Box);
        assert_eq!(doc.item(first).unwrap().position[0], 0.);
        let f = if revolve { doc.revolve(s, 180.) } else { doc.extrude(s, -8.) }.unwrap();
        let item = doc.item(f).unwrap();
        assert!(item.is_body() && item.visible);
        assert_eq!(item.name, if revolve { "Revolve 1" } else { "Extrude 1" });
        assert_eq!(item.position, [0.; 3]);
        assert_eq!(item.rotation, [0.; 3]);
        assert_ne!(item.color, doc.item(first).unwrap().color);
        assert_eq!(ids(doc.roots()), [first, f]);
        assert_eq!(ids(doc.inputs_of(f)), [s]);
        assert_eq!(doc.parent_of(s), Some(f));
        assert_eq!(doc.parent_of(f), None);
        if revolve {
            assert_eq!(doc.volume_of(f), None);
        }
        let solid = doc.solid_of(f).unwrap();
        let Solid::Placed { solid: inner, position, rotation } = &solid else { panic!() };
        assert_eq!(*position, [120., 1., 2.]);
        assert_eq!(*rotation, [0., 90., 0.]);
        assert!(matches!((&**inner, revolve), (Solid::Revolve { .. }, true) | (Solid::Extrude { .. }, false)));
        let mesh = MeshEngine::new().build(&solid).unwrap();
        let next = doc.add(ShapeKind::Box);
        assert!(doc.item(next).unwrap().position[0] - 20. >= f64::from(mesh.max[0]) + 19.99);
    }
}

#[test]
fn invalid_sketch_and_feature_edits_leave_the_document_and_history_alone() {
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    let other = doc.add(ShapeKind::Sphere);
    let rev = doc.revision();
    assert!(doc.extrude(s, 10.).is_none() && doc.revolve(s, 90.).is_none());
    assert!(doc.combine(CombineMode::Union, &[s, other]).is_none());
    assert!(doc.profile_of(other).is_none());
    assert!(doc.sketch_add(other, circle()).is_none());
    for bad in [
        Outline::Circle { center: [0., 0.], radius: 0. },
        Outline::Rect { center: [0.; 2], size: [1., -2.] },
        Outline::Path { start: [1., 2.], segments: vec![] },
        Outline::Circle { center: [f64::NAN, 0.], radius: 1. },
    ] {
        assert!(doc.sketch_add(s, bad).is_none());
    }
    assert_eq!(rev, doc.revision());
    let o = doc.sketch_add(s, circle()).unwrap();
    let rev = doc.revision();
    assert!(!doc.sketch_set(s, o, Outline::Circle { center: [0.; 2], radius: -1. }));
    assert!(!doc.sketch_set(s, o + 99, circle()));
    assert!(!doc.sketch_remove(other, o) && !doc.sketch_remove(s, o + 99));
    assert!(doc.extrude(99, 2.).is_none() && doc.revolve(99, 2.).is_none());
    for h in [0., f64::NAN, f64::INFINITY] {
        assert!(doc.extrude(s, h).is_none());
    }
    for a in [-1., 0., 361., f64::NAN] {
        assert!(doc.revolve(s, a).is_none());
    }
    assert_eq!(rev, doc.revision());
    let feature = doc.extrude(s, 2.).unwrap();
    let rev = doc.revision();
    assert!(doc.revolve(s, 90.).is_none() && doc.extrude(s, 2.).is_none());
    assert!(!doc.set_extrude(feature, 0., true) && !doc.set_extrude(other, 3., true));
    assert!(!doc.set_revolve(feature, 90.));
    assert_eq!(rev, doc.revision());
    let neg = doc.add_sketch(Plane::Yz);
    doc.sketch_add(neg, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
    let rev = doc.revision();
    assert!(doc.revolve(neg, 360.).is_none());
    assert_eq!(rev, doc.revision());
}

#[test]
fn duplicating_and_removing_a_feature_includes_its_own_sketch() {
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    let outline = doc.sketch_add(s, circle()).unwrap();
    let f = doc.revolve(s, 90.).unwrap();
    let revision = doc.revision();
    assert!(doc.remove(&[s]).is_empty() && doc.duplicate(&[s]).is_empty());
    assert!(!doc.set_revolve(f, 370.));
    assert_eq!(doc.revision(), revision);
    assert!(doc.set_revolve(f, 360.));
    let copy = doc.duplicate(&[f])[0];
    let input = doc.inputs_of(copy)[0].id;
    assert_ne!(input, s);
    assert_eq!(doc.item(input).unwrap().kind, doc.item(s).unwrap().kind);
    assert!(doc.sketch_remove(input, outline));
    assert_ne!(doc.profile_of(input), doc.profile_of(s));
    assert_eq!(doc.remove(&[f]), [f]);
    assert!(doc.item(s).is_none() && doc.item(input).is_some());
    assert!(doc.undo());
    assert_eq!(doc.inputs_of(f)[0].id, s);
}

#[test]
fn undo_and_redo_restore_each_sketch_edit_and_feature_parameter() {
    let mut doc = Document::new();
    let mut states = vec![doc.items().to_vec()];
    let s = doc.add_sketch(Plane::Yz);
    states.push(doc.items().to_vec());
    let id = doc.sketch_add(s, circle()).unwrap();
    states.push(doc.items().to_vec());
    let f = doc.extrude(s, -3.).unwrap();
    states.push(doc.items().to_vec());
    assert!(doc.set_extrude(f, 12., true));
    states.push(doc.items().to_vec());
    assert!(doc.sketch_set(s, id, bracket(60.)));
    states.push(doc.items().to_vec());
    assert!(doc.sketch_remove(s, id));
    assert_eq!(doc.volume_of(f), None);
    states.push(doc.items().to_vec());
    for before in states.iter().rev().skip(1) {
        assert!(doc.undo());
        assert_eq!(doc.items(), before);
    }
    assert!(!doc.undo());
    for after in states.iter().skip(1) {
        assert!(doc.redo());
        assert_eq!(doc.items(), after);
    }
    assert!(!doc.redo());
}

#[test]
fn saving_and_opening_preserves_outline_ids_arcs_and_feature_inputs() {
    let mut doc = Document::new();
    let body = doc.add(ShapeKind::Box);
    let s = doc.add_sketch(Plane::Xz);
    let removed = doc.sketch_add(s, circle()).unwrap();
    let keep = doc.sketch_add(s, bracket(60.)).unwrap();
    assert!(doc.sketch_remove(s, removed));
    let f = doc.extrude(s, 4.).unwrap();
    doc.set_extrude(f, -5., true);
    let cut = doc.combine(CombineMode::Cut, &[body, f]).unwrap();
    let r = doc.add_sketch(Plane::Yz);
    doc.sketch_add(
        r,
        Outline::Path {
            start: [2., 0.],
            segments: vec![Segment::Arc { through: [5., 1.], to: [3., 3.] }, Segment::Line { to: [2., 3.] }],
        },
    )
    .unwrap();
    doc.sketch_add(r, Outline::Rect { center: [20., 20.], size: [2., 3.] }).unwrap();
    doc.sketch_add(r, circle()).unwrap();
    let turn = doc.revolve(r, 180.).unwrap();
    let file = doc.to_json();
    assert!(file.contains(r#""version": 10"#));
    let mut back = Document::from_json(&file).unwrap();
    assert_eq!(back.to_json(), file);
    assert_eq!(back.items(), doc.items());
    assert_eq!(ids(back.roots()), [cut, turn]);
    assert_eq!(back.solid_of(cut), doc.solid_of(cut));
    assert!(back.sketch_set(s, keep, bracket(80.)));
}

#[test]
fn older_combinations_open_and_features_must_own_one_existing_sketch() {
    let v2 = r#"{"format":"solid-document","version":2,"next_id":9,"items":[
        {"id":1,"name":"a","shape":{"type":"sphere","radius":4},"position":[1,2,3],"rotation":[0,0,0],"color":[1,2,3],"visible":true},
        {"id":2,"name":"b","shape":{"type":"sphere","radius":2},"position":[1,2,3],"rotation":[0,0,0],"color":[1,2,3],"visible":false},
        {"id":8,"name":"hole","combine":{"mode":"cut","inputs":[1,2]},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}]}"#;
    let mut old = Document::from_json(v2).unwrap();
    assert_eq!(ids(old.roots()), [8]);
    assert_eq!(ids(old.inputs_of(8)), [1, 2]);
    assert!(!old.item(2).unwrap().visible);
    assert_eq!(old.add_sketch(Plane::Xy), 9);
    let make = |entries: &[&str]| {
        let items: Vec<_> = entries.iter().enumerate().map(|(i, k)| format!(
            r#"{{"id":{},"name":"item",{k},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}}"#, i+1)).collect();
        format!(r#"{{"format":"solid-document","version":3,"items":[{}]}}"#, items.join(","))
    };
    let sketch = r#""sketch":{"plane":"xy","outlines":[]}"#;
    let extrude = r#""extrude":{"sketch":1,"height":2,"both":false}"#;
    let revolve = r#""revolve":{"sketch":1,"angle":360}"#;
    let sphere = r#""shape":{"type":"sphere","radius":2}"#;
    for feature in [extrude, revolve] {
        for (file, words) in [
            (make(&[&feature.replace("sketch\":1", "sketch\":99")]), "does not exist"),
            (make(&[sphere, feature]), "not a sketch"),
            (make(&[sketch, feature, feature]), "more than one feature"),
        ] {
            let error = Document::from_json(&file).err().unwrap();
            assert!(error.contains(words), "{error}");
        }
    }
}

#[test]
fn inspecting_a_sketch_reuses_its_report_across_redraws_failed_edits_and_undo() {
    let mut d = Document::new();
    let sk = d.add_sketch(Plane::Xy);
    d.sketch_add(sk, Outline::Circle { center: [0.; 2], radius: 4. }).unwrap();
    let snapshot = d.build_snapshot();
    let report = snapshot.sketch_state(sk).unwrap();
    assert!(std::ptr::eq(report, d.sketch_state(sk).unwrap()));
    assert!(d.sketch_constrain(sk, solid_engine::Constraint::Radius(1, -3.)).is_err());
    assert!(std::ptr::eq(report, d.sketch_state(sk).unwrap()));
    d.sketch_constrain(sk, solid_engine::Constraint::Radius(1, 6.)).unwrap();
    assert_eq!(d.sketch_state(sk).unwrap().freedom + 1, report.freedom);
    assert!(d.undo());
    assert!(std::ptr::eq(report, d.sketch_state(sk).unwrap()));
}
