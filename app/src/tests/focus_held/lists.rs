//! N-656, the laws of an open list (review CX, findings 2 to 4), generated from the ways a list
//! opens: every choice field by a click and its ▾ by the mouse (the table's rows), every ▾ button
//! `layout.rs` declares that is no choice field's, and the lists a command opens by itself
//! (Revolve and Revolve Cut ask for the axis).
//!
//! A: while a list is open no key reaches the part. With the keys on the field or the button that
//!    owns it, the key is theirs (the table's rows); anywhere else (the view, nothing) Escape
//!    closes the list and does what it does for its command, and every other key does nothing.
//! B: a list does not outlive its field's turn: Return in the field, Tab or Shift+Tab away from
//!    the field or the button, a click elsewhere and the end of the command each close it. A
//!    click on another text field closes it and gives that field the keys (review DC, item 3).
//! C: the ▾ buttons are found in `layout.rs`, not listed: each one that is no choice field's is
//!    the window's (`field_choices::LIST_BUTTONS`), and a row here opens its list and holds it.
use super::*;

/// What opens a list.
#[derive(Clone, Copy, Debug)]
enum Opener {
    /// A choice field clicked, or its ▾ pressed with the mouse: a row of the table.
    Row(Row),
    /// A ▾ button of `layout.rs` that is no choice field's, pressed with the mouse.
    Button(LiveId),
    /// A command that opens its list by itself, the keys left on the view.
    Command(Feature),
}

impl std::fmt::Display for Opener {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Opener::Row(row) => write!(f, "{row}"),
            Opener::Button(b) => write!(f, "{b} pressed"),
            Opener::Command(c) => write!(f, "{c:?} asking for its axis"),
        }
    }
}

/// The ▾ buttons of `layout.rs` that are no choice field's.
pub(super) fn list_buttons() -> Vec<LiveId> {
    declared().into_iter().filter(|(_, kind)| *kind == "list").map(|(b, _)| b).collect()
}

/// Every way a list opens, each owner (the field's ▾, the list button) by the first of its rows
/// whose form shows it.
fn openers() -> Vec<Opener> {
    let mut out = vec![];
    for row in rows() {
        if row.showing == Showing::First && matches!(row.route, Route::Click | Route::Pressed) && button_of(row.field).is_some() {
            out.push(Opener::Row(row));
        }
    }
    out.extend(list_buttons().into_iter().map(Opener::Button));
    out.extend([Feature::Revolve, Feature::RevolveCut].map(Opener::Command));
    out
}

/// What owns the opened list and holds the keys right after the opening, if anything does.
fn owner(opener: Opener) -> Option<LiveId> {
    match opener {
        Opener::Row(row) if row.route == Route::Click => Some(row.field),
        Opener::Row(row) => button_of(row.field),
        Opener::Button(b) => Some(b),
        Opener::Command(_) => None,
    }
}

/// The ▾ a row stands for: what is paid when it opens its list.
fn paid(opener: Opener) -> String {
    match opener {
        Opener::Row(row) => format!("{} by {:?}", button_of(row.field).unwrap(), row.route),
        Opener::Button(b) => format!("{b}"),
        Opener::Command(c) => format!("{c:?}"),
    }
}

/// The window with the list just opened by `opener`.
fn open(opener: Opener) -> Result<Win, String> {
    let w = match opener {
        Opener::Row(row) => make(row)?,
        Opener::Button(button) => {
            let mut w = showing(button)?;
            w.focus_to(live_id!(viewport));
            w.click(button);
            w
        }
        Opener::Command(feature) => {
            let mut doc = document(Form::Panel);
            let sketch = sketch_of(&doc);
            let mut w = Win::open(&mut doc, false);
            w.tree_row(sketch, false);
            w.draw();
            w.command(Command::Sketch(SketchCommand::Feature(feature)));
            w.draw();
            w
        }
    };
    if w.app.open_menu_target(&w.cx).is_none() { return Err(format!("no list opened: {}", w.app.status_text())); }
    Ok(w)
}

/// The window with the command that shows the list button `button` waiting, the button drawn.
fn showing(button: LiveId) -> Result<Win, String> {
    let tool = match button {
        b if b == live_id!(choose_mirror_plane) => crate::patterns::PatternTool::Mirror,
        b if b == live_id!(choose_circular_axis) => crate::patterns::PatternTool::Circular,
        // Law C: a ▾ the layout declares that no row knows how to show is held by none.
        other => return Err(format!("{other}: no row knows the command that shows it")),
    };
    let mut w = Win::open(&mut document(Form::Panel), false);
    w.set_state(Form::Panel, State::Body);
    w.command(Command::Pattern(tool));
    w.draw();
    if !w.shown(button) { return Err(format!("{button} is not shown: {}", w.app.status_text())); }
    Ok(w)
}

