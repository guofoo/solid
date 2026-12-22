//! N-149 and N-150, through the window's own paths: what a Line click makes where the pointer
//! is after a click, against what the cue said before it. One table from the lists that define
//! the state: the field (blank, a size, a text it cannot read) by where the pointer is (free; on
//! a point, a line, an axis; on the first corner; on the last corner; not yet out of the last
//! click's reach after a plain click, after a click the two-degree rule squared, after a typed
//! click) by the act (a click, a double click, two slow clicks, Return, Escape). Each cell reads
//! what was made from the document. Review AF's fifth read, E1a, E1b, E2 and E3, and the cells
//! N-150 added, (a), (b) and Alt, by name.
//!
//! Without a window the view has no pointer to ask (`place_the_cue`), and its last report stands
//! in: here the hovers and clicks are that report, each on the place itself.
use crate::tests::widget_tree_without_a_window;
use crate::{App, Command, SketchTool};
use crate::features::SketchCommand;
use makepad_widgets::*;
use solid_engine::{Constraint, Curve, Plane, P2};
use solid_model::ItemId;
use solid_viewport::{Snap, SolidViewportWidgetRefExt, ViewportAction};
use super::next::stay;

pub(super) const REACH: f64 = 8. / 3.288;
const KEY: &str = "; hold Alt to place it free";

pub(super) fn viewport(cx: &mut Cx, app: &mut App, action: ViewportAction) {
    let view = app.ui.solid_viewport(cx, ids!(viewport));
    let actions = cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), action));
    app.handle_actions(cx, &actions);
}

pub(super) fn status(_cx: &Cx, app: &App) -> String {
    app.status_text()
}

pub(super) fn hover_as(cx: &mut Cx, app: &mut App, at: P2, snap: Snap) -> String {
    viewport(cx, app, ViewportAction::SketchHover { point: at, snap, reach: REACH });
    status(cx, app)
}

pub(super) fn hover(cx: &mut Cx, app: &mut App, at: P2) -> String {
    hover_as(cx, app, at, Snap::Grid)
}

/// A press where the pointer rests, without a move: `double` is the event's own count.
pub(super) fn press_as(cx: &mut Cx, app: &mut App, at: P2, snap: Snap, double: bool) -> String {
    viewport(cx, app, ViewportAction::SketchClick { point: at, raw: at, reach: REACH, snap, additive: false, double });
    status(cx, app)
}

pub(super) fn press(cx: &mut Cx, app: &mut App, at: P2, double: bool) -> String {
    press_as(cx, app, at, Snap::Grid, double)
}

/// A click as a hand makes it: the move, then the press.
pub(super) fn click(cx: &mut Cx, app: &mut App, at: P2) -> String {
    hover(cx, app, at);
    press(cx, app, at, false)
}

pub(super) fn type_in(cx: &mut Cx, app: &mut App, text: &str) {
    let input = app.ui.text_input(cx, ids!(sketch_size));
    input.set_text(cx, text);
    let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), TextInputAction::Changed(text.into())));
    app.handle_actions(cx, &actions);
}

pub(super) fn return_in_field(cx: &mut Cx, app: &mut App, text: &str) {
    let input = app.ui.text_input(cx, ids!(sketch_size));
    let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), TextInputAction::Returned(text.into(), Default::default())));
    app.handle_actions(cx, &actions);
}

pub(super) fn field(cx: &mut Cx, app: &App) -> String {
    app.ui.text_input(cx, ids!(sketch_size)).text()
}

pub(super) fn line_tool(cx: &mut Cx, app: &mut App) {
    assert!(app.command(cx, Command::Sketch(SketchCommand::Tool(SketchTool::Line))));
}

pub(super) fn open() -> (Cx, App, ItemId) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    line_tool(&mut cx, &mut app);
    let id = app.s.editor.as_ref().unwrap().id;
    (cx, app, id)
}

pub(super) fn settle(cx: &mut Cx, app: &mut App) {
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.input_is_held() {
        assert!(std::time::Instant::now() < deadline, "waiting for the sketch worker");
        crate::tests::frame_for_asked_field(cx, app);
        app.handle_signal(cx);
        app.replay_deferred_input(cx);
        std::thread::yield_now();
    }
}

pub(super) fn drawing(app: &App) -> &super::Drawing {
    &app.s.editor.as_ref().unwrap().drawing
}

pub(super) fn in_progress(app: &App) -> bool {
    app.s.editor.as_ref().is_some_and(|e| e.drawing.in_progress())
}

/// Escape until no chain is in work: a text first, then the chain kept as an open path.
pub(super) fn finish(cx: &mut Cx, app: &mut App) {
    for _ in 0..3 {
        if !in_progress(app) && field(cx, app).is_empty() { return; }
        app.sketch_key(cx, KeyCode::Escape, false);
    }
}

