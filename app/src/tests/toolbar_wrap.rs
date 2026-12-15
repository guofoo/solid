//! toolwrap1 (by-hand 16, finding 8; N-357): at every width the window can take, every button
//! of the toolbar in hand is on the window and can be pressed. Where one row does not hold
//! them the toolbar takes another row, in the same order, and the view gives the height; at a
//! width where one row holds them nothing moves.
//!
//! The table is generated from the window's own lists: the toolbars `layout::WRAPPING_BARS`
//! and the prompts' rows, each walked for the buttons, check boxes and fields it shows, in
//! every state that changes what a toolbar holds (a part; Section on; Plane and Mirror asking
//! for a plane; Delete asking; a sketch; a sketch on a part's face, under each of the four
//! sentences its bar can say), by every width from `NARROWEST` to 1400 in steps of 20, in a
//! window 820 high. What it asserts is what was drawn: each rectangle as the layout placed it.
use super::*;
use crate::layout::WRAPPING_BARS;
use crate::patterns::PatternTool;
use makepad_widgets::ui_checks::UiCheckTarget;
use solid_engine::Engine;
use solid_viewport::Part;
use std::collections::BTreeMap;

const HEIGHT: f64 = 820.;
/// The narrowest width, in steps of 20, at which the toolbars hold every button whole in a
/// window 820 high: below it the rows they take run past the bottom of the window (the window
/// takes any width down to 1, and sets no least size).
const NARROWEST: u32 = 240;
/// The bottom of the view in a window 820 high: the status bar's line below it (main's 779).
const VIEW_BOTTOM: f64 = 779.;

fn widths() -> impl Iterator<Item = u32> { (NARROWEST..=1400).step_by(20) }

