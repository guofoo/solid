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

const REACH: f64 = 8. / 3.288;
const KEY: &str = "; hold Alt to place it free";

fn viewport(cx: &mut Cx, app: &mut App, action: ViewportAction) {
    let view = app.ui.solid_viewport(cx, ids!(viewport));
    let actions = cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), action));
    app.handle_actions(cx, &actions);
}

fn status(cx: &Cx, app: &App) -> String {
    app.ui.label(cx, ids!(status)).text()
}

fn hover_as(cx: &mut Cx, app: &mut App, at: P2, snap: Snap) -> String {
    viewport(cx, app, ViewportAction::SketchHover { point: at, snap, reach: REACH });
    status(cx, app)
}

fn hover(cx: &mut Cx, app: &mut App, at: P2) -> String {
    hover_as(cx, app, at, Snap::Grid)
}

/// A press where the pointer rests, without a move: `double` is the event's own count.
fn press_as(cx: &mut Cx, app: &mut App, at: P2, snap: Snap, double: bool) -> String {
    viewport(cx, app, ViewportAction::SketchClick { point: at, raw: at, reach: REACH, snap, additive: false, double });
    status(cx, app)
}

fn press(cx: &mut Cx, app: &mut App, at: P2, double: bool) -> String {
    press_as(cx, app, at, Snap::Grid, double)
}

/// A click as a hand makes it: the move, then the press.
fn click(cx: &mut Cx, app: &mut App, at: P2) -> String {
    hover(cx, app, at);
    press(cx, app, at, false)
}

fn type_in(cx: &mut Cx, app: &mut App, text: &str) {
    let input = app.ui.text_input(cx, ids!(sketch_size));
    input.set_text(cx, text);
    let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), TextInputAction::Changed(text.into())));
    app.handle_actions(cx, &actions);
}

fn return_in_field(cx: &mut Cx, app: &mut App, text: &str) {
    let input = app.ui.text_input(cx, ids!(sketch_size));
    let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), TextInputAction::Returned(text.into(), Default::default())));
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

fn drawing(app: &App) -> &super::Drawing {
    &app.s.editor.as_ref().unwrap().drawing
}

fn in_progress(app: &App) -> bool {
    app.s.editor.as_ref().is_some_and(|e| e.drawing.in_progress())
}

/// Escape until no chain is in work: a text first, then the chain kept as an open path.
fn finish(cx: &mut Cx, app: &mut App) {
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

fn near(p: P2, q: P2, by: f64) -> bool {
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
struct Cue {
    status: String,
    end: Option<P2>,
}

fn cue(cx: &Cx, app: &App) -> Cue {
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
            // The two-degree corner is moved onto its axis when the chain is added (known, N-150).
            let slack = if place == Place::AfterSquared { 1. } else { 1e-6 };
            if !near(a, from, slack) || !near(b, end, slack) { return fail(format!("made {a:?}-{b:?}, cued {from:?}-{end:?}")); }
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
