use super::*;

#[test]
fn tiny_centre_coordinates_are_written_to_their_doubt() {
    use solid_engine::Bounded;
    let span = Some(50_000.);
    let uncertain = Bounded { value: -0.000002, error: 0.00009 };
    let exact = Bounded { value: 0.0002, error: 0. };
    assert_eq!(measure_text(uncertain, span).as_deref(), Some("0"));
    assert_eq!(measure_text(exact, span).as_deref(), Some("0.0002"));
}

#[test]
fn numbers_show_without_trailing_zeros() {
    assert_eq!(show_number(40.0), "40");
    assert_eq!(show_number(12.5), "12.5");
    assert_eq!(show_number(0.125), "0.125");
    assert_eq!(show_number(-0.0001), "-0.0001");
    for (v, expected) in [(0.0000009, "0"), (0.0000005, "0"), (0.000001, "0.000001"), (0.0004, "0.0004"),
        (0.0005, "0.001"), (0.00012349, "0.000123")] {
        assert_eq!(show_number(v), expected, "{v}");
        assert_eq!(show_number(-v), if expected == "0" { "0".to_string() } else { format!("-{expected}") });
    }
    assert_eq!(show_number(-0.), "0");
    for (value, expected) in [
        (f64::from_bits(1), "0"), (1e-20, "0"), (0.0000009, "0"), (0.000001, "0.000001"),
        (0.0001, "0.0001"), (1.23456789, "1.234568"), (1e20, "100000000000000000000"),
    ] {
        assert_eq!(field_number(value), expected);
        assert_eq!(field_number(-value), if expected == "0" { "0".into() } else { format!("-{expected}") });
    }
    assert_eq!(show_number(1.0004), "1");
    assert_eq!(show_number(-3.25), "-3.25");
}

#[test]
fn leaving_a_rounded_field_alone_preserves_the_typed_precision_and_history() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Cylinder);
    apply_field(&mut app.s.doc, id, Field::Size(0), "12.34567891");
    let stored = app.s.doc.item(id).unwrap().shape().unwrap().params()[0].1;
    let revision = app.s.doc.revision();
    assert_eq!(stored, 12.34567891);
    app.s.set_input_rows(vec![id]);
    app.document_changed(&mut cx);
    let leave = |app: &mut App, cx: &mut Cx| {
        let input = app.ui.text_input(cx, ids!(param0));
        assert_eq!(input.text(), "12.345679");
        let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), TextInputAction::KeyFocusLost));
        app.handle_actions(cx, &actions);
    };
    leave(&mut app, &mut cx);
    assert_eq!(app.s.doc.revision(), revision);
    let saved = app.s.doc.to_json();
    assert!(app.s.doc.undo());
    assert_eq!(app.s.doc.item(id).unwrap().shape().unwrap().params()[0].1, 15.0);
    app.s.doc = Document::from_json(&saved).unwrap();
    app.document_changed(&mut cx);
    leave(&mut app, &mut cx);
    assert!(!app.s.doc.is_modified());
    assert!(!app.s.doc.can_undo());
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
    submit.finish(&mut doc, id, Field::Size(0));
    assert_eq!(doc.item(id).unwrap().shape().unwrap().params()[0].1, 22.54321);
    let revision = doc.revision();
    let shown = show_number(22.54321);
    assert!(FieldExit::Escape.focuses_view());
    assert_eq!(FieldExit::Escape.finish(&mut doc, id, Field::Size(0)).as_deref(), Some("Edit cancelled"));
    let blur = FieldExit::Blur(shown.clone());
    assert!(!blur.focuses_view());
    assert_eq!(doc.revision(), revision);
}

mod dimensions_from_geometry {
    use super::*;
    use crate::dimensions::{self, Command, Pick};
    use crate::State;
    use solid_engine::{Constraint, Outline, Plane};

