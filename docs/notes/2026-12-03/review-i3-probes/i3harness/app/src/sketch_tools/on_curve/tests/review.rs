//! Review I's findings on ties (N-095): each starts from the reviewer's probe and is kept.
use super::*;
use solid_model::{DrawRelation, LooseCurve, SketchPoint::At};

fn drag(cx: &mut Cx, app: &mut App, index: usize, to: P2) {
    app.s.editor.as_mut().unwrap().drawing.choose(crate::SketchTool::Pick);
    viewport(cx, app, ViewportAction::SketchDragBegin { index });
    viewport(cx, app, ViewportAction::SketchDrag { point: to, snap: Snap::Grid, reach: REACH });
    viewport(cx, app, ViewportAction::SketchDragEnd);
}

fn new_sketch() -> (Cx, App, ItemId) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    press(&mut cx, &mut app, ids!(sketch_front));
    let id = sketch_id(&app);
    (cx, app, id)
}

/// Finding 2: a fixed point dragged over a free centreline and let go changes nothing; and the
/// review's test 2, a drop accepted reports the freedom the sketch has after the tie (finding 10).
#[test]
fn a_refused_drag_changes_nothing_and_an_accepted_one_says_the_count_after_its_tie() {
    let (mut cx, mut app, id) = new_sketch();
    let point = app.s.doc.sketch_add_point(id, [10., 4.], &[DrawRelation::Fix(0)]).unwrap();
    app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([2., 14.]), b: At([18., 14.]) }).unwrap();
    let before = app.s.doc.sketch_geometry(id).unwrap();
    let revision = app.s.doc.revision();
    drag(&mut cx, &mut app, 0, [10., 14.]);
    assert_eq!(app.s.doc.sketch_geometry(id).unwrap(), before, "the line under the pointer stays");
    assert_eq!(app.s.doc.revision(), revision);
    assert!(ties_of(&app, id, point).is_empty());
    assert!(status(&cx, &app).starts_with("Point 1 is fully constrained"), "{}", status(&cx, &app));

    // A free point dropped on a fixed line is tied, and the status counts what is left: one.
    let (mut cx, mut app, id) = new_sketch();
    let point = app.s.doc.sketch_add_point(id, [10., 4.], &[]).unwrap();
    let line = app.s.doc.sketch_add_curve_with(id, LooseCurve::Line { a: At([2., 14.]), b: At([18., 14.]) },
        &[DrawRelation::Fix(0), DrawRelation::Fix(1)]).unwrap();
    drag(&mut cx, &mut app, 0, [10., 14.]);
    assert_eq!(ties_of(&app, id, point), [line]);
    assert_eq!(app.s.doc.sketch_state(id).unwrap().freedom, 1);
    let said = status(&cx, &app);
    assert!(said.contains("on the centreline Line 1") && said.contains("1 degree of freedom left"), "{said}");
    // One Undo takes the move and the tie.
    app.command(&mut cx, crate::Command::Undo);
    assert!(ties_of(&app, id, point).is_empty());
    assert_eq!(point_at(&app, id, [10., 4.]), point);
}

/// A drag refused for another reason: the point is held off the line by a dimension, so it
/// does not reach the line, and it is not tied there.
#[test]
fn a_drag_that_cannot_reach_the_curve_is_not_tied_to_it() {
    let (mut cx, mut app, id) = new_sketch();
    let point = app.s.doc.sketch_add_point(id, [10., 4.], &[]).unwrap();
    let line = app.s.doc.sketch_add_curve_with(id, LooseCurve::Line { a: At([2., 14.]), b: At([18., 14.]) },
        &[DrawRelation::Fix(0), DrawRelation::Fix(1)]).unwrap();
    app.s.doc.sketch_constrain(id, Constraint::DistanceToLine(point, line, 10.)).unwrap();
    let before = app.s.doc.sketch_geometry(id).unwrap();
    drag(&mut cx, &mut app, 0, [10., 14.]);
    assert!(ties_of(&app, id, point).is_empty(), "{}", status(&cx, &app));
    let after = app.s.doc.sketch_geometry(id).unwrap();
    let at = after.points.iter().find(|(k, _)| *k == point).unwrap().1;
    assert!((at[1] - 4.).abs() < 1e-6, "{at:?}");
    assert_eq!(after.constraints, before.constraints);
}