/// The keys of law A: the stray keys, the keys that move on, and a letter.
fn keys(state: State) -> Vec<Key> {
    let mut keys = strays(state);
    keys.extend([Key::Tab, Key::ShiftTab, Key::Return, Key::Char('x'), Key::Char('1')]);
    keys
}

/// Where law A puts the keys while the list stays open.
#[derive(Clone, Copy, Debug)]
enum Away { View, Nothing }

fn put_keys(w: &mut Win, away: Away) {
    match away {
        Away::View => w.focus_to(live_id!(viewport)),
        Away::Nothing => {
            w.cx.set_key_focus_from_user(Area::Empty);
            w.settle(ActionsBuf::new());
        }
    }
}

/// Law A for one opener with the keys put `away`: what it found wrong, and what Escape did.
fn law_a(opener: Opener, away: Away) -> Result<(Vec<String>, String), String> {
    let mut w = open(opener)?;
    let state = match opener { Opener::Row(row) => row.state, _ => State::Body };
    put_keys(&mut w, away);
    w.draw();
    let mut wrong = vec![];
    if w.app.open_menu_target(&w.cx).is_none() { return Err("the list closed when the keys went away".into()); }
    let part = w.seen().doc;
    for key in keys(state) {
        let before = w.seen();
        w.key(key);
        w.draw();
        let changed = before.changed(&w.seen());
        if !changed.is_empty() { wrong.push(format!("{key:?} on {} changed {}", w.focus(), changed.join(", "))); }
    }
    w.key(Key::Escape);
    w.draw();
    if w.app.open_menu_target(&w.cx).is_some() { wrong.push("Escape left the list open".into()); }
    if w.seen().doc != part { wrong.push("Escape changed the part".into()); }
    Ok((wrong, w.app.status_text()))
}

/// The ways law B ends a list's turn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    /// Return in the field that owns the list.
    Return,
    Tab,
    ShiftTab,
    /// A click on the view.
    Elsewhere,
    /// A click on another text field of the window (review DC, item 3): the list closes and the
    /// field takes the keys as a click gives them.
    ClickField,
    /// The command the list chooses for ended, by no key or click of the person (its visit
    /// ended, as Cancel or another command ends it).
    Command,
}

/// Law B for one opener and one end: whether the list is closed after it.
fn law_b(opener: Opener, end: End) -> Result<Option<String>, String> {
    let mut w = open(opener)?;
    let owner = owner(opener);
    if let Some(owner) = owner {
        if !w.holds(owner) { return Err(format!("{owner} does not hold the keys after the opening: on {}", w.focus())); }
    }
    match end {
        End::Return => w.key(Key::Return),
        End::Tab => w.key(Key::Tab),
        End::ShiftTab => w.key(Key::ShiftTab),
        End::Elsewhere => {
            let at = w.centre(live_id!(viewport));
            w.click_at(at);
        }
        End::Command => {
            let actions = w.cx.capture_actions(|cx| { w.app.end_visit(cx); });
            w.settle(actions);
            w.event(Event::Signal);
        }
        End::ClickField => {
            let Some(other) = fields().into_iter().find(|f| Some(*f) != owner && button_of(*f).is_none() && w.shown(*f)) else {
                return Ok(Some(format!("no other text field is shown: {}", w.app.status_text())));
            };
            let at = w.centre(other);
            w.click_at(at);
            w.draw();
            if !(w.holds(other) && w.cx.key_focus_takes_text()) {
                return Ok(Some(format!("{other} clicked with the list open: the keys on {}", w.focus())));
            }
            for key in [Key::Backspace, Key::Delete] {
                let before = w.seen();
                w.key(key);
                w.draw();
                let changed = before.changed(&w.seen());
                if !changed.is_empty() { return Ok(Some(format!("{other} clicked with the list open: {key:?} changed {}", changed.join(", ")))); }
            }
        }
    }
    w.draw();
    Ok(w.app.open_menu_target(&w.cx).map(|target| format!("{target:?} still open after {end:?}, the keys on {}", w.focus())))
}

/// The ends that apply to an opener: Return where a field owns the list, Tab and Shift+Tab where
/// a field or a button does, a click elsewhere always, the command's end where the list is a
/// command's (a choice field's form ends by Return, by a click or by its own exits).
fn ends(opener: Opener) -> Vec<End> {
    let field = matches!(opener, Opener::Row(row) if row.route == Route::Click);
    let mut out = vec![];
    if field { out.push(End::Return); }
    if owner(opener).is_some() { out.extend([End::Tab, End::ShiftTab]); }
    out.extend([End::Elsewhere, End::ClickField]);
    if matches!(opener, Opener::Button(_) | Opener::Command(_)) { out.push(End::Command); }
    out
}