    /// A rectangle whose bottom side the solver has left a hair short of 20, as the knob's was.
    fn short_rectangle() -> (State, ItemId) {
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.inputs().rows()[0];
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

    // Historical test name retained across N-487. Full precision is
    // observable in the saved document, six places in the field.
    #[test]
    fn a_measure_loses_only_the_solvers_noise_and_the_edit_field_shows_every_stored_digit() {
        let (mut s, id) = short_rectangle();
        let k = press(&mut s, &[Pick::Curve(1)]);
        apply_field(&mut s.doc, id, Field::Dimension(k), "19.98765432109");
        s.editor.as_mut().unwrap().picked = vec![Pick::Label(k)];
        assert_eq!(s.sketch_panel(id).fields[0].1, "19.987654");
        s.doc = Document::from_json(&s.doc.to_json()).unwrap();
        assert_eq!(constraint(&s, id, k), Constraint::Length(1, 19.98765432109));
    }

    // A dimension made from a measurement stores the rounded value.
    // A typed dimension can keep more digits than its field shows.
    #[test]
    fn a_clicked_curve_stores_and_shows_the_rounded_length() {
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.inputs().rows()[0];
        s.doc.sketch_add(id, Outline::Rect { center: [0.; 2], size: [19.98765432109, 10.] }).unwrap();
        let k = press(&mut s, &[Pick::Curve(1)]);
        assert_eq!(constraint(&s, id, k), Constraint::Length(1, 19.987654));
        assert_eq!(s.sketch_panel(id).fields, vec![("Value", "19.987654".to_string())]);
    }

    #[test]
    fn a_measure_loses_only_the_solvers_noise_and_the_edit_field_uses_six_places() {
        assert_eq!(without_noise(19.999999998), 20.);
        assert_eq!(without_noise(12.345678912), 12.345679);
        assert_eq!(without_noise(-3.2500004), -3.25);
        assert_eq!(without_noise(0.0000004), 0.0000004, "a size that would round to 0 keeps its own value");
        assert_eq!(field_number(19.98765432109), "19.987654");
        assert_eq!(field_number(20.), "20");
        assert_eq!(field_number(0.0000004), "0");
        assert_eq!(field_number(-0.), "0");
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
        assert_eq!(v, without_noise(v));
        let k = press(&mut s, &[Pick::Point(1), Pick::Curve(2)]);
        assert_eq!(constraint(&s, id, k), Constraint::DistanceToLine(1, 2, 20.));
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.inputs().rows()[0];
        s.doc.sketch_add(id, Outline::Circle { center: [0., 0.], radius: 4.0000000013 }).unwrap();
        let k = press(&mut s, &[Pick::Curve(1)]);
        assert_eq!(constraint(&s, id, k), Constraint::Diameter(1, 8.));
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.inputs().rows()[0];
        let path = Outline::Path { start: [0., 0.], segments: [[10., 0.], [10. * 0.5f64.sqrt() * 1.0000000001, 7.0710678]]
            .map(|to| solid_engine::Segment::Line { to }).to_vec() };
        s.doc.sketch_add(id, path).unwrap();
        let k = press(&mut s, &[Pick::Curve(1), Pick::Curve(3)]);
        let Constraint::Angle(_, _, degrees) = constraint(&s, id, k) else { panic!() };
        assert_eq!(degrees, without_noise(degrees));
        assert_eq!(degrees.fract(), 0., "{degrees}");
    }

    #[test]
    fn a_typed_value_keeps_every_digit_and_a_size_already_fixed_is_refused_as_before() {
        let (mut s, id) = short_rectangle();
        let k = press(&mut s, &[Pick::Curve(1)]);
        let receipt = apply_field(&mut s.doc, id, Field::Dimension(k), "19.98765432109");
        assert!(receipt.contains("19.987654 mm"), "{receipt}");
        assert_eq!(s.doc.sketch_constraint_name(id, k).as_deref(), Some("Length 1 = 19.987654 mm"));
        assert_eq!(constraint(&s, id, k), Constraint::Length(1, 19.98765432109));
        assert!(s.doc.to_json().contains("19.98765432109"));
        // Value and its label show six places. The document keeps every digit.
        s.editor.as_mut().unwrap().picked = vec![Pick::Label(k)];
        assert_eq!(s.sketch_panel(id).fields, vec![("Value", "19.987654".to_string())]);
        // The top side is fixed by the bottom: neither 19.988 nor the measure can drive it.
        let revision = s.doc.revision();
        s.editor.as_mut().unwrap().picked = vec![Pick::Curve(3)];
        let message = s.constrain_picked(Command::Dimension);
        assert!(message.starts_with("The driving dimension is redundant"), "{message}");
        assert_eq!(s.doc.revision(), revision);
    }

    // The coordinator's four cases: a dimension clicked on what the sketch already fixes.
    fn points(s: &State, id: ItemId) -> Vec<(u32, [f64; 2])> {
        s.doc.sketch_geometry(id).unwrap().points.clone()
    }
    fn moved(before: &[(u32, [f64; 2])], s: &State, id: ItemId) -> f64 {
        let after = points(s, id);
        before.iter().filter_map(|(k, p)| dimensions::lookup(&after, *k).map(|q| (q[0] - p[0]).hypot(q[1] - p[1]))).fold(0., f64::max)
    }
    fn click(s: &mut State, id: ItemId, picks: &[Pick], sources: Vec<solid_engine::ProjectedEdge>) -> (String, f64, usize) {
        let before = points(s, id);
        let count = s.doc.sketch_geometry(id).unwrap().constraints.len();
        let e = s.editor.as_mut().unwrap();
        e.picked = picks.to_vec();
        e.source_picks = sources;
        let message = s.constrain_picked(Command::Dimension);
        let g = s.doc.sketch_geometry(id).unwrap();
        (message, moved(&before, s, id), g.constraints.len() - count)
    }
    fn sketch() -> (State, ItemId) {
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let id = s.inputs().rows()[0];
        (s, id)
    }

    fn hypotenuse() -> (String, f64, usize) {
        let (mut s, id) = sketch();
        let path = Outline::Path { start: [0., 0.], segments: [[3., 0.], [0., 4.1]].map(|to| solid_engine::Segment::Line { to }).to_vec() };
        s.doc.sketch_add(id, path).unwrap();
        s.doc.sketch_constrain_many(id, &[Constraint::Fix(1), Constraint::Horizontal(1), Constraint::Vertical(3),
            Constraint::Length(1, 3.), Constraint::Length(3, 4.1)]).unwrap();
        click(&mut s, id, &[Pick::Curve(2)], vec![])
    }
    fn opposite_sides() -> (String, f64, usize) {
        let (mut s, id) = sketch();
        s.doc.sketch_add(id, Outline::Rect { center: [10.061728, 5.], size: [20.12345678, 10.] }).unwrap();
        s.doc.sketch_constrain_many(id, &[Constraint::Fix(1), Constraint::Length(1, 20.12345678), Constraint::Length(2, 10.)]).unwrap();
        s.editor.as_mut().unwrap().drawing.choose(crate::SketchTool::Dimension);
        click(&mut s, id, &[Pick::Curve(2), Pick::Curve(4)], vec![])
    }
    fn point_on_a_part_edge() -> (String, f64, usize) {
        use solid_engine::{Engine, MeshEngine, ProjectedCurve};
        let mut s = State::default();
        let stock = s.doc.add(ShapeKind::Box);
        s.doc.set_shape(stock, solid_model::Shape::Box { width: 80., height: 10., depth: 60.0000001234 });
        let input = MeshEngine::new().build(&s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        let face = input.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
        let (name, grid, plane) = input.sketch_support(face).unwrap();
        let frame = input.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let support = crate::part_sketch::Support::on_face(&input, &name, frame).unwrap();
        let side = |sign: f64| support.edges.iter().find(|e| e.boundary && matches!(e.curve,
            Some(ProjectedCurve::Line { a, b }) if a[1] * sign > 29. && b[1] * sign > 29.)).unwrap().clone();
        let (near, far) = (side(1.), side(-1.));
        let id = s.doc.add_sketch(plane);
        s.doc.attach_sketch(id, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        let line = s.doc.convert_edges(id, std::slice::from_ref(&near), true).unwrap()[0];
        let Some(ProjectedCurve::Line { a, .. }) = near.curve else { panic!() };
        let p = s.doc.sketch_add_point(id, [7.25, a[1]], &[]).unwrap();
        s.doc.sketch_constrain(id, Constraint::PointOn(p, line)).unwrap();
        s.part_sketches.insert(id, support);
        s.enter_editor(id, crate::SketchTool::Pick, Vec::new());
        click(&mut s, id, &[Pick::Point(p)], vec![far])
    }
    fn circle_through_three_points() -> (String, f64, usize) {
        let (mut s, id) = sketch();
        s.doc.sketch_add(id, Outline::Circle { center: [2.5, 3.5], radius: 74f64.sqrt() / 2. }).unwrap();
        let circle = s.doc.sketch_geometry(id).unwrap().curves[0].0;
        for at in [[0., 0.], [5., 0.], [0., 7.]] {
            let p = s.doc.sketch_add_point(id, at, &[]).unwrap();
            s.doc.sketch_constrain_many(id, &[Constraint::Fix(p), Constraint::PointOn(p, circle)]).unwrap();
        }
        click(&mut s, id, &[Pick::Curve(circle)], vec![])
    }

    /// As before the dimension took its measure without noise: what the other relations fix
    /// is refused as redundant, and nothing moves.
    #[test]
    fn a_dimension_on_what_the_sketch_already_fixes_is_refused_as_before_and_nothing_moves() {
        for (name, (message, moved, added)) in [("hypotenuse", hypotenuse()), ("opposite sides", opposite_sides()),
            ("circle through three fixed points", circle_through_three_points())] {
            assert!(message.starts_with("The driving dimension is redundant"), "{name}: {message}");
            assert_eq!((moved, added), (0., 0), "{name}");
        }
    }

    /// A point on a part edge already follows a parallel edge offset by 60.0000001234 mm.
    /// Refuse the new driver even if the solver attributes the redundancy to a support hold.
    #[test]
    fn a_distance_the_part_already_fixes_is_refused_without_moving_the_point() {
        let (message, moved, added) = point_on_a_part_edge();
        assert!(message.starts_with("The driving dimension is redundant"), "{message}");
        assert_eq!((moved, added), (0., 0));
    }
}

#[test]
fn a_depth_typed_for_a_cut_names_the_end_that_is_set() {
    use solid_model::{CombineMode, ExtrusionEnd};
    let cut = |end: ExtrusionEnd, both: bool| {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        let sketch = doc.add_sketch_placed(solid_engine::Plane::Xy, [0., 0., 0.], [0.; 3]).unwrap();
        doc.try_sketch_add(sketch, solid_engine::Outline::Circle { center: [0., 0.], radius: 3. }).unwrap();
        let (cut, _) = doc.extrude_on_body(CombineMode::Cut, stock, sketch, -5.).unwrap();
        doc.set_extrusion_end_and_sides(cut, end, both, None).unwrap();
        (doc, cut)
    };
    // Mid Plane stays Mid Plane, and the words say so.
    let (mut doc, id) = cut(ExtrusionEnd::Blind, true);
    assert_eq!(apply_field(&mut doc, id, Field::Size(1), "4"), "Mid Plane depth 4 mm");
    let settings = doc.extrusion_settings(id).unwrap();
    assert!(settings.both && settings.end == ExtrusionEnd::Blind && settings.height.abs() == 4.);
    // One side: Blind.
    let (mut doc, id) = cut(ExtrusionEnd::Blind, false);
    assert_eq!(apply_field(&mut doc, id, Field::Size(1), "4"), "Blind depth 4 mm");
    // A depth typed for Through All makes it Blind, as the words say.
    let (mut doc, id) = cut(ExtrusionEnd::ThroughAll, false);
    assert_eq!(apply_field(&mut doc, id, Field::Size(1), "4"), "Blind depth 4 mm");
    assert_eq!(doc.extrusion_settings(id).unwrap().end, ExtrusionEnd::Blind);
}

#[test]
fn a_rename_to_another_rows_name_is_refused_and_an_older_file_says_so_on_open() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Box);
    assert_eq!(apply_field(&mut doc, b, Field::Name, "Box 1"), "Another row is named Box 1. Each row needs a name of its own. Kept Box 2");
    assert_eq!(doc.item(b).unwrap().name, "Box 2");
    assert_eq!(apply_field(&mut doc, b, Field::Name, "Lid"), "Renamed to Lid");
    assert_eq!(crate::file_commands::repeated_names_note(&doc), None);
    doc.rename(b, "Box 1");
    let c = doc.add(ShapeKind::Cylinder);
    assert_eq!(crate::file_commands::repeated_names_note(&doc).unwrap(),
        "More than one row is named Box 1: rename one so each name says which row it is");
    doc.rename(c, "Box 1");
    let d = doc.add(ShapeKind::Cylinder);
    doc.rename(d, "Cylinder 1");
    let e = doc.add(ShapeKind::Sphere);
    doc.rename(e, "Cylinder 1");
    assert_eq!(crate::file_commands::repeated_names_note(&doc).unwrap(),
        "More than one row is named Box 1 or Cylinder 1: rename them so each name says which row it is");
    let _ = a;
}

/// smalls1 item 4: every panel field that shows a length or an angle shows the stored number
/// to six decimal places, without trailing zeros (N-396).
/// The list of fields is made from the rows of real documents, every number of each row's kind
/// set to the value (the match on `Kind` has no catch-all), by the panel's own builders.
#[test]
fn every_length_and_angle_field_shows_the_stored_number() {
    use solid_model::{Item, Kind, PatternKind};
    let values = [20., 20.00002, 20.0004, 19.9996, 0.1 + 0.2, 1e-6, 1e-7, 123456.789012];
    let expected = |v: f64| match v {
        v if v == 0.1 + 0.2 => "0.3",
        v if v == 1e-6 => "0.000001",
        v if v == 1e-7 => "0",
        0. => "0",
        0.3 => "0.3",
        20.00002 => "20.00002",
        20.0004 => "20.0004",
        19.9996 => "19.9996",
        123456.789012 => "123456.789012",
        _ => "20",
    };
    let documents = [
        include_str!("../edge_edit/clamp.solid"),
        include_str!("../../../crates/model/tests/seed_off/review_ab/C-on.solid"),
        include_str!("../../../crates/model/tests/digits/knob.solid"),
        include_str!("../../../crates/model/tests/seed_off/review_ab/CM-on.solid"),
        include_str!("../../../crates/model/tests/seed_off/review_ab/LM-on.solid"),
    ];
    let set = |kind: &Kind, v: f64| -> Kind {
        let mut kind = kind.clone();
        match &mut kind {
            Kind::Imported(_) | Kind::Sketch(_) | Kind::Sweep { .. } | Kind::Loft { .. } | Kind::Combine { .. } => {}
            // A shape's sizes are set one at a time below: one may refuse what another allows.
            Kind::Shape(_) => {}
            Kind::Plane(plane) => plane.offset = v,
            Kind::Extrude { height, draft, .. } => { *height = v; *draft = v; }
            Kind::Rib { thickness, .. } | Kind::Shell { thickness, .. } => *thickness = v,
            Kind::Revolve { angle, .. } => *angle = v,
            Kind::Fillet { radius, .. } => *radius = v,
            Kind::Chamfer { size, .. } => *size = v,
            Kind::Hole { spec, diameter, depth, .. } => {
                *diameter = v;
                if depth.is_some() { *depth = Some(v); }
                match &mut spec.shape {
                    solid_engine::HoleShape::Counterbore { diameter, depth } => { *diameter = v; *depth = v; }
                    solid_engine::HoleShape::Countersink { diameter, angle } => { *diameter = v; *angle = v; }
                    _ => {}
                }
            }
            Kind::Pattern { pattern, .. } => match pattern {
                PatternKind::Linear { spacing, .. } | PatternKind::LinearEdge { spacing, .. } | PatternKind::LinearCylinder { spacing, .. } => *spacing = v,
                PatternKind::LinearGrid { spacing, second, .. } => { *spacing = v; second.spacing = v; }
                PatternKind::CircularPick { angle, .. } => *angle = v,
                PatternKind::Circular { center, angle, .. } => { *center = [v; 3]; *angle = v; }
            },
            Kind::Mirror { offset, .. } => *offset = v,
        }
        kind
    };
    let (mut wrong, mut cells, mut kinds) = (Vec::new(), 0, std::collections::BTreeSet::new());
    // A size the shape itself refuses (a torus's tube as wide as its ring) is not shown.
    let mut refused = Vec::new();
    let mut check = |what: String, fields: Vec<(&'static str, String)>, v: f64, wrong: &mut Vec<String>| {
        for (caption, text) in fields {
            // A field of words (a kind, a plane, an end, "Through All") is not a number's, and
            // a count is not a length.
            if text.parse::<f64>().is_err() || caption == "Count" { continue; }
            cells += 1;
            let want = expected(v);
            if text != want { wrong.push(format!("{what}, {caption} = {v}: {text:?}, expected {want:?}")); }
        }
    };
    // Every shape a part can start as, beside the rows of the documents.
    let mut shapes = Document::new();
    for kind in [ShapeKind::Box, ShapeKind::Cylinder, ShapeKind::Cone, ShapeKind::Sphere, ShapeKind::Torus] {
        // A kind added to the list of shapes and not here stops the build.
        match kind { ShapeKind::Box | ShapeKind::Cylinder | ShapeKind::Cone | ShapeKind::Sphere | ShapeKind::Torus => {} }
        shapes.add(kind);
    }
    let documents: Vec<Document> = documents.iter().map(|text| Document::from_json(text).unwrap()).chain([shapes]).collect();
    for doc in &documents {
        for item in doc.items() {
            for v in values {
                let changed = Item { kind: set(&item.kind, v), ..item.clone() };
                let kind = format!("{:?}", item.kind).split([' ', '(', '{']).next().unwrap().to_owned();
                let name = format!("{} ({kind})", item.name);
                kinds.insert(kind);
                if let Kind::Shape(ref shape) = item.kind {
                    for i in 0..shape.params().len() {
                        let Some(shape) = shape.with_param(i, v) else { refused.push(format!("{name} {} = {v}", shape.params()[i].0)); continue };
                        let one = crate::sketch_ui::params(&Item { kind: Kind::Shape(shape), ..item.clone() }, None);
                        check(name.clone(), vec![one[i].clone()], v, &mut wrong);
                    }
                    continue;
                }
                check(name.clone(), crate::sketch_ui::params(&changed, None), v, &mut wrong);
                if let Kind::Hole { mut spec, diameter, .. } = changed.kind {
                    for shape in [solid_engine::HoleShape::Counterbore { diameter: v, depth: v },
                        solid_engine::HoleShape::Countersink { diameter: v, angle: v }] {
                        spec.shape = shape;
                        check(format!("{name}, {shape:?}"), crate::finish::hole_spec::fields(spec, diameter), v, &mut wrong);
                    }
                }
                if let Some(mut settings) = doc.extrusion_settings(item.id) {
                    settings.height = v;
                    check(format!("{name}, end"), crate::extrusion_ends::fields(settings), v, &mut wrong);
                }
            }
        }
    }
    // The picked outlines of a sketch: a rectangle's and a circle's sizes.
    for v in values {
        let item = Item { kind: Kind::Sketch(solid_model::Sketch::new(solid_engine::Plane::Xy)), ..documents[1].items()[0].clone() };
        check("a picked rectangle".into(), crate::sketch_ui::params(&item, Some(&solid_engine::Outline::Rect { center: [v, v], size: [v, v] })), v, &mut wrong);
        let circle = crate::sketch_ui::params(&item, Some(&solid_engine::Outline::Circle { center: [v, v], radius: v / 2. }));
        check("a picked circle".into(), circle, v, &mut wrong);
    }
    // The fields made outside a row kind's builder (review AJ F2): a Hole's place
    // on a flat face and on a round face, a picked sketch point, the section's Offset.
    for v in values {
        for edges in [false, true] {
            check(format!("a Hole's place, by edges {edges}"), crate::fields::shown::hole_place(Some([v, v]), edges).to_vec(), v, &mut wrong);
        }
        check("a Hole on a round face".into(), crate::fields::shown::radial_hole(v, v).to_vec(), v, &mut wrong);
        let words = crate::fields::shown::radial_angle_words(v, "local −Z");
        let angle = words.strip_prefix("Angle ").and_then(|w| w.split_once('°')).map(|w| w.0.to_owned()).unwrap_or_default();
        check("a round face's Angle sentence".into(), vec![("Angle", angle)], v, &mut wrong);
        check("a picked sketch point".into(), crate::fields::shown::point(v, v), v, &mut wrong);
        check("the section".into(), vec![("Offset", crate::fields::shown::section_offset(v))], v, &mut wrong);
    }
    assert!(wrong.is_empty(), "{} of {cells} fields wrong:\n{}", wrong.len(), wrong.join("\n"));
    println!("{cells} fields, kinds {kinds:?}; refused by the shape: {refused:?}");
}

/// smalls1 item 10a: a picked outline's Corners field writes each corner as every length field
/// does: the designer's clicked L read "60,0.000000000000000024000478382742..." for (60, 0).
#[test]
fn a_picked_paths_corners_are_written_as_lengths_are() {
    use solid_engine::{Outline, Segment};
    let item = solid_model::Item { kind: solid_model::Kind::Sketch(solid_model::Sketch::new(solid_engine::Plane::Xy)),
        ..Document::from_json(include_str!("../../../crates/model/tests/seed_off/review_ab/C-on.solid")).unwrap().items()[0].clone() };
    let path = Outline::Path { start: [0., 0.], segments: vec![
        Segment::Line { to: [60., 2.4000478382742e-17] }, Segment::Line { to: [60., 8.5] },
        Segment::Line { to: [20.00002, 35.999996605] }, Segment::Line { to: [0., 41.] }] };
    let fields = crate::sketch_ui::params(&item, Some(&path));
    assert_eq!(fields, [("Corners", "0,0; 60,0; 60,8.5; 20.00002,35.999997; 0,41".to_owned())]);
    // What the field shows reads back as the corners it names.
    assert!(crate::sketch_tools::parse_path(&fields[0].1).is_ok());
}

mod panels;

/// smalls2 D.10 (the fourteenth by-hand session, finding 5): a size in a field's receipt is the
/// size as the field shows it, by the field's own function: "Depth 20 mm" was said of a depth
/// the field showed as 19.9996.
#[test]
fn a_receipt_says_a_size_as_its_field_shows_it() {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(solid_engine::Plane::Xy);
    doc.sketch_add(sketch, solid_engine::Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
    let extrude = doc.extrude(sketch, 20.).unwrap();
    let cylinder = doc.add(ShapeKind::Cylinder);
    for (id, field, text) in [(extrude, Field::Size(0), "19.9996"), (extrude, Field::Size(1), "1.2345"), (cylinder, Field::Size(0), "12.34567"), (cylinder, Field::Position(0), "1.0004")] {
        let message = apply_field(&mut doc, id, field, text);
        if text == "19.9996" { assert!(message.starts_with("Depth 19.9996 mm"), "{message}"); }
        assert!(message.contains(&format!("{} ", field_number(text.parse().unwrap()))) && message.contains(text), "{text}: {message}");
    }
}

mod size;

#[test]
fn the_centred_hole_does_not_show_projection_roundoff_as_an_offset() {
    let pair = |uv| shown::hole_place(Some(uv), false);
    assert_eq!(pair([0., -3.673940397e-16]), [("X", "0".into()), ("Y", "0".into())]);
    assert_eq!(pair([40., -1e-7])[1].1, "0");
    assert_eq!(point_words("Point 2", [-12., -4.262300161e-15]), "Point 2 at (-12, 0)");
    assert_eq!(point_words("Point 2", [-12., 1e-7]), "Point 2 at (-12, 0)");
    assert_eq!(show_number(0.000001), "0.000001");
    assert_eq!(field_number(-3.673940397e-16), "0");
}
