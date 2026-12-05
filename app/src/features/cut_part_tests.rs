//! The eighth by-hand session (N-093): Extrude Cut and Revolve Cut choose their part by one
//! rule (`Document::draft_cut`), an axis is never taken silently unless the person drew exactly
//! one centreline, and a cut that leaves its part in more pieces than it had says so.
use super::*;
use crate::PickedPart;
use solid_engine::{Engine, MeshEngine, Outline, Plane};
use solid_model::{LooseCurve, RevolveAxis, Shape, SketchPoint};
use solid_viewport::Part;

/// The designer's sheave (`docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid`) before
/// its groove: Revolve 1, and the V groove's section on Front (Sketch 2) that refers to the
/// rim's outer face by a projected line (Line 4) and has no centreline.
const SHEAVE: &str = include_str!("../../../demos/fixtures/v034-sheave.solid");

fn reply<R: Send + 'static>(worker: &TaskWorker<R>) -> R {
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        if let Some(reply) = worker.poll() { return reply; }
        assert!(std::time::Instant::now() < until, "waiting for the cut's build");
        std::thread::yield_now();
    }
}

#[derive(Clone, Copy, Debug)]
enum Press { Selected, InTheSketch, First }

/// What a cut did: the stock it wrapped, or its refusal with the command's name taken out.
fn outcome(app: &mut App, cx: &mut Cx, feature: Feature, sketch: ItemId, press: Press) -> Result<ItemId, String> {
    let command = Command::Sketch(SketchCommand::Feature(feature));
    match press {
        Press::Selected => {
            app.s.set_input_rows(vec![sketch]);
            app.command(cx, command);
        }
        Press::InTheSketch => {
            app.s.set_input_rows(vec![sketch]);
            app.s.edit_sketch();
            app.command(cx, command);
        }
        Press::First => {
            app.s.inputs_mut().rows_mut().clear();
            app.command(cx, command);
            app.command(cx, Command::Pick(Some(sketch), false));
            if feature == Feature::Cut { app.feature_pick_key(cx, KeyCode::ReturnKey); }
        }
    }
    let before = app.s.doc.items().len();
    let message = if app.s.pending_extrusion.is_some() {
        let answer = reply(app.s.extrusion_worker.as_ref().unwrap());
        app.s.finish_extrusion(answer).unwrap()
    } else {
        app.ui.label(cx, ids!(status)).text()
    };
    let words = |m: String| m.replace("Revolve Cut", "the command").replace("Extrude Cut", "the command");
    if app.s.doc.items().len() == before {
        return Err(words(message));
    }
    let cut = app.s.inputs().rows()[0];
    let stock = app.s.doc.inputs_of(cut)[0].id;
    assert!(app.s.doc.undo());
    Ok(stock)
}

fn boxed(s: &mut State, x: f64) -> ItemId {
    let b = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(b, Shape::Box { width: 20., height: 20., depth: 20. });
    s.doc.set_position(b, [x, 0., 0.]);
    b
}

/// A closed outline and one drawn centreline, so that neither command asks for its axis.
/// Squares, not circles: a circle turned about a line is built from triangles, and a cut that
/// cannot be built exact cannot tell which of two parts it meets.
fn groove(s: &mut State, sketch: ItemId, outline: Outline) -> ItemId {
    s.doc.try_sketch_add(sketch, outline).unwrap();
    s.doc.sketch_add_curve(sketch, LooseCurve::Line { a: SketchPoint::At([-60., -6.]), b: SketchPoint::At([60., -6.]) }).unwrap();
    sketch
}

