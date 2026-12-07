//! N-144, rule 1: the preview is the segment the next act makes, and the status says it. The
//! table is generated from the lists that define the class: the text of the Size field (nothing,
//! a length, a length and an angle, a length in other units, text that cannot be read), the zoom,
//! and where the pointer is (steps off an axis, how far along it, which axis). Each cell is built
//! through the tool, and asserts on the segment the act made: its end and its relation against a
//! hand figure, the preview's end against the made end, and the status word for word against an
//! oracle written from the made segment alone.
use super::*;
use solid_engine::{Constraint, Plane};
use solid_model::{Document, ItemId};

/// The Size field's text, and what Return (or a click, for nothing) makes of it by hand.
const TEXTS: [&str; 8] = ["", "50", "20 45", "20 3", "20 0", "20 90", "0.5in", "abc"];

/// 3.29 px/mm, the designer's window, and 10 px/mm: which pointers a typed length takes as
/// square (8 px of the axis, or 2 degrees), by steps off and distance along.
const ZOOMS: [(f64, [[bool; 4]; 3]); 2] = [
    (3.29, [[true; 4], [true; 4], [false; 4]]),
    (10., [[false, false, true, true], [false, false, false, true], [false; 4]]),
];
const OFF_STEPS: [f64; 3] = [1., 2., 4.];
const ALONG: [f64; 4] = [10., 18., 30., 60.];
/// A click is square within 2 degrees at any zoom.
const CLICK_IN_REACH: [[bool; 4]; 3] = [[false, false, true, true], [false, false, false, true], [false; 4]];

#[derive(Debug, PartialEq, Clone, Copy)]
enum Dir {
    H,
    V,
}

/// What one act made: the status before it, the preview's next segment's end, and the line made
/// (its end and its direction relation), or the words Return said instead.
#[derive(Debug)]
struct Cell {
    /// A click with no text: its own refusals are not said before it.
    clicked: bool,
    /// The field's text after the act: emptied by an act that made something, kept by one
    /// that did not (N-147).
    field_after: String,
    /// The act was Return: its refusal is said before it with the way out (N-148).
    returned: bool,
    /// A double click left the chain open (it must end it, N-148).
    left_open: bool,
    status: String,
    shown: Option<P2>,
    made: Result<(P2, Option<Dir>), String>,
}

fn made_line(doc: &Document, id: ItemId) -> (P2, Option<Dir>) {
    let g = doc.sketch_geometry(id).unwrap();
    let (curve, line) = g.curves.iter().find(|(_, c)| matches!(c, solid_engine::Curve::Line { .. })).unwrap();
    let (_, b) = line.ends().unwrap();
    let end = g.points.iter().find(|(k, _)| *k == b).unwrap().1;
    let dirs: Vec<Dir> = g.constraints.iter().filter_map(|(_, c)| match *c {
        Constraint::Horizontal(k) if k == *curve => Some(Dir::H),
        Constraint::Vertical(k) if k == *curve => Some(Dir::V),
        _ => None,
    }).collect();
    assert!(dirs.len() <= 1, "{dirs:?}");
    (end, dirs.first().copied())
}

/// The act that follows the cue: a click at the pointer, or Return in the field.
#[derive(Debug, PartialEq, Clone, Copy)]
enum By {
    Click,
    Return,
    /// A click, then the second click of a double click: the end of the chain (N-148).
    DoubleClick,
}

/// The acts there are for a text: with none, a click (Return with none closes or ends the
/// outline); with one, a click or Return, which make the same segment (N-147).
fn acts(text: &str) -> &'static [By] {
    if text.trim().is_empty() { &[By::Click, By::DoubleClick] } else { &[By::Click, By::Return, By::DoubleClick] }
}

/// From the origin, with the Size field holding `text` and the pointer at `pointer`: the cue, and
/// what the next act then makes.
fn act(reach: f64, free: bool, pointer: P2, text: &str) -> Cell {
    act_by(reach, free, pointer, text, if text.trim().is_empty() { By::Click } else { By::Return })
}

