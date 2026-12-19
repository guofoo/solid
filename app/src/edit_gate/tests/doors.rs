//! N-360, A: a typed field has one door (`commit_fields`), and no input that takes the field
//! passes it. Review BH's third read found the window's Close take a field that was refused and
//! go on: with unsaved work its prompt opened and took the focus (and the answer's refresh wrote
//! the old value over the 14), on a clean document the window closed and the 14 went with it.
//!
//! The rows are made from the callers of `commit_fields` (`tests::sources::` holds that list):
//! each input that reaches one, 14 typed in Length 1 while the support edges are checked, then
//! (a) refused whole: the text, the document and the file on disk as they were, no prompt, no
//! confirmation, nothing closed, and the bar says why; (b) the same input after the answer does
//! what the waited control does (the document, the file on disk, the prompt).
//!
//! Where each enters: a button by its action with the field's blur in the same batch (as the
//! platform reports a press elsewhere); the window's Close by the platform's
//! `WindowCloseRequested` and Quit by its `QuitRequested`, through `App::handle_event`; the
//! prompt's answers by their buttons' actions; a feature command by `App::command`, the door a
//! menu item or the remote reaches with no blur. A test window draws nothing, so the platform
//! cannot say that the key focus takes text (`Cx::key_focus_takes_text` is false): after the
//! answer Close and Quit take no field here, in the row and in its control alike; the hidden
//! windows of the release build show the field taken.
//!
//! N-366: rows for the other places that apply a field's exit (`tests::sources::`'s appliers):
//! Save and Save with a tool in hand, Save As's answer, a feature's reply (it waits for a focused
//! draft and says nothing), and the field's Return while input is held. A held exit's replay
//! (`apply_deferred_field`) is not a row: a test window cannot settle the focus that replays the
//! queue, so the held row stops where the exit would enter it.
use super::*;
use super::entries::{in_hand, label_click, length_field, press, returned, type_into};
use crate::tests::temp_place::TempPlace;

