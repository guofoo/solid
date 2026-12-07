//! sketch9, round 2, through the window's own paths (hover, click, key): a direction is added
//! only if the sketch has one freedom fewer with it (rule 2, asked of the sketch on trial), and
//! the pointer's cue (rule 1) reaches the status with the reach the view reports.
use crate::tests::widget_tree_without_a_window;
use crate::{App, Command, SketchTool};
use crate::features::SketchCommand;
use makepad_widgets::*;
use solid_engine::{Constraint, Plane, P2};
use solid_model::ItemId;
use solid_viewport::{Snap, SolidViewportWidgetRefExt, ViewportAction};

/// 8 px at the designer's 3.29 px/mm.
const REACH: f64 = 8. / 3.29;

fn viewport(cx: &mut Cx, app: &mut App, action: ViewportAction) {
    let view = app.ui.solid_viewport(cx, ids!(viewport));
    let actions = cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), action));
    app.handle_actions(cx, &actions);
}

fn status(cx: &Cx, app: &App) -> String {
    app.ui.label(cx, ids!(status)).text()
}

fn hover(cx: &mut Cx, app: &mut App, at: P2, snap: Snap) -> String {
    viewport(cx, app, ViewportAction::SketchHover { point: at, snap, reach: REACH });
    status(cx, app)
}

fn click(cx: &mut Cx, app: &mut App, at: P2) {
    hover(cx, app, at, Snap::Grid);
    viewport(cx, app, ViewportAction::SketchClick { point: at, raw: at, reach: REACH, snap: Snap::Grid, additive: false, double: false });
}

fn key(cx: &mut Cx, app: &mut App, key: KeyCode) {
    app.sketch_key(cx, key, false);
}

fn open(tool: SketchTool) -> (Cx, App, ItemId) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(tool))));
    let id = app.s.editor.as_ref().unwrap().id;
    (cx, app, id)
}

fn freedom(app: &App, id: ItemId) -> usize {
    app.s.doc.sketch_state(id).unwrap().freedom
}

fn directions(app: &App, id: ItemId) -> usize {
    app.s.doc.sketch_geometry(id).unwrap().constraints.iter()
        .filter(|(_, c)| matches!(c, Constraint::Horizontal(_) | Constraint::Vertical(_))).count()
}

/// Two lines clicked on the sketch's horizontal axis: each end's height is held by the axis.
fn two_lines_on_the_axis(cx: &mut Cx, app: &mut App) {
    for [a, b] in [[[10., 0.], [40., 0.]], [[50., 0.], [80., 0.]]] {
        click(cx, app, a);
        click(cx, app, b);
        key(cx, app, KeyCode::Escape);
    }
}

/// Review AF, section 4: a third line clicked between the two gets no Horizontal, which would
/// hold nothing (the freedoms stayed at 4 with it).
#[test]
fn a_line_between_two_ends_held_on_the_axis_gets_no_horizontal() {
    // Both ways (N-145): with the rule, and with every direction tried; the same in each.
    for every in [false, true] {
        super::relations::TRY_EVERY_DIRECTION.with(|c| c.set(every));
        let (mut cx, mut app, id) = open(SketchTool::Line);
        two_lines_on_the_axis(&mut cx, &mut app);
        // By hand: four ends, each with its height held, and the two lines' Horizontals: 4 left.
        assert_eq!(freedom(&app, id), 4);
        assert_eq!(directions(&app, id), 2);
        click(&mut cx, &mut app, [40., 0.]);
        click(&mut cx, &mut app, [50., 0.]);
        key(&mut cx, &mut app, KeyCode::Escape);
        // Three lines and the axis they lie on; four ends and the axis's two.
        let g = app.s.doc.sketch_geometry(id).unwrap();
        assert_eq!(g.curves.len(), 4, "{}", status(&cx, &app));
        assert_eq!(g.points.len(), 6, "the third line is on the two ends");
        assert_eq!(directions(&app, id), 2, "{:?}", g.constraints);
        assert_eq!(freedom(&app, id), 4);
    }
    super::relations::TRY_EVERY_DIRECTION.with(|c| c.set(false));
}

/// A chain between two partly held ends (heights held by the axis, places along it free): up,
/// across and down by clicks. Every direction holds something and is added.
#[test]
fn a_chain_between_two_partly_held_ends_gets_each_direction_that_holds_something() {
    // Both ways (N-145): with the rule, and with every direction tried; the same in each.
    for every in [false, true] {
        super::relations::TRY_EVERY_DIRECTION.with(|c| c.set(every));
        let (mut cx, mut app, id) = open(SketchTool::Line);
        two_lines_on_the_axis(&mut cx, &mut app);
        assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(SketchTool::Path))));
        for at in [[40., 0.], [40., 10.], [50., 10.], [50., 0.]] { click(&mut cx, &mut app, at); }
        key(&mut cx, &mut app, KeyCode::ReturnKey);
        assert_eq!(status(&cx, &app), "Path added: 1 horizontal, 2 vertical, 2 coincident");
        // By hand: 4 before, two new corners (4), three directions: 5 left (the chain's height and
        // width, and the two ends along the axis).
        assert_eq!(directions(&app, id), 5);
        assert_eq!(freedom(&app, id), 5);
    }
    super::relations::TRY_EVERY_DIRECTION.with(|c| c.set(false));
}

