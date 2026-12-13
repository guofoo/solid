//! N-268. The cue and the answer on small connected drawings, even when
//! the sketch also holds unrelated geometry.
use super::*;
use crate::sketch_tools::stay_tests::{click, hover, return_in_field, type_in};
use solid_model::SketchPoint::At;

fn rectangles(doc: &mut Document, id: ItemId, n: usize) {
    for i in 0..n {
        let x = 100. + 12. * i as f64;
        let path =
            [[x + 8., 100.], [x + 8., 106.], [x, 106.], [x, 100.]].map(|to| Segment::Line { to });
        doc.sketch_add_path(id, [x, 100.], &path, &[]).unwrap();
    }
}

#[test]
fn a_typed_join_still_says_it_ends_the_line() {
    for n in [5, 10, 15] {
        let (mut cx, mut app, id) = open();
        rectangles(&mut app.s.doc, id, n);
        let point = app.s.doc.sketch_add_point(id, [-40., -30.], &[]).unwrap();
        app.document_changed(&mut cx);
        click(&mut cx, &mut app, [-70., -30.]);
        type_in(&mut cx, &mut app, "30 0");
        let cue = hover(&mut cx, &mut app, [-50., -30.]);
        assert!(!app.s.editor.as_ref().unwrap().drawing.join_needs_worker());
        assert!(
            cue.ends_with(&format!(
                "The typed end joins Point {point}, at (-40, -30) and ends the line"
            )),
            "{cue}"
        );
        return_in_field(&mut cx, &mut app, "30 0");
        assert!(!app.input_is_held());
        let words = status(&cx, &app);
        assert!(words.contains("Joined at (-40, -30)"), "{words}");
    }
}

fn here(cx: &mut Cx, app: &mut App, want: &str) {
    let d = &mut app.s.editor.as_mut().unwrap().drawing;
    d.hover(*d.corners.last().unwrap());
    let effect = d.close();
    closework::WINDOW_COMMITS.set(0);
    app.drawing_effect(cx, effect);
    assert_eq!(closework::WINDOW_COMMITS.get(), 1);
    assert!(!app.input_is_held());
    assert_eq!(status(cx, app), want);
}

#[test]
fn thirty_sides_without_a_square_close() {
    let (mut cx, mut app, _) = open();
    let d = &mut app.s.editor.as_mut().unwrap().drawing;
    step(d, Step::P([-70., -30.]));
    for i in 0..29 {
        assert_eq!(
            step(d, Step::TypedAngle(10., 12. * i as f64)),
            Effect::Preview
        );
    }
    here(
        &mut cx,
        &mut app,
        "Outline added: 2 horizontal, 29 length dimension, 27 angle dimension",
    );
}

#[test]
fn rectangle_among_forty_lines() {
    let (mut cx, mut app, id) = open();
    for i in 0..40 {
        let y = 100. + 3. * i as f64;
        app.s
            .doc
            .sketch_add_curve(
                id,
                LooseCurve::Line {
                    a: At([100., y]),
                    b: At([120., y]),
                },
            )
            .unwrap();
    }
    let d = &mut app.s.editor.as_mut().unwrap().drawing;
    step(d, Step::P([-70., -30.]));
    for t in ["30 0", "40 90", "30 180"] {
        assert_eq!(d.typed(t), Effect::Preview);
    }
    here(&mut cx,&mut app,"Outline added: 2 horizontal, 2 vertical, 2 length dimension. The length of Line 43, 30 mm, follows from the close and was not added");
}

#[test]
fn a_fixed_edge_does_not_connect_eight_other_rectangles() {
    use solid_engine::Engine;
    let (mut cx, mut app, id) = open();
    rectangles(&mut app.s.doc, id, 8);
    let stock = app.s.doc.add(solid_model::ShapeKind::Box);
    let mesh = MeshEngine::new()
        .build(&app.s.doc.tagged_solid_of(stock).unwrap())
        .unwrap();
    let face = mesh
        .face_info
        .iter()
        .position(|f| f.normal == Some([0., 1., 0.]))
        .unwrap();
    let (fname, grid, plane) = mesh.sketch_support(face).unwrap();
    let frame = mesh.resolve_sketch_plane(&fname, &grid, plane).unwrap();
    app.s
        .doc
        .attach_sketch(
            id,
            stock,
            fname.clone(),
            grid,
            plane,
            (frame.position, frame.rotation),
        )
        .unwrap();
    let support = crate::part_sketch::Support::on_face(&mesh, &fname, frame).unwrap();
    let [a, b] = support
        .edges
        .iter()
        .filter_map(|e| e.curve?.ends())
        .next()
        .unwrap();
    let snap = support
        .snap([(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.], 0.1)
        .unwrap();
    let d = &mut app.s.editor.as_mut().unwrap().drawing;
    assert_eq!(
        d.place_on_part(snap, 0.1, Placement::default()),
        Effect::Preview
    );
    for t in ["30 0", "40 90", "30 180"] {
        assert_eq!(d.typed(t), Effect::Preview);
    }
    here(&mut cx,&mut app,"Outline added: 2 horizontal, 2 vertical, 1 coincident, 2 length dimension. The length of Line 36, 30 mm, follows from the close and was not added. Snapped to the part");
}

#[test]
fn a_declined_trade_on_eight_equal_circles() {
    let (mut cx, mut app, _, _) = background(Case::Boundary(14));
    let doc = &mut app.s.doc;
    let id = 1;
    let cs: Vec<u32> = (0..8)
        .map(|i| {
            doc.sketch_add_curve(
                id,
                LooseCurve::Circle {
                    center: At([-200. + 8. * i as f64, 150.]),
                    radius: 4.,
                },
            )
            .unwrap()
        })
        .collect();
    for &k in &cs[1..] {
        doc.sketch_constrain(id, Constraint::Equal(cs[0], k))
            .unwrap();
    }
    let h = 3. / 2_f64.sqrt();
    let d = &mut app.s.editor.as_mut().unwrap().drawing;
    step(
        d,
        Step::Tied([-200. + h, 150. + h], SketchTie::Curve(cs[0])),
    );
    for t in ["30 0", "40 90", "30 180"] {
        assert_eq!(d.typed(t), Effect::Preview);
    }
    d.hover(*d.corners.last().unwrap());
    let effect = d.close();
    app.drawing_effect(&mut cx, effect);
    assert!(app.input_is_held());
    settle(&mut cx, &mut app);
    assert!(status(&cx, &app).ends_with("was not squared"));
}