/// What the face sketch's bar can say (`App::refresh_part_ready`), each a state of the table.
const PART_READY: [&str; 4] = [
    "Fixed sketch: no snaps or dimensions to the part",
    "Pick a support edge or face",
    "Checking support edges",
    "Part references need an exact support body",
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum State { Part, Section, Plane, Mirror, Delete, Sketch, FaceSketch(usize) }

const STATES: [State; 10] = [
    State::Part, State::Section, State::Plane, State::Mirror, State::Delete, State::Sketch,
    State::FaceSketch(0), State::FaceSketch(1), State::FaceSketch(2), State::FaceSketch(3),
];

impl State {
    /// The controls the toolbars show in this state (counted on main's window, by-hand
    /// widths' measurement): a table that finds fewer has lost a toolbar, not passed.
    fn count(self) -> usize {
        match self {
            State::Part => 57, State::Section => 62, State::Plane => 61, State::Mirror => 62,
            State::Delete => 59, State::Sketch => 66, State::FaceSketch(_) => 69,
        }
    }

    /// Main's frame at 1320 (`toolbar_wrap/main_1320.txt`, read off main's window at
    /// `3ef2c71c`) under this state's name; a face sketch's under the words main's window
    /// showed, the second.
    fn main_name(self) -> Option<&'static str> {
        Some(match self {
            State::Part => "part", State::Section => "section", State::Plane => "plane",
            State::Mirror => "mirror", State::Delete => "delete", State::Sketch => "sketch",
            State::FaceSketch(1) => "faceSketch", State::FaceSketch(_) => return None,
        })
    }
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
    match state {
        State::Part => {}
        State::Section => {
            app.command(cx, Command::Section);
            assert!(shown(app, cx, ids!(section_bar)));
        }
        State::Plane => {
            app.command(cx, Command::Plane);
            assert!(shown(app, cx, ids!(plane_choice)), "{}", app.status_text());
        }
        State::Mirror => {
            let id = built_box(app, cx);
            app.pick(cx, Some(id), false);
            app.command(cx, Command::Pattern(PatternTool::Mirror));
            assert!(shown(app, cx, ids!(mirror_choice)), "{}", app.status_text());
        }
        State::Delete => {
            // Box 1 and a pattern built on it (main's window: Box, Mirror on the Front plane).
            let id = built_box(app, cx);
            app.s.doc.mirror(id, solid_model::Plane3::Xy, 0., true).unwrap();
            app.document_changed(cx);
            let boxed = app.s.doc.items().iter().find(|i| i.name == "Box 1").unwrap().id;
            app.pick(cx, Some(boxed), false);
            app.command(cx, Command::Delete);
            assert!(shown(app, cx, ids!(delete_prompt)), "{}", app.status_text());
        }
        State::Sketch => {
            app.command(cx, Command::Sketch(SketchCommand::New(Plane::Xy)));
            assert!(shown(app, cx, ids!(sketch_bar)));
        }
        State::FaceSketch(words) => {
            let body = built_box(app, cx);
            let mesh = app.s.bodies[&body].mesh.clone();
            let face = mesh.face_info.iter().position(|f| f.normal == Some([0., 1., 0.])).unwrap();
            app.s.pick_part(Some(PickedPart { body, part: Part::Face(face as u32), point: [0., 30., 0.], normal: [0., 1., 0.] }), false);
            app.s.sketch_on_face().unwrap();
            app.document_changed(cx);
            assert!(shown(app, cx, ids!(part_sketch_bar)) && shown(app, cx, ids!(part_ready)));
            app.ui.label(cx, ids!(part_ready)).set_text(cx, PART_READY[words]);
        }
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
    rect: Rect,
}

impl Control {
    fn name(&self) -> String { format!("{}.{}", self.bar, self.id) }
}

/// The toolbars on the window, top to bottom: the wrapping ones, then the prompts' rows.
fn bars(app: &App, cx: &Cx) -> Vec<(LiveId, WidgetRef)> {
    let prompts: [&[LiveId]; 3] = [ids!(mirror_choice), ids!(plane_choice), ids!(delete_prompt)];
    WRAPPING_BARS.iter().chain(prompts.iter())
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
            let from_right = from_right || bar == id!(delete_prompt);
            out.push(Control { bar, id, kind, uid: child.widget_uid(), from_right, rect: child.area().rect(cx) });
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
        if !near(r.size.x, n.rect.size.x) || !near(r.size.y, n.rect.size.y) {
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
            let squeezed = state == State::FaceSketch(1) && c.bar == id!(sketch_bar) && c.from_right;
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

#[test]
fn every_toolbar_button_is_whole_on_the_window_at_every_width() {
    for words in PART_READY { assert!(include_str!("../refresh.rs").contains(words), "{words} is not the bar's"); }
    let main = main_1320();
    let (mut cells, mut failed) = (0, 0);
    let mut rows_by_width = Vec::new();
    for state in STATES {
        let (mut cx, mut app) = open(state);
        let cx = &mut cx;
        let mut target = UiCheckTarget::new(cx);
        draw(&mut target, &mut app, cx, 1400.);
        let natural = controls(&app, cx);
        for width in widths() {
            draw(&mut target, &mut app, cx, width as f64);
            let drawn = controls(&app, cx);
            let view = app.ui.widget(cx, ids!(viewport)).area().rect(cx);
            let mut faults = judge(state, width, &drawn, &natural, view, &main);
            faults.extend(rows_hold(state, width, &drawn, &main));
            cells += 1;
            if !faults.is_empty() {
                failed += 1;
                eprintln!("FAIL {state:?} at {width}: {}", faults.join("; "));
            }
            if [760, 1000, 1320].contains(&width) { rows_by_width.push(format!("{state:?} {width}: view top {}", view.pos.y)); }
        }
    }
    eprintln!("[toolbar-wrap] {}", rows_by_width.join(", "));
    eprintln!("toolbar cells {cells}, failed {failed}");
    assert_eq!((cells, failed), (590, 0));
}

/// The commands that open the system's file panel or read the recent list from disk: their
/// press is asserted to land on them, and the release is taken off the button so that nothing
/// opens.
const PRESS_ONLY: [LiveId; 7] = [id!(open_doc), id!(recent_doc), id!(import_step), id!(save_doc), id!(save_as), id!(export_stl), id!(export_step)];

fn mouse(app: &mut App, cx: &mut Cx, at: Vec2d, down: bool, time: f64) -> ActionsBuf {
    let window_id = app.ui.window(cx, ids!(main_window)).window_id().unwrap();
    let event = if down {
        Event::MouseDown(MouseDownEvent { abs: at, button: MouseButton::PRIMARY, window_id, modifiers: Default::default(), handled: Default::default(), time })
    } else {
        Event::MouseUp(MouseUpEvent { abs: at, button: MouseButton::PRIMARY, window_id, modifiers: Default::default(), time })
    };
    cx.capture_actions(|cx| app.handle_event(cx, &event))
}

/// What a press did, as a person sees it: the bar's words, the document, the tool in hand, the
/// toolbars and prompts on the window, the field with the keys.
fn seen(app: &App, cx: &Cx) -> String {
    let bars: Vec<String> = bars(app, cx).into_iter().map(|(id, _)| id.to_string()).collect();
    let tool = app.s.editor.as_ref().map(|e| format!("{:?}", e.drawing.tool));
    let listing = app.s.menu_target_selected(crate::tree_menu::Target::SectionPlane);
    format!("{:?} | {} | {:?} {:?} | {:?} | plane list {listing}", app.status_text(), app.s.doc.to_json(), tool, app.s.tool, bars)
}

fn from(actions: &Actions, uid: WidgetUid) -> Vec<String> {
    actions.iter().filter_map(|a| a.as_widget_action()).filter(|a| a.widget_uid == uid).map(|a| format!("{:?}", a.action)).collect()
}

fn clicked_elsewhere(actions: &Actions, uid: WidgetUid) -> bool {
    actions.iter().filter_map(|a| a.as_widget_action())
        .any(|a| a.widget_uid != uid && format!("{:?}", a.action).contains("Clicked("))
}

/// At 760 and at the narrowest width, a real press and release at each control's centre,
/// entering where the window's inputs enter (`App::handle_event`), does what that control does:
/// the same as its own action on a window in the same state, said and done the same.
#[test]
fn a_click_at_each_toolbar_button_centre_does_what_the_button_does() {
    let (mut cells, mut failed) = (0, 0);
    for state in STATES {
        for width in [760, NARROWEST] {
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
                let at = c.rect.pos + c.rect.size * 0.5;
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
                    // The section's plane is a field of a few words: a click on it opens their list
                    // (N-077), as its arrow does.
                    let choices = c.id == id!(section_plane);
                    if choices && !app.s.menu_target_selected(crate::tree_menu::Target::SectionPlane) {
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
                        Kind::Field if c.id == id!(section_plane) => press(&mut twin, cx2, ids!(choose_section_plane)),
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
    assert_eq!((cells, failed), (2 * STATES.iter().map(|s| s.count()).sum::<usize>(), 0));
}

/// The view does not move under a held pointer (N-330). In a face sketch 1200 wide the
/// relation bar holds one row without the reference buttons (Convert, Replace Reference,
/// Release Reference) and takes two with them: they come while a button is held in the view,
/// and the view keeps its rectangle until the release; then the toolbar takes its row and the
/// view gives the height.
#[test]
fn the_view_does_not_move_while_a_pointer_is_held() {
    let (mut cx, mut app) = open(State::FaceSketch(1));
    let cx = &mut cx;
    let mut target = UiCheckTarget::new(cx);
    let view = |app: &App, cx: &Cx| app.ui.widget(cx, ids!(viewport)).area().rect(cx);
    app.ui.view(cx, ids!(part_sketch_bar)).set_visible(cx, false);
    draw(&mut target, &mut app, cx, 1200.);
    let before = view(&app, cx);
    let at = before.pos + before.size * 0.5;
    mouse(&mut app, cx, at, true, 1.);
    app.ui.view(cx, ids!(part_sketch_bar)).set_visible(cx, true);
    draw(&mut target, &mut app, cx, 1200.);
    assert_eq!(view(&app, cx), before, "the view moved under the held pointer");
    let moved = mouse(&mut app, cx, at + dvec2(0., 40.), false, 1.05);
    app.handle_actions(cx, &moved);
    draw(&mut target, &mut app, cx, 1200.);
    let after = view(&app, cx);
    assert_eq!((after.pos.y, after.pos.y + after.size.y), (before.pos.y + 34., VIEW_BOTTOM), "after the release the bar takes its row");
}

/// The words of a face sketch's bar change as the part's edges are checked: they alone never
/// move a button or the view, at any width (the demos of v0.3, v0.8, v0.10 and v0.12 click in
/// the view while they change).
#[test]
fn the_face_sketch_words_never_move_a_button_or_the_view() {
    let mut frames: Vec<Vec<(String, Vec<(String, Rect)>, Rect)>> = Vec::new();
    for words in 0..PART_READY.len() {
        let (mut cx, mut app) = open(State::FaceSketch(words));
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
    let (mut cx, mut app) = open(State::Sketch);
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
    PartTool(&'static str),
    PartSelected(&'static str),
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
    /// A Sketch Row or Ring waiting for its fields (the size field gives way to them).
    Copy(crate::sketch_copies::CopyTool),
    /// The sketch's circle selected, with Pick and with Line in hand.
    CircleSelected(SketchTool),
}

/// The controls that leave a bar within a mode, each with the widget that holds its room.
const ROOMS: [(&str, &str, &[LiveId]); 1] = [("sketch_bar", "sketch_size", ids!(sketch_size_room))];

const PART_TOOLS: [&str; 4] = ["tool_select", "tool_move", "tool_rotate", "tool_measure"];

fn within_list(mode: State) -> Vec<Within> {
    use crate::sketch_copies::CopyTool;
    let mut list = vec![Within::AsOpened];
    if mode == State::Part {
        list.extend(PART_TOOLS.map(Within::PartTool));
        list.extend(PART_TOOLS.map(Within::PartSelected));
        return list;
    }
    list.extend([SketchTool::Line, SketchTool::Rectangle, SketchTool::Circle, SketchTool::Centreline, SketchTool::Slot,
        SketchTool::Path, SketchTool::Pick, SketchTool::Dimension, SketchTool::CentreRectangle, SketchTool::Trim,
        SketchTool::Point].map(Within::Tool));
    list.extend([Within::Arc, Within::LineCorner, Within::LineBetween, Within::CircleCentre, Within::RectangleCorner,
        Within::FilletPicking, Within::Copy(CopyTool::Row), Within::Copy(CopyTool::Ring),
        Within::CircleSelected(SketchTool::Pick), Within::CircleSelected(SketchTool::Line)]);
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

/// The mode opened, with a part in it for Part and a circle in the sketch, then the change
/// made as a person makes it. Says what it reached, so that a cell cannot pass on a change
/// that did not happen.
fn open_within(mode: State, within: Within) -> (Cx, App, UiCheckTarget, String) {
    let (mut cx_owned, mut app) = open(mode);
    let cx = &mut cx_owned;
    let mut target_owned = UiCheckTarget::new(cx);
    let target = &mut target_owned;
    let mut part = None;
    if mode == State::Part {
        part = Some(built_box(&mut app, cx));
        app.pick(cx, None, false);
    } else {
        let id = app.s.editor.as_ref().unwrap().id;
        app.s.doc.sketch_add(id, solid_engine::Outline::Circle { center: [0., 0.], radius: 10. }).unwrap();
        app.document_changed(cx);
    }
    draw(target, &mut app, cx, 1320.);
    let view = app.ui.widget(cx, ids!(viewport)).area().rect(cx);
    let spot = |fx: f64, fy: f64| view.pos + dvec2(view.size.x * fx, view.size.y * fy);
    let tool = |app: &mut App, cx: &mut Cx, t| { app.command(cx, Command::Sketch(SketchCommand::Tool(t))); };
    match within {
        Within::AsOpened => {}
        Within::PartTool(id) => press(&mut app, cx, &[LiveId::from_str(id)]),
        Within::PartSelected(id) => {
            app.pick(cx, part, false);
            press(&mut app, cx, &[LiveId::from_str(id)]);
        }
        Within::Tool(t) => tool(&mut app, cx, t),
        Within::Arc => {
            tool(&mut app, cx, SketchTool::Line);
            app.command(cx, Command::Sketch(SketchCommand::Arc));
        }
        Within::LineCorner | Within::LineBetween => {
            tool(&mut app, cx, SketchTool::Line);
            view_click(&mut app, cx, target, spot(0.2, 0.2), 1.);
            if matches!(within, Within::LineBetween) { view_click(&mut app, cx, target, spot(0.35, 0.2), 3.); }
        }
        Within::CircleCentre => {
            tool(&mut app, cx, SketchTool::Circle);
            view_click(&mut app, cx, target, spot(0.2, 0.2), 1.);
        }
        Within::RectangleCorner => {
            tool(&mut app, cx, SketchTool::Rectangle);
            view_click(&mut app, cx, target, spot(0.2, 0.2), 1.);
        }
        Within::FilletPicking => { app.command(cx, Command::Sketch(SketchCommand::Fillet)); }
        Within::Copy(copy) => { app.command(cx, Command::Sketch(SketchCommand::Copy(copy))); }
        Within::CircleSelected(t) => {
            tool(&mut app, cx, SketchTool::Pick);
            let on = app.ui.solid_viewport(cx, ids!(viewport)).window_point_for_test([0., 10.]).unwrap();
            view_click(&mut app, cx, target, on, 1.);
            if t != SketchTool::Pick { tool(&mut app, cx, t); }
        }
    }
    let reached = match &app.s.editor {
        None => format!("tool {:?}, selected {:?}", app.s.tool, app.s.tree_selection()),
        Some(e) => format!("tool {:?}, corners {}, picked {:?}, pick session {:?}, copy {:?}", e.drawing.tool,
            e.drawing.in_progress(), e.picked, e.pick_session.as_ref().map(|s| s.command()), e.pending_copy),
    };
    (cx_owned, app, target_owned, reached)
}

/// N-370: within one mode (a part, a sketch, a sketch on a part) and one width, the toolbar's
/// rows and every control's place are the same whatever tool is in hand, whatever is selected
/// and wherever a gesture stands. Each cell: a mode, a width, a change within the mode; it
/// fails on any control or the view standing elsewhere than in the mode as it opened.
#[test]
fn within_a_mode_the_rows_do_not_change_with_the_tool_the_selection_or_a_gesture() {
    let modes = [State::Part, State::Sketch, State::FaceSketch(1)];
    let (mut cells, mut failed) = (0, 0);
    let mut reached_all = Vec::new();
    for mode in modes {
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
    assert_eq!(failed, 0, "{failed} of {cells} cells");
}
