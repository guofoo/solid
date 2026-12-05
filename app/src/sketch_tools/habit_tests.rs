//! Three sketch habits of the seventh by-hand session (finding 7, N-093): Undo that stays in an
//! open sketch, Fix pressed first, and Hole pressed in an open sketch. Each goes through the
//! window's own command path.
use crate::features::SketchCommand;
use crate::finish::Finish;
use crate::tests::widget_tree_without_a_window;
use crate::{App, Command, SketchTool};
use makepad_widgets::*;
use solid_engine::{Constraint, Engine, MeshEngine, Outline, Plane};
use solid_model::{ItemId, Kind, LooseCurve, ShapeKind, SketchPoint::At};
use solid_viewport::{Snap, SolidViewportWidgetRefExt, ViewportAction};

fn status(cx: &Cx, app: &App) -> String {
    app.ui.label(cx, ids!(status)).text()
}

fn click(cx: &mut Cx, app: &mut App, at: [f64; 2]) {
    let view = app.ui.solid_viewport(cx, ids!(viewport));
    let action = ViewportAction::SketchClick { point: at, raw: at, reach: 0.5, snap: Snap::Grid, additive: false, double: false };
    let actions = cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), action));
    app.handle_actions(cx, &actions);
}

fn points(app: &App, id: ItemId) -> usize {
    crate::features::sketch(&app.s.doc, id).unwrap().free_points().len()
}

/// A shaft revolved from a sketch with a centreline, and its sketch.
fn revolved(app: &mut App) -> (ItemId, ItemId) {
    let id = app.s.doc.add_sketch(Plane::Xy);
    app.s.doc.sketch_add(id, Outline::Rect { center: [0., 5.], size: [40., 10.] }).unwrap();
    app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([-40., 0.]), b: At([40., 0.]) }).unwrap();
    app.s.set_input_rows(vec![id]);
    app.s.make_feature(crate::features::Feature::Revolve);
    let job = app.s.revolve_job().unwrap();
    let reply = job.build(&mut MeshEngine::new(), &|| false);
    app.s.finish_revolve(reply).unwrap();
    (id, app.s.inputs().rows()[0])
}

#[test]
fn undo_in_a_sketch_opened_with_edit_sketch_takes_back_its_own_edits_and_stops() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (sketch, revolve) = revolved(&mut app);
    app.s.set_input_rows(vec![sketch]);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(SketchTool::Point))));
    click(&mut cx, &mut app, [30., 20.]);
    click(&mut cx, &mut app, [35., 20.]);
    assert_eq!(points(&app, sketch), 2);
    // One Undo per edit of this visit, and then the sketch is as it was opened.
    for left in [1, 0] {
        app.command(&mut cx, Command::Undo);
        assert_eq!(points(&app, sketch), left);
    }
    app.command(&mut cx, Command::Undo);
    assert_eq!(status(&cx, &app), "Sketch 1 is as it was opened. Finish Sketch before undoing earlier steps");
    assert!(app.s.doc.item(revolve).is_some(), "the Revolve made before the visit stays");
    assert!(app.s.editor.is_some(), "the sketch stays open");
    // Redo does the visit's edits again, and stops there too.
    for count in [1, 2] {
        app.command(&mut cx, Command::Redo);
        assert_eq!(points(&app, sketch), count);
    }
    app.command(&mut cx, Command::Redo);
    assert_eq!(status(&cx, &app), "Nothing to redo");
    // After Finish Sketch, Undo reaches the steps before the visit again: today one Undo per
    // edit of the visit (the visit is not one step).
    app.command(&mut cx, Command::Sketch(SketchCommand::Finish));
    assert!(app.s.editor.is_none());
    for _ in 0..3 { app.command(&mut cx, Command::Undo); }
    assert!(app.s.doc.item(revolve).is_none(), "{}", status(&cx, &app));
}

#[test]
fn undo_in_a_sketch_just_made_stops_at_the_empty_sketch() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::New(Plane::Xy))));
    let sketch = app.s.editor.as_ref().unwrap().id;
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(SketchTool::Point))));
    click(&mut cx, &mut app, [3., 4.]);
    app.command(&mut cx, Command::Undo);
    assert_eq!(points(&app, sketch), 0);
    app.command(&mut cx, Command::Undo);
    assert_eq!(status(&cx, &app), "Sketch 1 is as it was opened. Finish Sketch before undoing earlier steps");
    assert!(app.s.doc.item(sketch).is_some() && app.s.editor.is_some());
}

#[test]
fn fix_pressed_first_fixes_each_point_or_curve_clicked_and_stays() {
    use crate::dimensions::{Command as Relation, Pick};
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let id = app.s.editor.as_ref().unwrap().id;
    let point = app.s.doc.sketch_add_point(id, [8., 9.], &[]).unwrap();
    let line = app.s.doc.sketch_add_path(id, [-20., -10.], &[solid_engine::Segment::Line { to: [-5., -3.] }], &[]).unwrap()[0];
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Constrain(Relation::Fix))));
    assert_eq!(app.sketch_pick_prompt(), Some("Click a point or a curve to fix it where it is."));
    let pick = |cx: &mut Cx, app: &mut App, pick: Pick| {
        let extends = app.s.editor.as_ref().unwrap().extends_pick_set();
        let message = app.s.select_sketch(Some(pick), extends);
        app.complete_sketch_pick(cx, message, true);
    };
    let fixed = |app: &App| app.s.doc.sketch_geometry(id).unwrap().constraints.iter()
        .filter(|(_, c)| matches!(c, Constraint::Fix(_))).count();
    pick(&mut cx, &mut app, Pick::Point(point));
    assert_eq!(fixed(&app), 1);
    // The tool stays for the next: a line is fixed by its two ends.
    assert_eq!(app.sketch_pick_prompt(), Some("Click a point or a curve to fix it where it is."));
    pick(&mut cx, &mut app, Pick::Curve(line));
    assert_eq!(fixed(&app), 3, "{}", status(&cx, &app));
    // One Undo takes back one application.
    app.command(&mut cx, Command::Undo);
    assert_eq!(fixed(&app), 1);
}

#[test]
fn hole_pressed_in_an_open_sketch_finishes_it_and_drills_at_its_points() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
    app.s.accept_body(body, Ok(mesh));
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::New(Plane::Xz))));
    let sketch = app.s.editor.as_ref().unwrap().id;
    // Without a point the sketch says so and stays open.
    app.command(&mut cx, Command::Finish(Finish::Hole));
    assert_eq!(status(&cx, &app), "Sketch 1 has no point for a Hole. Place points with Point, then press Hole.");
    assert!(app.s.editor.is_some());
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(SketchTool::Point))));
    click(&mut cx, &mut app, [3., 4.]);
    app.command(&mut cx, Command::Finish(Finish::Hole));
    assert!(app.s.editor.is_none(), "{}", status(&cx, &app));
    let hole = app.s.inputs().rows()[0];
    assert!(matches!(app.s.doc.item(hole).unwrap().kind, Kind::Hole { .. }), "{}", status(&cx, &app));
    assert_eq!(app.s.doc.hole_sketch(hole), Some(sketch));
}
