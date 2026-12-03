use super::*;

#[test]
fn numbers_show_without_trailing_zeros() {
    assert_eq!(show_number(40.0), "40");
    assert_eq!(show_number(12.5), "12.5");
    assert_eq!(show_number(0.125), "0.125");
    assert_eq!(show_number(-0.0001), "0");
    assert_eq!(show_number(1.0004), "1");
    assert_eq!(show_number(-3.25), "-3.25");
}

#[test]
fn leaving_a_rounded_field_alone_preserves_the_typed_precision_and_history() {
    let mut doc = Document::new();
    let id = doc.add(ShapeKind::Cylinder);
    commit_field(&mut doc, id, Field::Size(0), "15", "12.34567").unwrap();
    let stored = doc.item(id).unwrap().shape().unwrap().params()[0].1;
    let revision = doc.revision();
    assert_eq!(stored, 12.34567);
    let shown = show_number(stored);
    assert!(commit_field(&mut doc, id, Field::Size(0), &shown, &shown).is_none());
    let mut reopened = Document::from_json(&doc.to_json()).unwrap();
    assert!(commit_field(&mut reopened, id, Field::Size(0), &shown, &shown).is_none());
    assert!(!reopened.is_modified());
    assert!(!reopened.can_undo());
    assert_eq!(doc.revision(), revision);
    assert!(doc.undo());
    assert_eq!(doc.item(id).unwrap().shape().unwrap().params()[0].1, 15.0);
}

#[test]
fn property_edits_report_the_name_or_value_and_its_units() {
    let mut doc = Document::new();
    let id = doc.add(ShapeKind::Cylinder);
    for (field, text, message) in [
        (Field::Name, "Pin", "Renamed to Pin"),
        (Field::Size(0), "22,5", "Radius 22.5 mm"),
        (Field::Position(1), "-3", "Position Y -3 mm"),
        (Field::Rotation(2), "90", "Rotation Z 90 degrees"),
    ] {
        assert_eq!(apply_field(&mut doc, id, field, text), message);
    }
}

#[test]
fn return_commits_and_escape_restores_the_field_before_focus_goes_to_the_view() {
    let mut doc = Document::new();
    let id = doc.add(ShapeKind::Cylinder);
    let submit = FieldExit::Return("22.54321".into());
    assert!(submit.focuses_view());
    submit.finish(&mut doc, id, Field::Size(0), "15");
    assert_eq!(doc.item(id).unwrap().shape().unwrap().params()[0].1, 22.54321);
    let revision = doc.revision();
    let shown = show_number(22.54321);
    assert!(FieldExit::Escape.focuses_view());
    assert_eq!(FieldExit::Escape.finish(&mut doc, id, Field::Size(0), &shown).as_deref(), Some("Edit cancelled"));
    let blur = FieldExit::Blur(shown.clone());
    assert!(!blur.focuses_view());
    assert!(blur.finish(&mut doc, id, Field::Size(0), &shown).is_none());
    assert_eq!(doc.revision(), revision);
}

mod dimensions_as_shown {
    use super::*;
    use crate::dimensions::{self, Command, Pick};
    use crate::State;
    use solid_engine::{Constraint, Outline, Plane};

    /// A rectangle whose bottom side the solver has left a hair short of 20, as the knob's was.
    fn short_rectangle() -> (State, ItemId) {
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.selection[0];
        s.doc.sketch_add(id, Outline::Rect { center: [9.999999999, 5.], size: [19.999999998, 10.] }).unwrap();
        (s, id)
    }
    fn constraint(s: &State, id: ItemId, k: u32) -> Constraint {
        dimensions::lookup(&s.doc.sketch_geometry(id).unwrap().constraints, k).unwrap()
    }
    fn press(s: &mut State, picks: &[Pick]) -> u32 {
        s.editor.as_mut().unwrap().picked = picks.to_vec();
        let message = s.constrain_picked(Command::Dimension);
        assert!(message.starts_with("Dimension added"), "{message}");
        let [Pick::Label(k)] = s.editor.as_ref().unwrap().picked[..] else { panic!("no label picked") };
        k
    }
    fn length_of(s: &State, id: ItemId, curve: u32) -> f64 {
        let g = s.doc.sketch_geometry(id).unwrap();
        let Some(solid_engine::Curve::Line { a, b }) = dimensions::lookup(&g.curves, curve) else { panic!() };
        let [p, q] = [a, b].map(|p| dimensions::lookup(&g.points, p).unwrap());
        (q[0] - p[0]).hypot(q[1] - p[1])
    }

