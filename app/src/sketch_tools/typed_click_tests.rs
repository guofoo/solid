//! N-147, through the window's own paths: with a size in the field a click is its Return (the
//! typed segment, and the field emptied after), and the status's tail "The point goes on …" and
//! the marker are said and lit only where the next act ties its point there. Review AF's third
//! read, F3 and F1, by name; each F1 step has the same pointer with the field blank beside it.
use crate::tests::widget_tree_without_a_window;
use crate::{App, Command, SketchTool};
use crate::features::SketchCommand;
use makepad_widgets::*;
use solid_engine::{Constraint, Plane, P2};
use solid_model::ItemId;
use solid_viewport::{Snap, SolidViewportWidgetRefExt, ViewportAction};

/// The reviewer's 3.288 px/mm: 8 px of reach.
const AF: f64 = 8. / 3.288;

fn viewport(cx: &mut Cx, app: &mut App, action: ViewportAction) {
    let view = app.ui.solid_viewport(cx, ids!(viewport));
    let actions = cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), action));
    app.handle_actions(cx, &actions);
}

fn status(cx: &Cx, app: &App) -> String {
    app.ui.label(cx, ids!(status)).text()
}

fn hover(cx: &mut Cx, app: &mut App, at: P2) -> String {
    viewport(cx, app, ViewportAction::SketchHover { point: at, snap: Snap::Grid, reach: AF });
    status(cx, app)
}

/// A click where the pointer rests, as a hand makes it: the hover first.
fn click(cx: &mut Cx, app: &mut App, at: P2) {
    hover(cx, app, at);
    viewport(cx, app, ViewportAction::SketchClick { point: at, raw: at, reach: AF, snap: Snap::Grid, additive: false, double: false });
}

/// The Size field's text typed, as the field tells the window.
fn type_in(cx: &mut Cx, app: &mut App, text: &str) {
    let input = app.ui.text_input(cx, ids!(sketch_size));
    input.set_text(cx, text);
    let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), TextInputAction::Changed(text.into())));
    app.handle_actions(cx, &actions);
}

fn field(cx: &mut Cx, app: &App) -> String {
    app.ui.text_input(cx, ids!(sketch_size)).text()
}

fn line_tool(cx: &mut Cx, app: &mut App) {
    assert!(app.command(cx, Command::Sketch(SketchCommand::Tool(SketchTool::Line))));
}

fn open() -> (Cx, App, ItemId) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    line_tool(&mut cx, &mut app);
    let id = app.s.editor.as_ref().unwrap().id;
    (cx, app, id)
}

/// The far end of the line drawn last from the origin's corner: where it is, and whether
/// anything holds it besides its own line (a relation naming it, or a second curve ending there).
fn last_end(app: &App, id: ItemId) -> (P2, bool) {
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let start = g.points.iter().filter(|(_, p)| *p == [0., 0.]).map(|(k, _)| *k).collect::<Vec<_>>();
    let (curve, b) = g.curves.iter().filter_map(|(k, c)| match c {
        solid_engine::Curve::Line { .. } => c.ends().filter(|(a, _)| start.contains(a)).map(|(_, b)| (*k, b)),
        _ => None,
    }).last().unwrap();
    let at = g.points.iter().find(|(k, _)| *k == b).unwrap().1;
    let named = g.constraints.iter().any(|(_, c)| match *c {
        Constraint::Coincident(p, q) | Constraint::HorizontalPoints(p, q) | Constraint::VerticalPoints(p, q) => p == b || q == b,
        Constraint::PointOn(p, _) | Constraint::Fix(p) => p == b,
        _ => false,
    });
    let shared = g.curves.iter().any(|(k, c)| *k != curve && c.ends().is_some_and(|(p, q)| p == b || q == b));
    (at, named || shared)
}

