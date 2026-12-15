//! toolwrap1 (by-hand 16, finding 8; N-357, N-376): from a stated least width, at the height
//! the window opens with (its title bar counted), every control of every stack of bars that
//! can stand together is whole on the window and can be pressed. Where one row does not hold
//! a toolbar's buttons it takes another row, in the same order, and the view gives the height;
//! at a width where one row holds them nothing moves.
//!
//! The table is generated from the window's own lists: the bars of the column above the view
//! (`TABLE_BARS`: the toolbars `layout::WRAPPING_BARS`, the strips of the working files and the
//! prompts' rows; `every_child_of_the_column_above_the_view_is_a_bar_of_the_table` reads the
//! column from the layout), each walked for the buttons, check boxes and fields it shows, in
//! every stack (`states`: each mode's bars, with Section on and off, and in a part with each
//! question; a sketch on a part's face under each of the four sentences its bar can say; each
//! with the recovery offer, Recent, both or neither, at a named content;
//! `the_stacks_are_every_set_of_bars_that_can_stand_together` holds the list to the program's
//! routes), by every whole width from `LEAST` to 600 and every 20 from there to 1400, in the
//! body a window 820 high gives. What it asserts is what was drawn:
//! each rectangle as the layout placed it.
use super::*;
use crate::layout::WRAPPING_BARS;
use crate::measurement::Tool;
use crate::patterns::PatternTool;
use crate::sketch_copies::CopyTool;
use makepad_widgets::ui_checks::UiCheckTarget;
use solid_engine::Engine;
use solid_viewport::Part;
use std::collections::{BTreeMap, BTreeSet};

/// The window opens 820 high, and on the owner's screen its title bar takes 32 of them: a
/// hidden window on Metal at 1320 by 820 draws New at y 35 and the view from 153 to 779, where
/// the body alone (this table's draw, and the headless backend) has New at 3 and the view from
/// 121; the status bar's line is at 792 in both. The body has 788.
const WINDOW_HEIGHT: f64 = 820.;
const TITLE_BAR: f64 = 32.;
const HEIGHT: f64 = WINDOW_HEIGHT - TITLE_BAR;
/// The width from which the view is shown (N-383), said in the changelog: the row under the
/// bars holds the Objects panel (230), a line (1), the view (the rest), a line (1) and the
/// Properties panel (250), so the view has the window's width less 482: none at 482, a point
/// at 483. The table finds it too: at every whole width from 200 the view has a width from
/// here and none below (`every_toolbar_button_is_whole_*`). From here every control of every
/// stack is asserted whole; below, each stack's least is measured and printed, and nothing is
/// claimed.
const LEAST: u32 = 483;
/// Every whole width is drawn up to here; above, every 20.
const WHOLE_TO: u32 = 600;
/// The bottom of the view: the status bar's line below it (main's 779 in a body 820 high).
const VIEW_BOTTOM: f64 = HEIGHT - 41.;

/// Every whole width from `LEAST` to `WHOLE_TO`, then every 20 to 1400: 158 widths.
fn widths() -> impl Iterator<Item = u32> {
    (LEAST..=WHOLE_TO).chain((WHOLE_TO + 20..=1400).step_by(20))
}

/// What the face sketch's bar can say (`App::refresh_part_ready`), each a state of the table.
const PART_READY: [&str; 4] = [
    "Fixed sketch: no snaps or dimensions to the part",
    "Pick a support edge or face",
    "Checking support edges",
    "Part references need an exact support body",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Mode { Part, Sketch, FaceSketch(usize) }

/// The questions that bring a bar of their own under the toolbars, each at a named content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Question {
    Plane,
    Mirror,
    /// Box 1 with a pattern built on it: two answers.
    Delete,
    /// The longest question a tracked part asks (review BM, second read, finding 1): Cut 1 of
    /// `bushing-built.solid` (by-hand 9), three answers under 155 characters of question.
    DeleteAlone,
}

impl Question {
    const ALL: [Question; 4] = [Question::Plane, Question::Mirror, Question::Delete, Question::DeleteAlone];
    /// The questions by their bars, for the routes: the three-answer question is Delete's bar.
    const ROUTES: [Question; 3] = [Question::Plane, Question::Mirror, Question::Delete];

    /// The controls its bar adds (main's window: Plane 61, Mirror 62, Delete 59 against the
    /// part's 57).
    fn controls(self) -> usize {
        match self { Question::Plane => 4, Question::Mirror => 5, Question::Delete => 2, Question::DeleteAlone => 3 }
    }
}

/// The part whose Cut 1 asks the three-answer question, and what it asks.
const BUSHING: &str = include_str!("../../../docs/notes/2026-12-04/by-hand-9/parts/bushing-built.solid");
const BUSHING_QUESTION: &str = "Delete Cut 1 and what is built on it: Hole 2? Revolve 2 and Sketch 2 go with them. Hole 2 is measured from an end of a round face that what goes may make";

/// The strips of the working files that stand at the top of the column whatever the mode: the
/// recovery offer and the Recent list, each at a named content (N-383).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Strips { offer: bool, recent: bool }

const NO_STRIPS: Strips = Strips { offer: false, recent: false };

impl Strips {
    const ALL: [Strips; 4] = [NO_STRIPS, Strips { offer: true, recent: false }, Strips { offer: false, recent: true }, Strips { offer: true, recent: true }];

    /// Open Recovered and Discard; a row for each of Recent's ten.
    fn controls(self) -> usize {
        2 * self.offer as usize + RECENT.len() * self.recent as usize
    }
}

/// The document whose recovery is offered, and Recent at its longest: ten rows (the list keeps
/// ten, `recent.rs`).
const OFFERED: &str = "machined-cover-plate-revision-two.solid";
const RECENT: [&str; 10] = [OFFERED, "bushing-built.solid", "pump-housing-rev-c.solid", "flange-with-six-holes.solid",
    "motor-mount-plate.solid", "keyway-shaft.solid", "hinge-leaf-left.solid", "bearing-cap.solid", "spacer.solid", "bracket.solid"];

/// The offer's words as the window says them for a copy written now, and Recent's rows.
fn offer_words() -> String {
    crate::recovery::offer_words(OFFERED, std::time::SystemTime::now())
}
fn recent_rows() -> Vec<String> {
    let entries: Vec<crate::recent::Entry> = RECENT.iter()
        .map(|name| crate::recent::Entry { path: std::path::Path::new("parts").join(name), missing: false }).collect();
    entries.iter().map(|e| e.label(&entries)).collect()
}

/// A stack of bars that can stand together: a mode's bars, Section's on or off, a question's,
/// the working files' strips.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct State { mode: Mode, section: bool, question: Option<Question>, strips: Strips }

const PART: State = State { mode: Mode::Part, section: false, question: None, strips: NO_STRIPS };
const SKETCH: State = State { mode: Mode::Sketch, section: false, question: None, strips: NO_STRIPS };
const FACE_SKETCH: State = State { mode: Mode::FaceSketch(1), section: false, question: None, strips: NO_STRIPS };

/// Every stack: each mode with Section off and on, and in a part each question with Section off
/// and on (a question in a sketch leaves the sketch), each with the strips in each of their
/// four ways (they stand with every stack: the program's routes, held by
/// `the_stacks_are_every_set_of_bars_that_can_stand_together`). 20 stacks by 4.
fn states() -> Vec<State> {
    let modes = [Mode::Part, Mode::Sketch, Mode::FaceSketch(0), Mode::FaceSketch(1), Mode::FaceSketch(2), Mode::FaceSketch(3)];
    let mut out = Vec::new();
    for strips in Strips::ALL {
        for mode in modes {
            for section in [false, true] {
                let questions: Vec<Option<Question>> = match mode {
                    Mode::Part => std::iter::once(None).chain(Question::ALL.map(Some)).collect(),
                    Mode::Sketch | Mode::FaceSketch(_) => vec![None],
                };
                out.extend(questions.into_iter().map(|question| State { mode, section, question, strips }));
            }
        }
    }
    out
}

impl State {
    /// The controls the toolbars show in this state (counted on main's window, by-hand
    /// widths' measurement: a part 57, a sketch 66, a sketch on a face 69, Section's bar 5
    /// more): a table that finds fewer has lost a toolbar, not passed.
    fn count(self) -> usize {
        let mode = match self.mode { Mode::Part => 57, Mode::Sketch => 66, Mode::FaceSketch(_) => 69 };
        mode + if self.section { 5 } else { 0 } + self.question.map_or(0, Question::controls) + self.strips.controls()
    }