/// The part written at a path of its own (Save writes there), opened, the check of Sketch 3 run
/// from Open with 14 typed in Length 1. `unsaved`: Length 1 made 16 after the answer first, then
/// Undo and Redo, the check run by the Redo: the document has unsaved work.
fn typed_at(place: &TempPlace, unsaved: bool, door: Door) -> (Cx, App, LiveId) {
    let path = place.join("part.solid");
    std::fs::write(&path, LOSS).unwrap();
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.open_from(&mut cx, path);
    crate::tests::wait_for_file(&mut cx, &mut app);
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    if !unsaved { hold_nested(&mut app); }
    app.document_changed(&mut cx);
    if unsaved { release_all(&mut app, &mut cx); }
    app.pick(&mut cx, Some(SKETCH), false);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
    if !unsaved { closed_fixture(&mut app, &mut cx, false); }
    label_click(&mut app, &mut cx, LENGTH_1);
    let mut key = length_field(&mut app, &mut cx);
    if unsaved {
        release_all(&mut app, &mut cx);
        type_into(&mut app, &mut cx, &[key], "16");
        returned(&mut app, &mut cx, &[key]);
        release_all(&mut app, &mut cx);
        press(&mut app, &mut cx, ids!(undo), None);
        release_all(&mut app, &mut cx);
        hold_nested(&mut app);
        press(&mut app, &mut cx, ids!(redo), None);
        label_click(&mut app, &mut cx, LENGTH_1);
        key = length_field(&mut app, &mut cx);
        assert_eq!(app.ui.text_input(&cx, &[key]).text(), "16");
        assert!(app.s.is_modified(), "unsaved work");
    } else {
        assert_eq!(app.ui.text_input(&cx, &[key]).text(), "12");
        assert!(!app.s.is_modified(), "a clean document");
    }
    if door == Door::SaveWithTool {
        // A tool in hand with Length 1's Value shown, as a double click on its label with
        // Dimension in hand leaves them (a tool's button drops the pick, so it is set here).
        app.s.editor.as_mut().unwrap().drawing.choose(SketchTool::Dimension);
        assert_eq!(app.s.editor.as_ref().unwrap().drawing.tool, SketchTool::Dimension, "Dimension in hand");
        key = length_field(&mut app, &mut cx);
    }
    assert!(app.s.unchecked_editor().is_some(), "the check runs");
    type_into(&mut app, &mut cx, &[key], "14");
    (cx, app, key)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Door {
    /// `apply_action_batch`: a sketch command's button, the field's blur in the same batch.
    Button,
    /// `dispatch_command`, a feature from the sketch: Extrude, by its command.
    Extrude,
    /// `request_window_close`: the window's Close, by the platform's close request.
    Close,
    /// `allow_close`: Quit, by the platform's quit request.
    Quit,
    /// Save, as its key and menu give it (`dispatch_command`'s Save, `save_in_hand`).
    Save,
    /// Save with Dimension in hand (`enter_save_field`).
    SaveWithTool,
    /// Save As's dialog answering with a path (`file_dialog_actions`, `commit_reply_field`).
    Dialog,
    /// A feature's reply arriving (`ready_for_reply`, `commit_reply_field`).
    Reply,
    /// The field's Return while input is held (`hold_action_batch`, `hold_field_exits`), then
    /// the hold ends as Finish in Edges' answer ends it.
    Held,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Then { Nothing, Cancel, Save }

/// The window's close request: whether the window may close.
fn request_close(app: &mut App, cx: &mut Cx) -> bool {
    let window = app.ui.window(cx, ids!(main_window)).window_id().unwrap();
    let accepted = std::rc::Rc::new(std::cell::Cell::new(true));
    app.handle_event(cx, &Event::WindowCloseRequested(WindowCloseRequestedEvent { window_id: window, accept_close: accepted.clone() }));
    accepted.get()
}

/// The platform's quit request: whether Solid may end (the request not held).
fn request_quit(app: &mut App, cx: &mut Cx) -> bool {
    let event = Event::QuitRequested(QuitRequestedEvent::new(QuitReason::Menu));
    app.handle_event(cx, &event);
    let Event::QuitRequested(request) = event else { unreachable!() };
    !request.handled.get()
}

fn choose(app: &mut App, cx: &mut Cx, path: &[LiveId]) {
    let button = app.ui.button(cx, path);
    let actions = cx.capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
    app.handle_actions(cx, &actions);
}

/// The input through its entry. Whether the window or Solid may close (Close, Quit).
fn enter(app: &mut App, cx: &mut Cx, door: Door, key: LiveId) -> bool {
    match door {
        Door::Button => { press(app, cx, ids!(sketch_horizontal), Some(key)); false }
        Door::Extrude => { app.command(cx, Command::Sketch(SketchCommand::Feature(crate::features::Feature::Extrude))); false }
        Door::Close => request_close(app, cx),
        Door::Quit => request_quit(app, cx),
        Door::Save | Door::SaveWithTool => { app.command(cx, Command::Save); crate::tests::wait_for_file(cx, app); false }
        Door::Dialog => {
            app.s.asked = Some(Asked::Save);
            let path = app.s.path.clone().unwrap();
            app.handle_actions(cx, &[Box::new(FileDialogAction::SaveFileSelected { id: id!(dialog), path })]);
            crate::tests::wait_for_file(cx, app);
            false
        }
        Door::Reply => { app.ready_for_reply(cx, Command::Sketch(SketchCommand::Feature(crate::features::Feature::Extrude))); false }
        Door::Held => {
            app.hold_input_until_edit_answers();
            returned(app, cx, &[key]);
            app.service_waited_edit(cx);
            app.replay_deferred_input(cx);
            false
        }
    }
}

/// Everything a row compares: what may close, the prompt and a confirmation asked, the field's
/// text, what is in hand, the document, the file on disk.
fn seen(app: &App, cx: &Cx, key: LiveId, closes: bool, place: &TempPlace) -> String {
    let text = app.ui.text_input(cx, &[key]).text();
    let hand = app.s.editor.as_ref().map(|_| in_hand(app, cx)).unwrap_or_default();
    format!("closes {closes} clean_close {} prompt {:?}/{} confirm {:?} held {} text {text:?} hand {hand} doc {} disk {}",
        app.clean_close, app.close_prompt.map(|p| p as u8), app.ui.view(cx, ids!(close_prompt)).visible(),
        app.s.confirm_discard, app.input_is_held(), app.s.doc.to_json().len(), std::fs::read(place.join("part.solid")).map_or(0, |b| b.len()))
}

/// After the answer: the input, and the prompt's answer if it asked.
fn after_answer(app: &mut App, cx: &mut Cx, door: Door, then: Then, key: LiveId, place: &TempPlace) -> (String, String, Vec<u8>) {
    let mut closes = enter(app, cx, door, key);
    let prompt = app.ui.view(cx, ids!(close_prompt)).visible();
    match then {
        Then::Nothing => {}
        Then::Cancel if prompt => choose(app, cx, ids!(close_cancel)),
        Then::Save if prompt => {
            choose(app, cx, ids!(close_save));
            crate::tests::wait_for_file(cx, app);
            closes = app.close_prompt == Some(crate::close_prompt::ClosePrompt::Closing);
        }
        _ => {}
    }
    (seen(app, cx, key, closes, place), app.s.doc.to_json(), std::fs::read(place.join("part.solid")).unwrap())
}

/// Every door of a typed field, refused whole while the edges are checked and taken after the
/// answer as its control takes it.
#[test]
fn a_typed_field_is_refused_at_every_door_that_takes_it() {
    let rows = [
        (Door::Button, false, Then::Nothing), (Door::Extrude, false, Then::Nothing),
        (Door::Close, false, Then::Nothing), (Door::Close, true, Then::Cancel), (Door::Close, true, Then::Save),
        (Door::Quit, false, Then::Nothing), (Door::Quit, true, Then::Nothing),
        // N-366: the other places that apply a field's exit (`tests::sources::`'s appliers).
        (Door::Save, false, Then::Nothing), (Door::Save, true, Then::Nothing),
        (Door::SaveWithTool, false, Then::Nothing), (Door::SaveWithTool, true, Then::Nothing),
        (Door::Dialog, false, Then::Nothing), (Door::Dialog, true, Then::Nothing),
        (Door::Reply, false, Then::Nothing), (Door::Held, false, Then::Nothing), (Door::Held, true, Then::Nothing),
    ];
    let mut faults = Vec::new();
    for (door, unsaved, then) in rows {
        let name = format!("{door:?} {} {then:?}", if unsaved { "unsaved" } else { "clean" });
        eprintln!("edit gate field doors: row {name}");
        let place = TempPlace::new("field-doors");
        let (mut cx, mut app, key) = typed_at(&place, unsaved, door);
        let before = (app.s.doc.to_json(), std::fs::read(place.join("part.solid")).unwrap(), seen(&app, &cx, key, false, &place), app.status_text());
        edit_gate::REFUSED_WITH.with(|r| r.borrow_mut().take());
        let closes = enter(&mut app, &mut cx, door, key);
        let mut wrong = Vec::new();
        if closes { wrong.push("the close went on".to_string()); }
        // A feature's reply waits while a field holds a draft with the focus
        // (`has_focused_property_draft`): it takes nothing, refuses nothing and says nothing.
        let said = if door == Door::Reply { before.3.clone() } else { CHECKING.to_string() };
        if app.status_text() != said { wrong.push(format!("said {:?}", app.status_text())); }
        if !super::entries::focused(&app, &cx, key) { wrong.push(format!("the focus went to {}", super::entries::focus(&app, &cx))); }
        if app.ui.text_input(&cx, &[key]).text() != "14" { wrong.push(format!("the field shows {:?}", app.ui.text_input(&cx, &[key]).text())); }
        if app.s.doc.to_json() != before.0 { wrong.push("the document CHANGED".into()); }
        if std::fs::read(place.join("part.solid")).unwrap() != before.1 { wrong.push("the file on disk CHANGED".into()); }
        let now = seen(&app, &cx, key, closes, &place);
        if now != before.2 { wrong.push(format!("{now} for {}", before.2)); }
        if app.input_is_held() {
            // The exit went into the queue: its replay applies the field's text (a test window
            // cannot settle the focus that replays it, and the answer waits behind the queue).
            wrong.push("the field's exit was held for the queue while the gate is closed".into());
            faults.push(format!("{name}: {}", wrong.join(", ")));
            continue;
        }
        release_all(&mut app, &mut cx);
        let (row, file, disk) = after_answer(&mut app, &mut cx, door, then, key, &place);
        app.s.gate = None;
        let control_place = TempPlace::new("field-doors-control");
        let (mut cx, mut control, key) = typed_at(&control_place, unsaved, door);
        release_all(&mut control, &mut cx);
        let (theirs, their_file, their_disk) = after_answer(&mut control, &mut cx, door, then, key, &control_place);
        control.s.gate = None;
        if row != theirs { wrong.push(format!("after the answer {row} for the control's {theirs}")); }
        if file != their_file { wrong.push("the document after the answer not the control's".into()); }
        if disk != their_disk { wrong.push("the file on disk after the answer not the control's".into()); }
        if !wrong.is_empty() { faults.push(format!("{name}: {}", wrong.join(", "))); }
    }
    eprintln!("edit gate field doors: {} rows, {} faults", rows.len(), faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Law U (e) (fieldundo1, N-457): a refused draft is the same visit and keeps its own Undo.
/// Length 1 (12) made 14 while the check runs, then "5" typed at its end through the window
/// (145); its Return is refused and the focus given back to the field; Cmd+Z in the field takes
/// the "5" back (14), and Cmd+Shift+Z puts it back (145). The window gives every focus change
/// as the platform does, `Event::KeyFocus` through `App::handle_event`, so the door sees it.
#[test]
fn a_refused_draft_keeps_its_own_undo() {
    use makepad_widgets::ui_checks::UiCheckTarget;
    fn window(app: &mut App, cx: &mut Cx, event: Event) {
        let actions = cx.capture_actions(|cx| app.handle_event(cx, &event));
        app.handle_actions(cx, &actions);
        for _ in 0..4 {
            let prev = cx.keyboard.key_focus();
            cx.action(());
            cx.handle_actions();
            let focus = cx.keyboard.key_focus();
            if focus == prev { return; }
            let event = Event::KeyFocus(KeyFocusEvent { prev, focus });
            let actions = cx.capture_actions(|cx| app.handle_event(cx, &event));
            app.handle_actions(cx, &actions);
        }
    }
    let key_down = |code: KeyCode, shift: bool, primary: bool| Event::KeyDown(KeyEvent {
        key_code: code,
        modifiers: KeyModifiers { logo: primary && cfg!(target_os = "macos"), control: primary && !cfg!(target_os = "macos"), shift, ..Default::default() },
        ..Default::default()
    });
    let place = TempPlace::new("refused-undo");
    let (mut cx, mut app, key) = typed_at(&place, false, Door::Save);
    let input = app.ui.text_input(&cx, &[key]);
    let widget = app.ui.widget(&cx, &[key]);
    let mut target = UiCheckTarget::new(&mut cx);
    target.draw(&mut cx, &widget, dvec2(170., 32.));
    cx.set_key_focus_from_user(input.area());
    window(&mut app, &mut cx, Event::Signal);
    assert!(cx.has_key_focus(input.area()), "the field has the focus");
    window(&mut app, &mut cx, key_down(KeyCode::KeyA, false, true));
    window(&mut app, &mut cx, key_down(KeyCode::ArrowRight, false, false));
    window(&mut app, &mut cx, Event::TextInput(TextInputEvent { input: "5".into(), ..Default::default() }));
    assert_eq!(input.text(), "145");
    window(&mut app, &mut cx, key_down(KeyCode::ReturnKey, false, false));
    assert_eq!(app.status_text(), CHECKING, "the Return is refused");
    target.draw(&mut cx, &widget, dvec2(170., 32.));
    window(&mut app, &mut cx, Event::Signal);
    assert!(cx.has_key_focus(input.area()), "the focus is given back to the field");
    assert_eq!(input.text(), "145", "the draft stays as typed");
    window(&mut app, &mut cx, key_down(KeyCode::KeyZ, false, true));
    let undone = input.text();
    window(&mut app, &mut cx, key_down(KeyCode::KeyZ, true, true));
    let redone = input.text();
    assert_eq!((undone.as_str(), redone.as_str()), ("14", "145"), "the refused draft's own Undo and Redo");
    // The focus taken away (a press elsewhere): the blur is refused, the focus comes back with
    // no key between, and the draft's own Undo is still there.
    cx.set_key_focus_from_user(Area::Empty);
    window(&mut app, &mut cx, Event::Signal);
    target.draw(&mut cx, &widget, dvec2(170., 32.));
    window(&mut app, &mut cx, Event::Signal);
    assert!(cx.has_key_focus(input.area()), "the refused blur gives the focus back to the field");
    assert_eq!(input.text(), "145");
    window(&mut app, &mut cx, key_down(KeyCode::KeyZ, false, true));
    assert_eq!(input.text(), "14", "the refused draft's own Undo after the focus came back");
    app.s.gate = None;
}