#[test]
fn extrude_cut_and_revolve_cut_choose_the_same_part_by_one_rule_however_they_are_pressed() {
    // Each case: the scene, the sketch, and the part both commands must cut (None: both refuse alike).
    type Case = (&'static str, fn(&mut State) -> (ItemId, Option<ItemId>));
    let cases: [Case; 6] = [
        ("on a face", |s| {
            let b = boxed(s, 0.);
            s.tool = Tool::Select;
            let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(b).unwrap()).unwrap();
            s.accept_body(b, Ok(mesh.clone()));
            let top = mesh.face_info.iter().position(|f| f.normal.is_some_and(|n| n[1] > 0.99999)).unwrap();
            let point = mesh.face_info[top].middle;
            s.pick_part(Some(PickedPart { body: b, part: Part::Face(top as u32), point, normal: [0., 1., 0.] }), false);
            s.sketch_on_face().unwrap();
            let sk = groove(s, s.inputs().rows()[0], Outline::Rect { center: [0., 0.], size: [4., 4.] });
            s.finish_sketch();
            (sk, Some(b))
        }),
        ("on a base plane over one part", |s| {
            let b = boxed(s, 0.);
            let sk = s.doc.add_sketch(Plane::Xy);
            (groove(s, sk, Outline::Rect { center: [0., 0.], size: [4., 4.] }), Some(b))
        }),
        ("over two parts, meeting one", |s| {
            boxed(s, -15.);
            let b = boxed(s, 15.);
            let sk = s.doc.add_sketch(Plane::Xy);
            (groove(s, sk, Outline::Rect { center: [15., 0.], size: [4., 4.] }), Some(b))
        }),
        ("over two parts, meeting both", |s| {
            boxed(s, -15.);
            boxed(s, 15.);
            let sk = s.doc.add_sketch(Plane::Xy);
            (groove(s, sk, Outline::Rect { center: [0., 0.], size: [40., 4.] }), None)
        }),
        ("on a reference plane", |s| {
            let b = boxed(s, 0.);
            let plane = s.doc.add_reference_plane(solid_model::ReferencePlane {
                support: solid_model::PlaneSupport::Base(Plane::Xy), offset: 2.,
            }, vec![]).unwrap();
            let sk = s.doc.add_sketch_on_plane(plane).unwrap();
            (groove(s, sk, Outline::Rect { center: [0., 0.], size: [4., 4.] }), Some(b))
        }),
        ("with projected references to a part (the sheave)", |s| {
            s.doc = Document::from_json(SHEAVE).unwrap();
            let sk = s.doc.items().iter().find(|i| i.name == "Sketch 2").unwrap().id;
            s.doc.sketch_add_curve(sk, LooseCurve::Line { a: SketchPoint::At([-20., 0.]), b: SketchPoint::At([50., 0.]) }).unwrap();
            let part = s.doc.roots().into_iter().find(|i| i.is_body()).unwrap().id;
            (sk, Some(part))
        }),
    ];
    for (name, scene) in cases {
        for press in [Press::Selected, Press::InTheSketch, Press::First] {
            let mut results = Vec::new();
            for feature in [Feature::Cut, Feature::RevolveCut] {
                let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
                let (sketch, expected) = scene(&mut app.s);
                let got = outcome(&mut app, &mut cx, feature, sketch, press);
                match expected {
                    Some(part) => assert_eq!(got, Ok(part), "{name}, {press:?}, {feature:?}"),
                    None => assert!(got.as_ref().is_err_and(|m| m.starts_with("The cut meets Part 1, Part 2. Shift-select the part to cut and press the command again")),
                        "{name}, {press:?}, {feature:?}: {got:?}"),
                }
                results.push(got);
            }
            assert_eq!(results[0], results[1], "{name}, {press:?}: Extrude Cut and Revolve Cut differ");
        }
    }
}

#[test]
fn a_projection_of_the_part_is_no_centreline_for_revolve_cut_or_revolve() {
    for feature in [Feature::RevolveCut, Feature::Revolve] {
        let mut s = State::default();
        s.doc = Document::from_json(SHEAVE).unwrap();
        let sk = s.doc.items().iter().find(|i| i.name == "Sketch 2").unwrap().id;
        assert!(s.doc.revolve_centrelines(sk).is_empty());
        s.set_input_rows(vec![sk]);
        let revision = s.doc.revision();
        let asked = s.make_feature(feature);
        let command = if feature == Feature::Revolve { "Revolve" } else { "Revolve Cut" };
        assert!(asked.starts_with(&format!("{command} needs an axis: Sketch 2 has no centreline.")), "{asked}");
        let choices: Vec<_> = s.revolve_ask.as_ref().unwrap().choices.iter().map(|c| c.0.clone()).collect();
        assert_eq!(choices, ["Vertical axis", "Horizontal axis"], "Line 4 is the rim's face, not a centreline");
        assert_eq!(s.doc.revision(), revision);
        // One drawn centreline beside the projection: it is the axis, without the question.
        let drawn = s.doc.sketch_add_curve(sk, LooseCurve::Line { a: SketchPoint::At([-20., 0.]), b: SketchPoint::At([50., 0.]) }).unwrap();
        assert_eq!(s.doc.revolve_centrelines(sk), [drawn]);
        s.set_input_rows(vec![sk]);
        assert_eq!(s.revolve_axis_given(sk), Some(RevolveAxis::Line(drawn)));
    }
}