    /// Main's frame at 1320 (`toolbar_wrap/main_1320.txt`, read off main's window at
    /// `3ef2c71c`) under this state's name; a face sketch's under the words main's window
    /// showed, the second.
    fn main_name(self) -> Option<&'static str> {
        if self.strips != NO_STRIPS { return None; }
        Some(match (self.mode, self.section, self.question) {
            (Mode::Part, false, None) => "part",
            (Mode::Part, true, None) => "section",
            (Mode::Part, false, Some(Question::Plane)) => "plane",
            (Mode::Part, false, Some(Question::Mirror)) => "mirror",
            (Mode::Part, false, Some(Question::Delete)) => "delete",
            (Mode::Sketch, false, None) => "sketch",
            (Mode::FaceSketch(1), false, None) => "faceSketch",
            _ => return None,
        })
    }

    fn with_section(self) -> State { State { section: true, ..self } }
}

fn press(app: &mut App, cx: &mut Cx, path: &[LiveId]) {
    let uid = app.ui.widget(cx, path).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
    app.handle_actions(cx, &actions);
}

fn built_box(app: &mut App, cx: &mut Cx) -> ItemId {
    app.command(cx, Command::Add(ShapeKind::Box));
    let id = app.s.inputs().rows()[0];
    app.s.accept_body(id, MeshEngine::new().build(&app.s.doc.solid_of(id).unwrap()));
    app.document_changed(cx);
    id
}

/// The window in `state`, by the commands a person uses (the face sketch by the state's own
/// Sketch on Face on a picked top face; its words then set to the state's sentence).
fn open(state: State) -> (Cx, App) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    set(state, &mut cx, &mut app);
    (cx, app)
}

fn set(state: State, cx: &mut Cx, app: &mut App) {
    let shown = |app: &App, cx: &Cx, path: &[LiveId]| app.ui.widget(cx, path).visible();
    if state.question == Some(Question::DeleteAlone) {
        app.s.doc = solid_model::Document::from_json(BUSHING).unwrap();
        app.document_changed(cx);
    }
    match state.mode {
        Mode::Part => {}
        Mode::Sketch => {
            app.command(cx, Command::Sketch(SketchCommand::New(Plane::Xy)));
            assert!(shown(app, cx, ids!(sketch_bar)));
        }
        Mode::FaceSketch(_) => {
            let body = built_box(app, cx);
            let mesh = app.s.bodies[&body].mesh.clone();
            let face = mesh.face_info.iter().position(|f| f.normal == Some([0., 1., 0.])).unwrap();
            app.s.pick_part(Some(PickedPart { body, part: Part::Face(face as u32), point: [0., 30., 0.], normal: [0., 1., 0.] }), false);
            app.s.sketch_on_face().unwrap();
            app.document_changed(cx);
            assert!(shown(app, cx, ids!(part_sketch_bar)) && shown(app, cx, ids!(part_ready)));
        }
    }
    if state.section {
        app.command(cx, Command::Section);
        assert!(shown(app, cx, ids!(section_bar)), "{state:?}: {}", app.status_text());
    }
    match state.question {
        None => {}
        Some(Question::Plane) => {
            app.command(cx, Command::Plane);
            assert!(shown(app, cx, ids!(plane_choice)), "{}", app.status_text());
        }
        Some(Question::Mirror) => {
            let id = built_box(app, cx);
            app.pick(cx, Some(id), false);
            app.command(cx, Command::Pattern(PatternTool::Mirror));
            assert!(shown(app, cx, ids!(mirror_choice)), "{}", app.status_text());
        }
        Some(Question::Delete) => {
            // Box 1 and a pattern built on it (main's window: Box, Mirror on the Front plane).
            let id = built_box(app, cx);
            app.s.doc.mirror(id, solid_model::Plane3::Xy, 0., true).unwrap();
            app.document_changed(cx);
            let boxed = app.s.doc.items().iter().find(|i| i.name == "Box 1").unwrap().id;
            app.pick(cx, Some(boxed), false);
            app.command(cx, Command::Delete);
            assert!(shown(app, cx, ids!(delete_prompt)), "{}", app.status_text());
        }
        Some(Question::DeleteAlone) => {
            let cut = app.s.doc.items().iter().find(|i| i.name == "Cut 1").unwrap().id;
            app.pick(cx, Some(cut), false);
            app.command(cx, Command::Delete);
            assert!(shown(app, cx, ids!(delete_prompt)), "{}", app.status_text());
            let answers = [ids!(delete_confirm), ids!(delete_alone), ids!(delete_cancel)].map(|b| app.ui.button(cx, b).text());
            assert_eq!(answers, ["Delete 4", "Delete Cut 1 only", "Cancel"]);
            assert_eq!(app.ui.label(cx, ids!(delete_question)).text(), BUSHING_QUESTION);
        }
    }
    let questions: [&[LiveId]; 3] = [ids!(plane_choice), ids!(mirror_choice), ids!(delete_prompt)];
    let question_shown = questions.iter().filter(|p| shown(app, cx, p)).count();
    assert_eq!(question_shown, state.question.is_some() as usize, "{state:?}");
    assert_eq!(shown(app, cx, ids!(sketch_bar)), state.mode != Mode::Part, "{state:?}");
    if let Mode::FaceSketch(words) = state.mode {
        app.ui.label(cx, ids!(part_ready)).set_text(cx, PART_READY[words]);
    }
    if state.strips != NO_STRIPS {
        let rows = recent_rows();
        app.show_working_files(cx, state.strips.offer.then(offer_words).as_deref(), state.strips.recent.then_some(rows.as_slice()));
        assert_eq!(shown(app, cx, ids!(recovery_offer)), state.strips.offer);
        assert_eq!(shown(app, cx, ids!(recent_files)), state.strips.recent);
    }
}

fn draw(target: &mut UiCheckTarget, app: &mut App, cx: &mut Cx, width: f64) {
    let body = app.ui.widget(cx, ids!(body));
    for _ in 0..3 {
        target.draw(cx, &body, dvec2(width, HEIGHT));
        app.refit_bar(cx);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind { Button, Check, Field }

#[derive(Clone, Debug)]
struct Control {
    bar: LiveId,
    id: LiveId,
    kind: Kind,
    uid: WidgetUid,
    /// Placed from the toolbar's right end where one row holds it (after main's filler, or a
    /// question's words that fill the row).
    from_right: bool,
    /// As wide as its strip (a row of Recent): its width is the window's, its height its own.
    fills: bool,
    rect: Rect,
}

impl Control {
    fn name(&self) -> String { format!("{}.{}", self.bar, self.id) }
}

/// The working files' strips: they stand at the top of the column, under the first toolbar.
const STRIPS: [&[LiveId]; 2] = [ids!(recent_files), ids!(recovery_offer)];
/// The questions' rows.
const PROMPTS: [&[LiveId]; 3] = [ids!(mirror_choice), ids!(plane_choice), ids!(delete_prompt)];

/// Every bar of the table: the wrapping toolbars, the strips, the prompts' rows.
fn table_bars() -> Vec<&'static [LiveId]> {
    WRAPPING_BARS.iter().chain(STRIPS.iter()).chain(PROMPTS.iter()).copied().collect()
}

/// The bars on the window, in the table's order.
fn bars(app: &App, cx: &Cx) -> Vec<(LiveId, WidgetRef)> {
    table_bars().into_iter()
        .map(|path| (path[0], app.ui.widget(cx, path)))
        .filter(|(_, bar)| bar.visible())
        .collect()
}

fn controls(app: &App, cx: &Cx) -> Vec<Control> {
    fn walk(cx: &Cx, bar: LiveId, from_right: bool, row: &WidgetRef, out: &mut Vec<Control>) {
        row.children(&mut |id, child| {
            if !child.visible() { return; }
            let kind = if child.borrow::<Button>().is_some() { Kind::Button }
                else if child.borrow::<CheckBox>().is_some() { Kind::Check }
                else if child.borrow::<TextInput>().is_some() { Kind::Field }
                else {
                    let right = from_right || [id!(view_run), id!(feature_run)].contains(&id);
                    return walk(cx, bar, right, &child, out);
                };
            let from_right = from_right || [id!(delete_prompt), id!(recovery_offer)].contains(&bar);
            let fills = bar == id!(recent_files);
            out.push(Control { bar, id, kind, uid: child.widget_uid(), from_right, fills, rect: child.area().rect(cx) });
        });
    }
    let mut out = Vec::new();
    for (bar, row) in bars(app, cx) { walk(cx, bar, false, &row, &mut out); }
    out
}

/// Main's rectangles at 1320, by state and control: `state bar.id x y w h`.
fn main_1320() -> HashMap<(String, String), Rect> {
    include_str!("toolbar_wrap/main_1320.txt").lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|line| {
        let f: Vec<&str> = line.split_whitespace().collect();
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        ((f[0].to_owned(), f[1].to_owned()), Rect { pos: dvec2(n(2), n(3)), size: dvec2(n(4), n(5)) })
    }).collect()
}

