// PRIVATE PROBE (triage 10, case 3). Not to be committed.
use super::*;
use crate::dimensions::{Command as Relation, Pick};
use solid_viewport::{Snap, ViewportAction};

fn status(cx: &Cx, app: &App) -> String { app.ui.label(cx, ids!(status)).text() }
fn click(cx: &mut Cx, app: &mut App, at: [f64; 2]) {
    let view = app.ui.solid_viewport(cx, ids!(viewport));
    let action = ViewportAction::SketchClick { point: at, raw: at, reach: 0.5, snap: Snap::Free, additive: false, double: false };
    let actions = cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), action));
    app.handle_actions(cx, &actions);
}
fn rows(app: &App, id: ItemId) -> Vec<String> {
    let solid_model::Kind::Sketch(sk) = &app.s.doc.item(id).unwrap().kind else { panic!() };
    sk.constraints.iter().filter_map(|&(cid, _)| app.s.doc.sketch_constraint_name(id, cid)).collect()
}

#[test]
fn triage10_tangent_tool() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let id = app.s.editor.as_ref().unwrap().id;
    let o1 = app.s.doc.sketch_add(id, solid_engine::Outline::Circle { center: [40., 0.], radius: 5. }).unwrap();
    let o2 = app.s.doc.sketch_add(id, solid_engine::Outline::Circle { center: [70., 0.], radius: 5. }).unwrap();
    let curve_of = |app: &App, o| { let solid_model::Kind::Sketch(sk) = &app.s.doc.item(id).unwrap().kind else { panic!() }; sk.outlines.iter().find(|(i, _)| *i == o).unwrap().1[0] };
    let (c1, c2) = (curve_of(&app, o1), curve_of(&app, o2));
    let l = app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([40., 5.]), b: At([70., 5.]) }).unwrap();
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let Some((_, solid_engine::Curve::Line { a, b, .. })) = g.curves.iter().find(|(i, _)| *i == l).cloned() else { panic!() };
    app.s.doc.sketch_constrain(id, solid_engine::Constraint::PointOn(a, c1)).unwrap();
    app.s.doc.sketch_constrain(id, solid_engine::Constraint::PointOn(b, c2)).unwrap();
    app.refresh_panels(&mut cx);
    println!("TOOL curves: line {l}, circle 1 {c1}, circle 2 {c2}; rows {:?}; freedoms {:?}", rows(&app, id), app.s.doc.sketch_state(id).map(|s| s.freedom));
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Constrain(Relation::Tangent))));
    println!("TOOL armed: {:?}", status(&cx, &app));
    let picks = |app: &App| app.s.editor.as_ref().map(|e| e.picked.clone());
    let steps: [(&str, [f64; 2]); 5] = [("the line", [55., 5.]), ("circle 1", [35., 0.]), ("the line again", [55., 5.]), ("circle 2", [75., 0.]), ("circle 1", [35., 0.])];
    for (what, at) in steps {
        click(&mut cx, &mut app, at);
        println!("TOOL click {what} at {at:?}: status {:?}; picks {:?}; rows {:?}; freedoms {:?}", status(&cx, &app), picks(&app), rows(&app, id), app.s.doc.sketch_state(id).map(|s| s.freedom));
    }
    let _ = Pick::Curve(0);
}