/// Finding 3: the status promises "on Arc 1" and the file holds the relation; the point
/// cannot be dragged off the arc. A circle the same.
#[test]
fn a_point_promised_on_an_arc_is_tied_to_it_and_stays_on_it() {
    for circle in [false, true] {
        let (mut cx, mut app, id) = new_sketch();
        let curve = if circle {
            app.s.doc.sketch_add_curve(id, LooseCurve::Circle { center: At([10., 10.]), radius: 5. }).unwrap()
        } else {
            app.s.doc.sketch_add_curve(id, LooseCurve::Arc { center: At([10., 10.]), start: At([15., 10.]), end: At([10., 15.]), clockwise: false }).unwrap()
        };
        press(&mut cx, &mut app, ids!(sketch_point));
        let said = hover(&mut cx, &mut app, [13., 14.]);
        assert!(said.contains(if circle { "on the construction Circle" } else { "on the construction Arc" }), "{said}");
        click(&mut cx, &mut app, [13., 14.]);
        let p = point_at(&app, id, [13., 14.]);
        assert_eq!(ties_of(&app, id, p), [curve], "{}", status(&cx, &app));
        app.s.doc.sketch_move_point(id, p, [19., 19.]).unwrap();
        let g = app.s.doc.sketch_geometry(id).unwrap();
        let c = g.curves.iter().find(|(k, _)| *k == curve).unwrap().1;
        let at = g.points.iter().find(|(k, _)| *k == p).unwrap().1;
        let point = |id| g.points.iter().find(|(k, _)| *k == id).unwrap().1;
        let centre = point(c.center().unwrap());
        let radius = match c {
            solid_engine::Curve::Circle { radius, .. } => radius,
            solid_engine::Curve::Arc { start, .. } => (point(start)[0] - centre[0]).hypot(point(start)[1] - centre[1]),
            _ => unreachable!(),
        };
        assert!(((at[0] - centre[0]).hypot(at[1] - centre[1]) - radius).abs() < 1e-6, "{at:?} off {c:?}");
    }
}

/// Finding 4 and the review's test 3: a chain's corner clicked at an off-grid crossing.
#[test]
fn a_chain_corner_at_an_off_grid_crossing_is_tied_to_both_lines() {
    let (mut cx, mut app, id) = new_sketch();
    let a = app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([2., 10.3]), b: At([20., 10.3]) }).unwrap();
    let b = app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([8.3, 2.]), b: At([8.3, 20.]) }).unwrap();
    press(&mut cx, &mut app, ids!(sketch_line));
    click(&mut cx, &mut app, [4., 6.]);
    viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: [8., 10.], raw: [8.3, 10.3], reach: 1., snap: Snap::Grid, additive: false, double: false });
    press(&mut cx, &mut app, ids!(finish_sketch));
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let (p, at) = g.points.iter().min_by(|(_, x), (_, y)| (x[0] - 8.3).hypot(x[1] - 10.3).total_cmp(&(y[0] - 8.3).hypot(y[1] - 10.3))).unwrap();
    assert!((at[0] - 8.3).hypot(at[1] - 10.3) < 1e-9, "{at:?}");
    let mut tied = ties_of(&app, id, *p);
    tied.sort();
    assert_eq!(tied, [a, b]);
}

/// Finding 5 and the review's test 3: disjoint parallel supports stay apart far from the origin.
#[test]
fn parallel_supports_far_from_the_origin_are_not_pulled_together() {
    for x in [10., 1_000_000.] {
        let (mut cx, mut app, id) = new_sketch();
        for y in [10., 10.0008] {
            app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([x - 8., y]), b: At([x + 8., y]) }).unwrap();
        }
        press(&mut cx, &mut app, ids!(sketch_point));
        viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: [x, 10.], raw: [x, 10.], reach: 1., snap: Snap::Grid, additive: false, double: false });
        let p = crate::features::sketch(&app.s.doc, id).unwrap().free_points()[0].0;
        assert_eq!(ties_of(&app, id, p), [1], "at x = {x}");
        let g = app.s.doc.sketch_geometry(id).unwrap();
        assert!(g.points.iter().filter(|(k, _)| *k != p).all(|(_, at)| at[1] == 10. || at[1] == 10.0008), "{:?}", g.points);
    }
}