fn act_by(reach: f64, free: bool, pointer: P2, text: &str, by: By) -> Cell {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let mut d = Drawing::default();
    d.set_reach(reach, free);
    assert_eq!(d.place([0., 0.], 0.1, Placement::default()), Effect::Preview);
    d.set_field(text);
    d.hover(pointer);
    let status = d.status();
    let shown = d.preview().outlines.iter().map(|o| match o {
        Outline::Path { segments, .. } => match segments[..] { [Segment::Line { to }] => to, _ => panic!("{o:?}") },
        _ => panic!("{o:?}"),
    }).collect::<Vec<_>>();
    assert!(shown.len() <= 1);
    let mut left_open = false;
    let effect = match by {
        By::Click => d.place(pointer, 0.1, Placement { point: None, free }),
        By::DoubleClick => {
            // As the window takes it: the first press a click, the second `double_click_line`
            // or, where that does nothing, a click again.
            let first = d.place(pointer, 0.1, Placement { point: None, free });
            let second = d.double_click_line().unwrap_or_else(|| d.place(pointer, 0.1, Placement { point: None, free }));
            match (first, second) {
                // The ended chain, committed as the window commits the second click.
                (Effect::Preview, ended @ Effect::Path { .. }) => ended,
                (Effect::Preview, _) => { left_open = true; Effect::Preview }
                (first, _) => first,
            }
        }
        By::Return => {
            // The window empties the field after a Return that made something (`size_action`).
            let effect = d.typed_with(text, free);
            if !matches!(effect, Effect::Say(_)) { d.set_field(""); }
            effect
        }
    };
    let field_after = d.field.clone();
    let made = match effect {
        Effect::Preview => {
            let effect = d.escape();
            d.commit(&mut doc, id, effect);
            Ok(made_line(&doc, id))
        }
        ended @ Effect::Path { .. } => {
            d.commit(&mut doc, id, ended);
            assert!(!d.in_progress());
            Ok(made_line(&doc, id))
        }
        Effect::Say(words) => Err(words),
        other => panic!("{other:?}"),
    };
    Cell { clicked: text.trim().is_empty() && by != By::Return, returned: by == By::Return, left_open, field_after, status, shown: shown.first().copied(), made }
}

/// The status of a segment, from the made segment alone: from the origin to `end`, with its
/// relation.
fn oracle(end: P2, dir: Option<Dir>) -> String {
    let n = crate::fields::show_number;
    let length = n(end[0].hypot(end[1]));
    match dir {
        Some(Dir::H) => format!("Segment {length} mm, horizontal, 1 corner"),
        Some(Dir::V) => format!("Segment {length} mm, vertical, 1 corner"),
        None => format!("Segment {length} mm at {} degrees, 1 corner", n(end[1].atan2(end[0]).to_degrees())),
    }
}