/// The sketch's lines in the order they were made, each with whether its far end is held by
/// something besides its own chain (a point of another line, a relation naming it).
fn lines(app: &App, id: ItemId) -> Vec<(P2, P2, bool)> {
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let sk = crate::features::sketch(&app.s.doc, id).unwrap();
    let at = |k| g.points.iter().find(|(p, _)| *p == k).unwrap().1;
    let mut out = Vec::new();
    for (k, c) in &g.curves {
        let Curve::Line { .. } = c else { continue };
        let Some((a, b)) = c.ends() else { continue };
        // The sketch's axes are curves of its own: not lines of the drawing.
        if sk.datum_axis(*k).is_some() { continue; }
        let named = g.constraints.iter().any(|(_, c)| match *c {
            Constraint::PointOn(p, _) => p == b,
            Constraint::Coincident(p, q) => p == b || q == b,
            _ => false,
        });
        let users = g.curves.iter().filter(|(j, d)| j != k && d.ends().is_some_and(|(p, q)| p == b || q == b)).count();
        out.push((at(a), at(b), named || users > 0));
    }
    out
}

pub(super) fn near(p: P2, q: P2, by: f64) -> bool {
    (p[0] - q[0]).abs() <= by && (p[1] - q[1]).abs() <= by
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Field { Blank, Size, Unread }
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place { Free, Point, Line, Axis, First, Last, AfterClick, AfterSquared, AfterTyped }
#[derive(Clone, Copy, Debug, PartialEq)]
enum Act { Click, Double, TwoSlow, Return, Escape }

impl Field {
    fn text(self) -> &'static str {
        match self { Field::Blank => "", Field::Size => "20", Field::Unread => "abc" }
    }
}

const A: P2 = [-10., 20.];
const C: P2 = [10., 40.];
const AWAY: P2 = [25., 45.];

/// Line 1 from (30, 2) to (40, 10), kept as a path; then a chain A (-10, 20), B (10, 20),
/// C (10, 40), and the pointer brought to `place`. Returns the pointer, the chain's lines made
/// before the act, and the window.
fn set_up(place: Place) -> (Cx, App, ItemId, P2, usize) {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [30., 2.]);
    click(&mut cx, &mut app, [40., 10.]);
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    line_tool(&mut cx, &mut app);
    for p in [A, [10., 20.], C] { click(&mut cx, &mut app, p); }
    let mut segments = 2;
    let pointer = match place {
        Place::Free => { hover(&mut cx, &mut app, AWAY); AWAY }
        Place::Point => { hover(&mut cx, &mut app, [30., 2.]); [30., 2.] }
        Place::Line => { hover(&mut cx, &mut app, [35., 6.]); [35., 6.] }
        Place::Axis => { hover(&mut cx, &mut app, [-20., 0.]); [-20., 0.] }
        Place::First => { hover(&mut cx, &mut app, AWAY); hover(&mut cx, &mut app, A); A }
        Place::Last => { hover(&mut cx, &mut app, AWAY); hover(&mut cx, &mut app, C); C }
        Place::AfterClick => C,
        // 1 mm across over 30 up: within two degrees, so the segment is squared Vertical.
        Place::AfterSquared => { click(&mut cx, &mut app, [11., 70.]); segments = 3; [11., 70.] }
        // "50" towards (10, 60): (10, 40) to (10, 90), and the pointer stays at (10, 60).
        Place::AfterTyped => {
            hover(&mut cx, &mut app, [10., 60.]);
            type_in(&mut cx, &mut app, "50");
            press(&mut cx, &mut app, [10., 60.], false);
            assert_eq!(field(&mut cx, &app), "");
            segments = 3;
            [10., 60.]
        }
    };
    (cx, app, id, pointer, segments)
}

/// What the cue said before the act: the status, and the end of the segment it drew to the
/// pointer, if it drew one.
pub(super) struct Cue {
    pub(super) status: String,
    pub(super) end: Option<P2>,
}

pub(super) fn cue(cx: &Cx, app: &App) -> Cue {
    let d = drawing(app);
    let outlines = d.preview().outlines;
    let end = (outlines.len() > d.segments.len()).then(|| match outlines.last() {
        Some(solid_engine::Outline::Path { segments, .. }) => match segments[..] {
            [solid_engine::Segment::Line { to }] => to,
            _ => panic!("{segments:?}"),
        },
        other => panic!("{other:?}"),
    });
    Cue { status: status(cx, app), end }
}

/// What a click does by the cue's words.
#[derive(Debug, PartialEq)]
enum Said { Nothing, Segment { tied: bool, ends: bool }, Closes }

fn said(cue: &Cue) -> Said {
    let s = &cue.status;
    if s.contains("A click here closes the outline") { return Said::Closes; }
    if cue.end.is_none() { return Said::Nothing; }
    Said::Segment { tied: s.contains("The point goes on"), ends: s.contains("and the line ends there") }
}

