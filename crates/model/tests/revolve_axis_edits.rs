use solid_engine::{Constraint, Engine, MeshEngine, Plane, P2};
use solid_model::Document;

const BEFORE: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid");
const AFTER: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift-after.solid");

fn at(doc: &Document, point: u32) -> P2 {
    doc.sketch_geometry(1).unwrap().points.iter().find(|row| row.0 == point).unwrap().1
}

fn volume(doc: &Document) -> f64 {
    let body = MeshEngine::new().build(&doc.tagged_solid_of(2).unwrap()).unwrap();
    assert!(body.exact);
    body.volume
}

fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
}

#[test]
fn the_saved_unattached_profile_resizes_into_a_solid_and_warns_about_its_free_edge() {
    let mut doc = Document::from_json(BEFORE).unwrap();
    assert_eq!(doc.to_json(), BEFORE);
    assert_eq!(doc.sketch_axis_warning(1).as_deref(), Some("Line 5 lies on the axis Line 1 and is not tied to it"));
    near(volume(&doc), 4000. * std::f64::consts::PI);
    let old_hollow = Document::from_json(AFTER).unwrap();
    near(volume(&old_hollow), 8000. * std::f64::consts::PI);
    assert!(old_hollow.revolve_notices().is_empty());

    doc.sketch_set_dimension(1, 6, 30.).unwrap();
    assert_eq!(at(&doc, 1), [-40., 0.]);
    assert_eq!(at(&doc, 2), [40., 0.]);
    near(at(&doc, 4)[1], 15.);
    near(at(&doc, 5)[1], 15.);
    assert_eq!(at(&doc, 3), [-20., 0.]);
    assert_eq!(at(&doc, 6), [20., 0.]);
    assert!(doc.sketch_axis_warning(1).is_some());
    assert!(doc.revolve_notices().is_empty());
    near(volume(&doc), 9000. * std::f64::consts::PI);
}

#[test]
fn the_fully_tied_profile_moves_only_its_diameter_and_has_no_free_edge_warning() {
    let mut doc = Document::from_json(BEFORE).unwrap();
    for relation in [
        Constraint::Fix(1), Constraint::Length(1, 80.), Constraint::Fix(3), Constraint::PointOn(6, 1),
        Constraint::Length(5, 40.),
    ] {
        // Horizontal already ties the second corner once both the first corner and the axis are fixed.
        if relation == Constraint::PointOn(6, 1) {
            assert!(doc.sketch_constrain(1, relation).is_err());
        } else {
            doc.sketch_constrain(1, relation).unwrap();
        }
    }
    assert_eq!(doc.sketch_state(1).unwrap().freedom, 0);
    assert!(doc.sketch_axis_warning(1).is_none());
    let before = doc.sketch_geometry(1).unwrap();
    doc.sketch_set_dimension(1, 6, 30.).unwrap();
    for (point, prior) in before.points {
        near(at(&doc, point)[0], prior[0]);
        near(at(&doc, point)[1], if [4, 5].contains(&point) { 15. } else { prior[1] });
    }
    assert_eq!(doc.sketch_state(1).unwrap().freedom, 0);
    near(volume(&doc), 9000. * std::f64::consts::PI);
}

#[test]
fn notices_follow_a_bore_gained_and_lost_by_edit_undo_and_redo() {
    let mut doc = Document::from_json(BEFORE).unwrap();
    doc.sketch_constrain(1, Constraint::Fix(1)).unwrap();
    doc.sketch_constrain(1, Constraint::Length(1, 80.)).unwrap();
    doc.sketch_move_point(1, 6, [20., 2.]).unwrap();
    let [(2, gained)] = doc.revolve_notices() else { panic!("{:?}", doc.revolve_notices()) };
    assert!(gained.ends_with("now has a bore"));
    assert!(doc.sketch_axis_warning(1).is_none());
    near(volume(&doc), 3840. * std::f64::consts::PI);
    assert!(doc.undo());
    assert!(doc.revolve_notices()[0].1.ends_with("no longer has a bore"));
    assert!(doc.redo());
    assert!(doc.revolve_notices()[0].1.ends_with("now has a bore"));
    doc.rename(2, "Shaft");
    assert!(doc.revolve_notices().is_empty());
}