fn overlap(a: &Rect, b: &Rect) -> f64 {
    let w = (a.pos.x + a.size.x).min(b.pos.x + b.size.x) - a.pos.x.max(b.pos.x);
    let h = (a.pos.y + a.size.y).min(b.pos.y + b.size.y) - a.pos.y.max(b.pos.y);
    if w > 0. && h > 0. { w * h } else { 0. }
}

fn near(a: f64, b: f64) -> bool { (a - b).abs() < 0.01 }

/// One cell: the controls as drawn at `width`, against their own sizes at 1400 and against
/// main's frame where one row holds them. Each fault is said; the cell fails on any.
fn judge(state: State, width: u32, drawn: &[Control], natural: &[Control], view: Rect,
    main: &HashMap<(String, String), Rect>) -> Vec<String> {
    let w = width as f64;
    let mut faults = Vec::new();
    if drawn.len() != state.count() || natural.len() != state.count() {
        faults.push(format!("{} controls drawn, {} at 1400, {} on main's window", drawn.len(), natural.len(), state.count()));
    }
    for (c, n) in drawn.iter().zip(natural) {
        let r = c.rect;
        if c.id != n.id { faults.push(format!("{} drawn where {} was at 1400: the order changed", c.name(), n.name())); continue; }
        if r.pos.x < -0.01 || r.pos.y < -0.01 || r.pos.x + r.size.x > w + 0.01 || r.pos.y + r.size.y > HEIGHT + 0.01 {
            faults.push(format!("{} at {r:?} is not whole on the window", c.name()));
        }
        if (!c.fills && !near(r.size.x, n.rect.size.x)) || !near(r.size.y, n.rect.size.y) {
            faults.push(format!("{} is {:?}, {:?} where it has its room", c.name(), r.size, n.rect.size));
        }
        // Below 482 the view has no width and is not drawn: the window's two panels take it all.
        if view.size.x > 0. && r.pos.y + r.size.y > view.pos.y + 0.01 { faults.push(format!("{} at {r:?} reaches into the view at {view:?}", c.name())); }
        for o in drawn.iter().filter(|o| o.uid != c.uid && o.uid.0 > c.uid.0) {
            if overlap(&r, &o.rect) > 0.01 { faults.push(format!("{} and {} overlap: {r:?} {:?}", c.name(), o.name(), o.rect)); }
        }
    }
    // The view gives the height: it begins under the last toolbar's line and ends where it did.
    if view.size.y > 0. && !near(view.pos.y + view.size.y, VIEW_BOTTOM) {
        faults.push(format!("the view ends at {} and not at {VIEW_BOTTOM}", view.pos.y + view.size.y));
    }
    // Where one row holds them nothing moves: at and above 1320, main's frame; those after a
    // filler move with the right edge, as main's did. In the face sketch whose bar says "Pick a
    // support edge or face", main's row ran 3 points into the bar's right padding at 1320: here
    // the row keeps its padding, so the buttons after the words stand 3 points left of main's.
    if let Some(name) = state.main_name().filter(|_| width >= 1320) {
        for c in drawn {
            let Some(m) = main.get(&(name.to_owned(), c.name())) else {
                faults.push(format!("{} is not in main's frame of {name}", c.name()));
                continue;
            };
            let squeezed = state == FACE_SKETCH && c.bar == id!(sketch_bar) && c.from_right;
            let shift = if c.from_right { w - 1320. - if squeezed { 3. } else { 0. } } else { 0. };
            let at = Rect { pos: dvec2(m.pos.x + shift, m.pos.y), size: m.size };
            if (at.pos.x - c.rect.pos.x).abs() > 0.05 || !near(at.pos.y, c.rect.pos.y) || !near(at.size.x, c.rect.size.x) || !near(at.size.y, c.rect.size.y) {
                faults.push(format!("{} at {:?}: main has it at {at:?}", c.name(), c.rect));
            }
        }
    }
    faults
}

/// Within a toolbar that one row holds on main at this width, nothing moves but the toolbar
/// itself, by the rows the toolbars above it took (main's frame at 1320 less the row's own
/// growth above). Only toolbars with nothing placed from the right; the rest are held at 1320.
fn rows_hold(state: State, width: u32, drawn: &[Control], main: &HashMap<(String, String), Rect>) -> Vec<String> {
    let Some(name) = state.main_name() else { return Vec::new() };
    let mut faults = Vec::new();
    let mut by_bar: Vec<(LiveId, Vec<&Control>)> = Vec::new();
    for c in drawn {
        match by_bar.last_mut() { Some((bar, list)) if *bar == c.bar => list.push(c), _ => by_bar.push((c.bar, vec![c])) }
    }
    for (bar, list) in by_bar {
        if list.iter().any(|c| c.from_right) { continue; }
        let mains: Vec<Rect> = list.iter().filter_map(|c| main.get(&(name.to_owned(), c.name())).copied()).collect();
        if mains.len() != list.len() || mains.iter().any(|m| m.pos.x + m.size.x + 8. > width as f64) { continue; }
        let dy = list[0].rect.pos.y - mains[0].pos.y;
        for (c, m) in list.iter().zip(&mains) {
            if !near(c.rect.pos.x, m.pos.x) || !near(c.rect.pos.y - m.pos.y, dy) || !near(c.rect.size.x, m.size.x) {
                faults.push(format!("{bar}: {} at {:?}, main {m:?} (the bar moved {dy})", c.name(), c.rect));
            }
        }
    }
    faults
}

/// What a strip came to (N-383, c). The recovery offer: from `LEAST` every control of every
/// stack with it is whole and the view is shown, as without it. Recent, with its ten rows
/// (alone or under the offer): its own controls are whole and can be pressed, and at some
/// widths from `LEAST` it pushes the view off the window (alone, in a part with Section and a
/// Delete question, up to 514 with two answers and 555 with three; under the offer, in most
/// stacks, up to 579), and under the offer also a question's answers (to 501), Cancel Mirror
/// (to 491) and Section's Flip and On Face in a sketch on a face (to 515); what it pushes off is whole
/// again, and the view drawn, in the same stack without the strips. `pushed_to` holds the
/// widest width at which it pushes something off, said in the changelog.
fn pushes_off(strips: Strips) -> bool {
    strips.recent
}

/// The widest width at which the strips push something off: Recent alone, and under the offer.
fn pushed_to(strips: Strips) -> u32 {
    match (strips.offer, strips.recent) { (false, true) => 555, (true, true) => 579, _ => 0 }
}

fn is_strip(c: &Control) -> bool {
    STRIPS.iter().any(|p| p[0] == c.bar)
}

/// The strips' own controls as drawn at `width`: whole, at their own size, over no other control.
fn strip_faults(drawn: &[Control], natural: &[Control], width: f64) -> Vec<String> {
    let mut faults = Vec::new();
    let (own, at_1400): (Vec<&Control>, Vec<&Control>) = (drawn.iter().filter(|c| is_strip(c)).collect(), natural.iter().filter(|c| is_strip(c)).collect());
    if own.len() != at_1400.len() { faults.push(format!("{} of the strips' controls drawn, {} at 1400", own.len(), at_1400.len())); }
    for (c, n) in own.iter().zip(&at_1400) {
        let r = c.rect;
        if r.pos.x < -0.01 || r.pos.y < -0.01 || r.pos.x + r.size.x > width + 0.01 || r.pos.y + r.size.y > HEIGHT + 0.01 {
            faults.push(format!("{} at {r:?} is not whole on the window", c.name()));
        }
        if (!c.fills && !near(r.size.x, n.rect.size.x)) || !near(r.size.y, n.rect.size.y) {
            faults.push(format!("{} is {:?}, {:?} where it has its room", c.name(), r.size, n.rect.size));
        }
        for o in drawn.iter().filter(|o| o.uid != c.uid) {
            if overlap(&r, &o.rect) > 0.01 { faults.push(format!("{} and {} overlap: {r:?} {:?}", c.name(), o.name(), o.rect)); }
        }
    }
    faults
}

