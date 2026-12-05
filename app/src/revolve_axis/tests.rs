//! Revolve asks for its axis (N-088, finding N5 of the fifth by-hand session).
use super::*;
use crate::features::Feature;
use solid_engine::{Engine, Outline, Plane};
use solid_model::{Kind, LooseCurve, SketchPoint::At};
use std::f64::consts::PI;

/// A knob's profile: its left edge on the sketch's vertical axis, crossing the horizontal one.
fn knob(s: &mut State) -> ItemId {
    let id = s.doc.add_sketch(Plane::Xy);
    s.doc.sketch_add(id, Outline::Rect { center: [7.5, 0.], size: [15., 20.] }).unwrap();
    s.set_input_rows(vec![id]);
    id
}

/// Build the job Revolve submitted and hand its answer back, as the worker would.
fn build(s: &mut State) -> String {
    let job = s.revolve_job().unwrap();
    let reply = job.build(&mut MeshEngine::new(), &|| false);
    s.finish_revolve(reply).unwrap()
}

fn volume(s: &State, id: ItemId) -> f64 {
    MeshEngine::new().build(&s.doc.solid_of(id).unwrap()).unwrap().volume
}

#[test]
fn with_no_centreline_revolve_asks_and_offers_the_axis_the_profile_does_not_cross_first() {
    let mut s = State::default();
    let id = knob(&mut s);
    // The designer's sketch had the Horizontal axis as a line of its own (from a relation).
    s.doc.sketch_datum(id, SketchDatum::HorizontalAxis).unwrap();
    let revision = s.doc.revision();
    let status = s.make_feature(Feature::Revolve);
    assert_eq!(status, "Revolve needs an axis: Sketch 1 has no centreline. Choose Vertical axis or Horizontal axis from the list, \
        or pick a line in the sketch and press Revolve. The profile crosses the Horizontal axis, so Vertical axis is first");
    assert_eq!(s.doc.revision(), revision, "nothing is made while Revolve waits");
    assert!(s.pending_revolve.is_none() && s.revolve_waiting());
    let ask = s.revolve_ask.clone().unwrap();
    assert_eq!(ask.choices, [("Vertical axis".into(), RevolveAxis::Vertical), ("Horizontal axis".into(), RevolveAxis::Horizontal)]);
    assert!(ask.show, "the list is opened under Revolve");
    // Choosing the axis that the profile crosses says so and keeps waiting.
    let refused = s.choose_revolve_axis(RevolveAxis::Horizontal);
    assert_eq!(refused, "Horizontal axis cannot be the axis: the whole profile must lie on one side of the revolve axis. Choose another");
    assert_eq!(s.doc.revision(), revision);
    assert!(s.revolve_waiting());
    assert_eq!(s.choose_revolve_axis(RevolveAxis::Vertical), "Building revolve");
    assert_eq!(build(&mut s), "Created Revolve 1 about Vertical axis");
    let f = s.inputs().rows()[0];
    assert_eq!(s.doc.item(f).unwrap().kind, Kind::Revolve { sketch: id, angle: 360., axis: None });
    let exact = PI * 15f64.powi(2) * 20.;
    assert!((volume(&s, f) / exact - 1.).abs() < 0.003, "{}", volume(&s, f));
    assert_eq!(crate::features::axis_field(&s.doc, &s.doc.item(f).unwrap().kind).unwrap(), "Vertical axis");
}