    #[test]
    fn the_window_writes_three_decimals_and_a_number_is_read_back_as_written() {
        assert_eq!(as_shown(19.999999998), 20.);
        assert_eq!(as_shown(12.34567), 12.346);
        assert_eq!(as_shown(-3.2504), -3.25);
        assert_eq!(as_shown(0.0004), 0.0004, "a size that would read 0 keeps its own value");
        assert_eq!(show_number(as_shown(25.0004999)), show_number(25.0004999));
    }

    #[test]
    fn a_clicked_length_stores_what_it_shows_and_the_sketch_is_solved_to_it() {
        let (mut s, id) = short_rectangle();
        let k = press(&mut s, &[Pick::Curve(1)]);
        assert_eq!(constraint(&s, id, k), Constraint::Length(1, 20.));
        assert!((length_of(&s, id, 1) - 20.).abs() < 1e-9, "{}", length_of(&s, id, 1));
        // Saved and opened, it is still 20, and opening changes nothing.
        let json = s.doc.to_json();
        assert!(json.contains("\"value\": 20.0"), "{json}");
        let reopened = Document::from_json(&json).unwrap();
        assert_eq!(reopened.to_json(), json);
    }

    #[test]
    fn every_kind_of_clicked_dimension_takes_the_value_as_written() {
        let (mut s, id) = short_rectangle();
        // Two points (the bottom corners), a point to a line, two lines at an angle.
        let k = press(&mut s, &[Pick::Point(1), Pick::Point(3)]);
        let Constraint::Distance(_, _, v) = constraint(&s, id, k) else { panic!() };
        assert_eq!(v, as_shown(v));
        let k = press(&mut s, &[Pick::Point(1), Pick::Curve(2)]);
        assert_eq!(constraint(&s, id, k), Constraint::DistanceToLine(1, 2, 20.));
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.selection[0];
        s.doc.sketch_add(id, Outline::Circle { center: [0., 0.], radius: 4.0000000013 }).unwrap();
        let k = press(&mut s, &[Pick::Curve(1)]);
        assert_eq!(constraint(&s, id, k), Constraint::Diameter(1, 8.));
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.selection[0];
        let path = Outline::Path { start: [0., 0.], segments: [[10., 0.], [10. * 0.5f64.sqrt() * 1.0000000001, 7.0710678]]
            .map(|to| solid_engine::Segment::Line { to }).to_vec() };
        s.doc.sketch_add(id, path).unwrap();
        let k = press(&mut s, &[Pick::Curve(1), Pick::Curve(3)]);
        let Constraint::Angle(_, _, degrees) = constraint(&s, id, k) else { panic!() };
        assert_eq!(degrees, as_shown(degrees));
        assert_eq!(degrees.fract(), 0., "{degrees}");
    }

    #[test]
    fn a_typed_value_keeps_every_digit_and_a_size_already_fixed_is_refused_as_before() {
        let (mut s, id) = short_rectangle();
        let k = press(&mut s, &[Pick::Curve(1)]);
        commit_field(&mut s.doc, id, Field::Dimension(k), "20", "19.98765432109").unwrap();
        assert_eq!(constraint(&s, id, k), Constraint::Length(1, 19.98765432109));
        assert!(s.doc.to_json().contains("19.98765432109"));
        // The top side is fixed by the bottom: neither 19.988 nor the measure can drive it.
        let revision = s.doc.revision();
        s.editor.as_mut().unwrap().picked = vec![Pick::Curve(3)];
        let message = s.constrain_picked(Command::Dimension);
        assert!(message.starts_with("The driving dimension is redundant"), "{message}");
        assert_eq!(s.doc.revision(), revision);
    }
}
