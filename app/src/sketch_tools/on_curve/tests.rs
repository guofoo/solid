//! A point placed on a curve is tied to it (N-093; finding 1 of the seventh by-hand session).
use crate::features::Feature;
use crate::tests::widget_tree_without_a_window;
use crate::App;
use makepad_widgets::*;
use solid_engine::{Constraint, Engine, MeshEngine, P2};
use solid_model::{ItemId, Kind, SketchDatum};
use solid_viewport::{Snap, SolidViewportWidgetRefExt, ViewportAction};
use std::f64::consts::PI;

/// The pointer a little off the grid point, as a hand puts it; the reach is the snap's radius.
const OFF: P2 = [0.21, 0.27];
const REACH: f64 = 1.0;

fn press(cx: &mut Cx, app: &mut App, path: &[LiveId]) {
    let button = app.ui.button(cx, path);
    let actions = cx.capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
    app.handle_actions(cx, &actions);
}

fn viewport(cx: &mut Cx, app: &mut App, action: ViewportAction) {
    let view = app.ui.solid_viewport(cx, ids!(viewport));
    let actions = cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), action));
    app.handle_actions(cx, &actions);
}

fn status(cx: &Cx, app: &App) -> String {
    app.ui.label(cx, ids!(status)).text()
}

/// The pointer rests at the grid point `at`, and the status says what is under it.
fn hover(cx: &mut Cx, app: &mut App, at: P2) -> String {
    viewport(cx, app, ViewportAction::SketchHover { point: at, snap: Snap::Grid, reach: REACH });
    status(cx, app)
}

/// A click at the grid point `at`, through the window's own path (the input queue).
fn click_with(cx: &mut Cx, app: &mut App, at: P2, snap: Snap) {
    let raw = [at[0] + OFF[0], at[1] + OFF[1]];
    viewport(cx, app, ViewportAction::SketchClick { point: at, raw, reach: REACH, snap, additive: false, double: false });
}

fn click(cx: &mut Cx, app: &mut App, at: P2) {
    click_with(cx, app, at, Snap::Grid)
}

fn sketch_id(app: &App) -> ItemId {
    app.s.editor.as_ref().unwrap().id
}

fn point_at(app: &App, id: ItemId, at: P2) -> u32 {
    let g = app.s.doc.sketch_geometry(id).unwrap();
    g.points.iter().find(|(_, p)| (p[0] - at[0]).abs() < 1e-9 && (p[1] - at[1]).abs() < 1e-9).unwrap().0
}

fn curve_through(app: &App, id: ItemId, a: P2, b: P2) -> u32 {
    let (pa, pb) = (point_at(app, id, a), point_at(app, id, b));
    let sk = crate::features::sketch(&app.s.doc, id).unwrap();
    sk.curves.iter().find(|(_, c)| matches!(c.ends(), Some((x, y)) if (x, y) == (pa, pb) || (y, x) == (pa, pb))).unwrap().0
}

fn revolve_volume(app: &App, revolve: ItemId) -> f64 {
    MeshEngine::new().build(&app.s.doc.solid_of(revolve).unwrap()).unwrap().volume
}

/// Revolve the open sketch about its centreline (or the axis asked for) and return the feature.
fn revolve(app: &mut App, axis: Option<solid_model::RevolveAxis>) -> ItemId {
    app.s.finish_sketch();
    let sketch = app.s.doc.items().iter().find(|i| matches!(i.kind, Kind::Sketch(_))).unwrap().id;
    app.s.selection = vec![sketch];
    let first = app.s.make_feature(Feature::Revolve);
    if let Some(axis) = axis {
        assert_eq!(app.s.choose_revolve_axis(axis), "Building revolve", "{first}");
    }
    let job = app.s.revolve_job().unwrap();
    let reply = job.build(&mut MeshEngine::new(), &|| false);
    app.s.finish_revolve(reply).unwrap();
    app.s.selection[0]
}