/// Finding 13: at the history's limit Undo does not claim the sketch is as it was opened.
#[test]
fn undo_at_the_history_limit_says_so() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.command(&mut cx, crate::Command::Sketch(crate::features::SketchCommand::New(solid_engine::Plane::Xy)));
    let id = app.s.editor.as_ref().unwrap().id;
    let p = app.s.doc.sketch_add_point(id, [1., 3.], &[]).unwrap();
    for i in 0..200 { app.s.doc.sketch_move_point(id, p, [2. + i as f64, 3.]).unwrap(); }
    for _ in 0..200 { app.command(&mut cx, crate::Command::Undo); }
    assert!(app.s.editor.is_some());
    assert!(app.s.doc.sketch_geometry(id).unwrap().points.iter().any(|(k, _)| *k == p));
    app.command(&mut cx, crate::Command::Undo);
    let said = status(&cx, &app);
    assert!(!said.contains("as it was opened"), "{said}");
    assert!(said.contains("history's limit") && said.contains("can no longer be undone"), "{said}");
}

/// 500 lines, each 10 mm long at y = 2, 4, ... 1000: a large sketch, read from a file.
fn five_hundred_lines() -> solid_model::Document {
    use std::fmt::Write as _;
    let (mut points, mut curves) = (String::new(), String::new());
    for i in 1..=500 {
        let d = if i == 1 { "" } else { "," };
        let y = 2 * i;
        write!(points, r#"{d}{{"id":{},"at":[0,{y}]}},{{"id":{},"at":[10,{y}]}}"#, 2 * i - 1, 2 * i).unwrap();
        write!(curves, r#"{d}{{"id":{i},"number":{i},"type":"line","a":{},"b":{}}}"#, 2 * i - 1, 2 * i).unwrap();
    }
    solid_model::Document::from_json(&format!(r#"{{"format":"solid-document","version":31,"units":"mm","next_id":2,
        "items":[{{"id":1,"name":"Sketch 1","position":[0,0,0],"rotation":[0,0,0],"color":[138,160,186],"visible":true,
        "sketch":{{"plane":"xy","points":[{points}],"curves":[{curves}],"constraints":[],"outlines":[],"next_ids":[1001,501,1]}}}}]}}"#)).unwrap()
}

/// Ruling 7 of N-095: a point placed in a large sketch is tied by the document and solved on the
/// sketch worker, as a dimension edit is. Measured in counts and CPU time of the window's thread,
/// with the drawing solved on that thread (as before) and on the worker.
#[test]
fn a_point_placed_in_a_large_sketch_is_solved_on_the_sketch_worker() {
    use makepad_widgets::makepad_draw::makepad_platform::makepad_hal::clock::thread_cpu_ns;
    let mut measured = Vec::new();
    for here in [true, false] {
        crate::dimension_edit::DRAW_HERE.set(here);
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.s.doc = five_hundred_lines();
        app.s.selection = vec![1];
        assert!(app.command(&mut cx, crate::Command::Sketch(crate::features::SketchCommand::Edit)));
        press(&mut cx, &mut app, ids!(sketch_point));
        let revision = app.s.doc.revision();
        let start = thread_cpu_ns();
        viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: [5., 500.], raw: [5.2, 500.2], reach: 1., snap: Snap::Grid, additive: false, double: false });
        let mut window = thread_cpu_ns() - start;
        // Edits solved on the window's thread while the click was handled.
        let here_edits = usize::from(app.s.doc.revision() != revision);
        let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.dimension_edit.is_some() {
            let start = thread_cpu_ns();
            app.finish_dimension_edit(&mut cx);
            if app.dimension_edit.is_none() { window += thread_cpu_ns() - start; }
            assert!(std::time::Instant::now() < deadline, "waiting for the sketch worker's answer");
            std::thread::yield_now();
        }
        let p = crate::features::sketch(&app.s.doc, 1).unwrap().free_points()[0].0;
        assert_eq!(ties_of(&app, 1, p), [250], "{}", status(&cx, &app));
        assert!(status(&cx, &app).starts_with("Point added: 1 coincident"), "{}", status(&cx, &app));
        // One Undo takes the point and its tie.
        app.command(&mut cx, crate::Command::Undo);
        assert!(crate::features::sketch(&app.s.doc, 1).unwrap().free_points().is_empty());
        measured.push((here_edits, window));
    }
    crate::dimension_edit::DRAW_HERE.set(false);
    let [(before_edits, before), (after_edits, after)] = measured[..] else { unreachable!() };
    eprintln!("500 lines, a Point on Line 250: on the window's thread {before_edits} edit, {} us of CPU; \
        with the worker {after_edits} edits, {} us", before / 1000, after / 1000);
    assert_eq!((before_edits, after_edits), (1, 0));
    assert!(after < before, "{after} ns against {before} ns");
}