/// Each stack's least width: every whole width from the platform's least window (200) to
/// `WHOLE_TO` is drawn, and every 20 above; a stack's least is one past the widest width at
/// which something of it is not whole. From `LEAST` up every cell is asserted, the view among
/// it: it is drawn at every width from `LEAST` and at none below. The stacks with the strips
/// `strips`; where the strips push something off (`pushes_off`), each cell asserts the strips'
/// own controls and that what they pushed off is whole in the same stack without them.
fn whole_from_least(strips: Strips) {
    for words in PART_READY { assert!(include_str!("../refresh.rs").contains(words), "{words} is not the bar's"); }
    let main = main_1320();
    let (mut cells, mut failed) = (0, 0);
    let mut rows_by_width = Vec::new();
    let mut least = Vec::new();
    let mut view_from = BTreeSet::new();
    let mut pushed: BTreeMap<String, (u32, u32, usize)> = BTreeMap::new();
    let mut pushed_in: BTreeMap<(State, String), (u32, u32)> = BTreeMap::new();
    let stacks: Vec<State> = states().into_iter().filter(|s| s.strips == strips).collect();
    for &state in &stacks {
        let (mut cx, mut app) = open(state);
        let cx = &mut cx;
        let mut target = UiCheckTarget::new(cx);
        draw(&mut target, &mut app, cx, 1400.);
        let natural = controls(&app, cx);
        // The same stack without the strips, for what they push off.
        let without = State { strips: NO_STRIPS, ..state };
        let (mut bare_cx, mut bare) = open(without);
        let bare_cx = &mut bare_cx;
        let mut bare_target = UiCheckTarget::new(bare_cx);
        draw(&mut bare_target, &mut bare, bare_cx, 1400.);
        let bare_natural = controls(&bare, bare_cx);
        let mut stack_least = 200;
        let mut shown_from = None;
        let (mut at_200, mut last_cut) = (String::new(), String::new());
        for width in (200..LEAST).chain(widths()) {
            draw(&mut target, &mut app, cx, width as f64);
            let drawn = controls(&app, cx);
            let view = app.ui.widget(cx, ids!(viewport)).area().rect(cx);
            let view_drawn = view.size.x > 0. && view.size.y > 0.;
            if view_drawn { shown_from.get_or_insert(width); } else { shown_from = None; }
            let mut faults = judge(state, width, &drawn, &natural, view, &main);
            faults.extend(rows_hold(state, width, &drawn, &main));
            if !faults.is_empty() {
                stack_least = width + 1;
                last_cut = faults.join("; ");
                if width == 200 { at_200 = last_cut.clone(); }
            }
            if width < LEAST { continue; }
            // The claim begins where the view is shown.
            if !view_drawn { faults.push(format!("the view is not drawn: {view:?}")); }
            cells += 1;
            let faults = if pushes_off(strips) {
                let mut own = strip_faults(&drawn, &natural, width as f64);
                if !faults.is_empty() {
                    for fault in &faults {
                        let what = if fault.starts_with("the view") { "the view".to_owned() } else { fault.split(' ').next().unwrap().to_owned() };
                        let entry = pushed.entry(what.clone()).or_insert((width, width, 0));
                        *entry = (entry.0.min(width), entry.1.max(width), entry.2 + 1);
                        let entry = pushed_in.entry((state, what)).or_insert((width, width));
                        *entry = (entry.0.min(width), entry.1.max(width));
                    }
                    draw(&mut bare_target, &mut bare, bare_cx, width as f64);
                    let bare_view = bare.ui.widget(bare_cx, ids!(viewport)).area().rect(bare_cx);
                    let mut back = judge(without, width, &controls(&bare, bare_cx), &bare_natural, bare_view, &main);
                    if bare_view.size.x <= 0. || bare_view.size.y <= 0. { back.push(format!("the view is not drawn: {bare_view:?}")); }
                    if !back.is_empty() { own.push(format!("without the strips: {}", back.join("; "))); }
                }
                own
            } else { faults };
            if !faults.is_empty() {
                failed += 1;
                eprintln!("FAIL {state:?} at {width}: {}", faults.join("; "));
            }
            if [760, 1000, 1320].contains(&width) { rows_by_width.push(format!("{state:?} {width}: view top {}", view.pos.y)); }
        }
        view_from.insert(shown_from);
        least.push((stack_least, state));
        eprintln!("[cut] {state:?}: at {} {last_cut}", stack_least - 1);
        eprintln!("[cut] {state:?}: at 200 {at_200}");
    }
    eprintln!("[toolbar-wrap] {}", rows_by_width.join(", "));
    for (width, state) in &least { eprintln!("[least] {width} {state:?}"); }
    for ((state, what), (from, to)) in &pushed_in { eprintln!("[pushed-in] {state:?}: {what} off the window from {from} to {to}"); }
    for (what, (from, to, n)) in &pushed { eprintln!("[pushed] {strips:?}: {what} off the window at {n} cells from {from} to {to}"); }
    let (most, stack) = least.iter().max().copied().unwrap();
    let widest = pushed.values().map(|p| p.1).max().unwrap_or(0);
    eprintln!("toolbar cells {cells}, failed {failed}, the view drawn from {view_from:?}, pushed off up to {widest}; the most demanding stack needs {most}: {stack:?}");
    assert_eq!(failed, 0, "{failed} of {cells} cells");
    if pushes_off(strips) {
        assert_eq!(widest, pushed_to(strips), "the widest width at which {strips:?} push something off");
    } else {
        assert_eq!(view_from, BTreeSet::from([Some(LEAST)]), "the view is drawn from {LEAST} and not below");
        assert!(most <= LEAST, "the most demanding stack needs {most}: {stack:?}");
    }
    assert_eq!(cells, stacks.len() * widths().count());
    assert_eq!(cells, 20 * 158, "the table's size: 20 stacks by 158 widths (every whole width from 483 to 600, every 20 to 1400)");
}

#[test]
fn every_toolbar_button_is_whole_on_the_window_from_the_least_width() {
    whole_from_least(NO_STRIPS);
}

#[test]
fn every_toolbar_button_is_whole_from_the_least_width_with_the_recovery_offer() {
    whole_from_least(Strips { offer: true, recent: false });
}

#[test]
fn every_toolbar_button_is_whole_from_the_least_width_with_recent() {
    whole_from_least(Strips { offer: false, recent: true });
}

#[test]
fn every_toolbar_button_is_whole_from_the_least_width_with_the_offer_and_recent() {
    whole_from_least(Strips { offer: true, recent: true });
}

/// The column above the view, read from the layout: each child of the window's body above the
/// row that holds the view.
fn column_above_the_view(app: &App, cx: &Cx) -> Vec<(LiveId, WidgetRef)> {
    let view = app.ui.widget(cx, ids!(viewport)).widget_uid();
    let mut children = Vec::new();
    app.ui.widget(cx, ids!(body)).children(&mut |id, child| children.push((id, child.clone())));
    let row = children.iter().position(|(_, c)| c.widget(cx, ids!(viewport)).widget_uid() == view)
        .expect("a child of the body holds the view");
    children.truncate(row);
    children
}

/// The children of the column above the view that are not bars of the table, each with its
/// reason. The layout names every bar; the one child it leaves unnamed (id 0) is `Line{}`.
const NOT_IN_THE_TABLE: [(&str, &str); 1] = [
    ("0", "the line under the bars (`Line{}`, one point high): it holds nothing, so nothing on it can be cut"),
];

/// Every child of the column above the view is a bar of the table, or named in
/// `NOT_IN_THE_TABLE` with its reason; and every bar of the table is a child of the column.
#[test]
fn every_child_of_the_column_above_the_view_is_a_bar_of_the_table() {
    let (cx, app) = widget_tree_without_a_window();
    let column = column_above_the_view(&app, &cx);
    let in_table: Vec<LiveId> = table_bars().iter().map(|p| p[0]).collect();
    let mut faults = Vec::new();
    let mut seen = Vec::new();
    for (id, child) in &column {
        let name = id.to_string();
        let mut held = 0;
        child.children(&mut |_, _| held += 1);
        seen.push(format!("{name} ({held} children)"));
        if in_table.contains(id) { continue; }
        if held == 0 && NOT_IN_THE_TABLE.iter().any(|(n, _)| *n == name) { continue; }
        faults.push(format!("{name} stands above the view and is neither a bar of the table nor named with its reason"));
    }
    for id in &in_table {
        if !column.iter().any(|(c, _)| c == id) { faults.push(format!("{id} is a bar of the table and not in the column above the view")); }
    }
    eprintln!("[column] {}", seen.join(", "));
    assert!(faults.is_empty(), "{faults:#?}");
}