/// The designer's steps with the profile's bottom corners `a` and `b` on the centreline
/// `axis` and its top corners `c` and `d`; the diameter from `d` to the centreline goes from
/// `from` to `to`, and the volumes are those of solid cylinders of length |ab|.
#[allow(clippy::too_many_arguments)]
fn shaft(centreline: Option<[P2; 2]>, centreline_after: bool, corners: [P2; 4], from: f64, to: f64) -> (App, ItemId, ItemId, String) {
    shaft_with(centreline, centreline_after, corners, from, to, false)
}

/// `square`: the slanted profile is made a rectangle by Perpendicular and Parallel, as a
/// designer does where Horizontal and Vertical do not apply.
fn shaft_with(centreline: Option<[P2; 2]>, centreline_after: bool, corners: [P2; 4], from: f64, to: f64, square: bool) -> (App, ItemId, ItemId, String) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    press(&mut cx, &mut app, ids!(sketch_front));
    let id = sketch_id(&app);
    let draw_centreline = |cx: &mut Cx, app: &mut App| {
        if let Some([p, q]) = centreline {
            press(cx, app, ids!(sketch_centreline));
            click(cx, app, p);
            click(cx, app, q);
        }
    };
    if !centreline_after { draw_centreline(&mut cx, &mut app); }
    press(&mut cx, &mut app, ids!(sketch_line));
    let [a, d, c, b] = corners;
    // Before the click the status names the curve the point will be tied to.
    let said = hover(&mut cx, &mut app, a);
    for p in [a, d, c, b, a] {
        click(&mut cx, &mut app, p);
    }
    let made = status(&cx, &app);
    assert_eq!(crate::features::sketch(&app.s.doc, id).unwrap().outlines.len(), 1, "{made}");
    if centreline_after {
        press(&mut cx, &mut app, ids!(sketch_centreline));
        // Through two of the profile's corners: points on points, tied as they always were.
        let sk = crate::features::sketch(&app.s.doc, id).unwrap();
        let index = |at: P2| sk.points.iter().filter(|(k, _)| !sk.is_datum_point(*k)).position(|(_, p)| *p == at).unwrap();
        let [p, q] = centreline.unwrap();
        let (i, j) = (index(p), index(q));
        click_with(&mut cx, &mut app, p, Snap::Point(i));
        click_with(&mut cx, &mut app, q, Snap::Point(j));
    }
    if square {
        let [left, top, right, bottom] = [(a, d), (d, c), (c, b), (b, a)].map(|(p, q)| curve_through(&app, id, p, q));
        for relation in [Constraint::Perpendicular(left, bottom), Constraint::Perpendicular(right, bottom), Constraint::Parallel(top, bottom)] {
            app.s.doc.sketch_constrain(id, relation).unwrap();
        }
    }
    // The dimension from the top line to the centreline, across the axis.
    let top = point_at(&app, id, d);
    let sk = crate::features::sketch(&app.s.doc, id).unwrap();
    let constraint = match centreline {
        Some([p, q]) => {
            let line = curve_through(&app, id, p, q);
            Constraint::DiameterToLine(top, line, from)
        }
        None => {
            let axis = sk.curves.iter().find(|(k, _)| sk.datum_axis(*k) == Some(SketchDatum::HorizontalAxis)).map(|(k, _)| *k);
            let axis = axis.unwrap_or_else(|| app.s.doc.sketch_datum(id, SketchDatum::HorizontalAxis).unwrap());
            Constraint::DistanceToLine(top, axis, from / 2.)
        }
    };
    let key = app.s.doc.sketch_constrain(id, constraint).unwrap();
    let length = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    let f = revolve(&mut app, centreline.is_none().then_some(solid_model::RevolveAxis::Horizontal));
    let before = revolve_volume(&app, f);
    let exact = PI * (from / 2.).powi(2) * length;
    assert!((before / exact - 1.).abs() < 0.003, "{before} for {exact}");
    // Edit Sketch, the diameter to `to`, Finish.
    let value = if centreline.is_some() { to } else { to / 2. };
    app.s.doc.sketch_set_dimension(id, key, value).unwrap();
    (app, id, f, format!("{said} | {made}"))
}