fn near(p: P2, q: P2) -> bool {
    (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6
}

/// F3: "50" typed, then a click at (30, 2): the click makes what the cue said, the 50 mm
/// horizontal segment, the field is empty after, and the next cue is the pointer's click again.
#[test]
fn f3_a_click_with_50_typed_makes_the_50_and_empties_the_field() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., 0.]);
    hover(&mut cx, &mut app, [30., 2.]);
    type_in(&mut cx, &mut app, "50");
    assert_eq!(status(&cx, &app), "Segment 50 mm, horizontal, 1 corner");
    click(&mut cx, &mut app, [30., 2.]);
    assert_eq!(field(&mut cx, &app), "");
    // The next cue, before the pointer moves: a click where it is places nothing until the
    // pointer has left the place of the click (N-149, rule 2; it said "Segment 20.1 mm at
    // 174.289 degrees", and a slow second click made that segment).
    assert_eq!(status(&cx, &app), super::next::stay(2));
    assert_eq!(hover(&mut cx, &mut app, [80., 30.]), "Segment 42.426 mm at 45 degrees, 2 corners");
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    let (end, tied) = last_end(&app, id);
    assert!(near(end, [50., 0.]), "{end:?}");
    assert!(!tied);
    let g = app.s.doc.sketch_geometry(id).unwrap();
    assert_eq!(g.constraints.iter().filter(|(_, c)| matches!(c, Constraint::Horizontal(_))).count(), 1);
    assert_eq!(g.constraints.iter().filter(|(_, c)| matches!(c, Constraint::Length(_, l) if (*l - 50.).abs() < 1e-9)).count(), 1);
}

/// A text that cannot be read: neither act makes a segment; the click says why in the field's
/// own words, the field keeps the text, and emptying it gives the click back.
#[test]
fn a_click_with_text_that_cannot_be_read_makes_nothing_and_says_why() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., 0.]);
    hover(&mut cx, &mut app, [30., 2.]);
    type_in(&mut cx, &mut app, "abc");
    let why = ABC;
    assert_eq!(status(&cx, &app), why);
    click(&mut cx, &mut app, [30., 2.]);
    assert_eq!(status(&cx, &app), why);
    assert_eq!(field(&mut cx, &app), "abc");
    assert_eq!(app.s.editor.as_ref().unwrap().drawing.corners.len(), 1);
    type_in(&mut cx, &mut app, "");
    click(&mut cx, &mut app, [30., 2.]);
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    assert!(near(last_end(&app, id).0, [30., 2.]));
}

/// What one F1 step shows and makes: the status, whether the marker is lit, the made end and
/// whether it is tied.
struct Step {
    status: String,
    lit: bool,
    end: P2,
    tied: bool,
}

/// Line 1 from (30, 2) to (40, 10), kept as a path; then a line from the origin with the pointer
/// at `pointer` and `text` in the field, made by a click there.
fn f1_step(pointer: P2, text: &str) -> Step {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [30., 2.]);
    click(&mut cx, &mut app, [40., 10.]);
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    line_tool(&mut cx, &mut app);
    click(&mut cx, &mut app, [0., 0.]);
    hover(&mut cx, &mut app, pointer);
    type_in(&mut cx, &mut app, text);
    let status = status(&cx, &app);
    // The tail's place lit, and the view's cross lit on a point: both only where the act ties.
    let lit = app.next_point_on().is_some();
    let snaps = app.view_snap_points().unwrap();
    assert_eq!(snaps.contains(&[30., 2.]), text.is_empty(), "{snaps:?}");
    viewport(&mut cx, &mut app, ViewportAction::SketchClick { point: pointer, raw: pointer, reach: AF, snap: Snap::Grid, additive: false, double: false });
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    let (end, tied) = last_end(&app, id);
    Step { status, lit, end, tied }
}

const KEY: &str = "; hold Alt to place it free";