/// One cell: the cue before the act, the act, and what was made, read from the document. `Err`
/// says where the two differ.
fn cell(text: Field, place: Place, act: Act) -> Result<(), String> {
    let (mut cx, mut app, id, pointer, before) = set_up(place);
    type_in(&mut cx, &mut app, text.text());
    let cue = cue(&cx, &app);
    let corners = drawing(&app).corners.len();
    let from = *drawing(&app).corners.last().unwrap();
    // What the act makes, by the cue: a click makes what the cue says; Return with a text is
    // the same act (N-147); Return with the field blank closes the outline; Escape makes nothing.
    let by_cue = match (act, text) {
        (Act::Escape, _) => Said::Nothing,
        // Return with the field blank closes the outline (N-140: the cue speaks of the click).
        (Act::Return, Field::Blank) => Said::Closes,
        _ => said(&cue),
    };
    let first = match act {
        Act::Click | Act::Double | Act::TwoSlow => press(&mut cx, &mut app, pointer, false),
        Act::Return if text == Field::Blank => { app.sketch_key(&mut cx, KeyCode::ReturnKey, false); status(&cx, &app) }
        Act::Return => { return_in_field(&mut cx, &mut app, text.text()); status(&cx, &app) }
        Act::Escape => { app.sketch_key(&mut cx, KeyCode::Escape, false); status(&cx, &app) }
    };
    let open_after_first = in_progress(&app) && drawing(&app).corners.len() >= corners;
    let second = match act {
        Act::Double => Some(press(&mut cx, &mut app, pointer, true)),
        Act::TwoSlow => Some(press(&mut cx, &mut app, pointer, false)),
        _ => None,
    };
    let open_after = in_progress(&app) && drawing(&app).corners.len() >= corners;
    let field_after = field(&mut cx, &app);
    // A chain begun by the second click (the first closed the outline or ended the line) is
    // one corner and nothing else: Escape cancels it.
    finish(&mut cx, &mut app);
    let all = lines(&app, id);
    let chain = &all[1..];
    let made = chain.len() as isize - before as isize;
    let fail = |why: String| Err(format!("{why}; cue {:?} (end {:?}); first {first:?}; second {second:?}", cue.status, cue.end));
    // What a refused click says is what its cue said.
    if by_cue == Said::Nothing && act == Act::Click && first != cue.status {
        return fail(format!("the click said {first:?}"));
    }
    match by_cue {
        Said::Nothing => {
            if made != 0 { return fail(format!("{made} lines made")); }
            // A double click ends the chain where the first click left it (N-148); every other
            // act that makes nothing leaves it open, and Escape empties a text first.
            let want_open = act != Act::Double && !(act == Act::Escape && text == Field::Blank);
            if open_after != want_open { return fail(format!("the chain is open: {open_after}")); }
            if act == Act::Escape && !field_after.is_empty() { return fail(format!("the field kept {field_after:?}")); }
            if act == Act::TwoSlow && second.as_deref() != Some(cue.status.as_str()) {
                return fail("the second slow click said something else".into());
            }
        }
        Said::Closes => {
            if !first.starts_with("Outline added") { return fail("the outline did not close".into()); }
            // The closing edge back to the first corner.
            if made != 1 || !near(chain.last().unwrap().1, A, 1e-6) { return fail(format!("{made} lines made")); }
        }
        Said::Segment { tied, ends } => {
            if made != 1 { return fail(format!("{made} lines made")); }
            let (a, b, held) = *chain.last().unwrap();
            let end = cue.end.unwrap();
            // The two-degree corner is stored on its axis, where its cue drew it, and stays there
            // (N-157, ruling 2; N-150 allowed it 1 mm for the move the chain's adding made).
            if !near(a, from, 1e-6) || !near(b, end, 1e-6) { return fail(format!("made {a:?}-{b:?}, cued {from:?}-{end:?}")); }
            if held != tied { return fail(format!("the end is held: {held}")); }
            if open_after_first == ends { return fail(format!("the chain is open after the click: {open_after_first}")); }
            // A double click ends the chain; a slow second click where the first was makes nothing.
            match act {
                Act::Double if !ends && open_after => return fail("the double click left the chain open".into()),
                Act::TwoSlow if !ends && second != Some(stay(corners + 1)) => return fail("the slow second click made something".into()),
                _ => {}
            }
        }
    }
    Ok(())
}

const FIELDS: [Field; 3] = [Field::Blank, Field::Size, Field::Unread];
const PLACES: [Place; 9] = [Place::Free, Place::Point, Place::Line, Place::Axis, Place::First, Place::Last,
    Place::AfterClick, Place::AfterSquared, Place::AfterTyped];
const ACTS: [Act; 5] = [Act::Click, Act::Double, Act::TwoSlow, Act::Return, Act::Escape];

#[test]
fn every_cell_makes_what_its_cue_said() {
    let mut cells = 0;
    let mut failures = Vec::new();
    for text in FIELDS {
        for place in PLACES {
            for act in ACTS {
                cells += 1;
                // A cell that panics is a cell that fails: the count is of every cell.
                let result = std::panic::catch_unwind(|| cell(text, place, act))
                    .unwrap_or_else(|_| Err("panicked".into()));
                if let Err(why) = result {
                    failures.push(format!("{text:?} {place:?} {act:?}: {why}"));
                }
            }
        }
    }
    assert_eq!(cells, 135);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// Where the pointer has not left the last click, or rests on the last corner, the cue with the
/// field blank says that a click places nothing, draws no segment, and says no tie (rule 2).
#[test]
fn where_a_click_makes_nothing_the_cue_says_so_and_draws_nothing() {
    for place in [Place::Last, Place::AfterClick, Place::AfterSquared, Place::AfterTyped] {
        let (cx, app, ..) = set_up(place);
        let cue = cue(&cx, &app);
        let corners = drawing(&app).corners.len();
        assert_eq!((cue.status, cue.end), (stay(corners), None), "{place:?}");
        assert!(app.next_point_on().is_none(), "{place:?}");
    }
}

/// E1a: Line, (0, 0), (20, 0), 50 typed without moving. The status says the typed segment and
/// no sentence about emptying the field; emptied, the cue says a click places nothing, and one
/// does nothing.
#[test]
fn e1a_on_the_last_corner_the_typed_size_says_no_tie() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., 0.]);
    click(&mut cx, &mut app, [20., 0.]);
    type_in(&mut cx, &mut app, "50");
    assert_eq!(status(&cx, &app), "Segment 50 mm at 0 degrees, 2 corners");
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    assert_eq!(field(&mut cx, &app), "");
    assert_eq!(status(&cx, &app), stay(2));
    assert_eq!(press(&mut cx, &mut app, [20., 0.], false), stay(2));
    assert!(in_progress(&app));
    finish(&mut cx, &mut app);
    let chain = lines(&app, id);
    assert_eq!(chain.len(), 1);
    assert!(near(chain[0].1, [20., 0.], 1e-9));
}