fn assert_solid(app: &App, f: ItemId, to: f64, length: f64, words: &str) {
    let after = revolve_volume(app, f);
    let exact = PI * (to / 2.).powi(2) * length;
    assert!((after / exact - 1.).abs() < 0.003, "a tube, not a shaft: {after} for {exact}; {words}");
}

#[test]
fn the_designers_shaft_stays_solid_when_its_diameter_grows() {
    // The by-hand session's sketch: 12,566.371 at 20, and 28,274.334 at 30 (not 25,132.741).
    let (app, id, f, words) = shaft(Some([[-40., 0.], [40., 0.]]), false,
        [[-20., 0.], [-20., 10.], [20., 10.], [20., 0.]], 20., 30.);
    assert!(words.starts_with("Line: click the corners. Return closes the outline. The point goes on the centreline Line 1; \
        hold Alt to place it free | Outline added: 1 horizontal, 2 vertical, 2 coincident"), "{words}");
    assert_solid(&app, f, 30., 40., &words);
    // The two corners are tied to the centreline by a relation each, and nothing redundant.
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let on: Vec<_> = g.constraints.iter().filter(|(_, c)| matches!(c, Constraint::PointOn(_, 1))).collect();
    assert_eq!(on.len(), 2, "{:?}", g.constraints);
    let state = app.s.doc.sketch_state(id).unwrap();
    assert!(state.redundant.is_empty(), "{:?}", state.redundant);
}

#[test]
fn the_shaft_stays_solid_off_the_origin_at_a_slant_drawn_first_and_on_the_sketchs_axis() {
    // A centreline away from the origin.
    let (app, _, f, words) = shaft(Some([[-40., 7.], [40., 7.]]), false,
        [[-20., 7.], [-20., 17.], [20., 17.], [20., 7.]], 20., 30.);
    assert_solid(&app, f, 30., 40., &words);
    // At a slant: along (4, 3) / 5, the profile's corners on whole millimetres.
    let (app, _, f, words) = shaft_with(Some([[-8., -6.], [40., 30.]]), false,
        [[8., 6.], [2., 14.], [26., 32.], [32., 24.]], 20., 30., true);
    assert_solid(&app, f, 30., 30., &words);
    // The profile first, and the centreline after it through two of its corners.
    let (app, _, f, words) = shaft(Some([[-20., 5.], [20., 5.]]), true,
        [[-20., 5.], [-20., 15.], [20., 15.], [20., 5.]], 20., 30.);
    assert_solid(&app, f, 30., 40., &words);
    // No centreline: the sketch's own Horizontal axis is the Revolve's axis.
    let (app, _, f, words) = shaft(None, false,
        [[-20., 0.], [-20., 10.], [20., 10.], [20., 0.]], 20., 30.);
    assert!(words.contains("The point goes on the Horizontal axis; hold Alt"), "{words}");
    assert_solid(&app, f, 30., 40., &words);
}

#[test]
fn an_older_sketch_opens_as_it_was_and_a_coincident_per_corner_ties_it_afterwards() {
    use solid_model::Document;
    // The by-hand session's file, saved before points were tied to the curves they were placed on.
    let json = include_str!("../../../../docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid");
    let mut doc = Document::from_json(json).unwrap();
    let (sketch, revolve) = (1, 2);
    let before = doc.sketch_geometry(sketch).unwrap();
    assert!(!before.constraints.iter().any(|(_, c)| matches!(c, Constraint::PointOn(..))), "nothing is added on opening");
    let reopened = Document::from_json(&doc.to_json()).unwrap();
    assert_eq!(reopened.sketch_geometry(sketch), Some(before.clone()));
    // A person adds it with Coincident, a corner and the centreline: one step. The other corner
    // then follows by the bottom line's Horizontal, and a second Coincident is refused in words.
    let revision = doc.revision();
    doc.sketch_constrain(sketch, Constraint::PointOn(3, 1)).unwrap();
    assert!(doc.revision() > revision);
    assert_eq!(doc.sketch_constrain(sketch, Constraint::PointOn(6, 1)).unwrap_err(), "The relation is redundant. The sketch already holds it.");
    let key = before.constraints.iter().find(|(_, c)| matches!(c, Constraint::DiameterToLine(..))).unwrap().0;
    doc.sketch_set_dimension(sketch, key, 30.).unwrap();
    let volume = MeshEngine::new().build(&doc.solid_of(revolve).unwrap()).unwrap().volume;
    let exact = PI * 15f64.powi(2) * 40.;
    assert!((volume / exact - 1.).abs() < 0.003, "{volume} for {exact}");
}