/// F1 on a point: the pointer on Line 1's start (30, 2).
#[test]
fn f1_on_a_point_a_typed_length_says_and_lights_no_tie() {
    let typed = f1_step([30., 2.], "50");
    // What the click would have tied it to, said as set aside (N-148).
    assert!(typed.status.starts_with("Segment 50 mm, horizontal, 1 corner. The typed size is used; empty the Size field to place the point on Point ") && typed.status.ends_with(", at (30, 2), and end the line"), "{}", typed.status);
    assert!(!typed.lit);
    assert!(near(typed.end, [50., 0.]) && !typed.tied, "{:?}", typed.end);
    let clicked = f1_step([30., 2.], "");
    assert!(clicked.status.starts_with("Segment 30.067 mm at 3.814 degrees, 1 corner. The point goes on Point "), "{}", clicked.status);
    assert!(clicked.status.ends_with(&format!(", at (30, 2), and the line ends there{KEY}")), "{}", clicked.status);
    assert!(clicked.lit);
    assert!(near(clicked.end, [30., 2.]) && clicked.tied, "{:?}", clicked.end);
}

/// F1 on an axis: the pointer on the horizontal axis at (30, 0).
#[test]
fn f1_on_the_axis_a_typed_length_says_and_lights_no_tie() {
    let typed = f1_step([30., 0.], "50");
    assert_eq!(typed.status, "Segment 50 mm, horizontal, 1 corner. The typed size is used; empty the Size field to place the point on the Horizontal axis, at (30, 0)");
    assert!(!typed.lit);
    assert!(near(typed.end, [50., 0.]) && !typed.tied, "{:?}", typed.end);
    let clicked = f1_step([30., 0.], "");
    assert_eq!(clicked.status, format!("Segment 30 mm, horizontal, 1 corner. The point goes on the Horizontal axis, at (30, 0){KEY}"));
    assert!(clicked.lit);
    // From the origin its Horizontal holds the end on the axis: the axis tie is redundant and
    // left out, so the end is held there without one.
    assert!(near(clicked.end, [30., 0.]), "{:?}", clicked.end);
}

/// F1 on a line: the pointer on Line 1 at (35, 6).
#[test]
fn f1_on_a_line_a_typed_length_says_and_lights_no_tie() {
    let typed = f1_step([35., 6.], "50");
    assert_eq!(typed.status, "Segment 50 mm at 9.728 degrees, 1 corner. The typed size is used; empty the Size field to place the point on Line 1, at (35, 6)");
    assert!(!typed.lit);
    // 50 mm along the pointer's direction, (35, 6) / 35.511.
    let end = typed.end;
    assert!((end[0] - 49.281113).abs() < 1e-5 && (end[1] - 8.448191).abs() < 1e-5 && !typed.tied, "{end:?}");
    let clicked = f1_step([35., 6.], "");
    assert_eq!(clicked.status, format!("Segment 35.511 mm at 9.728 degrees, 1 corner. The point goes on Line 1, at (35, 6){KEY}"));
    assert!(clicked.lit);
    assert!(near(clicked.end, [35., 6.]) && clicked.tied, "{:?}", clicked.end);
}

/// F2, by each act: Rectangle (or Centre Rectangle) from (-60, -40), the pointer at (-50, -30),
/// "60 40" typed. The status and the preview are the 60 x 40 the act makes; the field is empty
/// after. Returns the status and the made outline's bounds.
fn f2(tool: SketchTool, by_click: bool) -> (String, [P2; 2], [P2; 2], String) {
    let (mut cx, mut app, id) = open();
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(tool))));
    click(&mut cx, &mut app, [-60., -40.]);
    hover(&mut cx, &mut app, [-50., -30.]);
    type_in(&mut cx, &mut app, "60 40");
    let said = status(&cx, &app);
    let shown = app.s.editor.as_ref().unwrap().drawing.preview().outlines[0].bounds();
    if by_click {
        click(&mut cx, &mut app, [-50., -30.]);
    } else {
        let input = app.ui.text_input(cx_ref(&mut cx), ids!(sketch_size));
        let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), TextInputAction::Returned("60 40".into(), Default::default())));
        app.handle_actions(&mut cx, &actions);
    }
    let made = app.s.doc.profile_of(id).unwrap().outlines[0].bounds();
    (said, shown, made, field(&mut cx, &app))
}

fn cx_ref(cx: &mut Cx) -> &mut Cx {
    cx
}

