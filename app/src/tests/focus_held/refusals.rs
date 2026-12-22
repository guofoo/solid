//! N-656 law D, round 3 (review DC, finding 2): a field that refuses what was typed keeps the
//! keys. The class is every text field `layout.rs` declares that can refuse a text; the table is
//! generated from that list, each field by every form that shows it (`Form::fields`), each by the
//! texts it refuses and by each way the text is given: Return, the form's own button where it has
//! one, and Tab.
//!
//! By Return or the button: the field is still shown, holds the keys and takes text; Backspace
//! and Delete change the field and not the document, the tool, the view or the selection. The
//! field left on purpose (the keys to the view, a click on another field) and clicked again holds
//! the keys again, and Backspace there changes the field and nothing else.
//!
//! By Tab: the keys go where Tab sends them, as from the field holding its own text, and a
//! Backspace there changes the document exactly when it does from that field.
use super::*;

/// How a typed text is given to its field.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Exit {
    Return,
    Button(LiveId),
    Tab,
    /// Return while the window holds the input behind a worker's answer (the large sketch's
    /// Centre u solving): the Return is held and played when the answer comes.
    Held,
}

/// A field that cannot refuse, and why. Empty: every declared text field can refuse a text.
const CANNOT: &[(LiveId, &str)] = &[];

/// The texts a field refuses wherever it is shown: not a number, plus what each refuses of its
/// own (an empty name or one in use, a count under two, a size that is not positive).
fn refused_texts(form: Form, state: State, field: LiveId) -> Vec<&'static str> {
    let id = |s: &str| LiveId::from_str(s);
    match field {
        // The name of another row: the box's when the sketch is open, else the sketch's.
        f if f == id("name") => vec!["", if state == State::Sketch { "Box 1" } else { "Sketch 1" }],
        // An existing Row's Direction is the Row's own: Apply does not read the field (see the
        // hand-back of round 3), so it refuses nothing.
        f if f == id("copy_direction") && form == Form::RowEdit => vec![],
        f if f == id("conflict_name") => vec![""],
        f if [id("copy_count"), id("copy_second_count"), id("feature_pick_count")].contains(&f) => vec!["abc", "1"],
        f if f == id("density") => vec!["abc", "0"],
        f if f == id("param5") && form == Form::Circular => vec!["abc", "1"],
        f if [id("param0"), id("param1"), id("param2")].contains(&f) && form == Form::Panel && state == State::Body => vec!["abc", "-5"],
        _ => vec!["abc"],
    }
}

/// The form's own button that takes its fields, if it has one.
fn button(form: Form) -> Option<LiveId> {
    match form {
        Form::Fillet | Form::LinearPattern => Some(live_id!(feature_pick_apply)),
        Form::Row | Form::RowGrid | Form::RowEdit => Some(live_id!(copy_apply)),
        Form::Conflict => Some(live_id!(save_copy)),
        _ => None,
    }
}

/// The forms of the table and the fields each shows of its own (the panel's name, placement and
/// density are the Panel form's rows).
fn forms() -> Vec<(Form, State, Vec<LiveId>)> {
    let mut out = vec![];
    for form in FORMS {
        // The bars have no text field; the gate's refusal is the table's own row (`refuse_at_gate`).
        if matches!(form, Form::Bars | Form::GateRow) { continue; }
        for &state in form.states() {
            let mut fields: Vec<LiveId> = form.fields().into_iter().filter(|f| form == Form::Panel || is_param(*f)
                || !(PANEL.contains(f) || *f == live_id!(density))).collect();
            // A field the window answers itself, held behind the worker and played after it.
            if form == Form::AskLarge { fields.push(live_id!(name)); }
            out.push((form, state, fields));
        }
    }
    out
}

fn is_param(field: LiveId) -> bool {
    (0..8).any(|i| LiveId::from_str(&format!("param{i}")) == field)
}

/// A row of the table.
#[derive(Clone, Copy, Debug)]
struct Refusal { form: Form, state: State, field: LiveId, text: &'static str, exit: Exit }

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} {:?} by {:?}, {:?} form, {:?}", self.field, self.text, self.exit, self.form, self.state)
    }
}