/// E1b: one corner at the origin, 50 typed: no sentence about the origin; emptied, a click
/// places nothing and says so (it said "A line outline needs at least three corners").
#[test]
fn e1b_on_the_only_corner_the_typed_size_says_no_tie() {
    let (mut cx, mut app, _) = open();
    click(&mut cx, &mut app, [0., 0.]);
    type_in(&mut cx, &mut app, "50");
    assert_eq!(status(&cx, &app), "Segment 50 mm at 0 degrees, 1 corner");
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    assert_eq!(status(&cx, &app), stay(1));
    assert_eq!(press(&mut cx, &mut app, [0., 0.], false), stay(1));
    assert_eq!(drawing(&app).corners.len(), 1);
}

/// E2: Line 1 (30, 2)-(40, 10); a line from the origin, the pointer on (30, 2), 50 typed and
/// clicked. The cue then says a click there places nothing, and it does; away and back, the cue
/// says the click joins the point and ends the line, and it does.
#[test]
fn e2_after_a_typed_click_on_a_point_the_cue_says_what_the_next_click_does() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [30., 2.]);
    click(&mut cx, &mut app, [40., 10.]);
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    line_tool(&mut cx, &mut app);
    click(&mut cx, &mut app, [0., 0.]);
    hover(&mut cx, &mut app, [30., 2.]);
    type_in(&mut cx, &mut app, "50");
    press(&mut cx, &mut app, [30., 2.], false);
    assert_eq!(status(&cx, &app), stay(2));
    assert!(app.next_point_on().is_none());
    assert_eq!(press(&mut cx, &mut app, [30., 2.], false), stay(2));
    assert_eq!(drawing(&app).corners.len(), 2);
    hover(&mut cx, &mut app, AWAY);
    let said = hover(&mut cx, &mut app, [30., 2.]);
    assert!(said.starts_with("Segment 20.1 mm at 174.289 degrees, 2 corners. The point goes on Point ")
        && said.ends_with(&format!(", at (30, 2), and the line ends there{KEY}")), "{said}");
    assert!(app.next_point_on().is_some());
    let done = press(&mut cx, &mut app, [30., 2.], false);
    assert!(!in_progress(&app), "{done}");
    let all = lines(&app, id);
    let (a, b, held) = *all.last().unwrap();
    assert!(near(a, [50., 0.], 1e-6) && near(b, [30., 2.], 1e-6) && held, "{all:?}");
}

/// E3: (0, 0), (20, 0), 50 typed, two slow clicks at (20, 30): the first makes (20, 0)-(20, 50);
/// the second places nothing and says so (it drew (20, 50)-(20, 30) back over it). `main`
/// refuses it too, with "Choose a different corner".
#[test]
fn e3_two_slow_clicks_with_a_size_typed_make_one_segment() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., 0.]);
    click(&mut cx, &mut app, [20., 0.]);
    type_in(&mut cx, &mut app, "50");
    hover(&mut cx, &mut app, [20., 30.]);
    press(&mut cx, &mut app, [20., 30.], false);
    assert_eq!(status(&cx, &app), stay(3));
    assert_eq!(press(&mut cx, &mut app, [20., 30.], false), stay(3));
    assert!(in_progress(&app));
    finish(&mut cx, &mut app);
    let chain = lines(&app, id);
    assert_eq!(chain.len(), 2, "{chain:?}");
    assert!(near(chain[1].1, [20., 50.], 1e-9), "{chain:?}");
}

/// (a): the pointer on a middle corner of the chain, the field blank: the cue says the click's
/// own refusal and draws no segment. `main` cued "Segment 20 mm, 3 corners" there and the click
/// refused with these words.
#[test]
fn a_on_a_middle_corner_the_cue_says_the_click_s_refusal() {
    let (mut cx, mut app, id, ..) = set_up(Place::Free);
    let said = hover(&mut cx, &mut app, [10., 20.]);
    assert_eq!(said, "That corner is already in this chain");
    assert_eq!(cue(&cx, &app).end, None);
    assert_eq!(press(&mut cx, &mut app, [10., 20.], false), said);
    finish(&mut cx, &mut app);
    assert_eq!(lines(&app, id).len(), 3);
}