fn ties_of(app: &App, id: ItemId, point: u32) -> Vec<u32> {
    let g = app.s.doc.sketch_geometry(id).unwrap();
    g.constraints.iter().filter_map(|(_, c)| match *c { Constraint::PointOn(p, curve) if p == point => Some(curve), _ => None }).collect()
}

/// The neighbours of a tied point: on a line's end, its middle, where two lines cross, on a
/// construction circle, a chain's second click on a line; then patterns of a tied point, its
/// line deleted, and the file saved and opened.
#[test]
fn the_neighbours_of_a_point_placed_on_a_curve() {
    use solid_model::{Document, SketchPatternLayout, SketchPatternMember, SketchRowDirection};
    let (mut cx, mut app) = widget_tree_without_a_window();
    press(&mut cx, &mut app, ids!(sketch_front));
    let id = sketch_id(&app);
    // Two lines that cross at (10, 10), a construction circle round (40, 30).
    press(&mut cx, &mut app, ids!(sketch_centreline));
    for p in [[0., 0.], [20., 20.], [0., 20.], [20., 0.]] { click(&mut cx, &mut app, p); }
    app.s.doc.sketch_add_curve(id, solid_model::LooseCurve::Circle { center: solid_model::SketchPoint::At([40., 30.]), radius: 5. }).unwrap();
    let (first, second) = (curve_through(&app, id, [0., 0.], [20., 20.]), curve_through(&app, id, [0., 20.], [20., 0.]));
    let circle = crate::features::sketch(&app.s.doc, id).unwrap().curves.iter().find(|(_, c)| matches!(c, solid_engine::Curve::Circle { .. })).unwrap().0;
    press(&mut cx, &mut app, ids!(sketch_point));
    // Where two lines cross: tied to both. The status names both before the click.
    let said = hover(&mut cx, &mut app, [10., 10.]);
    assert!(said.contains("The point goes on the centreline Line 1 and the centreline Line 2"), "{said}");
    click(&mut cx, &mut app, [10., 10.]);
    let crossing = point_at(&app, id, [10., 10.]);
    let mut tied = ties_of(&app, id, crossing);
    tied.sort();
    assert_eq!(tied, [first, second]);
    // On the middle of a line: a point on the line, not a Midpoint (the snap does not show a
    // middle, so the click says nothing about it).
    click(&mut cx, &mut app, [5., 5.]);
    assert_eq!(ties_of(&app, id, point_at(&app, id, [5., 5.])), [first]);
    // On a construction circle: tied to it, the pointer a little off the rim.
    assert!(hover(&mut cx, &mut app, [45., 30.]).contains("on the construction Circle"));
    click(&mut cx, &mut app, [45., 30.]);
    let on_rim = point_at(&app, id, [45., 30.]);
    assert_eq!(ties_of(&app, id, on_rim), [circle]);
    // Away from every curve: nothing.
    click(&mut cx, &mut app, [60., 60.]);
    assert!(ties_of(&app, id, point_at(&app, id, [60., 60.])).is_empty());
    // On a line's end: a point on a point, as before (the coincident of v0.5), no tie to the line.
    let end = crate::features::sketch(&app.s.doc, id).unwrap();
    let index = end.points.iter().filter(|(k, _)| !end.is_datum_point(*k)).position(|(_, p)| *p == [20., 20.]).unwrap();
    press(&mut cx, &mut app, ids!(sketch_line));
    click_with(&mut cx, &mut app, [20., 20.], Snap::Point(index));
    // A chain whose second click lands on a line: its end is tied to it.
    click(&mut cx, &mut app, [15., 5.]);
    assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
    let chain_end = point_at(&app, id, [15., 5.]);
    assert_eq!(ties_of(&app, id, chain_end), [second], "{}", status(&cx, &app));
    // A Mirror, a Ring and a Row of a tied point each make their copies.
    let saved = app.s.doc.to_json();
    let pivot = point_at(&app, id, [20., 20.]);
    let doc = &mut app.s.doc;
    let copies = doc.sketch_mirror_members(id, &[SketchPatternMember::Point(on_rim)], second).unwrap();
    assert_eq!(copies.len(), 1);
    doc.create_sketch_pattern_members(id, &[SketchPatternMember::Point(on_rim)], SketchPatternLayout::Ring { count: 4, pivot }).unwrap();
    doc.create_sketch_pattern_members(id, &[SketchPatternMember::Point(crossing)],
        SketchPatternLayout::Row { direction: SketchRowDirection::X, count: [3, 1], spacing: [7., 10.] }).unwrap();
    assert!(app.s.doc.sketch_state(id).is_some());
    // Saved and opened: the ties are kept.
    let reopened = Document::from_json(&saved).unwrap();
    assert_eq!(reopened.sketch_geometry(id).unwrap().constraints, Document::from_json(&saved).unwrap().sketch_geometry(id).unwrap().constraints);
    assert!(saved.contains("point_on"), "the file holds the relations");
    // The line deleted: its relations go with it, and one Undo brings both back.
    let mut doc = Document::from_json(&saved).unwrap();
    doc.sketch_remove_curve(id, first).unwrap();
    assert!(!doc.sketch_geometry(id).unwrap().constraints.iter().any(|(_, c)| matches!(c, Constraint::PointOn(_, l) if *l == first)));
    assert!(doc.undo());
    assert_eq!(doc.sketch_geometry(id), Document::from_json(&saved).unwrap().sketch_geometry(id));
}

