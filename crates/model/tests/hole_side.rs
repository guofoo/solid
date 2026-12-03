//! N-088: a Hole at the points of a sketch on a plane drills from the side of the part the
//! plane is on (finding N6 of the fifth by-hand session). A file of version 32 or before
//! keeps drilling from the side the sketch faces; a Hole made now is written with version 33.
use solid_engine::{DrillSide, Engine, MeshEngine, Plane};
use solid_model::{Document, HoleSpec, ItemId, Kind, Shape, ShapeKind};

/// A 40 x 10 x 20 box and a point on a Right plane `x` along X, and a Hole at it.
fn knob(x: f64) -> (Document, ItemId) {
    let mut doc = Document::new();
    let body = doc.add(ShapeKind::Box);
    doc.set_shape(body, Shape::Box { width: 40., height: 10., depth: 20. });
    let sketch = doc.add_sketch_placed(Plane::Yz, [x, doc.item(body).unwrap().position[1], 0.], [0.; 3]).unwrap();
    doc.sketch_add_point(sketch, [0., 0.], &[]).unwrap();
    let hole = doc.hole_at_sketch_points(body, sketch, HoleSpec::default(), 2., Some(3.)).unwrap();
    (doc, hole)
}

fn side(doc: &Document, hole: ItemId) -> DrillSide {
    match doc.item(hole).unwrap().kind { Kind::Hole { side, .. } => side, _ => panic!("not a hole") }
}

#[test]
fn a_new_hole_from_a_plane_takes_file_version_33_and_a_file_of_version_32_keeps_its_side() {
    for x in [30., -30.] {
        let (doc, hole) = knob(x);
        assert_eq!(side(&doc, hole), DrillSide::PlaneSide(None));
        let saved = doc.to_json();
        assert!(saved.contains(r#""version": 33"#) && saved.contains(r#""from": "plane""#), "{saved}");
        let opened = Document::from_json(&saved).unwrap();
        assert_eq!(side(&opened, hole), DrillSide::PlaneSide(None));
        assert_eq!(opened.to_json(), saved);
        let removed = 40. * 10. * 20. - MeshEngine::new().build(&doc.solid_of(hole).unwrap()).unwrap().volume;
        assert!((removed / (std::f64::consts::PI * 3.) - 1.).abs() < 0.01, "a blind hole 2 across, 3 deep: {removed}");
        // The same Hole in a file of version 32: no "from", the side the sketch faces.
        let old = saved.replace(r#""version": 33"#, r#""version": 32"#).replace(r#", "from": "plane""#, "");
        let opened = Document::from_json(&old).unwrap();
        assert_eq!(side(&opened, hole), DrillSide::SketchFacing);
        assert!(!opened.to_json().contains(r#""from""#), "it is saved with its own meaning");
        // A file of version 32 cannot carry the new meaning.
        let wrong = saved.replace(r#""version": 33"#, r#""version": 32"#);
        assert!(Document::from_json(&wrong).err().unwrap().contains("needs file version 33"));
    }
}

#[test]
fn the_side_known_when_the_hole_was_made_and_reverse_direction_are_kept() {
    let (mut doc, hole) = knob(30.);
    assert!(doc.set_hole_reversed(hole, true));
    let saved = doc.to_json();
    assert!(saved.contains(r#""reversed": true, "from": "plane""#), "{saved}");
    assert_eq!(Document::from_json(&saved).unwrap().to_json(), saved);
    for (known, word) in [(true, "front"), (false, "back")] {
        let mut doc = Document::new();
        let body = doc.add(ShapeKind::Box);
        let sketch = doc.add_sketch_placed(Plane::Yz, [30., 0., 0.], [0.; 3]).unwrap();
        doc.sketch_add_point(sketch, [0., 0.], &[]).unwrap();
        let hole = doc.hole_at_sketch_points_from(body, sketch, HoleSpec::default(), 2., None, Some(known)).unwrap();
        let saved = doc.to_json();
        assert!(saved.contains(&format!(r#""from": "{word}""#)), "{saved}");
        let opened = Document::from_json(&saved).unwrap();
        assert_eq!(side(&opened, hole), DrillSide::PlaneSide(Some(known)));
        assert!(format!("{:?}", opened.solid_of(hole).unwrap()).contains(&format!("side: PlaneSide(Some({known}))")));
    }
}