#[test]
fn the_horizontal_axis_is_added_to_the_sketch_with_the_revolve_in_one_undo_step() {
    let mut s = State::default();
    let id = s.doc.add_sketch(Plane::Xy);
    // Spans the vertical axis, above the horizontal one: only Horizontal axis can turn it.
    s.doc.sketch_add(id, Outline::Rect { center: [0., 5.], size: [20., 10.] }).unwrap();
    s.set_input_rows(vec![id]);
    let status = s.make_feature(Feature::Revolve);
    assert!(status.ends_with("The profile crosses the Vertical axis, so Horizontal axis is first"), "{status}");
    assert_eq!(s.revolve_ask.as_ref().unwrap().choices[0].1, RevolveAxis::Horizontal);
    assert_eq!(s.choose_revolve_axis(RevolveAxis::Horizontal), "Building revolve");
    assert_eq!(build(&mut s), "Created Revolve 1 about Horizontal axis");
    let f = s.inputs().rows()[0];
    assert_eq!(s.doc.revolve_axis(f), Some(RevolveAxis::Horizontal));
    let exact = PI * 10f64.powi(2) * 20.;
    assert!((volume(&s, f) / exact - 1.).abs() < 0.003, "{}", volume(&s, f));
    // The file keeps it, and it opens to the same part.
    let saved = s.doc.to_json();
    let reopened = Document::from_json(&saved).unwrap();
    assert_eq!(reopened.revolve_axis(f), Some(RevolveAxis::Horizontal));
    assert_eq!(reopened.to_json(), saved);
    assert!(s.doc.undo());
    assert_eq!(s.doc.items().len(), 1, "one Undo takes back the Revolve and the axis it added");
    assert_eq!(crate::features::sketch(&s.doc, id).unwrap().curves.len(), 4);
    assert!(s.doc.to_json().contains(r#""version": 10"#), "a sketch with no axis of its own");
}

#[test]
fn several_centrelines_are_offered_by_name_and_one_is_taken_without_asking() {
    let mut s = State::default();
    let id = s.doc.add_sketch(Plane::Xy);
    s.doc.sketch_add(id, Outline::Rect { center: [15., 5.], size: [10., 10.] }).unwrap();
    let first = s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([2., 0.]), b: At([2., 1.]) }).unwrap();
    s.set_input_rows(vec![id]);
    // One centreline: the axis, as before, with no question.
    assert_eq!(s.make_feature(Feature::Revolve), "Building revolve");
    assert!(s.revolve_ask.is_none());
    assert_eq!(build(&mut s), "Created Revolve 1");
    assert_eq!(s.doc.item(s.inputs().rows()[0]).unwrap().kind, Kind::Revolve { sketch: id, angle: 360., axis: Some(first) });
    assert!(s.doc.undo());
    s.set_input_rows(vec![id]);
    let second = s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([4., 0.]), b: At([4., 1.]) }).unwrap();
    let status = s.make_feature(Feature::Revolve);
    assert!(status.starts_with("Revolve needs an axis: Sketch 1 has 2 centrelines. Choose one from the list"), "{status}");
    let names: Vec<_> = s.revolve_ask.as_ref().unwrap().choices.iter().map(|c| c.0.clone()).collect();
    assert_eq!(names, ["Line 5", "Line 6", "Vertical axis", "Horizontal axis"]);
    assert_eq!(s.choose_revolve_axis(RevolveAxis::Line(second)), "Building revolve");
    assert_eq!(build(&mut s), "Created Revolve 1 about Line 6");
    let f = s.inputs().rows()[0];
    assert_eq!(s.doc.item(f).unwrap().kind, Kind::Revolve { sketch: id, angle: 360., axis: Some(second) });
    let exact = PI * (16f64.powi(2) - 6f64.powi(2)) * 10.;
    assert!((volume(&s, f) / exact - 1.).abs() < 0.003, "{}", volume(&s, f));
}

#[test]
fn a_line_picked_last_in_the_sketch_is_the_axis_and_a_stale_choice_is_refused() {
    let mut s = State::default();
    let id = knob(&mut s);
    // A stale question: the sketch changed after Revolve asked.
    s.make_feature(Feature::Revolve);
    s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([30., 0.]), b: At([30., 1.]) }).unwrap();
    assert_eq!(s.choose_revolve_axis(RevolveAxis::Vertical), "Press Revolve again to choose its axis");
    assert!(s.pending_revolve.is_none());
    let lines = s.doc.revolve_centrelines(id);
    s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([-5., 0.]), b: At([-5., 1.]) }).unwrap();
    // Two centrelines, so Revolve would ask; the one picked last in the sketch is the answer.
    s.set_input_rows(vec![id]);
    s.enter_editor(id, SketchTool::Pick, Vec::new());
    let editor = s.editor.as_mut().unwrap();
    editor.picked = vec![dimensions::Pick::Curve(lines[0])];
    assert!(!s.blocks_in_sketch(Command::Sketch(SketchCommand::Feature(Feature::Revolve))));
    assert_eq!(s.make_feature(Feature::Revolve), "Building revolve");
    assert!(s.editor.is_none(), "the sketch is finished first");
    assert_eq!(build(&mut s), "Created Revolve 1 about Line 5");
    assert_eq!(s.doc.revolve_axis(s.inputs().rows()[0]), Some(RevolveAxis::Line(lines[0])));
    // The sketch's own axis picked in the sketch is an answer too; an outline's edge is not.
    assert!(s.doc.undo());
    s.set_input_rows(vec![id]);
    s.enter_editor(id, SketchTool::Pick, Vec::new());
    let edge = crate::features::sketch(&s.doc, id).unwrap().outlines[0].1[0];
    s.editor.as_mut().unwrap().picked = vec![dimensions::Pick::Curve(edge)];
    assert!(!s.blocks_in_sketch(Command::Sketch(SketchCommand::Feature(Feature::Revolve))));
    assert!(s.make_feature(Feature::Revolve).starts_with("Revolve needs an axis"));
    assert!(s.editor.is_some() && s.revolve_waiting());
    s.editor.as_mut().unwrap().picked = vec![dimensions::Pick::Curve(edge), dimensions::Pick::Datum(SketchDatum::VerticalAxis)];
    assert_eq!(s.make_feature(Feature::Revolve), "Building revolve");
    assert_eq!(build(&mut s), "Created Revolve 1 about Vertical axis");
}

