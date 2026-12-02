use super::*;
use solid_engine::{Constraint, Plane};
use solid_model::Document;

#[test]
fn typed_lines_commit_the_length_and_optional_heading_together() {
    for (entry, pointer, length, angle, offset) in [
        ("2cm", Some([4., 6.]), 20., None, [12., 16.]),
        ("10 + 5", None, 15., None, [15., 0.]),
        ("10 90", None, 10., Some(90.), [0., 10.]),
        ("10,180", None, 10., Some(180.), [-10., 0.]),
        ("10 -90", None, 10., Some(270.), [0., -10.]),
        ("1 cm, 0rad", None, 10., Some(0.), [10., 0.]),
    ] {
        let mut doc = Document::new();
        let sk = doc.add_sketch(Plane::Xy);
        let before = doc.items().to_vec();
        let mut drawing = Drawing::default();
        drawing.click([1., 2.], 0.1);
        if let Some(p) = pointer { drawing.hover(p); }
        let effect = drawing.typed(entry);
        assert!(matches!(effect, Effect::Path { .. }), "{entry}: {effect:?}");
        let message = drawing.commit(&mut doc, sk, effect);
        let g = doc.sketch_geometry(sk).unwrap();
        let &(_, line) = g.curves.iter().find(|(key, _)| *key == 1).unwrap_or_else(|| panic!("{entry}: {message}"));
        let (_, end) = line.ends().unwrap();
        let p = crate::dimensions::lookup(&g.points, end).unwrap();
        assert!((p[0]-1.-offset[0]).hypot(p[1]-2.-offset[1]) < 1e-8, "{entry}: {p:?}");
        assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Length(1, length)));
        let angles: Vec<_> = g.constraints.iter().filter_map(|(_, c)| match c {
            Constraint::Angle(_, 1, n) => Some(*n), _ => None,
        }).collect();
        assert_eq!(angles, angle.into_iter().collect::<Vec<_>>(), "{entry}");
        assert_eq!(doc.undo_description().as_deref(), Some("Line"));
        let saved = doc.to_json();
        assert_eq!(Document::from_json(&saved).unwrap().to_json(), saved);
        assert!(doc.undo());
        assert_eq!(doc.items(), before.as_slice());
        assert!(doc.redo());
    }
}

#[test]
fn a_typed_end_sizes_only_the_last_segment_and_preserves_a_failed_draft() {
    let mut doc = Document::new();
    let sk = doc.add_sketch(Plane::Xy);
    let mut d = Drawing::default();
    d.click([0., 0.], 0.1);
    d.click([8., 0.], 0.1);
    for bad in ["", "0", "-1", "12mm 1in", "2 3 4", "overflow", "1/0"] {
        assert!(matches!(d.typed(bad), Effect::Say(_)), "{bad}");
    }
    let effect = d.typed("20 1deg");
    assert!(matches!(effect, Effect::Path { .. }), "{effect:?}");
    d.commit(&mut doc, sk, effect);
    let g = doc.sketch_geometry(sk).unwrap();
    assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Length(2, 20.)));
    assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Horizontal(1)));
    assert!(!g.constraints.iter().any(|(_, c)| *c == Constraint::Horizontal(2)));
    assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Fix(1)));
    let (_, b) = g.curves[1].1.ends().unwrap();
    let [x, y] = crate::dimensions::lookup(&g.points, b).unwrap();
    assert!((x-8.-20.*1_f64.to_radians().cos()).hypot(y-20.*1_f64.to_radians().sin())<1e-8);
}


#[test]
fn a_line_from_a_shared_corner_keeps_its_dimensions_when_resized_after_reopen() {
    let mut doc = Document::new();
    let sk = doc.add_sketch(Plane::Xy);
    let first = doc.sketch_add_path(sk, [-10., 0.], &[Segment::Line { to: [0., 0.] }], &[]).unwrap()[0];
    let start = doc.sketch_geometry(sk).unwrap().curves[0].1.ends().unwrap().1;
    let mut d = Drawing::default();
    d.place([0., 0.], 0.1, Placement { point: Some(start), free: false });
    let effect = d.typed("12 45");
    d.commit(&mut doc, sk, effect);
    let mut doc = Document::from_json(&doc.to_json()).unwrap();
    let geometry = doc.sketch_geometry(sk).unwrap();
    let &(length, Constraint::Length(line, _)) = geometry.constraints.iter()
        .find(|(_, c)| matches!(c, Constraint::Length(..))).unwrap() else { unreachable!() };
    assert_ne!(line, first);
    let (a, b) = crate::dimensions::lookup(&geometry.curves, line).unwrap().ends().unwrap();
    assert_eq!(a, start);
    let angle = geometry.constraints.iter().find(|(_, c)| matches!(c, Constraint::Angle(..))).unwrap().0;
    doc.sketch_set_dimension(sk, length, 25.).unwrap();
    doc.sketch_set_dimension(sk, angle, 135.).unwrap();
    let g = doc.sketch_geometry(sk).unwrap();
    let p = crate::dimensions::lookup(&g.points, b).unwrap();
    assert!((p[0] + 25./2_f64.sqrt()).hypot(p[1] - 25./2_f64.sqrt()) < 1e-6, "{p:?}");
}

#[test]
fn returning_to_the_first_corner_closes_the_path_and_armed_arcs_keep_their_gesture() {
    let mut doc = Document::new();
    let sk = doc.add_sketch(Plane::Xy);
    let mut d = Drawing::default();
    d.click([0., 0.], 0.1);
    d.click([5., 0.], 0.1);
    d.click([5., 5.], 0.1);
    let effect = d.typed("7.0710678118654755 225");
    d.commit(&mut doc, sk, effect);
    assert_eq!(doc.profile_of(sk).unwrap().outlines.len(), 1);
    d.click([10., 10.], 0.1);
    d.arc();
    assert!(matches!(d.typed("15"), Effect::Say(_)));
    assert!(d.arc_armed());
}
