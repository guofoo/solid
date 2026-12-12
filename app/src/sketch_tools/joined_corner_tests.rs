//! N-227. The join measures the actual span. Even so, an inferred tangent
//! can move an earlier corner, either before sizing or only with a size.
use super::*;

#[derive(Debug, Clone, Copy)]
enum Slide { Across, Along, Fixed }

/// Two loose points or the ends of a path the joined side will close.
fn ends(doc: &mut Document, id: ItemId, a: P2, b: P2, path: &[Segment]) -> (u32, u32) {
    let (start, end) = if path.is_empty() {
        (doc.sketch_add_point(id, a, &[]).unwrap(), doc.sketch_add_point(id, b, &[]).unwrap())
    } else {
        doc.sketch_add_path(id, a, path, &[]).unwrap();
        let g = doc.sketch_geometry(id).unwrap();
        (g.curves[0].1.ends().unwrap().0, g.curves.last().unwrap().1.ends().unwrap().1)
    };
    doc.sketch_constrain(id, Constraint::Fix(start)).unwrap();
    (start, end)
}

fn extrude(mut doc: Document, id: ItemId, hand: f64) {
    let feature = doc.extrude(id, 10.).unwrap();
    let body = MeshEngine::new().build_within(&doc.tagged_solid_of(feature).unwrap(), crate::worker_failures::GATE_WAIT).unwrap();
    eprintln!("volume {} hand {hand}", body.volume);
    assert!(body.exact && (body.volume - hand).abs() < 0.0005, "{}", body.volume);
}

fn slide_cell(closed: bool, span: f64, gap: f64, slide: Slide) {
    let (mut cx, mut app, id) = open();
    let doc = &mut app.s.doc;
    let start = [10., 10.];
    let end = [10. + span, 10.];
    let path = [Segment::Line { to: [10. + span / 2., 10. + span / 2.] }, Segment::Line { to: end }];
    let (a, b) = ends(doc, id, start, end, if closed { &path } else { &[] });
    let (hold, words) = match slide {
        Slide::Across => {
            let p = doc.sketch_add_point(id, [end[0], -15.], &[]).unwrap();
            doc.sketch_constrain(id, Constraint::Fix(p)).unwrap();
            (Constraint::VerticalPoints(b, p), "The length follows from the join and was not added")
        }
        Slide::Along => (Constraint::HorizontalPoints(a, b), "The horizontal direction follows from the join and was not added"),
        Slide::Fixed => (Constraint::Fix(b), "The length and horizontal direction follow from the join and were not added"),
    };
    doc.sketch_constrain(id, hold).unwrap();
    let before = doc.sketch_geometry(id).unwrap();
    click(&mut cx, &mut app, start);
    enter(&mut cx, &mut app, &format!("{} 0", span + gap), false);
    let receipt = status(&cx, &app);
    assert!(receipt.starts_with("Joined at") && receipt.ends_with(words), "{slide:?} {span} {gap} {receipt}");
    let doc = saved(&app);
    let g = doc.sketch_geometry(id).unwrap();
    assert_eq!(before.points, g.points);
    let (line, curve) = g.curves[before.curves.len()];
    assert!(matches!(curve.ends(), Some(pair) if pair == (a, b) || pair == (b, a)));
    let sizes: Vec<_> = g.constraints.iter().skip(before.constraints.len()).map(|&(_, c)| c).collect();
    match slide {
        Slide::Across => assert_eq!(sizes, [Constraint::Horizontal(line)]),
        Slide::Along => assert_eq!(sizes, [Constraint::Length(line, span)]),
        Slide::Fixed => assert!(sizes.is_empty()),
    }
    if closed { extrude(doc, id, span * (span / 2.) / 2. * 10.); }
}

#[test]
fn joined_span() {
    for closed in [false, true] {
        for span in [3., 30., 300.] {
            for gap in [-0.00049, 0.00049] {
                for slide in [Slide::Across, Slide::Along, Slide::Fixed] {
                    slide_cell(closed, span, gap, slide);
                }
            }
        }
    }
}