fn rows_of(forms: &[Form]) -> Vec<Refusal> {
    let mut out = vec![];
    for (form, state, fields) in self::forms() {
        if !forms.contains(&form) { continue; }
        for field in fields {
            // Return in a field with a next one in its form's chain goes on to it: the form
            // judges its fields by Return in its last field or by its button.
            let goes_on = form.fields().into_iter().any(|g| form.chained(g) == Some(field));
            for text in refused_texts(form, state, field) {
                let mut exits = if goes_on { vec![] } else { vec![Exit::Return] };
                exits.extend(button(form).map(Exit::Button));
                if form == Form::AskLarge { exits.push(Exit::Held); }
                exits.push(Exit::Tab);
                for exit in exits { out.push(Refusal { form, state, field, text, exit }); }
            }
        }
    }
    out
}

/// The form shown, the field clicked as a hand clicks it, its text selected and `text` typed.
fn typed(row: &Refusal) -> Result<Win, String> {
    let mut w = shown_form(row.form, row.state)?;
    if !w.shown(row.field) { return Err(format!("{} is not shown", row.field)); }
    // A click on a choice field opens its list, and a click elsewhere then only closes it: the
    // field is given the keys as Tab gives them before its form's button is pressed.
    if matches!(row.exit, Exit::Button(_)) && button_of(row.field).is_some() { w.focus_to(row.field); }
    if row.exit == Exit::Held {
        w.click(live_id!(param0));
        w.type_text("17");
        w.hold_sketch_worker();
        w.key(Key::Return);
        if w.app.dimension_edit.is_none() { return Err(format!("no edit waits for the worker: {}", w.app.status_text())); }
    }
    enter(&mut w, row.field, row.text);
    Ok(w)
}

fn shown_form(form: Form, state: State) -> Result<Win, String> {
    let mut w = Win::open(&mut document(form), form == Form::Hole);
    show(&mut w, form, state, None);
    w.draw();
    Ok(w)
}

fn enter(w: &mut Win, field: LiveId, text: &str) {
    if !w.holds(field) { w.click(field); }
    if !w.holds(field) { w.focus_to(field); }
    if let Some(mut input) = w.app.ui.text_input(&w.cx, &[field]).borrow_mut() { input.select_all(&mut w.cx); }
    if text.is_empty() { w.key(Key::Backspace); } else { w.type_text(text); }
}

fn give(w: &mut Win, exit: Exit) {
    match exit {
        Exit::Return | Exit::Held => w.key(Key::Return),
        Exit::Button(b) => w.click(b),
        Exit::Tab => w.key(Key::Tab),
    }
    // A large sketch's edit is solved on the worker: its answer taken, and the input held behind it.
    w.release();
    w.draw();
}

/// Backspace and Delete with the keys on `field`: they change the field and nothing the part has.
fn keys_stay(w: &mut Win, field: LiveId, wrong: &mut Vec<String>, when: &str) {
    if !(w.holds(field) && w.cx.key_focus_takes_text()) {
        wrong.push(format!("{when}: the keys on {}", w.focus()));
        return;
    }
    let text = w.text(field);
    for key in [Key::Backspace, Key::Delete] {
        let before = w.seen();
        w.key(key);
        w.draw();
        let changed = before.changed(&w.seen());
        if !changed.is_empty() { wrong.push(format!("{when}: {key:?} changed {}", changed.join(", "))); }
    }
    if w.text(field) == text && !text.is_empty() { wrong.push(format!("{when}: Backspace and Delete left the field reading {text:?}")); }
}