#[test]
fn f2_a_rectangle_with_60_40_typed_says_and_draws_the_60_by_40_it_makes() {
    for by_click in [true, false] {
        let (said, shown, made, field) = f2(SketchTool::Rectangle, by_click);
        assert_eq!(said, "Rectangle 60 x 40 mm");
        assert_eq!(made, [[-60., -40.], [0., 0.]], "by click {by_click}");
        assert_eq!(shown, made);
        assert_eq!(field, "");
    }
}

#[test]
fn f2_a_centre_rectangle_with_60_40_typed_says_and_draws_the_60_by_40_it_makes() {
    for by_click in [true, false] {
        let (said, shown, made, field) = f2(SketchTool::CentreRectangle, by_click);
        assert_eq!(said, "Centre Rectangle 60 x 40 mm");
        assert_eq!(made, [[-90., -60.], [-30., -20.]], "by click {by_click}");
        assert_eq!(shown, made);
        assert_eq!(field, "");
    }
}

/// A rectangle's size typed with the pointer on a point: no tail, no marker; with the field
/// blank the click's tail and marker are there. (A circle's rim point is tied to nothing, so it
/// has neither.)
#[test]
fn a_rectangle_with_its_size_typed_says_and_lights_no_tie() {
    for text in ["60 40", ""] {
        let (mut cx, mut app, _) = open();
        click(&mut cx, &mut app, [30., 2.]);
        click(&mut cx, &mut app, [40., 10.]);
        app.sketch_key(&mut cx, KeyCode::Escape, false);
        assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(SketchTool::Rectangle))));
        click(&mut cx, &mut app, [0., 0.]);
        hover(&mut cx, &mut app, [30., 2.]);
        type_in(&mut cx, &mut app, text);
        let said = status(&cx, &app);
        if text.is_empty() {
            assert!(said.starts_with("Rectangle 30 x 2 mm. The point goes on Point ") && said.ends_with(KEY), "{said}");
            assert!(app.next_point_on().is_some());
        } else {
            assert!(said.starts_with("Rectangle 60 x 40 mm. The typed size is used; empty the Size field to place the point on Point "), "{said}");
            assert!(app.next_point_on().is_none());
        }
    }
}

/// A double click through the window: the first press a click, the second the same click with
/// the event's count of two.
fn double_click(cx: &mut Cx, app: &mut App, at: P2) {
    click(cx, app, at);
    viewport(cx, app, ViewportAction::SketchClick { point: at, raw: at, reach: AF, snap: Snap::Grid, additive: false, double: true });
}

/// D1 (review AF's fourth read): Line, (0, 0) and (20, 0), "50" typed, a double click at
/// (20, 30). The first click makes the typed (20, 0)-(20, 50) and empties the field; the second
/// ends the chain there and makes nothing.
#[test]
fn d1_a_double_click_with_50_typed_makes_the_50_and_ends_the_chain() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., 0.]);
    click(&mut cx, &mut app, [20., 0.]);
    hover(&mut cx, &mut app, [20., 30.]);
    type_in(&mut cx, &mut app, "50");
    assert_eq!(status(&cx, &app), "Segment 50 mm, vertical, 2 corners");
    double_click(&mut cx, &mut app, [20., 30.]);
    assert!(!app.s.editor.as_ref().unwrap().drawing.in_progress(), "{}", status(&cx, &app));
    assert_eq!(field(&mut cx, &app), "");
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let at = |p: u32| g.points.iter().find(|(k, _)| *k == p).unwrap().1;
    let lines: Vec<(u32, [P2; 2])> = g.curves.iter().filter_map(|(k, c)| c.ends().map(|(a, b)| (*k, [at(a), at(b)]))).collect();
    assert_eq!(lines.iter().map(|(_, l)| *l).collect::<Vec<_>>(), [[[0., 0.], [20., 0.]], [[20., 0.], [20., 50.]]]);
    let second = lines[1].0;
    assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Vertical(second)));
    assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Length(second, 50.)));
}

const ABC: &str = "Enter a positive length, or a length and angle from the horizontal axis, such as 20 45. Escape empties the Size field";