/// Review AF's named cell: two partly held ends 0.2 mm off level. The Horizontal the segment
/// would get is refused on trial, so it is not added and nothing is said; the joints stay.
#[test]
fn a_segment_between_two_partly_held_ends_off_level_keeps_its_joints_and_says_nothing() {
    // Both ways (N-145): with the rule, and with every direction tried; the same in each.
    for every in [false, true] {
        super::relations::TRY_EVERY_DIRECTION.with(|c| c.set(every));
        let (mut cx, mut app, id) = open(SketchTool::Line);
        click(&mut cx, &mut app, [10., 0.]);
        click(&mut cx, &mut app, [40., 0.]);
        key(&mut cx, &mut app, KeyCode::Escape);
        // A level line 0.2 mm higher, its far end fixed: its near end's height is held, not its place.
        app.s.doc.sketch_add_path(id, [50., 0.2], &[solid_engine::Segment::Line { to: [80., 0.2] }], &[solid_model::DrawRelation::Horizontal(0)]).unwrap();
        let far = app.s.doc.sketch_geometry(id).unwrap().points.iter().find(|(_, p)| *p == [80., 0.2]).unwrap().0;
        app.s.doc.sketch_constrain(id, Constraint::Fix(far)).unwrap();
        let before = app.s.doc.sketch_geometry(id).unwrap();
        assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(SketchTool::Path))));
        click(&mut cx, &mut app, [40., 0.]);
        click(&mut cx, &mut app, [50., 0.2]);
        key(&mut cx, &mut app, KeyCode::ReturnKey);
        assert_eq!(status(&cx, &app), "Path added: 2 coincident");
        let g = app.s.doc.sketch_geometry(id).unwrap();
        assert_eq!(g.points.len(), before.points.len(), "the segment is on the two ends");
        assert_eq!(app.s.doc.sketch_paths(id).len(), 1, "one chain through the three lines");
        assert_eq!(directions(&app, id), 2);
    }
    super::relations::TRY_EVERY_DIRECTION.with(|c| c.set(false));
}

/// Text in the Size field, as typing it does: the field changes, and Return sends it.
fn field(cx: &mut Cx, app: &mut App, text: &str, enter: bool) -> String {
    let input = app.ui.text_input(cx, ids!(sketch_size));
    input.set_text(cx, text);
    let action = if enter { TextInputAction::Returned(text.into(), Default::default()) } else { TextInputAction::Changed(text.into()) };
    let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), action));
    app.handle_actions(cx, &actions);
    status(cx, app)
}

fn line_end(app: &App, id: ItemId) -> P2 {
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let (_, line) = g.curves.iter().find(|(_, c)| matches!(c, solid_engine::Curve::Line { .. })).unwrap();
    let (_, b) = line.ends().unwrap();
    g.points.iter().find(|(k, _)| *k == b).unwrap().1
}

/// The cue through the window (N-140): with the Size field empty the next act is a click and the
/// cue follows the click's 2 degrees; with a length typed it follows the typed reach; Alt (a free
/// pointer) shows the angle. What is made is what the cue showed.
#[test]
fn the_cue_through_the_window_follows_the_next_act() {
    for typed in [false, true] {
        let (mut cx, mut app, id) = open(SketchTool::Line);
        click(&mut cx, &mut app, [0., 0.]);
        assert_eq!(hover(&mut cx, &mut app, [18., 1.], Snap::Free), "Segment 18.028 mm at 3.18 degrees, 1 corner");
        assert_eq!(hover(&mut cx, &mut app, [18., 4.], Snap::Grid), "Segment 18.439 mm at 12.529 degrees, 1 corner");
        assert_eq!(hover(&mut cx, &mut app, [18., 1.], Snap::Grid), "Segment 18.028 mm at 3.18 degrees, 1 corner");
        if typed {
            assert_eq!(field(&mut cx, &mut app, "5", false), "Segment 5 mm, horizontal, 1 corner");
            assert_eq!(field(&mut cx, &mut app, "50", false), "Segment 50 mm, horizontal, 1 corner");
            assert_eq!(field(&mut cx, &mut app, "", false), "Segment 18.028 mm at 3.18 degrees, 1 corner");
            field(&mut cx, &mut app, "50", false);
            field(&mut cx, &mut app, "50", true);
        } else {
            click(&mut cx, &mut app, [18., 1.]);
        }
        key(&mut cx, &mut app, KeyCode::Escape);
        assert_eq!(line_end(&app, id), if typed { [50., 0.] } else { [18., 1.] });
        assert_eq!(directions(&app, id), usize::from(typed));
    }
}
