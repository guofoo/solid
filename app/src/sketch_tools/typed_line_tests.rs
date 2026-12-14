use super::*;
use solid_engine::{Constraint, Plane};
use solid_model::Document;

#[test]
fn typed_lines_commit_the_length_and_optional_heading_together() {
    for (entry, pointer, length, alignment, offset) in [
        ("2cm", Some([4., 6.]), 20., None, [12., 16.]),
        ("10 + 5", None, 15., None, [15., 0.]),
        ("10 90", None, 10., Some(Constraint::Vertical(1)), [0., 10.]),
        ("10,180", None, 10., Some(Constraint::Horizontal(1)), [-10., 0.]),
        ("10 -90", None, 10., Some(Constraint::Vertical(1)), [0., -10.]),
        ("1 cm, 0rad", None, 10., Some(Constraint::Horizontal(1)), [10., 0.]),
    ] {
        let mut doc = Document::new();
        let sk = doc.add_sketch(Plane::Xy);
        let before = doc.items().to_vec();
        let mut drawing = Drawing::default();
        drawing.click([1., 2.], 0.1);
        if let Some(p) = pointer { drawing.hover(p); }
        assert_eq!(drawing.typed(entry), Effect::Preview, "{entry}");
        let effect = drawing.escape();
        let message = drawing.commit(&mut doc, sk, effect);
        let g = doc.sketch_geometry(sk).unwrap();
        let &(_, line) = g.curves.iter().find(|(key, _)| *key == 1).unwrap_or_else(|| panic!("{entry}: {message}"));
        let (_, end) = line.ends().unwrap();
        let p = crate::dimensions::lookup(&g.points, end).unwrap();
        assert!((p[0]-1.-offset[0]).hypot(p[1]-2.-offset[1]) < 1e-8, "{entry}: {p:?}");
        assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Length(1, length)));
        let directions: Vec<_> = g.constraints.iter().filter_map(|(_, c)| match c {
            Constraint::Horizontal(_) | Constraint::Vertical(_) | Constraint::Angle(..) => Some(*c), _ => None,
        }).collect();
        assert_eq!(directions, alignment.into_iter().collect::<Vec<_>>(), "{entry}");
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
    assert_eq!(d.typed("20 1deg"), Effect::Preview);
    let effect = d.escape();
    d.commit(&mut doc, sk, effect);
    let g = doc.sketch_geometry(sk).unwrap();
    assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Length(2, 20.)));
    assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Horizontal(1)));
    assert!(!g.constraints.iter().any(|(_, c)| *c == Constraint::Horizontal(2)));
    assert!(g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Angle(1, 2, a) if (a - 179.).abs() < 1e-6)));
    let sketch = crate::features::sketch(&doc, sk).unwrap();
    let origin = g.points.iter().find(|(p, at)| sketch.is_datum_point(*p) && *at == [0.; 2]).unwrap().0;
    assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Coincident(1, origin)));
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
    assert_eq!(d.typed("12 45"), Effect::Preview);
    let effect = d.escape();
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