/// (b): two corners, the pointer on the first: the cue says the click's refusal. `main` cued
/// "Segment 20 mm, 2 corners" there and the click refused with these words.
#[test]
fn b_on_the_first_corner_of_two_the_cue_says_the_click_s_refusal() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., 0.]);
    click(&mut cx, &mut app, [20., 0.]);
    hover(&mut cx, &mut app, AWAY);
    let said = hover(&mut cx, &mut app, [0., 0.]);
    assert_eq!(said, "A line outline needs at least three corners");
    assert_eq!(cue(&cx, &app).end, None);
    assert_eq!(press(&mut cx, &mut app, [0., 0.], false), said);
    finish(&mut cx, &mut app);
    assert_eq!(lines(&app, id).len(), 1);
}

/// Alt (N-150, 3): with Alt held, a free click that has not left the last click places nothing
/// and its cue says so; away and back, the free click places its point. (`main` placed a very
/// short free segment at once.)
#[test]
fn alt_a_free_click_that_has_not_left_the_last_click_places_nothing() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., 0.]);
    click(&mut cx, &mut app, [20., 0.]);
    let alt = KeyEvent { key_code: KeyCode::Alt, modifiers: KeyModifiers { alt: true, ..Default::default() }, is_repeat: false, time: 0. };
    app.handle_event(&mut cx, &Event::KeyDown(alt));
    assert_eq!(status(&cx, &app), stay(2));
    assert_eq!(press_as(&mut cx, &mut app, [20., 0.], Snap::Free, false), stay(2));
    hover_as(&mut cx, &mut app, AWAY, Snap::Free);
    hover_as(&mut cx, &mut app, [20.3, 0.4], Snap::Free);
    press_as(&mut cx, &mut app, [20.3, 0.4], Snap::Free, false);
    finish(&mut cx, &mut app);
    let chain = lines(&app, id);
    assert_eq!(chain.len(), 2, "{chain:?}");
    assert!(near(chain[1].1, [20.3, 0.4], 1e-9) && !chain[1].2, "{chain:?}");
}

/// On the first corner with three corners and the field blank, the cue says the click closes
/// the outline, and it does (N-149, rule 3).
#[test]
fn on_the_first_corner_the_cue_says_a_click_closes() {
    let (mut cx, mut app, ..) = set_up(Place::First);
    assert_eq!(status(&cx, &app), "Segment 28.284 mm at -135 degrees, 3 corners. A click here closes the outline");
    assert!(press(&mut cx, &mut app, A, false).starts_with("Outline added"));
}

/// Rule 3: the tie is made anew when the cue is: Alt going down over a point takes the tail and
/// the marker away (an Alt click places free), and Alt going up brings them back.
#[test]
fn alt_over_a_point_takes_the_tie_away_and_brings_it_back() {
    let (mut cx, mut app, _, pointer, _) = set_up(Place::Point);
    assert!(status(&cx, &app).contains("The point goes on Point "));
    let key = |down: bool| {
        let k = KeyEvent { key_code: KeyCode::Alt, modifiers: KeyModifiers { alt: down, ..Default::default() }, is_repeat: false, time: 0. };
        if down { Event::KeyDown(k) } else { Event::KeyUp(k) }
    };
    app.handle_event(&mut cx, &key(true));
    assert_eq!(status(&cx, &app), "Segment 42.942 mm at -62.241 degrees, 3 corners");
    assert!(app.next_point_on().is_none());
    app.handle_event(&mut cx, &key(false));
    assert!(status(&cx, &app).contains("The point goes on Point "));
    assert!(app.next_point_on().is_some());
    let _ = pointer;
}


/// N-157, ruling 3: Return answers for the Size field wherever the key focus is, as Escape does.
/// For every tool that reads the field, at the stage it reads it, a text it reads and one it
/// cannot: Return from the view (the key focus off the field, as a refused click leaves it) does
/// what Return in the field does, word for word and in the document. `main` closed the Line's
/// outline with "2O" in the field (by-hand session 12, finding 3).
#[test]
fn return_answers_for_the_size_field_wherever_the_key_focus_is() {
    use crate::SketchTool as T;
    let tools: [(T, &[P2]); 5] = [
        (T::Line, &[[0., 0.], [20., 0.], [20., 20.]]),
        (T::Rectangle, &[[0., 0.]]),
        (T::CentreRectangle, &[[0., 0.]]),
        (T::Circle, &[[0., 0.]]),
        (T::Slot, &[[0., 0.], [20., 0.]]),
    ];
    let mut cells = 0;
    let mut failures = Vec::new();
    for (tool, clicks) in tools {
        for text in ["20", "2O"] {
            cells += 1;
            let run = |from_view: bool| {
                let (mut cx, mut app, id) = open();
                assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(tool))));
                for &p in clicks { click(&mut cx, &mut app, p); }
                hover(&mut cx, &mut app, [0., 20.]);
                type_in(&mut cx, &mut app, text);
                assert!(drawing(&app).reads_field(), "{tool:?}");
                if from_view {
                    // A refused click first, as the designer's: it said the field's refusal.
                    if text == "2O" { press(&mut cx, &mut app, [0., 20.], false); }
                    assert!(app.sketch_key(&mut cx, KeyCode::ReturnKey, false));
                } else {
                    return_in_field(&mut cx, &mut app, text);
                }
                let said = status(&cx, &app);
                let outlines = app.s.doc.profile_of(id).map_or(0, |p| p.outlines.len());
                (said, outlines, in_progress(&app), drawing(&app).corners.len(), field(&mut cx, &app))
            };
            let (in_field, from_view) = (run(false), run(true));
            let reads = text == "20";
            // What the field's Return does: the size makes its act; a text it cannot read makes
            // nothing and stays.
            let right = in_field == from_view && (reads || (in_field.1 == 0 && in_field.2 && in_field.4 == text));
            if !right { failures.push(format!("{tool:?} {text:?}: in the field {in_field:?}, from the view {from_view:?}")); }
        }
    }
    assert_eq!(cells, 10);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// How the chain's last corner was made, in the table of N-157's ruling 4.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Made { Clicked, Typed }