#[test]
fn a_sketch_axis_takes_a_point_only_where_the_grid_puts_it_on_the_axis() {
    use super::{find, Tie};
    let mut doc = solid_model::Document::new();
    let id = doc.add_sketch(solid_engine::Plane::Xy);
    let sk = crate::features::sketch(&doc, id).unwrap().clone();
    let g = doc.sketch_geometry(id).unwrap();
    // A grid place one beside the axis stays where it is, untied, though the pointer is near.
    assert_eq!(find(&sk, &g, [-0.6, 12.2], [-1., 12.], 1.), None);
    // On the axis: tied to it, where the grid put it.
    let on = find(&sk, &g, [0.3, 12.2], [0., 12.], 1.).unwrap();
    assert_eq!((on.at, on.ties), ([0., 12.], [Some(Tie::Axis(SketchDatum::VerticalAxis)), None]));
}

#[test]
fn a_click_beside_a_curve_off_the_grid_lands_on_the_curve_where_the_grid_put_it_across() {
    use super::{find, Tie};
    let mut doc = solid_model::Document::new();
    let id = doc.add_sketch(solid_engine::Plane::Xy);
    let line = doc.sketch_add_curve(id, solid_model::LooseCurve::Line {
        a: solid_model::SketchPoint::At([0., 3.5]), b: solid_model::SketchPoint::At([10., 3.5]) }).unwrap();
    let sk = crate::features::sketch(&doc, id).unwrap().clone();
    let g = doc.sketch_geometry(id).unwrap();
    let on = find(&sk, &g, [4.2, 3.8], [4., 4.], 1.).unwrap();
    assert_eq!((on.at, on.ties), ([4., 3.5], [Some(Tie::Curve(line)), None]));
    // Out of reach: nothing.
    assert_eq!(find(&sk, &g, [4.2, 5.8], [4., 6.], 1.), None);
}