#[test]
fn an_oblique_typed_line_after_an_arc_uses_the_arc_tangent() {
    let mut doc = Document::new();
    let sk = doc.add_sketch(Plane::Xy);
    let mut drawing = Drawing::default();
    drawing.click([0., 0.], 0.1);
    drawing.arc();
    drawing.click([10., 0.], 0.1);
    drawing.click([5., 5.], 0.1);
    assert_eq!(drawing.typed("12 45"), Effect::Preview);
    let effect = drawing.escape();
    drawing.commit(&mut doc, sk, effect);
    let geometry = doc.sketch_geometry(sk).unwrap();
    let &(angle, _) = geometry.constraints.iter().find(|(_, c)|
        matches!(c, Constraint::Angle(1, 2, v) if (v - 45.).abs() < 1e-6)).unwrap();
    let text = doc.to_json();
    assert!(text.contains(r#""version": 35"#));
    let mut reopened = Document::from_json(&text).unwrap();
    reopened.sketch_set_dimension(sk, angle, 75.).unwrap();
    let angle = reopened.sketch_geometry(sk).unwrap().line_angle(1, 2).unwrap();
    assert!((angle - 75.).abs() < 1e-6, "{angle}");
}

#[test]
fn a_typed_chain_keeps_independent_sizes_and_closes_with_a_typed_or_clicked_end() {
    for typed_end in [false, true] {
        let mut doc = Document::new();
        let sk = doc.add_sketch(Plane::Xy);
        let mut d = Drawing::default();
        d.click([2., 3.], 0.1);
        assert_eq!(d.typed("60 0"), Effect::Preview);
        assert_eq!(d.typed("40 90"), Effect::Preview);
        assert_eq!(d.typed("100 180"), Effect::Preview);
        assert_eq!(d.backspace(), Effect::Preview);
        let effect = if typed_end {
            assert_eq!(d.typed("60 180"), Effect::Preview);
            d.typed("40 -90")
        } else {
            assert_eq!(d.click([2., 43.], 0.1), Effect::Preview);
            d.click([2., 3.], 0.1)
        };
        let message = d.commit(&mut doc, sk, effect);
        assert_eq!(doc.profile_of(sk).unwrap().outlines.len(), 1, "{message}");
        let geo = doc.sketch_geometry(sk).unwrap();
        let lengths: Vec<_> = geo.constraints.iter().filter_map(|(_, c)| match c {
            Constraint::Length(_, length) => Some(*length),
            _ => None,
        }).collect();
        assert_eq!(lengths, vec![60., 40.]);
    }
}

#[test]
fn the_typed_knob_has_four_drivers_and_its_third_length_resizes_the_outline() {
    for extra_freedom in [false, true] {
        let mut document = Document::new();
        let sketch = document.add_sketch(Plane::Xy);
        if extra_freedom {
            document.sketch_add_point(sketch, [-30., -30.], &[]).unwrap();
        }
        let mut drawing = Drawing::default();
        drawing.click([0., 0.], 0.1);
        let mut closing = Effect::Preview;
        for size in ["12.5 0", "6 90", "7.5 0", "18 90", "20 180", "24 270"] {
            closing = drawing.typed(size);
        }
        // Closed by typing, the receipt counts what was added (sketch9): the six typed
        // directions, and four of the six lengths (the last two follow from the others).
        assert_eq!(drawing.commit(&mut document, sketch, closing),
            "Outline added: 3 horizontal, 3 vertical, 4 length dimension, 1 coincident with the origin");
        let geometry = document.sketch_geometry(sketch).unwrap();
        assert_eq!(document.sketch_state(sketch).unwrap().freedom, usize::from(extra_freedom) * 2);
        let lengths: Vec<_> = geometry.constraints.iter().filter_map(|&(id, relation)| match relation {
            Constraint::Length(_, length) => Some((id, length)),
            _ => None,
        }).collect();
        assert_eq!(lengths.iter().map(|&(_, l)| l).collect::<Vec<_>>(), [12.5, 6., 7.5, 18.]);
        let mut opened = Document::from_json(&document.to_json()).unwrap();
        opened.sketch_set_dimension(sketch, lengths[2].0, 12.5).unwrap();
        let [low, high] = opened.profile_of(sketch).unwrap().outlines[0].bounds();
        assert!(low[0].abs().max(low[1].abs()) < 1e-9, "{low:?}");
        assert_eq!(high, [25., 24.]);
    }
}

#[test]
fn double_click_finishes_a_mixed_chain_at_its_last_corner() {
    let mut doc = Document::new();
    let sk = doc.add_sketch(Plane::Xy);
    let mut drawing = Drawing::default();
    drawing.click([2., 3.], 0.1);
    assert_eq!(drawing.typed("60 0"), Effect::Preview);
    // A double click: its first click a click, its second the end of the chain (N-148).
    assert_eq!(drawing.click([62., 43.], 0.1), Effect::Preview);
    let effect = drawing.double_click_line().unwrap();
    drawing.commit(&mut doc, sk, effect);
    assert_eq!(doc.sketch_paths(sk), [vec![1, 2]]);
    assert!(!drawing.in_progress());
    assert!(doc.sketch_geometry(sk).unwrap().constraints.iter().any(|(_, c)| *c == Constraint::Length(1, 60.)));
}

#[test]
fn typed_rectangle_circle_and_slot_sizes_are_drivers_but_click_sizes_are_free() {
    for (tool, value, expected) in [
        (SketchTool::Rectangle, "16 x 12", vec![16., 12.]),
        (SketchTool::CentreRectangle, "16 x 12", vec![16., 12.]),
        (SketchTool::Circle, "6", vec![6.]),
        (SketchTool::Slot, "6", vec![6.]),
    ] {
        for typed in [false, true] {
            let mut doc = Document::new();
            let sketch = doc.add_sketch(Plane::Xy);
            let mut drawing = Drawing::default();
            drawing.choose(tool);
            drawing.click([10., 10.], 0.1);
            if tool == SketchTool::Slot {
                assert_eq!(drawing.click([26., 10.], 0.1), Effect::Preview);
            }
            let effect = if typed { drawing.typed(value) } else { drawing.click([20., 16.], 0.1) };
            let result = drawing.commit(&mut doc, sketch, effect);
            let profile = doc.profile_of(sketch).unwrap();
            assert_eq!(profile.outlines.len(), 1, "{tool:?}: {result}");
            let dimensions: Vec<_> = doc.sketch_geometry(sketch).unwrap().constraints.into_iter()
                .filter_map(|(id, c)| c.dimension_value().map(|v| (id, v))).collect();
            if typed {
                assert_eq!(dimensions.iter().map(|&(_, v)| v).collect::<Vec<_>>(), expected, "{tool:?}");
                let (id, old) = dimensions[0];
                if tool == SketchTool::Slot {
                    let err = doc.sketch_constrain(sketch, Constraint::Radius(2, old / 2.)).unwrap_err();
                    assert!(err.contains("redundant"), "{err}");
                }
                doc.sketch_set_dimension(sketch, id, old + 2.).unwrap();
                let bounds = doc.profile_of(sketch).unwrap().outlines[0].bounds();
                let axis = usize::from(tool == SketchTool::Slot);
                assert!((bounds[1][axis] - bounds[0][axis] - old - 2.).abs() < 1e-5, "{tool:?}: {bounds:?}");
            } else {
                assert!(dimensions.is_empty(), "{tool:?}: {dimensions:?}");
            }
        }
    }
}

#[test]
fn clicking_after_a_refused_typed_size_does_not_add_a_dimension() {
    let mut doc = Document::new();
    let mut drawing = Drawing::default();
    drawing.choose(SketchTool::Circle);
    drawing.click([10., 10.], 0.1);
    let typed = drawing.typed("6");
    assert!(drawing.commit(&mut doc, 100, typed).contains("not a sketch"));
    let sketch = doc.add_sketch(Plane::Xy);
    let clicked = drawing.click([15., 10.], 0.1);
    drawing.commit(&mut doc, sketch, clicked);
    assert!(doc.sketch_geometry(sketch).unwrap().constraints.is_empty());
}

/// smalls2 D.3 (the thirteenth by-hand session, finding 7): a circle's receipt says every
/// relation and dimension the tool added, in one form wherever it is drawn: a circle typed at
/// 100 on the origin said "Outline added: 1 coincident with the origin" and left out the
/// diameter it made; one typed away from the origin said "Added closed outline".
#[test]
fn a_typed_circle_s_receipt_says_the_diameter_it_made() {
    for (centre, words) in [
        ([0., 0.], "Outline added: 1 coincident with the origin, 1 diameter dimension"),
        ([10., 10.], "Outline added: 1 diameter dimension"),
    ] {
        let mut doc = Document::new();
        let sketch = doc.add_sketch(Plane::Xy);
        let mut drawing = Drawing::default();
        drawing.choose(SketchTool::Circle);
        drawing.click(centre, 0.1);
        let effect = drawing.typed("100");
        let result = drawing.commit(&mut doc, sketch, effect);
        assert!(result.starts_with(words), "{centre:?}: {result}");
        let dimensions: Vec<_> = doc.sketch_geometry(sketch).unwrap().constraints.into_iter()
            .filter_map(|(_, c)| c.dimension_value()).collect();
        assert_eq!(dimensions, [100.], "{centre:?}");
    }
}