/// What the cue promises, in the table of N-157's ruling 4: every cue ending that says a click
/// ends the line or closes the outline.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Promise {
    /// On a point of another outline: "... The point goes on Point N ..., and the line ends there".
    EndsOnPoint,
    /// On a point of another outline where the last corner lies exactly: "... A click here puts
    /// the last corner on Point N ..., and ends the line".
    JoinsExact,
    /// The same where it lies within rounding (a typed length and angle from the outline's other
    /// open end, as the designer's).
    JoinsNear,
    /// On the first corner, the field blank: "... A click here closes the outline".
    Closes,
    /// A size typed whose end is the first corner: "... The typed size closes the outline on its
    /// first corner"; the click is its Return (N-147).
    TypedCloses,
}

const A4: P2 = [-10., 20.];
const POINT: P2 = [30., 2.];
const OTHER_END: P2 = [50., -10.];

/// A path (30, 2), (40, 10), (50, -10), kept open; a chain from A4 (from its other open end for
/// `JoinsNear`) whose last corner is made as `made`
/// says, and the pointer and field brought to where the cue says `promise`. Returns the window
/// and the place the act's corner goes.
fn promise_set_up(promise: Promise, made: Made) -> (Cx, App, ItemId, P2) {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, POINT);
    click(&mut cx, &mut app, [40., 10.]);
    click(&mut cx, &mut app, OTHER_END);
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    line_tool(&mut cx, &mut app);
    // The designer's chain ran from one open end of an outline to the other: there the click's
    // segment of 0 mm left the outline too few different corners.
    if promise == Promise::JoinsNear {
        click(&mut cx, &mut app, OTHER_END);
    } else {
        click(&mut cx, &mut app, A4);
        click(&mut cx, &mut app, [10., 20.]);
    }
    // The last corner: clicked there, or typed to land there from (10, 20) with the pointer `toward`.
    let last = |cx: &mut Cx, app: &mut App, at: P2, typed: &str, toward: P2| match made {
        Made::Clicked => { press_as(cx, app, at, Snap::Free, false); }
        Made::Typed => {
            hover(cx, app, toward);
            type_in(cx, app, typed);
            // To exercise the later click, deliberately leave the typed end free.
            if matches!(promise, Promise::JoinsExact | Promise::JoinsNear) {
                app.size_returned(cx, typed, true);
            } else {
                return_in_field(cx, app, typed);
            }
        }
    };
    let target = match promise {
        Promise::EndsOnPoint | Promise::Closes => {
            last(&mut cx, &mut app, [10., 40.], "20", [10., 30.]);
            let target = if promise == Promise::Closes { A4 } else { POINT };
            hover(&mut cx, &mut app, AWAY);
            hover(&mut cx, &mut app, target);
            target
        }
        Promise::JoinsExact => {
            click(&mut cx, &mut app, [10., 2.]);
            hover(&mut cx, &mut app, [10., 2.]);
            last(&mut cx, &mut app, POINT, &(POINT[0] - 10.).to_string(), [20., 2.]);
            hover(&mut cx, &mut app, AWAY);
            hover(&mut cx, &mut app, POINT);
            POINT
        }
        Promise::JoinsNear => {
            // From the other open end to (30, 2) by a length and an angle: within rounding of
            // the point.
            let (dx, dy) = (POINT[0] - OTHER_END[0], POINT[1] - OTHER_END[1]);
            let typed = format!("{} {}", dx.hypot(dy), dy.atan2(dx).to_degrees());
            let at = match made { Made::Clicked => [POINT[0] + 1e-9, POINT[1]], Made::Typed => POINT };
            last(&mut cx, &mut app, at, &typed, [40., -4.]);
            hover(&mut cx, &mut app, AWAY);
            hover(&mut cx, &mut app, POINT);
            POINT
        }
        Promise::TypedCloses => {
            last(&mut cx, &mut app, [10., 40.], "20", [10., 30.]);
            click(&mut cx, &mut app, [-10., 40.]);
            hover(&mut cx, &mut app, [-10., 30.]);
            type_in(&mut cx, &mut app, "20");
            A4
        }
    };
    (cx, app, id, target)
}