/// A 12 by 4 rise on a circle of radius 20 centred at (30,10).
/// Move its middle click out radially by bump. The tangent to the
/// horizontal run then pulls the arc end back towards the start.
fn tangent(closed: bool, bump: f64) -> (Cx, App, ItemId, P2) {
    let (mut cx, mut app, id) = open();
    let start = [18., 26.];
    let end = [60., 26.];
    let path = [Segment::Line { to: end }];
    let (_, b) = ends(&mut app.s.doc, id, start, end, if closed { &path } else { &[] });
    app.s.doc.sketch_constrain(id, Constraint::Fix(b)).unwrap();
    let d = (20. + bump) / 10f64.sqrt();
    let through = [30. - d, 10. + 3. * d];
    let top = [30., 30.];
    click(&mut cx, &mut app, start);
    app.command(&mut cx, Command::Sketch(SketchCommand::Arc));
    for p in [top, through, [60., 30.]] { click(&mut cx, &mut app, p); }
    enter(&mut cx, &mut app, "4.00049 270", false);
    (cx, app, id, solid_engine::arc_center(start, through, top).unwrap().0)
}

#[test]
fn tangent_refuses_join() {
    for closed in [false, true] {
        // Already 0.00065 mm away without the length. Keep the draft,
        // including the end where typed. Escape can keep it unjoined.
        let (mut cx, mut app, id, _) = tangent(closed, 0.00015);
        let receipt = status(&cx, &app);
        assert!(in_progress(&app) && !receipt.contains("Joined"), "{receipt}");
        assert_eq!(saved(&app).sketch_geometry(id).unwrap().points, [(1, [18., 26.]), (2, [60., 26.])]);
        finish(&mut cx, &mut app);
        let g = saved(&app).sketch_geometry(id).unwrap();
        let (line, curve) = *g.curves.last().unwrap();
        let (_, b) = curve.ends().unwrap();
        assert_ne!(b, 2);
        assert!(near(crate::dimensions::lookup(&g.points, b).unwrap(), [60., 26. - 0.00049], 0.0005));
        assert!(g.constraints.iter().any(|&(_, c)| c == Constraint::Length(line, 4.00049)));
    }
}

#[test]
fn tangent_refuses_only_length() {
    for closed in [false, true] {
        // The joint moves the arc end by 0.000433 mm. A 4 mm
        // dimension takes a freedom but moves it by 0.000585 mm.
        let (cx, app, id, center) = tangent(closed, 0.0001);
        let receipt = status(&cx, &app);
        assert!(receipt.starts_with("Joined at (60, 26). Segment 4 mm at -90 degrees"), "{receipt}");
        assert!(receipt.ends_with("The length could not be held with the join and was not added"), "{receipt}");
        let doc = saved(&app);
        let g = doc.sketch_geometry(id).unwrap();
        let expected = [[18., 26.], [60., 26.], [30., 30.], [60., 30.], center];
        assert_eq!(g.points.len(), expected.len());
        for (&(_, p), at) in g.points.iter().zip(expected) {
            assert!((p[0] - at[0]).hypot(p[1] - at[1]) < 0.0005, "{p:?} vs {at:?}");
        }
        let (line, curve) = *g.curves.last().unwrap();
        assert!(matches!(curve.ends(), Some((2, 4) | (4, 2))));
        assert!(g.constraints.iter().any(|&(_, c)| c == Constraint::Vertical(line)));
        assert!(!g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Length(..))));
        if closed {
            // Rectangle plus circular segment. Use the solved tangent
            // point because the sub-micron move affects the volume.
            let [x, y] = g.points[2].1;
            let (w, h) = (x - 18., y - 26.);
            let radius = (w * w + h * h) / (2. * h);
            let sector = radius * radius * h.atan2(w);
            let triangle = w * (radius - h) / 2.;
            extrude(doc, id, ((60. - x) * h + sector - triangle) * 10.);
        }
    }
}