/// The commands that open the system's file panel or read the recent list from disk: their
/// press is asserted to land on them, and the release is taken off the button so that nothing
/// opens.
const PRESS_ONLY: [LiveId; 7] = [id!(open_doc), id!(recent_doc), id!(import_step), id!(save_doc), id!(save_as), id!(export_stl), id!(export_step)];

fn mouse(app: &mut App, cx: &mut Cx, at: Vec2d, down: bool, time: f64) -> ActionsBuf {
    mouse_button(app, cx, at, down, time, MouseButton::PRIMARY)
}

fn mouse_button(app: &mut App, cx: &mut Cx, at: Vec2d, down: bool, time: f64, button: MouseButton) -> ActionsBuf {
    let window_id = app.ui.window(cx, ids!(main_window)).window_id().unwrap();
    let event = if down {
        Event::MouseDown(MouseDownEvent { abs: at, button, window_id, modifiers: Default::default(), handled: Default::default(), time })
    } else {
        Event::MouseUp(MouseUpEvent { abs: at, button, window_id, modifiers: Default::default(), time })
    };
    cx.capture_actions(|cx| app.handle_event(cx, &event))
}

/// What a press did, as a person sees it: the bar's words, the document, the tool in hand, the
/// toolbars and prompts on the window, the field with the keys.
fn seen(app: &App, cx: &Cx) -> String {
    let bars: Vec<String> = bars(app, cx).into_iter().map(|(id, _)| id.to_string()).collect();
    let tool = app.s.editor.as_ref().map(|e| format!("{:?}", e.drawing.tool));
    let list = app.open_menu_target(cx);
    format!("{:?} | {} | {:?} {:?} | {:?} | list open for {list:?}", app.status_text(), app.s.doc.to_json(), tool, app.s.tool, bars)
}

fn from(actions: &Actions, uid: WidgetUid) -> Vec<String> {
    actions.iter().filter_map(|a| a.as_widget_action()).filter(|a| a.widget_uid == uid).map(|a| format!("{:?}", a.action)).collect()
}

fn clicked_elsewhere(actions: &Actions, uid: WidgetUid) -> bool {
    actions.iter().filter_map(|a| a.as_widget_action())
        .any(|a| a.widget_uid != uid && format!("{:?}", a.action).contains("Clicked("))
}

/// At 760 and at the least width, a real press and release at each control's centre,
/// entering where the window's inputs enter (`App::handle_event`), does what that control does:
/// the same as its own action on a window in the same state, said and done the same. With the
/// working files' strips, their own controls at the least width.
#[test]
fn a_click_at_each_toolbar_button_centre_does_what_the_button_does() {
    let (mut cells, mut failed) = (0, 0);
    for state in states() {
        let widths: &[u32] = if state.strips == NO_STRIPS { &[760, LEAST] } else { &[LEAST] };
        for &width in widths {
            let count = {
                let (mut cx, mut app) = open(state);
                let mut target = UiCheckTarget::new(&mut cx);
                draw(&mut target, &mut app, &mut cx, width as f64);
                controls(&app, &cx).len()
            };
            assert_eq!(count, state.count(), "{state:?} at {width}");
            for index in 0..count {
                let (mut cx, mut app) = open(state);
                let cx = &mut cx;
                let mut target = UiCheckTarget::new(cx);
                draw(&mut target, &mut app, cx, width as f64);
                let c = controls(&app, cx)[index].clone();
                if state.strips != NO_STRIPS && !is_strip(&c) { continue; }
                let at = c.rect.pos + c.rect.size * 0.5;
                // The section's plane is a field of a few words: where the section is shown in
                // the view, a click on it opens their list (N-077), as its arrow does; in a
                // sketch the section is not shown and the field takes the keys
                // (`App::choice_clicked`'s gate on `view_section`, as on main).
                let choices = c.id == id!(section_plane) && app.s.view_section().is_some();
                let pressed = mouse(&mut app, cx, at, true, 1.);
                let mut faults = Vec::new();
                // A pointer is only ever on the window: a centre off it cannot be clicked.
                if !(0. ..width as f64).contains(&at.x) || !(0. ..HEIGHT).contains(&at.y) {
                    faults.push(format!("its centre {at:?} is off the window"));
                }
                if c.kind == Kind::Button && !from(&pressed, c.uid).iter().any(|a| a.contains("Pressed")) {
                    faults.push(format!("the press at {at:?} did not reach it: {pressed:?}"));
                }
                if PRESS_ONLY.contains(&c.id) {
                    let released = mouse(&mut app, cx, dvec2(-50., -50.), false, 1.05);
                    if !from(&released, c.uid).iter().all(|a| !a.contains("Clicked")) { faults.push("a release off it clicked it".into()); }
                } else {
                    let released = mouse(&mut app, cx, at, false, 1.05);
                    match c.kind {
                        Kind::Button if !from(&released, c.uid).iter().any(|a| a.contains("Clicked")) => faults.push(format!("the release did not click it: {released:?}")),
                        Kind::Check if from(&released, c.uid).is_empty() => faults.push(format!("the release did not toggle it: {released:?}")),
                        _ => {}
                    }
                    if clicked_elsewhere(&released, c.uid) { faults.push(format!("another button was clicked: {released:?}")); }
                    app.handle_actions(cx, &released);
                    // The keys go to the field once the click's event settles (the window's loop
                    // takes the queued focus before the next event).
                    let field = app.ui.widget(cx, &[c.id]);
                    if choices && !matches!(app.open_menu_target(cx), Some(crate::tree_menu::Target::SectionPlane)) {
                        faults.push("the plane's list did not open".into());
                    }
                    if c.kind == Kind::Field && !choices && !field.key_focus(cx) && cx.next_key_focus() != field.area() {
                        faults.push("the field did not take the keys".into());
                    }
                    // The same control's own action, on a window in the same state.
                    let (mut cx2, mut twin) = open(state);
                    let cx2 = &mut cx2;
                    let mut target2 = UiCheckTarget::new(cx2);
                    draw(&mut target2, &mut twin, cx2, width as f64);
                    let uid = controls(&twin, cx2)[index].uid;
                    match c.kind {
                        Kind::Button => press(&mut twin, cx2, &[c.id]),
                        Kind::Check => {
                            let on = twin.ui.check_box(cx2, &[c.id]).active(cx2);
                            let actions = cx2.capture_actions(|cx| cx.widget_action(uid, CheckBoxAction::Change(!on)));
                            twin.handle_actions(cx2, &actions);
                        }
                        Kind::Field if choices => press(&mut twin, cx2, ids!(choose_section_plane)),
                        Kind::Field => twin.ui.widget(cx2, &[c.id]).set_key_focus(cx2),
                    }
                    let (real, own) = (seen(&app, cx), seen(&twin, cx2));
                    if real != own { faults.push(format!("the click made {real} and the button's own action {own}")); }
                }
                cells += 1;
                if !faults.is_empty() {
                    failed += 1;
                    eprintln!("FAIL click {state:?} at {width}: {}: {}", c.name(), faults.join("; "));
                }
            }
        }
    }
    eprintln!("toolbar clicks {cells}, failed {failed}");
    let expected: usize = states().iter().map(|s| if s.strips == NO_STRIPS { 2 * s.count() } else { s.strips.controls() }).sum();
    assert_eq!((cells, failed), (expected, 0));
}

/// What happens to the buttons between a left press in the view and the release that ends
/// the hold, each a row of the hold's table.
#[derive(Clone, Copy, Debug)]
enum Between {
    /// Nothing: the left button's own release ends it.
    Nothing,
    /// The right button pressed and released elsewhere while the left is down: the left's
    /// release ends it (review BM, finding 3).
    RightPressAndRelease,
    /// The right button pressed while the left is down, the left released first: the right's
    /// release ends it.
    LeftUpFirst,
    /// The left button's release never comes, and the window loses the focus: that ends it.
    LostFocus,
    /// The left button's release never comes, and the left is pressed again: that press's
    /// release ends it.
    PressedAgain,
    /// The right button pressed while the left is down, the left's release never comes and the
    /// left is pressed again and released: the right is still down and holds the rows; its
    /// release ends it (review BM, second read, finding 3).
    PressedAgainRightHeld,
}

