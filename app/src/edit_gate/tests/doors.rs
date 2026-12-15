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
use super::*;
use super::entries::{in_hand, label_click, length_field, press, returned, type_into};
use crate::tests::temp_place::TempPlace;

/// The part written at a path of its own (Save writes there), opened, the check of Sketch 3 run
/// from Open with 14 typed in Length 1. `unsaved`: Length 1 made 16 after the answer first, then
/// Undo and Redo, the check run by the Redo: the document has unsaved work.
fn typed_at(place: &TempPlace, unsaved: bool) -> (Cx, App, LiveId) {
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
    }
}

/// Everything a row compares: what may close, the prompt and a confirmation asked, the field's
/// text, what is in hand, the document, the file on disk.
fn seen(app: &App, cx: &Cx, key: LiveId, closes: bool, place: &TempPlace) -> String {
    let text = app.ui.text_input(cx, &[key]).text();
    let hand = app.s.editor.as_ref().map(|_| in_hand(app, cx)).unwrap_or_default();
    format!("closes {closes} clean_close {} prompt {:?}/{} confirm {:?} text {text:?} hand {hand} doc {} disk {}",
        app.clean_close, app.close_prompt.map(|p| p as u8), app.ui.view(cx, ids!(close_prompt)).visible(),
        app.s.confirm_discard, app.s.doc.to_json().len(), std::fs::read(place.join("part.solid")).map_or(0, |b| b.len()))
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
    ];
    let mut faults = Vec::new();
    for (door, unsaved, then) in rows {
        let name = format!("{door:?} {} {then:?}", if unsaved { "unsaved" } else { "clean" });
        let place = TempPlace::new("field-doors");
        let (mut cx, mut app, key) = typed_at(&place, unsaved);
        let before = (app.s.doc.to_json(), std::fs::read(place.join("part.solid")).unwrap(), seen(&app, &cx, key, false, &place));
        edit_gate::REFUSED_WITH.with(|r| r.borrow_mut().take());
        let closes = enter(&mut app, &mut cx, door, key);
        let mut wrong = Vec::new();
        if closes { wrong.push("the close went on".to_string()); }
        if app.status_text() != CHECKING { wrong.push(format!("said {:?}", app.status_text())); }
        if app.ui.text_input(&cx, &[key]).text() != "14" { wrong.push(format!("the field shows {:?}", app.ui.text_input(&cx, &[key]).text())); }
        if app.s.doc.to_json() != before.0 { wrong.push("the document CHANGED".into()); }
        if std::fs::read(place.join("part.solid")).unwrap() != before.1 { wrong.push("the file on disk CHANGED".into()); }
        let now = seen(&app, &cx, key, closes, &place);
        if now != before.2 { wrong.push(format!("{now} for {}", before.2)); }
        release_all(&mut app, &mut cx);
        let (row, file, disk) = after_answer(&mut app, &mut cx, door, then, key, &place);
        app.s.gate = None;
        let control_place = TempPlace::new("field-doors-control");
        let (mut cx, mut control, key) = typed_at(&control_place, unsaved);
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