/// One opener's rows of laws A and B.
fn rows_of(opener: Opener, red: &mut Vec<String>, escapes: &mut Vec<String>) -> Result<usize, String> {
    let mut count = 0;
    for away in [Away::View, Away::Nothing] {
        let (wrong, escape) = law_a(opener, away)?;
        count += 1;
        escapes.push(format!("{opener}, the keys on {away:?}: Escape -> {escape:?}"));
        red.extend(wrong.into_iter().map(|w| format!("A {opener}, the keys on {away:?}: {w}")));
    }
    for end in ends(opener) {
        if let Some(wrong) = law_b(opener, end)? { red.push(format!("B {opener}: {wrong}")); }
        count += 1;
    }
    Ok(count)
}

/// Laws A and B by every way a list opens, each owner by the first row whose form shows it; the
/// owners no row showed are named, and must be none.
#[test]
fn an_open_list_keeps_the_keys_from_the_part_and_closes_with_its_turn() {
    let mut red = vec![];
    let mut escapes = vec![];
    let mut held: Vec<String> = vec![];
    let mut cells = 0;
    let mut unshown = vec![];
    for opener in openers() {
        if held.contains(&paid(opener)) { continue; }
        eprintln!("open list row: {opener}");
        match rows_of(opener, &mut red, &mut escapes) {
            Ok(n) => { cells += n; held.push(paid(opener)); }
            Err(why) => unshown.push(format!("{opener}: {why}")),
        }
    }
    eprintln!("open lists: {} owners, {cells} cells, {} red\nEscape:\n{}", held.len(), red.len(), escapes.join("\n"));
    // Every choice field's ▾ by a click in its field and by the mouse, every list button, and
    // the lists commands open.
    let mut owed: Vec<String> = vec![];
    for b in crate::field_choices::CHOICE_BUTTONS { owed.extend([format!("{b} by Click"), format!("{b} by Pressed")]); }
    owed.extend(list_buttons().into_iter().map(|b| format!("{b}")));
    owed.extend([Feature::Revolve, Feature::RevolveCut].map(|c| format!("{c:?}")));
    let missing: Vec<&String> = owed.iter().filter(|o| !held.contains(o)).collect();
    assert!(missing.is_empty(), "{} ways a list opens held by no row:\n{missing:#?}\nnot shown:\n{}", missing.len(), unshown.join("\n"));
    assert!(red.is_empty(), "{} red:\n{}", red.len(), red.join("\n"));
}

/// Law C: the ▾ buttons that are no choice field's are found in `layout.rs`, and they are the
/// window's list buttons, which hold the keys on them. Each is pressed with the mouse (its list
/// open) and reached by Tab, and a key on it does what a button does and nothing to the part.
#[test]
fn every_list_button_of_the_layout_holds_the_keys() {
    let mut found = list_buttons();
    let mut window = crate::field_choices::LIST_BUTTONS.to_vec();
    found.sort();
    window.sort();
    assert_eq!(found, window, "the ▾ buttons of layout.rs that are no choice field's, and the window's list");
    let mut red = vec![];
    for button in list_buttons() {
        let mut shown = 0;
        for route in [Route::Pressed, Route::Tab] {
            let opened = match route {
                Route::Pressed => open(Opener::Button(button)),
                _ => showing(button).map(|mut w| {
                    w.focus_to(button);
                    w.key(Key::Tab);
                    for key in [Key::ShiftTab, Key::ShiftTab, Key::Tab] {
                        if w.holds(button) { break; }
                        w.key(key);
                    }
                    w
                }),
            };
            let mut w = match opened {
                Ok(w) => w,
                Err(why) => { red.push(format!("{button}: {why}")); break; }
            };
            if route == Route::Tab && !w.holds(button) { eprintln!("{button}: Tab does not reach it ({})", w.focus()); continue; }
            shown += 1;
            let waiting = |w: &Win| w.app.s.pattern_waiting();
            for key in strays(State::Body) {
                let before = w.seen();
                w.key(key);
                w.draw();
                let changed = before.changed(&w.seen());
                if !changed.is_empty() { red.push(format!("{button} by {route:?}: {key:?} changed {} (the focus on {})", changed.join(", "), w.focus())); }
                if !waiting(&w) { red.push(format!("{button} by {route:?}: {key:?} ended the command: {}", w.app.status_text())); break; }
            }
        }
        if shown == 0 { red.push(format!("{button} reached by no route")); }
    }
    assert!(red.is_empty(), "{} red:\n{}", red.len(), red.join("\n"));
}