/// N-157, ruling 4: what the cue promises the click does. Every cue ending that says a click
/// ends the line or closes the outline, after a clicked and after a typed last corner, against
/// the click, read from the document. `main` cued "Segment 0 mm ... and the line ends there"
/// after a typed end on a point and the click refused "A path needs at least three different
/// corners" (by-hand session 12, finding 4).
#[test]
fn every_cue_that_ends_or_closes_is_what_its_click_does() {
    let promises = [Promise::EndsOnPoint, Promise::JoinsExact, Promise::JoinsNear, Promise::Closes, Promise::TypedCloses];
    let mut cells = 0;
    let mut failures = Vec::new();
    for promise in promises {
        for made in [Made::Clicked, Made::Typed] {
            cells += 1;
            let result = std::panic::catch_unwind(|| {
                let (mut cx, mut app, id, target) = promise_set_up(promise, made);
                let said = status(&cx, &app);
                let words = match promise {
                    Promise::EndsOnPoint => ", and the line ends there",
                    Promise::JoinsExact | Promise::JoinsNear => ", and ends the line",
                    Promise::Closes => "A click here closes the outline",
                    Promise::TypedCloses => "The typed size closes the outline on its first corner",
                };
                if !said.contains(words) { return Err(format!("the cue {said:?}")); }
                let pointer = drawing(&app).pointer().unwrap();
                let done = press(&mut cx, &mut app, pointer, false);
                if in_progress(&app) { return Err(format!("the chain is open after the click: {done:?}")); }
                let chain = lines(&app, id);
                let (_, end, held) = *chain.last().unwrap();
                match promise {
                    Promise::Closes | Promise::TypedCloses => {
                        if !(done.starts_with("Outline added") || done == "Added closed outline") || !near(end, target, 1e-6) {
                            return Err(format!("the click said {done:?}; last side ends at {end:?}"));
                        }
                    }
                    _ => if !near(end, target, 1e-6) || !held {
                        return Err(format!("the click said {done:?}; last side ends at {end:?}, held {held}"));
                    }
                }
                Ok(())
            }).unwrap_or_else(|_| Err("panicked".into()));
            if let Err(why) = result { failures.push(format!("{promise:?} after a {made:?} corner: {why}")); }
        }
    }
    assert_eq!(cells, 10);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// N-157, ruling 4: the Coincident tool's second click where two points lie takes the one not
/// yet picked. Two ends at one place (a typed end on a point, not joined), and a free point on the
/// origin. `main` answered the second click "No outline selected".
#[test]
fn coincident_s_second_click_at_one_place_takes_the_other_point() {
    for (case, at) in [("two ends", [30., 0.]), ("the origin", [0., 0.])] {
        let (mut cx, mut app, id) = open();
        if case == "two ends" {
            click(&mut cx, &mut app, [30., 0.]);
            click(&mut cx, &mut app, [40., 10.]);
            app.sketch_key(&mut cx, KeyCode::Escape, false);
            line_tool(&mut cx, &mut app);
            click(&mut cx, &mut app, [0., 40.]);
            hover(&mut cx, &mut app, [20., 20.]);
            type_in(&mut cx, &mut app, "50 -53.13010235415598");
            app.size_returned(&mut cx, "50 -53.13010235415598", true); // Alt leaves two ends.
            finish(&mut cx, &mut app);
        } else {
            assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(crate::SketchTool::Point))));
            press_as(&mut cx, &mut app, at, Snap::Free, false);
        }
        let count = |app: &App| app.s.doc.sketch_geometry(id).unwrap().constraints.iter()
            .filter(|(_, c)| matches!(c, Constraint::Coincident(..))).count();
        let before = count(&app);
        assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Constrain(crate::dimensions::Command::Coincident))));
        let first = press_as(&mut cx, &mut app, at, Snap::Free, false);
        assert!(first.starts_with("Selected "), "{case}: {first}");
        let second = press_as(&mut cx, &mut app, at, Snap::Free, false);
        assert!(second.starts_with("Coincident added"), "{case}: {second}");
        assert_eq!(count(&app), before + 1, "{case}");
    }
}

/// N-157, ruling 5a: a size typed with the pointer on the first corner, whose end is that corner:
/// the cue says so (the changelog's claim), and the click closes the outline. `main` said only
/// "Segment 30 mm, vertical, 4 corners".
#[test]
fn a_size_typed_on_the_first_corner_says_it_closes_the_outline() {
    let (mut cx, mut app, _) = open();
    for p in [[0., 0.], [40., 0.], [40., 30.], [0., 30.]] { click(&mut cx, &mut app, p); }
    hover(&mut cx, &mut app, [0., 0.]);
    type_in(&mut cx, &mut app, "30");
    assert_eq!(status(&cx, &app), "Segment 30 mm, vertical, 4 corners. The typed size closes the outline on its first corner");
    assert!(press(&mut cx, &mut app, [0., 0.], false).starts_with("Outline added"));
}

/// N-157, ruling 5b: within the view's 8 px of the last corner the words say how to go on, and a
/// size typed there goes the way the pointer is from the corner. The view reports the snapped
/// place (the corner) and the pointer's own. `main` said "move the pointer to the next corner"
/// and made the 2 mm at 0 degrees, (22, -20).
#[test]
fn within_reach_of_the_last_corner_a_typed_size_goes_the_pointer_s_way() {
    let (mut cx, mut app, id) = open();
    click(&mut cx, &mut app, [0., -20.]);
    click(&mut cx, &mut app, [20., -20.]);
    hover(&mut cx, &mut app, AWAY);
    app.sketch_hover_at(&mut cx, [20., -22.], [20., -20.], Snap::Grid, REACH);
    assert_eq!(status(&cx, &app), "2 corners. A click here places nothing: move the pointer farther from the corner, zoom in, or type a length");
    type_in(&mut cx, &mut app, "2");
    assert_eq!(status(&cx, &app), "Segment 2 mm, vertical, 2 corners");
    return_in_field(&mut cx, &mut app, "2");
    finish(&mut cx, &mut app);
    let chain = lines(&app, id);
    assert!(near(chain[1].1, [20., -22.], 1e-9), "{chain:?}");
}