fn near(p: P2, q: P2) -> bool {
    (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6
}

/// The cell's own checks: the preview's end is the made end, and the status is the oracle's
/// words for the made segment (or, where Return makes nothing, its own words and no preview).
fn agrees(cell: &Cell, text: &str) -> Result<(), String> {
    let field = if cell.made.is_ok() { "" } else { text };
    if cell.field_after != field { return Err(format!("the field holds {:?} after the act, not {field:?}", cell.field_after)); }
    if cell.left_open { return Err("the double click left the chain open".into()); }
    match &cell.made {
        Ok((end, dir)) => {
            if !cell.shown.is_some_and(|s| near(s, *end)) { return Err(format!("preview {:?}, made {end:?}", cell.shown)); }
            let want = oracle(*end, *dir);
            if cell.status != want { return Err(format!("status {:?}, the made segment says {want:?}", cell.status)); }
        }
        // A click on the corner it starts from makes nothing; the cue says the click's own
        // words and draws no segment (N-149, rule 2; it said "Segment 0 mm").
        Err(words) if cell.clicked => {
            if cell.status != *words { return Err(format!("status {:?} for a click that says {words:?}", cell.status)); }
            if cell.shown.is_some() { return Err(format!("a preview {:?} where a click makes nothing", cell.shown)); }
        }
        Err(words) => {
            if cell.shown.is_some() { return Err(format!("a preview {:?} where Return makes nothing", cell.shown)); }
            let said = if cell.returned { super::next::refused(words) } else { words.clone() };
            if cell.status != said { return Err(format!("status {:?}, the act says {said:?}", cell.status)); }
        }
    }
    Ok(())
}

#[test]
fn the_preview_and_the_status_are_the_segment_the_next_act_makes() {
    let mut cells = 0;
    let mut failures = Vec::new();
    for text in TEXTS {
      for &by in acts(text) {
        for (px_per_mm, typed_in_reach) in ZOOMS {
            let reach = 8. / px_per_mm;
            for (s, steps) in OFF_STEPS.into_iter().enumerate() {
                for (a, along) in ALONG.into_iter().enumerate() {
                    for (axis, pointer, unit) in [(Dir::H, [along, steps], [1., 0.]), (Dir::V, [steps, -along], [0., -1.])] {
                        cells += 1;
                        let cell = act_by(reach, false, pointer, text, by);
                        // By hand: what the act makes.
                        let along_pointer = |length: f64, square: bool| {
                            let towards = if square { unit } else { [pointer[0] / pointer[0].hypot(pointer[1]), pointer[1] / pointer[0].hypot(pointer[1])] };
                            ([length * towards[0], length * towards[1]], square.then_some(axis))
                        };
                        let polar = |degrees: f64| {
                            let (sin, cos) = f64::to_radians(degrees).sin_cos();
                            [20. * cos, 20. * sin]
                        };
                        let want: Result<(P2, Option<Dir>), ()> = match text {
                            "" => {
                                let square = CLICK_IN_REACH[s][a];
                                Ok((if square { [unit[0] * along, unit[1] * along] } else { pointer }, square.then_some(axis)))
                            }
                            "50" => Ok(along_pointer(50., typed_in_reach[s][a])),
                            "0.5in" => Ok(along_pointer(12.7, typed_in_reach[s][a])),
                            "20 45" => Ok((polar(45.), None)),
                            "20 3" => Ok((polar(3.), None)),
                            "20 0" => Ok(([20., 0.], Some(Dir::H))),
                            "20 90" => Ok(([0., 20.], Some(Dir::V))),
                            _ => Err(()),
                        };
                        let by_hand = match (&cell.made, want) {
                            (Ok((end, dir)), Ok((want_end, want_dir))) if near(*end, want_end) && *dir == want_dir => Ok(()),
                            (Err(_), Err(())) => Ok(()),
                            (made, want) => Err(format!("made {made:?}, by hand {want:?}")),
                        };
                        if let Err(why) = by_hand.and_then(|()| agrees(&cell, text)) {
                            failures.push(format!("{text:?} by {by:?} at {px_per_mm} px/mm, {steps} off at {along} mm, {axis:?}: {why}"));
                        }
                    }
                }
            }
        }
      }
    }
    // 48 pointers by: a click and a double click for each of the 8 texts, and Return for the 7
    // that are not blank.
    assert_eq!(cells, 1104);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// Review AF's second report, section 3, row by row (its scale 3.288 px/mm; the line starts at
/// the origin; the pointer at (30, 2) mm unless the row says otherwise).
fn row(reach: f64, free: bool, pointer: P2, text: &str, status: &str, made: Result<(P2, Option<Dir>), &str>) {
    let cell = act(reach, free, pointer, text);
    assert_eq!(cell.status, status, "{text:?} at {pointer:?}");
    match (&cell.made, made) {
        (Ok((end, dir)), Ok((want, want_dir))) => {
            assert!((end[0] - want[0]).abs() < 5e-4 && (end[1] - want[1]).abs() < 5e-4, "made {end:?}, want {want:?}");
            assert_eq!(*dir, want_dir);
        }
        (Err(words), Err(want)) => assert_eq!(words, want),
        (made, want) => panic!("made {made:?}, want {want:?}"),
    }
    agrees(&cell, text).unwrap();
}

const AF: f64 = 8. / 3.288;

#[test]
fn af_row_clicked() {
    row(AF, false, [30., 2.], "", "Segment 30.067 mm at 3.814 degrees, 1 corner", Ok(([30., 2.], None)));
}

#[test]
fn af_row_50_typed_says_50_and_draws_50() {
    row(AF, false, [30., 2.], "50", "Segment 50 mm, horizontal, 1 corner", Ok(([50., 0.], Some(Dir::H))));
}

#[test]
fn af_row_5_typed_then_deleted() {
    row(AF, false, [30., 2.], "", "Segment 30.067 mm at 3.814 degrees, 1 corner", Ok(([30., 2.], None)));
}

#[test]
fn af_row_50_typed_pointer_moved_out_of_reach() {
    row(AF, false, [30., 5.], "50", "Segment 50 mm at 9.462 degrees, 1 corner", Ok(([49.32, 8.22], None)));
}

#[test]
fn af_row_alt_held_while_hovering_50_typed() {
    row(AF, true, [30., 2.], "50", "Segment 50 mm at 3.814 degrees, 1 corner", Ok(([49.889, 3.326], None)));
}

#[test]
fn af_row_pointer_snapped_onto_the_start() {
    // On the only corner, which is the last: a click places nothing, and the cue says so
    // (N-149, rule 2; it said "Segment 0 mm" and the click "needs at least three corners").
    let stay = super::next::stay(1);
    row(AF, false, [0., 0.], "", &stay, Err(&stay))
}

#[test]
fn af_row_pointer_snapped_onto_the_start_20_typed() {
    row(AF, false, [0., 0.], "20", "Segment 20 mm at 0 degrees, 1 corner", Ok(([20., 0.], None)));
}

/// Zoomed out, 100 px = 248 mm: the reach is 19.84 mm.
#[test]
fn af_row_zoomed_out_300_along_15_up() {
    let reach = 8. * 2.48;
    row(reach, false, [300., 15.], "", "Segment 300.375 mm at 2.862 degrees, 1 corner", Ok(([300., 15.], None)));
    row(reach, false, [300., 15.], "50", "Segment 50 mm, horizontal, 1 corner", Ok(([50., 0.], Some(Dir::H))));
}

#[test]
fn af_row_zoomed_out_50_along_15_up() {
    let reach = 8. * 2.48;
    row(reach, false, [50., 15.], "", "Segment 52.202 mm at 16.699 degrees, 1 corner", Ok(([50., 15.], None)));
    row(reach, false, [50., 15.], "50", "Segment 50 mm, horizontal, 1 corner", Ok(([50., 0.], Some(Dir::H))));
}

#[test]
fn af_row_20_45_typed_says_45_degrees() {
    row(AF, false, [30., 2.], "20 45", "Segment 20 mm at 45 degrees, 1 corner", Ok(([14.142, 14.142], None)));
}

#[test]
fn af_row_20_3_typed_says_3_degrees() {
    row(AF, false, [30., 2.], "20 3", "Segment 20 mm at 3 degrees, 1 corner", Ok(([19.973, 1.047], None)));
}

/// Through the window: Alt going down is told to the window, and the cue follows it at once;
/// Return with Alt then makes what the cue said. Alt going up brings the square cue back.
#[test]
fn af_row_alt_pressed_before_return_turns_the_cue_at_once() {
    use crate::tests::widget_tree_without_a_window;
    use crate::{Command, features::SketchCommand};
    use makepad_widgets::*;
    use solid_viewport::{Snap, SolidViewportWidgetRefExt, ViewportAction};
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.new_sketch(solid_engine::Plane::Xy);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(SketchTool::Line))));
    let id = app.s.editor.as_ref().unwrap().id;
    let view = |cx: &mut Cx, app: &mut crate::App, action: ViewportAction| {
        let uid = app.ui.solid_viewport(cx, ids!(viewport)).widget_uid();
        let actions = cx.capture_actions(|cx| cx.widget_action(uid, action));
        app.handle_actions(cx, &actions);
    };
    let status = |cx: &Cx, app: &crate::App| app.ui.label(cx, ids!(status)).text();
    view(&mut cx, &mut app, ViewportAction::SketchHover { point: [0., 0.], snap: Snap::Grid, reach: AF });
    view(&mut cx, &mut app, ViewportAction::SketchClick { point: [0., 0.], raw: [0., 0.], reach: AF, snap: Snap::Grid, additive: false, double: false });
    view(&mut cx, &mut app, ViewportAction::SketchHover { point: [30., 2.], snap: Snap::Grid, reach: AF });
    let field = |cx: &mut Cx, app: &mut crate::App, action: TextInputAction| {
        let input = app.ui.text_input(cx, ids!(sketch_size));
        if let TextInputAction::Changed(text) = &action { input.set_text(cx, text); }
        let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), action));
        app.handle_actions(cx, &actions);
    };
    field(&mut cx, &mut app, TextInputAction::Changed("50".into()));
    assert_eq!(status(&cx, &app), "Segment 50 mm, horizontal, 1 corner");
    let alt = |down: bool| {
        let key = KeyEvent { key_code: KeyCode::Alt, modifiers: KeyModifiers { alt: down, ..Default::default() }, is_repeat: false, time: 0. };
        if down { Event::KeyDown(key) } else { Event::KeyUp(key) }
    };
    app.handle_event(&mut cx, &alt(true));
    assert_eq!(status(&cx, &app), "Segment 50 mm at 3.814 degrees, 1 corner");
    app.handle_event(&mut cx, &alt(false));
    assert_eq!(status(&cx, &app), "Segment 50 mm, horizontal, 1 corner");
    app.handle_event(&mut cx, &alt(true));
    let modifiers = KeyModifiers { alt: true, ..Default::default() };
    field(&mut cx, &mut app, TextInputAction::Returned("50".into(), modifiers));
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    let (end, dir) = made_line(&app.s.doc, id);
    assert!((end[0] - 49.889).abs() < 5e-4 && (end[1] - 3.326).abs() < 5e-4, "{end:?}");
    assert_eq!(dir, None);
}