/// What a row found wrong; empty when it holds. `Err`: the form does not show the field.
fn run(row: Refusal) -> Result<Vec<String>, String> {
    let mut wrong = vec![];
    let mut w = typed(&row)?;
    let before = w.seen();
    give(&mut w, row.exit);
    let changed = before.changed(&w.seen());
    // The held row's first edit (Centre u) is taken when the worker answers: its refusal is told
    // by the field, which reads again what it read.
    if row.exit == Exit::Held && w.text(row.field) == row.text {
        return Ok(vec![format!("the held Return was not refused: {}", w.app.status_text())]);
    }
    if row.exit != Exit::Held && changed.iter().any(|c| c == "the document") {
        return Ok(vec![format!("the text was taken: {}", w.app.status_text())]);
    }
    if row.exit == Exit::Tab && row.form == Form::Ask {
        // The dimension's ask keeps its Value open on a value it refuses, Tab or Return (N-352):
        // the keys stay in it.
        keys_stay(&mut w, row.field, &mut wrong, "after the refused Tab, the ask open");
        return Ok(wrong);
    }
    if row.exit == Exit::Tab {
        // Where Tab sends the keys from the field holding its own text.
        let mut c = shown_form(row.form, row.state)?;
        c.click(row.field);
        if !c.holds(row.field) { c.focus_to(row.field); }
        c.key(Key::Tab);
        c.draw();
        if w.focus() != c.focus() { wrong.push(format!("Tab sent the keys to {}, from the field's own text to {}", w.focus(), c.focus())); }
        let (a, b) = (w.seen(), c.seen());
        w.key(Key::Backspace);
        c.key(Key::Backspace);
        w.draw();
        c.draw();
        let (moved, own) = (a.doc != w.seen().doc, b.doc != c.seen().doc);
        eprintln!("refusal tab: {row}: the keys to {}, Backspace there changed the document: {moved}", w.focus());
        if moved != own { wrong.push(format!("Backspace after the refused Tab changed the document {moved}, from the field's own text {own}")); }
        return Ok(wrong);
    }
    if !w.shown(row.field) { return Ok(vec![format!("the field is not shown after the refusal: {}", w.app.status_text())]); }
    let said = w.app.status_text();
    keys_stay(&mut w, row.field, &mut wrong, "after the refusal");
    // Left on purpose, and clicked again.
    w.focus_to(live_id!(viewport));
    w.click(row.field);
    keys_stay(&mut w, row.field, &mut wrong, "the view, then the field clicked again");
    let other = row.form.fields().into_iter().find(|f| *f != row.field && w.shown(*f) && button_of(*f).is_none());
    if let Some(other) = other {
        w.click(other);
        if !w.holds(other) { wrong.push(format!("{other} clicked after the refusal: the keys on {}", w.focus())); }
        w.click(row.field);
        keys_stay(&mut w, row.field, &mut wrong, &format!("{other} clicked, then the field again"));
    }
    if !wrong.is_empty() { wrong.insert(0, format!("(the bar said: {said})")); }
    Ok(wrong)
}

fn table(forms: &[Form]) {
    let mut red = vec![];
    let mut held = 0;
    let mut unshown = vec![];
    for row in rows_of(forms) {
        eprintln!("refusal row: {row}");
        match run(row) {
            Err(why) => unshown.push(format!("{row}: {why}")),
            Ok(wrong) if wrong.is_empty() => held += 1,
            Ok(wrong) => red.push(format!("{row}:\n    {}", wrong.join("\n    "))),
        }
    }
    eprintln!("refusals {forms:?}: {held} rows held, {} red, {} not shown\n{}", red.len(), unshown.len(), unshown.join("\n"));
    assert!(red.is_empty(), "{} rows red:\n{}", red.len(), red.join("\n"));
}

/// Every declared text field is in the table, refusing by Return or its form's button in a form
/// that shows it, or is
/// listed with why it cannot refuse.
#[test]
fn every_text_field_that_can_refuse_is_in_the_table() {
    let mut missing = vec![];
    let all: Vec<Form> = FORMS.to_vec();
    let rows = rows_of(&all);
    for field in fields() {
        if CANNOT.iter().any(|(f, _)| *f == field) { continue; }
        let mut shown = false;
        for row in rows.iter().filter(|r| r.field == field && r.exit != Exit::Tab) {
            if matches!(run(*row), Ok(ref wrong) if wrong.is_empty()) { shown = true; break; }
        }
        if !shown { missing.push(format!("{field}")); }
    }
    assert!(missing.is_empty(), "{} text fields with no refusal held by Return or a button: {}", missing.len(), missing.join(", "));
}

#[test]
fn a_refusal_in_the_panel_keeps_the_keys() { table(&[Form::Panel, Form::Driving]); }

#[test]
fn a_refusal_in_a_feature_s_panel_keeps_the_keys() { table(&[Form::Hole, Form::Circular, Form::Extrude, Form::Linear, Form::Grid]); }

#[test]
fn a_refusal_in_a_form_keeps_the_keys() { table(&[Form::Fillet, Form::LinearPattern, Form::Section, Form::Conflict]); }

#[test]
fn a_refusal_in_a_sketch_keeps_the_keys() { table(&[Form::SketchBar, Form::Row, Form::RowGrid, Form::RowEdit, Form::Ask, Form::AskLarge]); }