/// The view does not move under a held pointer (N-330), from the first press to the release of
/// the last button down. In a face sketch 1200 wide the relation bar holds one row without the
/// reference buttons (Convert, Replace Reference, Release Reference) and takes two with them:
/// they come while a button is held in the view, and the view keeps its rectangle until the
/// hold ends; then the toolbar takes its row and the view gives the height. A hold whose release
/// never comes does not last for good.
#[test]
fn the_view_does_not_move_until_the_last_button_is_up() {
    let rows = [Between::Nothing, Between::RightPressAndRelease, Between::LeftUpFirst, Between::LostFocus, Between::PressedAgain,
        Between::PressedAgainRightHeld];
    let mut failed = Vec::new();
    for between in rows {
        let (mut cx, mut app) = open(FACE_SKETCH);
        let cx = &mut cx;
        let mut target = UiCheckTarget::new(cx);
        let view = |app: &App, cx: &Cx| app.ui.widget(cx, ids!(viewport)).area().rect(cx);
        app.ui.view(cx, ids!(part_sketch_bar)).set_visible(cx, false);
        draw(&mut target, &mut app, cx, 1200.);
        let before = view(&app, cx);
        let at = before.pos + before.size * 0.5;
        let elsewhere = at + dvec2(100., 80.);
        let (left, right) = (MouseButton::PRIMARY, MouseButton::SECONDARY);
        let mut held_views = Vec::new();
        let mut step = |app: &mut App, cx: &mut Cx, target: &mut UiCheckTarget, what: &str, event: Option<(Vec2d, bool, MouseButton)>| {
            match event {
                Some((p, down, button)) => {
                    let actions = mouse_button(app, cx, p, down, 1. + held_views.len() as f64 * 0.05, button);
                    app.handle_actions(cx, &actions);
                }
                None => {
                    let window_id = app.ui.window(cx, ids!(main_window)).window_id().unwrap();
                    app.handle_event(cx, &Event::WindowLostFocus(window_id));
                }
            }
            draw(target, app, cx, 1200.);
            held_views.push((what.to_owned(), view(app, cx)));
        };
        step(&mut app, cx, &mut target, "left down", Some((at, true, left)));
        app.ui.view(cx, ids!(part_sketch_bar)).set_visible(cx, true);
        draw(&mut target, &mut app, cx, 1200.);
        let last: &[(&str, Option<(Vec2d, bool, MouseButton)>)] = match between {
            Between::Nothing => &[("left up", Some((at, false, left)))],
            Between::RightPressAndRelease => &[("right down", Some((elsewhere, true, right))), ("right up", Some((elsewhere, false, right))), ("left up", Some((at, false, left)))],
            Between::LeftUpFirst => &[("right down", Some((elsewhere, true, right))), ("left up", Some((at, false, left))), ("right up", Some((elsewhere, false, right)))],
            Between::LostFocus => &[("the focus lost", None)],
            Between::PressedAgain => &[("left down again", Some((at, true, left))), ("left up", Some((at, false, left)))],
            Between::PressedAgainRightHeld => &[("right down", Some((elsewhere, true, right))), ("left down again", Some((at, true, left))),
                ("left up", Some((at, false, left))), ("right up", Some((elsewhere, false, right)))],
        };
        for (what, event) in last { step(&mut app, cx, &mut target, what, *event); }
        // Every view before the last step is the held one; the last step lets the rows go.
        let (end, after) = held_views.pop().unwrap();
        for (what, v) in &held_views {
            if *v != before { failed.push(format!("{between:?}: after {what} the view is {v:?}, held at {before:?}")); }
        }
        if (after.pos.y, after.pos.y + after.size.y) != (before.pos.y + 34., VIEW_BOTTOM) {
            failed.push(format!("{between:?}: after {end} the view is {after:?}: the bar did not take its row"));
        }
        // A later press and release in the view leaves the rows as the bars need them.
        let actions = mouse(&mut app, cx, after.pos + after.size * 0.5, true, 5.);
        app.handle_actions(cx, &actions);
        let actions = mouse(&mut app, cx, after.pos + after.size * 0.5, false, 5.05);
        app.handle_actions(cx, &actions);
        draw(&mut target, &mut app, cx, 1200.);
        if view(&app, cx) != after { failed.push(format!("{between:?}: a later click moved the view to {:?}", view(&app, cx))); }
    }
    eprintln!("hold rows {}, faults {}", rows.len(), failed.len());
    assert!(failed.is_empty(), "{failed:#?}");
}

/// The words of a face sketch's bar change as the part's edges are checked: they alone never
/// move a button or the view, at any width (the demos of v0.3, v0.8, v0.10 and v0.12 click in
/// the view while they change).
#[test]
fn the_face_sketch_words_never_move_a_button_or_the_view() {
    let mut frames: Vec<Vec<(String, Vec<(String, Rect)>, Rect)>> = Vec::new();
    for words in 0..PART_READY.len() {
        let (mut cx, mut app) = open(State { mode: Mode::FaceSketch(words), ..FACE_SKETCH });
        let cx = &mut cx;
        let mut target = UiCheckTarget::new(cx);
        let mut frame = Vec::new();
        for width in widths() {
            draw(&mut target, &mut app, cx, width as f64);
            let drawn = controls(&app, cx).iter().map(|c| (c.name(), c.rect)).collect();
            frame.push((format!("{width}"), drawn, app.ui.widget(cx, ids!(viewport)).area().rect(cx)));
        }
        frames.push(frame);
    }
    let mut moved = Vec::new();
    for (words, frame) in frames.iter().enumerate().skip(1) {
        for (a, b) in frames[0].iter().zip(frame) {
            if a != b {
                let what = a.1.iter().zip(&b.1).find(|(x, y)| x != y).map(|(x, y)| format!("{} {:?} -> {:?}", x.0, x.1, y.1))
                    .unwrap_or_else(|| format!("the view {:?} -> {:?}", a.2, b.2));
                moved.push(format!("{:?} at {}: {what}", PART_READY[words], a.0));
            }
        }
    }
    assert!(moved.is_empty(), "the words moved the window against {:?}: {moved:?}", PART_READY[0]);
}

/// A pick in the view at 760 lands on what is drawn there after the view gave the height: a
/// real click on a sketch's circle, where the view itself draws it, picks the circle; the same
/// place before the toolbars took their rows picks nothing.
#[test]
fn a_pick_in_the_view_at_760_lands_on_what_is_drawn_there() {
    let (mut cx, mut app) = open(SKETCH);
    let cx = &mut cx;
    let id = app.s.inputs().rows()[0];
    app.s.doc.sketch_add(id, solid_engine::Outline::Circle { center: [0., 0.], radius: 10. }).unwrap();
    app.document_changed(cx);
    app.command(cx, Command::Sketch(SketchCommand::Tool(SketchTool::Pick)));
    let mut target = UiCheckTarget::new(cx);
    let at = |app: &App, cx: &Cx| app.ui.solid_viewport(cx, ids!(viewport)).window_point_for_test([0., 10.]).unwrap();
    draw(&mut target, &mut app, cx, 1320.);
    let wide = at(&app, cx);
    draw(&mut target, &mut app, cx, 760.);
    let view = app.ui.widget(cx, ids!(viewport)).area().rect(cx);
    assert_eq!(view.pos.y, 257., "the sketch's toolbars take four rows more at 760 (34 each)");
    let narrow = at(&app, cx);
    assert!(narrow.y - wide.y > 60., "the circle is drawn lower: {wide:?} {narrow:?}");
    let stale = dvec2(narrow.x, wide.y);
    for (point, picks) in [(stale, false), (narrow, true)] {
        let down = mouse(&mut app, cx, point, true, 1.);
        app.handle_actions(cx, &down);
        let up = mouse(&mut app, cx, point, false, 1.05);
        app.handle_actions(cx, &up);
        let picked = format!("{:?}", app.s.editor.as_ref().unwrap().picked).contains("Curve");
        assert_eq!(picked, picks, "a click at {point:?} ({}): {}", if picks { "on the circle" } else { "where it was drawn at 1320" }, app.status_text());
        draw(&mut target, &mut app, cx, 760.);
    }
}

/// What a person can change within a mode without leaving it (N-370): the tool in hand, the
/// selection, a gesture's stand.
#[derive(Clone, Copy, Debug)]
enum Within {
    /// The mode as it opens: the part's Select, the sketch's Line, nothing selected.
    AsOpened,
    /// A part's tool in hand, with nothing and with the box selected.
    PartTool(Tool),
    PartSelected(Tool),
    /// A sketch's tool in hand.
    Tool(SketchTool),
    Arc,
    /// A gesture's stand: Line's first corner, a line between corners (two corners), Circle's
    /// centre, Rectangle's first corner.
    LineCorner,
    LineBetween,
    CircleCentre,
    RectangleCorner,
    /// Sketch Fillet picking its corner (the field takes a radius).
    FilletPicking,
    /// A sketch copy waiting for its picks or its fields (Row's and Ring's fields take the size
    /// field's place).
    Copy(CopyTool),
    /// The sketch's circle selected, with Pick in hand: the one tool that selects in the view.
    /// (Choosing another tool clears the selection, `SketchCommand::Tool` in `sketch_ui.rs`,
    /// and a click with a drawing tool draws: a circle selected with Line in hand is not a
    /// state the window can reach.)
    CircleSelected,
}