#[test]
fn the_second_point_of_a_distance_stays_put_until_it_has_to_move() {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    let a = doc.sketch_add_point(sketch, [10., 0.], &[]).unwrap();
    let b = doc.sketch_add_point(sketch, [0., 0.], &[]).unwrap();
    let driver = doc.sketch_constrain(sketch, Constraint::Distance(a, b, 10.)).unwrap();
    doc.sketch_set_dimension(sketch, driver, 15.).unwrap();
    assert_eq!(at(&doc, b), [0., 0.]);
    near(at(&doc, a)[0], 15.);

    doc.sketch_constrain(sketch, Constraint::Fix(a)).unwrap();
    doc.sketch_set_dimension(sketch, driver, 20.).unwrap();
    near(at(&doc, a)[0], 15.);
    near(at(&doc, b)[0], -5.);
}

#[test]
fn two_diameters_to_a_slanted_centreline_change_independently() {
    let mut text = BEFORE.to_owned();
    for (from, to) in [
        ("[-40.0, 0.0]", "[-32.0, -24.0]"), ("[40.0, 0.0]", "[32.0, 24.0]"),
        ("[-20.0, 0.0]", "[-16.0, -12.0]"), ("[20.0, 0.0]", "[16.0, 12.0]"),
        ("[-20.0, 10.0]", "[-22.0, -4.0]"), ("[20.0, 10.0]", "[10.0, 20.0]"),
    ] {
        text = text.replace(from, to);
    }
    text = text.replace(r#"{"id": 1, "type": "horizontal", "curve": 1}, "#, "");
    for (id, kind, replacement) in [
        (2, "vertical", "perpendicular"), (3, "horizontal", "parallel"),
        (4, "vertical", "perpendicular"), (5, "horizontal", "parallel"),
    ] {
        text = text.replace(
            &format!(r#""id": {id}, "type": "{kind}", "curve": {id}"#),
            &format!(r#""id": {id}, "type": "{replacement}", "a": {id}, "b": 1"#),
        );
    }
    let mut doc = Document::from_json(&text).unwrap();
    let point = doc.sketch_add_point(1, [-6., 8.], &[]).unwrap();
    let second = doc.sketch_constrain(1, Constraint::DiameterToLine(point, 1, 20.)).unwrap();
    let prior_point = at(&doc, point);
    let axis = [at(&doc, 1), at(&doc, 2)];
    doc.sketch_set_dimension(1, 6, 30.).unwrap();
    for (actual, expected) in at(&doc, point).into_iter().zip(prior_point) { near(actual, expected); }
    near(volume(&doc), 9000. * std::f64::consts::PI);
    let outline = [3, 4, 5, 6].map(|p| at(&doc, p));
    doc.sketch_set_dimension(1, second, 40.).unwrap();
    let p = at(&doc, point);
    near(-0.6 * p[0] + 0.8 * p[1], 20.);
    assert_eq!([3, 4, 5, 6].map(|p| at(&doc, p)), outline);
    assert_eq!([at(&doc, 1), at(&doc, 2)], axis);
}

#[test]
fn the_axis_can_move_when_the_dimensioned_point_is_fixed() {
    let mut doc = Document::from_json(BEFORE).unwrap();
    doc.sketch_constrain(1, Constraint::Fix(4)).unwrap();
    doc.sketch_set_dimension(1, 6, 30.).unwrap();
    assert_eq!(at(&doc, 4), [-20., 10.]);
    near(at(&doc, 1)[1], -5.);
    near(at(&doc, 2)[1], -5.);
    assert!(doc.revolve_notices()[0].1.ends_with("now has a bore"));
}
