//! Revolve Cut in the window's state (decision N-093): pressed in the sketch, asked for its
//! axis as Revolve is, refused in Revolve's and Extrude Cut's words, one undo step; and a
//! Revolve of a sketch on a part adds to that part as an Extrude does (made so on `main` by
//! the names engineer's `revolve_from_sketch`; this test holds it for Revolve).
use super::*;
use solid_engine::{Engine, MeshEngine, Outline, Plane};
use crate::PickedPart;
use solid_model::{LooseCurve, SketchPoint};
use solid_viewport::Part;
use std::f64::consts::PI;

fn wait_for_build(s: &mut State, status: String) -> String {
    if s.pending_extrusion.is_none() { return status; }
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        if let Some(reply) = s.extrusion_worker.as_ref().unwrap().poll() { return s.finish_extrusion(reply).unwrap(); }
        assert!(std::time::Instant::now() < until, "waiting for the Revolve Cut's build");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// A shaft of radius 10 from x = -50 to 55 about the Horizontal axis of a Front sketch.
fn shaft(s: &mut State) -> ItemId {
    let sketch = s.doc.add_sketch(Plane::Xy);
    s.doc.try_sketch_add(sketch, Outline::Rect { center: [2.5, 5.], size: [105., 10.] }).unwrap();
    s.doc.revolve_on(sketch, solid_model::RevolveAxis::Horizontal, 360.).unwrap()
}

fn exact_volume(s: &State, id: ItemId) -> f64 {
    let mesh = MeshEngine::new().build(&s.doc.solid_of(id).unwrap()).unwrap();
    assert!(mesh.exact);
    mesh.volume
}

#[test]
fn revolve_cut_pressed_in_the_sketch_asks_its_axis_as_revolve_does_and_cuts_the_groove_in_one_step() {
    let mut s = State::default();
    let part = shaft(&mut s);
    let before_volume = exact_volume(&s, part);
    let groove = s.doc.add_sketch(Plane::Xy);
    s.doc.try_sketch_add(groove, Outline::Rect { center: [-44.25, 10.], size: [1.5, 2.] }).unwrap();
    s.set_input_rows(vec![groove]);
    s.edit_sketch();
    let before = s.doc.items().to_vec();
    let asked = s.make_feature(Feature::RevolveCut);
    assert!(asked.starts_with("Revolve Cut needs an axis: Sketch 2 has no centreline."), "{asked}");
    assert!(s.editor.is_none() && s.revolve_waiting());
    let choices: Vec<_> = s.revolve_ask.as_ref().unwrap().choices.iter().map(|c| c.0.clone()).collect();
    assert_eq!(choices, ["Vertical axis", "Horizontal axis"]);
    let building = s.choose_revolve_axis(solid_model::RevolveAxis::Horizontal);
    assert_eq!(building, "Building Revolve Cut");
    let made = wait_for_build(&mut s, building);
    assert_eq!(made, "Cut 1 cuts 360 degrees about Horizontal axis. Change Angle or Axis on the right");
    let cut = s.inputs().rows()[0];
    let rows: Vec<_> = s.tree_rows().into_iter().map(|r| (r.name, r.depth)).collect();
    assert_eq!(rows, [("Part 1".into(), 0), ("Revolve 1".into(), 1), ("Sketch 1".into(), 2),
        ("Cut 1".into(), 1), ("Revolve 2".into(), 2), ("Sketch 2".into(), 3)]);
    let removed = before_volume - exact_volume(&s, cut);
    assert!((removed - PI * 19. * 1.5).abs() < 1e-6, "{removed}");
    // The Cut's row edits its Revolve's Angle and Axis, as an Extrude Cut's edits its depth.
    assert_eq!(fields::apply_field(&mut s.doc, cut, Field::Size(0), "90"), "Angle 90 degrees");
    let quarter = before_volume - exact_volume(&s, cut);
    assert!((quarter - PI * 19. * 1.5 / 4.).abs() < 1e-6, "{quarter}");
    assert_eq!(fields::apply_field(&mut s.doc, cut, Field::Size(1), "Vertical axis"), "Axis Vertical axis");
    assert_eq!(s.doc.revolve_axis(s.doc.revolve_feature_inputs(cut).unwrap().1), Some(solid_model::RevolveAxis::Vertical));
    assert!(s.doc.undo());
    assert!(s.doc.undo());
    assert!(s.doc.undo());
    assert_eq!(s.doc.items(), before);
}

#[test]
fn revolve_cut_takes_the_one_centreline_and_refuses_in_the_words_revolve_and_extrude_cut_use() {
    let mut s = State::default();
    shaft(&mut s);
    let sketch = |s: &mut State, outline: Outline| {
        let id = s.doc.add_sketch(Plane::Xy);
        s.doc.try_sketch_add(id, outline).unwrap();
        s.doc.sketch_add_curve(id, LooseCurve::Line { a: SketchPoint::At([-60., 0.]), b: SketchPoint::At([60., 0.]) }).unwrap();
        s.set_input_rows(vec![id]);
        id
    };
    // Across the axis: refused before anything is built, in Revolve's words.
    let across = sketch(&mut s, Outline::Rect { center: [0., 0.], size: [2., 4.] });
    let revision = s.doc.revision();
    assert_eq!(s.make_feature(Feature::RevolveCut), "The whole profile must lie on one side of the revolve axis.");
    assert_eq!((s.doc.revision(), s.inputs().rows()), (revision, [across].as_slice()));
    // Off the part: nothing is cut, nothing is made.
    sketch(&mut s, Outline::Rect { center: [200., 10.], size: [2., 4.] });
    let revision = s.doc.revision();
    let status = s.make_feature(Feature::RevolveCut);
    assert_eq!(status, "Building Revolve Cut");
    let status = wait_for_build(&mut s, status);
    assert!(status.starts_with("The cut removes no material"), "{status}");
    assert_eq!(s.doc.revision(), revision);
    // An open profile: Extrude Cut's words.
    let open = s.doc.add_sketch(Plane::Xy);
    s.doc.sketch_add_curve(open, LooseCurve::Line { a: SketchPoint::At([0., 9.]), b: SketchPoint::At([0., 11.]) }).unwrap();
    s.set_input_rows(vec![open]);
    assert_eq!(s.make_feature(Feature::RevolveCut), "For Revolve Cut, select an unused sketch with a closed outline");
    // With no part at all, Extrude Cut's words with this command's name.
    let mut empty = State::default();
    let lone = sketch(&mut empty, Outline::Rect { center: [0., 10.], size: [2., 4.] });
    empty.set_input_rows(vec![lone]);
    assert_eq!(empty.make_feature(Feature::RevolveCut), "Add a part before making a Revolve Cut.");
}

#[test]
fn a_revolve_of_a_sketch_on_a_face_adds_to_its_part_unless_separate_body_is_ticked() {
    for separate in [false, true] {
        let mut s = State::default();
        s.tool = Tool::Select;
        let b = s.doc.add(ShapeKind::Box);
        let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(b).unwrap()).unwrap();
        s.accept_body(b, Ok(mesh.clone()));
        let top = mesh.face_info.iter().position(|f| f.normal.is_some_and(|n| n[1] > 0.99999)).unwrap();
        let point = mesh.face_info[top].middle;
        s.pick_part(Some(PickedPart { body: b, part: Part::Face(top as u32), point, normal: [0., 1., 0.] }), false);
        s.sketch_on_face().unwrap();
        let sk = s.inputs().rows()[0];
        // A washer 2 thick between radii 2 and 4 about a centreline in the face: half of it
        // stands above the face.
        s.doc.sketch_add(sk, Outline::Rect { center: [3., 0.], size: [2., 2.] }).unwrap();
        s.doc.sketch_add_curve(sk, LooseCurve::Line { a: SketchPoint::At([0., -5.]), b: SketchPoint::At([0., 5.]) }).unwrap();
        s.finish_sketch();
        s.doc.set_separate_body(sk, separate);
        s.set_input_rows(vec![sk]);
        assert_eq!(s.make_feature(Feature::Revolve), "Building revolve");
        let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        let status = loop {
            if let Some(reply) = s.revolve_worker.as_ref().unwrap().poll() { break s.finish_revolve(reply).unwrap(); }
            assert!(std::time::Instant::now() < until, "waiting for the Revolve's build");
            std::thread::sleep(std::time::Duration::from_millis(1));
        };
        if separate {
            assert_eq!((status.as_str(), s.doc.roots().len()), ("Created Revolve 1", 2));
            continue;
        }
        assert_eq!(status, "Created Union 1");
        assert_eq!(s.doc.roots().len(), 1);
        let union = s.doc.roots()[0].id;
        assert!(s.doc.revolve_feature_inputs(union).is_some_and(|(stock, _)| stock == b));
        let added = exact_volume(&s, union) - 40. * 20. * 30.;
        assert!((added - 12. * PI).abs() < 1e-6, "{added}");
    }
}