#[test]
fn the_sheave_groove_asks_for_its_axis_and_removes_the_hand_figure() {
    let mut s = State::default();
    s.doc = Document::from_json(SHEAVE).unwrap();
    let sk = s.doc.items().iter().find(|i| i.name == "Sketch 2").unwrap().id;
    let part = s.doc.roots().into_iter().find(|i| i.is_body()).unwrap().id;
    let before = MeshEngine::new().build(&s.doc.solid_of(part).unwrap()).unwrap();
    assert!(before.exact);
    assert_eq!(format!("{:.3}", before.volume), "61826.543");
    s.set_input_rows(vec![sk]);
    assert!(s.make_feature(Feature::RevolveCut).starts_with("Revolve Cut needs an axis"));
    assert_eq!(s.choose_revolve_axis(RevolveAxis::Horizontal), "Building Revolve Cut");
    let answer = reply(s.extrusion_worker.as_ref().unwrap());
    let made = s.finish_extrusion(answer).unwrap();
    assert_eq!(made, "Cut 1 cuts 360 degrees about Horizontal axis. Change Angle or Axis on the right");
    let cut = s.inputs().rows()[0];
    assert_eq!(s.doc.inputs_of(cut)[0].id, part);
    let after = MeshEngine::new().build(&s.doc.solid_of(cut).unwrap()).unwrap();
    assert!(after.exact);
    assert_eq!(format!("{:.3}", after.volume), "57009.435");
    assert_eq!(after.combination.unwrap().split_pieces, None);

    // The rim made 100 across by its dimension: the groove, not tied to the rim, now cuts
    // through the web and the rim is a piece of its own. The Cut's panel says so.
    let profile = s.doc.items().iter().find(|i| i.name == "Sketch 1").unwrap().id;
    s.doc.sketch_set_dimension(profile, 24, 100.).unwrap();
    let rebuilt = MeshEngine::new().build(&s.doc.solid_of(cut).unwrap()).unwrap();
    assert!(rebuilt.exact);
    assert_eq!(rebuilt.combination.unwrap().split_pieces, Some(2));
    s.accept_body(cut, Ok(rebuilt));
    assert_eq!(s.combination_notice(cut).as_deref(), Some("The cut leaves the part in 2 pieces that do not touch"));
}

#[test]
fn a_cut_made_into_pieces_says_so_once_in_the_status_extrude_cut_and_revolve_cut_alike() {
    for feature in [Feature::Cut, Feature::RevolveCut] {
        let mut s = State::default();
        s.doc = Document::from_json(SHEAVE).unwrap();
        let part = s.doc.roots().into_iter().find(|i| i.is_body()).unwrap().id;
        let mesh = MeshEngine::new().build(&s.doc.solid_of(part).unwrap()).unwrap();
        s.accept_body(part, Ok(mesh));
        // A slot across the web at the rim's foot, on Front: through all for the Extrude Cut.
        let sk = s.doc.add_sketch(Plane::Xy);
        s.doc.try_sketch_add(sk, Outline::Rect { center: [8., 31.], size: [12., 4.] }).unwrap();
        s.doc.sketch_add_curve(sk, LooseCurve::Line { a: SketchPoint::At([-20., 0.]), b: SketchPoint::At([50., 0.]) }).unwrap();
        s.set_input_rows(vec![sk]);
        let status = s.make_feature(feature);
        assert!(status.starts_with("Building"), "{status}");
        let answer = reply(s.extrusion_worker.as_ref().unwrap());
        let made = s.finish_extrusion(answer).unwrap();
        if feature == Feature::RevolveCut {
            assert!(made.ends_with(". The cut leaves the part in 2 pieces that do not touch"), "{made}");
        } else {
            // A blind slot 10 deep on one side leaves the rim joined on the other.
            assert!(!made.contains("pieces"), "{made}");
        }
    }
    // A hole through a box is one piece, not two (the first try counted corners).
    let mut s = State::default();
    let b = boxed(&mut s, 0.);
    let sk = s.doc.add_sketch(Plane::Xz);
    s.doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
    s.set_input_rows(vec![b, sk]);
    s.make_feature(Feature::Cut);
    let made = s.finish_extrusion(reply(s.extrusion_worker.as_ref().unwrap())).unwrap();
    let cut = s.inputs().rows()[0];
    s.doc.set_extrusion_end(cut, solid_model::ExtrusionEnd::ThroughAll, None).unwrap();
    let through = MeshEngine::new().build(&s.doc.solid_of(cut).unwrap()).unwrap();
    assert!(!made.contains("pieces") && through.combination.unwrap().split_pieces.is_none(), "{made}");
}