/// Every sketch copy: a match with no default arm, so that a copy added to `CopyTool` fails to
/// compile here until it joins the list.
fn copy_tools() -> Vec<CopyTool> {
    let all = [CopyTool::Mirror, CopyTool::Row, CopyTool::Ring, CopyTool::Offset];
    let index = |c: CopyTool| match c { CopyTool::Mirror => 0, CopyTool::Row => 1, CopyTool::Ring => 2, CopyTool::Offset => 3 };
    assert!(all.iter().enumerate().all(|(i, c)| index(*c) == i));
    all.to_vec()
}

/// The controls that leave a bar within a mode, each with the widget that holds its room.
const ROOMS: [(&str, &str, &[LiveId]); 1] = [("sketch_bar", "sketch_size", ids!(sketch_size_room))];

/// The changes within a mode, from the program's closed lists: the part's tools
/// (`Tool::ALL`), the sketch's (`SketchTool::ALL`), the sketch copies.
fn within_list(mode: State) -> Vec<Within> {
    let mut list = vec![Within::AsOpened];
    if mode.mode == Mode::Part {
        list.extend(Tool::ALL.map(Within::PartTool));
        list.extend(Tool::ALL.map(Within::PartSelected));
        return list;
    }
    list.extend(SketchTool::ALL.map(Within::Tool));
    list.extend([Within::Arc, Within::LineCorner, Within::LineBetween, Within::CircleCentre, Within::RectangleCorner,
        Within::FilletPicking]);
    list.extend(copy_tools().into_iter().map(Within::Copy));
    list.push(Within::CircleSelected);
    list
}

/// Clicks in the view at 1320 as the window's loop gives them: the press, its actions as an
/// event of their own, the release and its actions.
fn view_click(app: &mut App, cx: &mut Cx, target: &mut UiCheckTarget, at: Vec2d, time: f64) {
    draw(target, app, cx, 1320.);
    let down = mouse(app, cx, at, true, time);
    app.handle_event(cx, &Event::Actions(down));
    let up = mouse(app, cx, at, false, time + 0.05);
    app.handle_event(cx, &Event::Actions(up));
}

/// A click in the sketch at `p` (sketch millimetres) as the view says it to the window: the
/// pointer's move, then the press, the view's own actions (`ViewportAction::SketchHover`,
/// `SketchClick`). A real press in a test leaves the press open: after a release the platform
/// ends it (`fingers.mouse_up`, which a test does not reach).
fn view_place(app: &mut App, cx: &mut Cx, p: [f64; 2]) {
    use solid_viewport::{Snap, ViewportAction};
    let reach = 8. / 3.288;
    let view = app.ui.solid_viewport(cx, ids!(viewport)).widget_uid();
    for action in [ViewportAction::SketchHover { point: p, snap: Snap::Grid, reach },
        ViewportAction::SketchClick { point: p, raw: p, reach, snap: Snap::Grid, additive: false, double: false }] {
        let actions = cx.capture_actions(|cx| cx.widget_action(view, action));
        app.handle_actions(cx, &actions);
    }
}

/// The mode opened, with a part in it for Part and a circle in the sketch, then the change
/// made as a person makes it. Says what it reached, so that a cell cannot pass on a change
/// that did not happen.
fn open_within(mode: State, within: Within) -> (Cx, App, UiCheckTarget, String) {
    let (mut cx_owned, mut app) = open(mode);
    let cx = &mut cx_owned;
    let mut target_owned = UiCheckTarget::new(cx);
    let target = &mut target_owned;
    let mut part = None;
    if mode.mode == Mode::Part {
        part = Some(built_box(&mut app, cx));
        app.pick(cx, None, false);
    } else {
        let id = app.s.editor.as_ref().unwrap().id;
        app.s.doc.sketch_add(id, solid_engine::Outline::Circle { center: [0., 0.], radius: 10. }).unwrap();
        app.document_changed(cx);
    }
    draw(target, &mut app, cx, 1320.);
    let tool = |app: &mut App, cx: &mut Cx, t| press(app, cx, App::sketch_tool_button(t));
    match within {
        Within::AsOpened => {}
        Within::PartTool(t) => press(&mut app, cx, t.button()),
        Within::PartSelected(t) => {
            app.pick(cx, part, false);
            press(&mut app, cx, t.button());
        }
        Within::Tool(t) => press(&mut app, cx, App::sketch_tool_button(t)),
        Within::Arc => {
            tool(&mut app, cx, SketchTool::Line);
            app.command(cx, Command::Sketch(SketchCommand::Arc));
        }
        Within::LineCorner | Within::LineBetween => {
            tool(&mut app, cx, SketchTool::Line);
            view_place(&mut app, cx, [-40., 20.]);
            if matches!(within, Within::LineBetween) { view_place(&mut app, cx, [0., 20.]); }
        }
        Within::CircleCentre => {
            tool(&mut app, cx, SketchTool::Circle);
            view_place(&mut app, cx, [-40., 20.]);
        }
        Within::RectangleCorner => {
            tool(&mut app, cx, SketchTool::Rectangle);
            view_place(&mut app, cx, [-40., 20.]);
        }
        Within::FilletPicking => { app.command(cx, Command::Sketch(SketchCommand::Fillet)); }
        Within::Copy(copy) => { app.command(cx, Command::Sketch(SketchCommand::Copy(copy))); }
        Within::CircleSelected => {
            tool(&mut app, cx, SketchTool::Pick);
            let on = app.ui.solid_viewport(cx, ids!(viewport)).window_point_for_test([0., 10.]).unwrap();
            view_click(&mut app, cx, target, on, 1.);
        }
    }
    // What it reached, and whether that is the state its name says.
    let (reached, is) = match &app.s.editor {
        None => {
            let selected = app.s.tree_selection();
            let is = match within {
                Within::AsOpened => app.s.tool == Tool::Select && selected.is_empty(),
                Within::PartTool(t) => app.s.tool == t && selected.is_empty(),
                Within::PartSelected(t) => app.s.tool == t && !selected.is_empty(),
                _ => false,
            };
            (format!("tool {:?}, selected {selected:?}", app.s.tool), is)
        }
        Some(e) => {
            let d = &e.drawing;
            let session = e.pick_session.as_ref().map(|s| s.command());
            let plain = e.picked.is_empty() && session.is_none() && !d.arc_armed();
            let is = match within {
                Within::AsOpened => d.tool == SketchTool::Line && d.corner_count() == 0 && plain,
                Within::Tool(t) => d.tool == t && d.corner_count() == 0 && plain,
                Within::Arc => d.arc_armed(),
                Within::LineCorner => d.tool == SketchTool::Line && d.corner_count() == 1 && plain,
                Within::LineBetween => d.tool == SketchTool::Line && d.corner_count() == 2 && plain,
                Within::CircleCentre => d.tool == SketchTool::Circle && d.corner_count() == 1 && plain,
                Within::RectangleCorner => d.tool == SketchTool::Rectangle && d.corner_count() == 1 && plain,
                Within::FilletPicking => session == Some(crate::sketch_ui::picking::PickCommand::Fillet),
                Within::Copy(c) => session == Some(crate::sketch_ui::picking::PickCommand::Copy(c)),
                Within::CircleSelected => d.tool == SketchTool::Pick && format!("{:?}", e.picked) == "[Curve(1)]",
                Within::PartTool(_) | Within::PartSelected(_) => false,
            };
            (format!("tool {:?}, corners {}, arc {}, picked {:?}, pick session {session:?}, copy {:?}", d.tool,
                d.corner_count(), d.arc_armed(), e.picked, e.pending_copy), is)
        }
    };
    assert!(is, "{mode:?} {within:?} did not reach its state: {reached}");
    (cx_owned, app, target_owned, reached)
}