/// D3: a text the field cannot read, a refused click, then Escape in the view: the field is
/// emptied, the chain kept, and the next click is the pointer's.
#[test]
fn d3_escape_after_a_refused_click_empties_the_field_and_keeps_the_chain() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., 0.]);
    hover(&mut cx, &mut app, [30., 2.]);
    type_in(&mut cx, &mut app, "abc");
    assert_eq!(status(&cx, &app), ABC);
    click(&mut cx, &mut app, [30., 2.]);
    assert_eq!(status(&cx, &app), ABC);
    assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
    assert_eq!(field(&mut cx, &app), "");
    assert_eq!(app.s.editor.as_ref().unwrap().drawing.corners.len(), 1);
    assert_eq!(status(&cx, &app), "Segment 30.067 mm at 3.814 degrees, 1 corner");
    click(&mut cx, &mut app, [30., 2.]);
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    assert!(near(last_end(&app, id).0, [30., 2.]));
}

/// D3 with "50" typed and the key focus in the view: Escape empties the field and keeps the
/// chain; the next click is the pointer's.
#[test]
fn d3_escape_with_50_typed_empties_the_field_and_keeps_the_chain() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., 0.]);
    hover(&mut cx, &mut app, [30., 2.]);
    type_in(&mut cx, &mut app, "50");
    assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
    assert_eq!(field(&mut cx, &app), "");
    assert_eq!(app.s.editor.as_ref().unwrap().drawing.corners.len(), 1);
    click(&mut cx, &mut app, [30., 2.]);
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    assert!(near(last_end(&app, id).0, [30., 2.]));
}

/// Escape with the field empty does what it did: it ends the chain, kept as an open path.
#[test]
fn escape_with_the_field_empty_ends_the_chain_as_before() {
    let (mut cx, mut app, _) = open();
    click(&mut cx, &mut app, [0., 0.]);
    click(&mut cx, &mut app, [30., 2.]);
    assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
    assert!(!app.s.editor.as_ref().unwrap().drawing.in_progress());
    assert_eq!(status(&cx, &app), "Kept as an open path. An outline must be closed to extrude");
}

/// D2, by target and by the field's text: where a click with the field empty would tie the
/// point (a point, a line, an axis) or close the chain (its first corner) and a size is typed,
/// the status says that the typed size is used and how to place the point there; never with the
/// field blank or the text refused.
#[test]
fn where_a_typed_size_sets_aside_a_tie_the_status_says_so() {
    let mut failures = Vec::new();
    let targets: [(&str, P2, &str); 4] = [
        ("a point", [30., 2.], "place the point on Point "),
        ("a line", [35., 6.], "place the point on Line 1, at (35, 6)"),
        ("an axis", [30., 0.], "place the point on the Horizontal axis, at (30, 0)"),
        ("the first corner", [-20., -20.], "close the outline on its first corner"),
    ];
    for (target, pointer, place) in targets {
        for text in ["", "50", "abc"] {
            let (mut cx, mut app, _) = open();
            click(&mut cx, &mut app, [30., 2.]);
            click(&mut cx, &mut app, [40., 10.]);
            app.sketch_key(&mut cx, KeyCode::Escape, false);
            line_tool(&mut cx, &mut app);
            if target == "the first corner" {
                for p in [[-20., -20.], [20., -20.], [20., 20.]] { click(&mut cx, &mut app, p); }
            } else {
                click(&mut cx, &mut app, [0., 0.]);
            }
            hover(&mut cx, &mut app, pointer);
            type_in(&mut cx, &mut app, text);
            let said = status(&cx, &app);
            let sentence = format!("The typed size is used; empty the Size field to {place}");
            let ok = match text {
                "" => !said.contains("typed size") && (target == "the first corner" || said.contains("The point goes on")),
                "50" => said.starts_with("Segment 50 mm") && said.contains(&format!(". {sentence}")),
                _ => said == ABC,
            };
            if !ok { failures.push(format!("{target}, {text:?}: {said}")); }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
