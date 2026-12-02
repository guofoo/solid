use solid_engine::{Engine, FacePick, MeshEngine};
use solid_model::{Document, HoleKind, HoleSpec, Kind, Metric, ShapeKind};

#[test]
fn only_special_holes_need_the_new_version_and_a_custom_tapped_hole_keeps_its_thread() {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    let at = FacePick {
        point: [0., 10., 0.],
        normal: [0., 1., 0.],
    };
    let hole = doc.hole(plate, 3., Some(8.), at).unwrap();
    let legacy = doc.to_json();
    let mut doc = Document::from_json(&legacy).unwrap();
    assert!(!legacy.contains("\"version\": 24"));
    assert!(matches!(doc.item(hole).unwrap().kind,Kind::Hole{spec,..} if spec==HoleSpec::default()));
    let mut engine = MeshEngine::new();
    for kind in [
        HoleKind::Simple,
        HoleKind::Counterbore,
        HoleKind::Countersink,
        HoleKind::Tapped,
    ] {
        let (spec, d) = HoleSpec::preset(kind, Metric::named("M3").unwrap());
        doc.set_hole_spec(hole, spec, d, Some(8.));
        let json = doc.to_json();
        assert_eq!(json.contains("\"version\": 24"), kind != HoleKind::Simple);
        doc = Document::from_json(&json).unwrap();
        assert_eq!(doc.to_json(), json);
        assert!(engine.build(&doc.tagged_solid_of(hole).unwrap()).unwrap().exact);
    }
    let Kind::Hole { spec, .. } = doc.item(hole).unwrap().kind else {
        unreachable!()
    };
    assert_eq!(spec.description(2.5), "M3 tapped");
    doc.set_hole(hole, 2.6, Some(8.));
    assert_eq!(spec.description(2.6), "M3 custom tapped");
    let json = doc.to_json();
    assert_eq!(Document::from_json(&json).unwrap().to_json(), json);
    assert!(Document::from_json(&json.replace("\"version\": 24", "\"version\": 23")).is_err());
    assert!(Document::from_json(&json.replace("\"M3\"", "\"M99\"")).is_err());
}

#[test]
fn a_diameter_driven_circle_and_a_screw_hole_round_trip_together() {
    use solid_engine::{Constraint, Outline, Plane};

    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xz);
    doc.try_sketch_add(
        sketch,
        Outline::Circle {
            center: [0.; 2],
            radius: 20.,
        },
    )
    .unwrap();
    let circle = doc.sketch_geometry(sketch).unwrap().curves[0].0;
    doc.sketch_constrain(sketch, Constraint::Diameter(circle, 40.))
        .unwrap();
    let plate = doc.extrude(sketch, 12.).unwrap();
    let at = FacePick {
        point: [0., 12., 0.],
        normal: [0., 1., 0.],
    };
    let hole = doc.hole(plate, 4., None, at).unwrap();
    let legacy = doc.to_json();
    assert!(legacy.contains("\"version\": 21"));
    let mut doc = Document::from_json(&legacy).unwrap();
    let (spec, d) = HoleSpec::preset(HoleKind::Counterbore, Metric::named("M6").unwrap());
    doc.set_hole_spec(hole, spec, d, None);
    let bytes = doc.to_json();
    assert!(bytes.contains("\"version\": 24"));
    let doc = Document::from_json(&bytes).unwrap();
    assert_eq!(doc.to_json(), bytes);
    let m = MeshEngine::new()
        .build(&doc.tagged_solid_of(hole).unwrap())
        .unwrap();
    let expected =
        std::f64::consts::PI * ((400. - 3.3_f64.powi(2)) * 12. - (5.5_f64.powi(2) - 3.3_f64.powi(2)) * 6.8);
    assert!(m.exact && (m.volume - expected).abs() < 0.0005);
}

#[test]
fn a_through_all_cut_and_an_m3_tapped_hole_keep_their_own_depths_after_a_resize() {
    use solid_engine::{Outline, Plane};
    use solid_model::{CombineMode, ExtrusionEnd, Shape};

    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    let wall = |doc: &mut Document, t| {
        doc.set_shape(
            stock,
            Shape::Box {
                width: 80.,
                height: 40.,
                depth: t,
            },
        );
        doc.set_position(stock, [0., 0., -t / 2.]);
    };
    wall(&mut doc, 8.);
    let sk = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(
        sk,
        Outline::Rect {
            center: [0.; 2],
            size: [8., 2.],
        },
    )
    .unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, sk, -2.).unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::ThroughAll, None)
        .unwrap();
    assert!(doc.to_json().contains("\"version\": 22"));
    let hole = doc
        .hole(
            cut,
            3.,
            Some(4.),
            FacePick {
                point: [20., 0., 0.],
                normal: [0., 0., 1.],
            },
        )
        .unwrap();
    let (spec, drill) = HoleSpec::preset(HoleKind::Tapped, Metric::named("M3").unwrap());
    doc.set_hole_spec(hole, spec, drill, Some(4.));
    let bytes = doc.to_json();
    assert!(bytes.contains("\"version\": 24"));
    let mut doc = Document::from_json(&bytes).unwrap();
    assert_eq!(bytes, doc.to_json());
    let mut engine = MeshEngine::new();
    for thickness in [8., 14.] {
        wall(&mut doc, thickness);
        let m = engine.build(&doc.tagged_solid_of(hole).unwrap()).unwrap();
        let expected = (80. * 40. - 16.) * thickness - std::f64::consts::PI * 1.25_f64.powi(2) * 4.;
        assert!(
            m.exact && (m.volume - expected).abs() < 0.0005,
            "{} {expected}",
            m.volume
        );
    }
}