/// N-370: within one mode (a part, a sketch, a sketch on a part) and one width, the toolbar's
/// rows and every control's place are the same whatever tool is in hand, whatever is selected
/// and wherever a gesture stands. Each cell: a mode, a width, a change within the mode; it
/// fails on any control or the view standing elsewhere than in the mode as it opened.
#[test]
fn within_a_mode_the_rows_do_not_change_with_the_tool_the_selection_or_a_gesture() {
    let modes = [PART, SKETCH, FACE_SKETCH].into_iter().flat_map(|m| [m, m.with_section()]).collect::<Vec<_>>();
    let (mut cells, mut failed) = (0, 0);
    let mut reached_all = Vec::new();
    for mode in modes.clone() {
        let mut frames: Vec<(BTreeMap<String, Rect>, Rect)> = Vec::new();
        for within in within_list(mode) {
            let (mut cx, mut app, mut target, reached) = open_within(mode, within);
            let cx = &mut cx;
            reached_all.push(format!("{mode:?} {within:?}: {reached}"));
            let mut own: Vec<(BTreeMap<String, Rect>, Rect)> = Vec::new();
            for width in widths() {
                draw(&mut target, &mut app, cx, width as f64);
                let mut drawn: BTreeMap<String, Rect> = controls(&app, cx).iter().map(|c| (c.name(), c.rect)).collect();
                // A control that leaves the bar within the mode has its room (N-370): where the
                // room stands, the control is counted as standing.
                for (bar, control, room) in ROOMS {
                    let name = format!("{bar}.{control}");
                    let room = app.ui.widget(cx, room);
                    if room.visible() {
                        // A field's rectangle is read back from its drawn instance, in single
                        // precision; a label's is not: the room's is taken to the same precision.
                        let r = room.area().rect(cx);
                        let single = |v: f64| v as f32 as f64;
                        let r = Rect { pos: dvec2(single(r.pos.x), single(r.pos.y)), size: dvec2(single(r.size.x), single(r.size.y)) };
                        assert!(drawn.insert(name.clone(), r).is_none(), "{name} and its room both shown");
                    }
                }
                own.push((drawn, app.ui.widget(cx, ids!(viewport)).area().rect(cx)));
            }
            if matches!(within, Within::AsOpened) { frames = own; continue; }
            for (width, (got, mode_own)) in widths().zip(own.iter().zip(&frames)) {
                cells += 1;
                if got == mode_own { continue; }
                failed += 1;
                let missing = mode_own.0.keys().find(|k| !got.0.contains_key(*k));
                let extra = got.0.keys().find(|k| !mode_own.0.contains_key(*k));
                let what = if let Some(name) = missing.or(extra) {
                    format!("{name} on the window in one and not the other ({} controls where the mode has {})",
                        got.0.len(), mode_own.0.len())
                } else {
                    let moved: Vec<String> = got.0.iter().filter(|(k, r)| mode_own.0[*k] != **r)
                        .map(|(k, r)| format!("{k} at {r:?}, the mode's {:?}", mode_own.0[k])).collect();
                    if moved.is_empty() { format!("the view at {:?}, the mode's {:?}", got.1, mode_own.1) }
                    else { format!("{} moved: {}", moved.len(), moved.join("; ")) }
                };
                eprintln!("FAIL within {mode:?} {within:?} at {width}: {what}");
            }
        }
    }
    eprintln!("[within] {}", reached_all.join("\n[within] "));
    eprintln!("within cells {cells}, failed {failed}");
    assert_eq!(cells, modes.iter().map(|m| within_list(*m).len() - 1).sum::<usize>() * widths().count());
    assert_eq!(cells, (2 * 8 + 4 * 22) * 158, "the table's size: 8 changes in a part, 22 in a sketch, each with Section off and on, by 158 widths");
    assert_eq!(failed, 0, "{failed} of {cells} cells");
}

/// The bars on the window, as a set: each toolbar and prompt shown, and the face sketch's own
/// row.
fn stack(app: &App, cx: &Cx) -> Vec<String> {
    let mut shown: Vec<String> = bars(app, cx).into_iter().map(|(id, _)| id.to_string()).collect();
    if app.ui.widget(cx, ids!(part_sketch_bar)).visible() { shown.push("part_sketch_bar".into()); }
    shown
}

/// The table's stacks are every set of bars that can stand together: from a part, a sketch and
/// a sketch on a part's face, every sequence of up to three of Section, Plane, Mirror and
/// Delete by the program's own commands shows one of the sets `states()` draws, and each of
/// those is shown by some sequence. The working files' strips stand with each of them: in a
/// window opened after an unclean end (the recovery offered) and with Recent pressed, each
/// stack's commands leave the offer, Recent or both on the window, at the table's content.
#[test]
fn the_stacks_are_every_set_of_bars_that_can_stand_together() {
    #[derive(Clone, Copy, Debug)]
    enum Step { Section, Question(Question) }
    let steps: Vec<Option<Step>> = std::iter::once(None).chain(std::iter::once(Some(Step::Section)))
        .chain(Question::ROUTES.map(|q| Some(Step::Question(q)))).collect();
    let mut reached = BTreeSet::new();
    for mode in [Mode::Part, Mode::Sketch, Mode::FaceSketch(1)] {
        for a in &steps { for b in &steps { for c in &steps {
            let sequence = [*a, *b, *c];
            let (mut cx, mut app) = widget_tree_without_a_window();
            let cx = &mut cx;
            // A part with a box; a sketch on a face has its own; a plain sketch has none (with a
            // body in the document a sketch shows the part's reference row).
            if mode == Mode::Part { built_box(&mut app, cx); }
            set(State { mode, section: false, question: None, strips: NO_STRIPS }, cx, &mut app);
            let boxed = app.s.doc.items().iter().find(|i| i.name == "Box 1").map(|i| i.id);
            // Delete asks when the box has a pattern built on it.
            if let Some(boxed) = boxed.filter(|_| sequence.iter().any(|s| matches!(s, Some(Step::Question(Question::Delete))))) {
                app.s.doc.mirror(boxed, solid_model::Plane3::Xy, 0., true).unwrap();
                app.document_changed(cx);
            }
            for step in sequence.into_iter().flatten() {
                match step {
                    Step::Section => { app.command(cx, Command::Section); }
                    Step::Question(Question::Plane) => { app.command(cx, Command::Plane); }
                    Step::Question(Question::Mirror) => { app.pick(cx, boxed, false); app.command(cx, Command::Pattern(PatternTool::Mirror)); }
                    Step::Question(Question::Delete | Question::DeleteAlone) => { app.pick(cx, boxed, false); app.command(cx, Command::Delete); }
                }
            }
            reached.insert(stack(&app, cx));
        }}}
    }
    let drawn_by = |strips: Strips| -> BTreeSet<Vec<String>> {
        states().into_iter().filter(|s| s.strips == strips).map(|state| { let (cx, app) = open(state); stack(&app, &cx) }).collect()
    };
    let drawn = drawn_by(NO_STRIPS);
    assert_eq!(reached, drawn, "the stacks the commands reach, against the table's");
    assert_eq!(drawn.len(), 12, "a part with nothing, Section, each question and each with Section; a sketch and a sketch on a face, each with and without Section");

    let mut faults = Vec::new();
    for strips in &Strips::ALL[1..] {
        let mut reached = BTreeSet::new();
        for state in states().into_iter().filter(|s| s.strips == NO_STRIPS) {
            let place = crate::tests::temp_place::TempPlace::new("toolbar-strips");
            let recent: &[&str] = if strips.recent { &RECENT } else { &[] };
            let (mut cx, mut app) = crate::working_files::tests::window_with_offer_and_recent(&place, OFFERED, strips.offer, recent);
            let cx = &mut cx;
            set(state, cx, &mut app);
            let shown = |path: &[LiveId]| app.ui.widget(cx, path).visible();
            if (shown(ids!(recovery_offer)), shown(ids!(recent_files))) != (strips.offer, strips.recent) {
                faults.push(format!("{state:?} {strips:?}: the offer shown {}, Recent {}", shown(ids!(recovery_offer)), shown(ids!(recent_files))));
            }
            let words = app.ui.label(cx, ids!(recovery_text)).text();
            let table = offer_words();
            if strips.offer && (words.len() != table.len() || !words.starts_with(&format!("Recover {OFFERED} from less than a minute ago ("))) {
                faults.push(format!("{state:?}: the offer says {words:?}, the table {table:?}"));
            }
            let mut rows = Vec::new();
            app.ui.widget(cx, ids!(recent_files)).children(&mut |_, row| rows.push(row.text()));
            if strips.recent && rows != recent_rows() { faults.push(format!("{state:?}: Recent shows {rows:?}")); }
            reached.insert(stack(&app, cx));
            crate::working_files::tests::let_go(&mut app);
        }
        let drawn = drawn_by(*strips);
        if reached != drawn { faults.push(format!("{strips:?}: the stacks reached {reached:?}, the table's {drawn:?}")); }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