#[test]
fn an_older_files_revolve_opens_as_it_was_and_its_axis_field_names_both_axes_alike() {
    // A file of v0.32: a Revolve with no axis turned about the sketch's vertical axis, and one
    // about the Horizontal axis turned about that line. Both keep their part.
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    doc.sketch_add(id, Outline::Rect { center: [7.5, 10.], size: [15., 20.] }).unwrap();
    let f = doc.revolve(id, 360.).unwrap();
    let saved = doc.to_json();
    let mut opened = Document::from_json(&saved).unwrap();
    assert_eq!(opened.item(f).unwrap().kind, Kind::Revolve { sketch: id, angle: 360., axis: None });
    assert_eq!(opened.to_json(), saved);
    let field = |doc: &Document| crate::features::axis_field(doc, &doc.item(f).unwrap().kind).unwrap();
    assert_eq!(field(&opened), "Vertical axis");
    let names: Vec<_> = crate::features::axis_choices(&opened, id).into_iter().map(|c| c.0).collect();
    assert_eq!(names, ["Vertical axis", "Horizontal axis"]);
    assert_eq!(crate::features::edit_axis(&mut opened, f, id, "Horizontal axis"), "Axis Horizontal axis");
    assert_eq!(field(&opened), "Horizontal axis");
    // The old word still works.
    assert_eq!(crate::features::edit_axis(&mut opened, f, id, "vertical"), "Axis Vertical axis");
    assert_eq!(opened.item(f).unwrap().kind, Kind::Revolve { sketch: id, angle: 360., axis: None });
}

#[test]
fn revolve_first_waits_for_one_closed_sketch_then_asks_the_same_axis_question() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let body = app.s.doc.add(solid_model::ShapeKind::Box);
    let open = app.s.doc.add_sketch(Plane::Xy);
    let profile = knob(&mut app.s);
    app.s.set_input_rows(Vec::new());
    let before = app.s.doc.revision();
    let revolve = Command::Sketch(SketchCommand::Feature(Feature::Revolve));
    app.command(&mut cx, revolve);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Pick an unused closed sketch in the tree to revolve it.");
    assert!(!app.ui.widget(&cx, ids!(feature_pick_panel)).visible());
    for id in [body, open] {
        app.command(&mut cx, Command::Pick(Some(id), false));
        assert!(app.s.inputs().rows().is_empty());
        assert_eq!(app.s.doc.revision(), before);
    }
    app.command(&mut cx, revolve);
    assert!(app.s.feature_pick.is_none(), "a second press cancels the pick");
    app.command(&mut cx, revolve);
    app.command(&mut cx, Command::Pick(Some(profile), false));
    assert!(app.s.feature_pick.is_none());
    assert!(app.s.revolve_waiting());
    assert_eq!(app.s.doc.revision(), before);
    let (choices, prompt) = app.s.revolve_question(profile);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("Picked: {}. {prompt}", app.s.doc.item(profile).unwrap().name));
    assert_eq!(app.s.revolve_ask.as_ref().unwrap().choices, choices);
}