/// N-160, ruling 4 (review AF's F5): there the pointer a fraction of a pixel off the axis through
/// the corner goes along it, squared as every typed segment is. 2 mm below the corner and 0.1 mm
/// (a third of a pixel) to the side went at -87.18 degrees; 0.6 mm (2 pixels) to the side it
/// still goes the pointer's way.
#[test]
fn within_reach_of_the_last_corner_a_typed_size_a_pixel_off_an_axis_goes_along_it() {
    for (pointer, said, end) in [([20.1, -22.], "Segment 2 mm, vertical, 2 corners", [20., -22.]),
        ([19.9, -22.], "Segment 2 mm, vertical, 2 corners", [20., -22.]),
        ([22., -20.1], "Segment 2 mm, horizontal, 2 corners", [22., -20.])] {
        let (mut cx, mut app, id) = open();
        click(&mut cx, &mut app, [0., -20.]);
        click(&mut cx, &mut app, [20., -20.]);
        hover(&mut cx, &mut app, AWAY);
        app.sketch_hover_at(&mut cx, pointer, [20., -20.], Snap::Grid, REACH);
        type_in(&mut cx, &mut app, "2");
        assert_eq!(status(&cx, &app), said, "{pointer:?}");
        return_in_field(&mut cx, &mut app, "2");
        finish(&mut cx, &mut app);
        let chain = lines(&app, id);
        assert!(near(chain[1].1, end, 1e-9), "{pointer:?}: {chain:?}");
    }
    let (mut cx, mut app, _) = open();
    click(&mut cx, &mut app, [0., -20.]);
    click(&mut cx, &mut app, [20., -20.]);
    hover(&mut cx, &mut app, AWAY);
    app.sketch_hover_at(&mut cx, [20.6, -22.], [20., -20.], Snap::Grid, REACH);
    type_in(&mut cx, &mut app, "2");
    assert!(status(&cx, &app).contains(" degrees"), "{}", status(&cx, &app));
}

/// Ruling 5b's edge: nearer than 2 of the 8 pixels the pointer still rests where it clicked, and
/// the rounding of that click is no direction: a size typed there goes at 0 degrees, as before.
/// Nor does the rule turn a Rectangle typed at its first corner (the v0.10 demo's funnel: "20 20"
/// at (-10, -10) is drawn up and to the right).
#[test]
fn a_size_typed_where_the_pointer_rests_on_the_corner_goes_as_before() {
    let (mut cx, mut app, _) = open();
    click(&mut cx, &mut app, [0., -20.]);
    click(&mut cx, &mut app, [20., -20.]);
    app.sketch_hover_at(&mut cx, [20.3, -20.2], [20., -20.], Snap::Grid, REACH);
    type_in(&mut cx, &mut app, "2");
    assert_eq!(status(&cx, &app), "Segment 2 mm at 0 degrees, 2 corners");
    let (mut cx, mut app, id) = open();
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(crate::SketchTool::Rectangle))));
    click(&mut cx, &mut app, [-10., -10.]);
    app.sketch_hover_at(&mut cx, [-11., -11.], [-10., -10.], Snap::Grid, REACH);
    type_in(&mut cx, &mut app, "20 20");
    return_in_field(&mut cx, &mut app, "20 20");
    let g = app.s.doc.sketch_geometry(id).unwrap();
    let mut corners: Vec<P2> = g.points.iter().filter(|(k, _)| !crate::features::sketch(&app.s.doc, id).unwrap().is_datum_point(*k)).map(|(_, p)| *p).collect();
    corners.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(corners, [[-10., -10.], [-10., 10.], [10., -10.], [10., 10.]]);
}


/// Ruling 4 on the window, where the view snaps the pointer to the chain's own last corner (the
/// point lying there is as near, or farther by rounding): the cue still finds the point and the
/// click joins it. By-hand finding 4 again on the hidden window: the cue said a click places
/// nothing there, and it did.
#[test]
fn a_point_under_the_last_corner_is_joined_where_the_view_snapped_to_the_corner() {
    let (mut cx, mut app, id, _) = promise_set_up(Promise::JoinsExact, Made::Typed);
    let corner = Snap::Point(drawing(&app).corners.len() + 50);
    hover(&mut cx, &mut app, AWAY);
    let said = hover_as(&mut cx, &mut app, POINT, corner);
    assert!(said.ends_with("A click here puts the last corner on Point 1, at (30, 2), and ends the line"), "{said}");
    let done = press_as(&mut cx, &mut app, POINT, corner, false);
    assert!(!in_progress(&app), "{done}");
    let (_, end, held) = *lines(&app, id).last().unwrap();
    assert!(near(end, POINT, 1e-9) && held, "{end:?} {held}");
}

#[path = "typed_ends_tests.rs"]
mod typed_ends;