#[test]
fn a_cut_through_to_the_axis_parts_the_shaft_and_one_over_the_whole_part_is_refused() {
    let mut s = State::default();
    let part = shaft(&mut s);
    let mesh = MeshEngine::new().build(&s.doc.solid_of(part).unwrap()).unwrap();
    s.accept_body(part, Ok(mesh));
    let parting = s.doc.add_sketch(Plane::Xy);
    s.doc.try_sketch_add(parting, Outline::Rect { center: [0., 6.], size: [2., 12.] }).unwrap();
    s.set_input_rows(vec![parting]);
    let status = s.make_feature(Feature::RevolveCut);
    assert!(status.starts_with("Revolve Cut needs an axis"), "{status}");
    let status = s.choose_revolve_axis(solid_model::RevolveAxis::Horizontal);
    let status = wait_for_build(&mut s, status);
    // Made, and not yet said: the notice that the part is now in two pieces is left out.
    assert!(status.starts_with("Cut 1 cuts 360 degrees"), "{status}");
    let cut = s.inputs().rows()[0];
    let left = exact_volume(&s, cut);
    assert!((left - PI * 100. * 103.).abs() < 1e-6, "{left}");

    let mut s = State::default();
    shaft(&mut s);
    let all = s.doc.add_sketch(Plane::Xy);
    s.doc.try_sketch_add(all, Outline::Rect { center: [0., 6.], size: [120., 12.] }).unwrap();
    s.doc.sketch_add_curve(all, LooseCurve::Line { a: SketchPoint::At([-70., 0.]), b: SketchPoint::At([70., 0.]) }).unwrap();
    s.set_input_rows(vec![all]);
    let revision = s.doc.revision();
    let status = s.make_feature(Feature::RevolveCut);
    let status = wait_for_build(&mut s, status);
    assert_eq!(status, "The cut removes the entire base body.");
    assert_eq!(s.doc.revision(), revision);
}
