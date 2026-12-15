//! N-357: a driving dimension asks for its value.
//!
//! Every placement of a driving dimension (by the tool, by picks and then the command, by a
//! double click on its label) opens an ask: the dimension selected alone, its Value field with
//! the focus and the whole value selected, and the bar's sentence ("Length 1 = 10 mm. Type its
//! value and press Return, or Escape to keep 10.", then the freedoms). The ask is open while the
//! dimension stays selected alone, until its value is reached, Escape ends it, or a typed text
//! is taken by a click elsewhere or by Save.
//!
//! Return or Tab takes the text: reached, said, the ask is over and the focus is on the canvas
//! with the tool in hand; or nothing changes, the bar says the value the dimension stays at and
//! what holds it (`stays`, through `fields::stays`), and the ask stays open with the text
//! selected. The first Escape ends the ask at the value it has; the next is the tool's. A click
//! elsewhere takes the text first and its own answer begins with what became of it (`said`).
//!
//! The ask goes in by the doors that are there: the Value field's exits through `commit_fields`
//! (which asks the editor's gate first), Save through its own entry, the placements behind
//! `refuse_view_input` and the sketch commands.
use super::*;
use crate::commands::FieldCommit;
use crate::fields::{Field, FieldExit};

/// The ask's words after the dimension's name and value.
pub(crate) const ASK: &str = "Type its value and press Return, or Escape to keep";

/// An open ask: its sketch and its dimension.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ask {
    pub sketch: ItemId,
    pub label: u32,
}

/// What a click elsewhere took from the ask, said at the head of the click's own answer.
#[derive(Clone, Debug, Default)]
pub(crate) struct Said {
    pub words: String,
    /// A mouse button was released since: the next press ends the words if no answer took them.
    pub released: bool,
}

/// What holds a dimension: the relations and dimensions of the sketch on its points and curves
/// (a curve's ends and centre count as its points), by name, reference dimensions left out; the
/// directions only where nothing else holds it. As `Sketch::field_holds` names a field's.
pub(crate) fn dimension_holds(sk: &solid_model::Sketch, k: u32) -> String {
    let Some(c) = lookup(&sk.constraints, k) else { return String::new() };
    // The relations' own points and curves (the engine's `Constraint::operands`, not a
    // command's operands, which only `selection.rs` reads).
    let (mut points, curves) = Constraint::operands(c);
    for &curve in &curves {
        if let Some(curve) = lookup(&sk.curves, curve) {
            points.extend(curve.ends().map(|(a, b)| [a, b]).into_iter().flatten());
            points.extend(curve.center());
        }
    }
    let mut holds = Vec::new();
    let mut directions = Vec::new();
    for &(id, other) in &sk.constraints {
        if id == k || sk.is_reference_dimension(other) { continue; }
        let (ps, cs) = Constraint::operands(other);
        if !ps.iter().any(|p| points.contains(p)) && !cs.iter().any(|c| curves.contains(c)) { continue; }
        let Some(label) = sk.constraint_label(id, other) else { continue };
        if matches!(other, Constraint::Horizontal(_) | Constraint::Vertical(_)) { directions.push(label); } else { holds.push(label); }
    }
    if holds.is_empty() { holds = directions; }
    holds.join(", ")
}

/// N-352's second sentence for a dimension's typed value that is not taken: the value it stays
/// at, what holds it, and why ("Length 1 stays 10 mm. Related constraints: …. Refused: …").
/// A reference dimension keeps its own words.
pub(crate) fn stays(doc: &Document, id: ItemId, k: u32, reason: &str) -> String {
    let Some(sk) = features::sketch(doc, id) else { return reason.into() };
    if lookup(&sk.constraints, k).is_none_or(|c| sk.is_reference_dimension(c)) { return reason.into(); }
    let Some(label) = doc.sketch_constraint_name(id, k) else { return reason.into() };
    crate::fields::stays(&label.replacen(" = ", " stays ", 1), &dimension_holds(sk, k), reason)
}

impl App {
    /// The open ask, while its dimension is selected alone in the sketch in Edit Sketch, and
    /// driving.
    pub(crate) fn ask(&self) -> Option<Ask> {
        let ask = self.ask?;
        let e = self.s.editor.as_ref()?;
        if e.id != ask.sketch || e.picked != [Pick::Label(ask.label)] { return None; }
        let sk = features::sketch(&self.s.doc, ask.sketch)?;
        let c = lookup(&sk.constraints, ask.label)?;
        (value(c).is_some() && !sk.is_reference_dimension(c)).then_some(ask)
    }

    /// The Value field of the open ask, as Properties shows it.
    fn ask_field(&self) -> Option<(Ask, LiveId)> {
        let ask = self.ask()?;
        let key = self.s.shown_fields.iter().find(|(_, f, _)| *f == Field::Dimension(ask.label))?.0;
        Some((ask, key))
    }

    /// Law 1: the dimension selected alone asks for its value, if it is a driving one. Its Value
    /// field is given the focus at the next frame (`focus_dimension_value`) and the bar says what
    /// the keys do, until the next answer. While the part's edges are checked (the gate of Edit
    /// Sketch) nothing asks; the Value field takes the focus as it did.
    pub(crate) fn open_ask(&mut self, cx: &mut Cx) {
        self.ask = None;
        let Some(e) = &self.s.editor else { return };
        let [Pick::Label(k)] = e.picked[..] else { return };
        let id = e.id;
        let Some(sk) = features::sketch(&self.s.doc, id) else { return };
        let Some(c) = lookup(&sk.constraints, k) else { return };
        let Some(v) = value(c) else { return };
        if sk.is_reference_dimension(c) { return; }
        self.dimension_value_focus = true;
        if self.s.support_unchecked(id) { return; }
        let Some(label) = self.s.shown_constraint_label(id, k, c) else { return };
        self.ask = Some(Ask { sketch: id, label: k });
        let words = with_state(&self.s.doc, id, format!("{label}. {ASK} {}", crate::fields::full_number(v)));
        self.status(cx, &words);
    }

    /// Law 3, after the Value field's exit was taken at its door (`commit_fields`): `said` is
    /// what the exit answered. Return: reached (the dimension's name and its value first), the
    /// ask is over and the focus stays on the canvas; not reached, the text stays in Value,
    /// selected, with the focus, and the ask stays open. A text taken by a click elsewhere is said
    /// at the head of the click's own answer (law 5).
    pub(crate) fn ask_answered(&mut self, cx: &mut Cx, key: LiveId, exit: &FieldExit, said: Option<&str>) {
        let Some(ask) = self.ask() else { return };
        let Some(label) = self.s.doc.sketch_constraint_name(ask.sketch, ask.label) else { return };
        let name = label.split(" = ").next().unwrap_or_default().to_owned();
        let reached = said.is_none_or(|s| s.starts_with(&format!("{name} = ")));
        match exit {
            FieldExit::Escape => {}
            FieldExit::Return(_) if reached => {
                self.ask = None;
                // A Return with the value as it was: the value is the one asked for.
                if said.is_none() { self.field_answer(cx, &with_state(&self.s.doc, ask.sketch, label)); }
            }
            FieldExit::Return(text) => {
                let input = self.ui.text_input(cx, &[key]);
                input.set_text(cx, text);
                input.set_key_focus(cx);
                if let Some(mut field) = input.borrow_mut() { field.select_all(cx); };
            }
            // The ask stays open while its dimension is selected alone (the focus gone to the
            // Size field, law 2); a click that selects something else ends it.
            FieldExit::Blur(_) => {
                if let Some(words) = said { self.ask_said = Some(Said { words: words.to_owned(), released: false }); }
            }
        }
    }

    /// Law 4: the first Escape ends the ask at the value it has, the tool still in hand and the
    /// dimension still selected; the next Escape is the tool's. True when there was an ask.
    pub(crate) fn ask_kept(&mut self, cx: &mut Cx) -> bool {
        let Some(ask) = self.ask() else { return false };
        self.ask = None;
        let Some(label) = self.s.doc.sketch_constraint_name(ask.sketch, ask.label) else { return false };
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        self.status(cx, &with_state(&self.s.doc, ask.sketch, label.replacen(" = ", " kept at ", 1)));
        true
    }

    /// The ask's text taken as its Return takes it, through the Value field's door
    /// (`commit_fields`, which asks the editor's gate first): Tab in Value (law 3), and a number
    /// entered in the Size field (law 2), put into Value first.
    fn ask_take(&mut self, cx: &mut Cx, text: Option<String>) -> bool {
        let Some((_, key)) = self.ask_field() else { return false };
        let input = self.ui.text_input(cx, &[key]);
        if let Some(text) = text { input.set_text(cx, &text); }
        let uid = input.widget_uid();
        let text = input.text();
        let actions = cx.capture_actions(|cx| cx.widget_action(uid, TextInputAction::Returned(text, Default::default())));
        if self.commit_fields(cx, Some(&actions)) == FieldCommit::Refused {
            // The gate keeps the text in Value, with the focus and its sentence.
            return true;
        }
        true
    }

    /// Law 2: a number entered in the Size field while an ask is open is the ask's. The Size
    /// field is emptied. True when taken.
    pub(crate) fn ask_from_size(&mut self, cx: &mut Cx, text: &str) -> bool {
        if self.ask_field().is_none() || text.trim().is_empty() { return false; }
        self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
        if let Some(e) = &mut self.s.editor { e.drawing.set_field(""); }
        self.ask_take(cx, Some(text.trim().to_owned()))
    }

    /// The keys of an ask and of a reference dimension, as the window gets them and before the
    /// drawing's keys: Tab in Value takes the text as Return does (law 3); Escape with the focus
    /// on the canvas ends the ask (law 4); digits typed on the canvas while the ask is open go to
    /// Value (law 2); digits or Return on the canvas after a reference dimension say that it
    /// measures the part (law 7). A key ends the words a click took (law 5). True when taken.
    pub(crate) fn ask_window_event(&mut self, cx: &mut Cx, event: &Event) -> bool {
        match event {
            Event::KeyDown(_) | Event::TextInput(_) => self.ask_said = None,
            Event::MouseDown(_) if self.ask_said.as_ref().is_some_and(|s| s.released) => self.ask_said = None,
            Event::MouseUp(_) => if let Some(said) = &mut self.ask_said { said.released = true; },
            _ => {}
        }
        if self.s.file.is_some() || self.s.editor.is_none() { return false; }
        let field = self.ask_field();
        let in_value = field.is_some_and(|(_, key)| cx.has_key_focus(self.ui.text_input(cx, &[key]).area()));
        let canvas = !cx.key_focus_takes_text();
        match event {
            Event::KeyDown(k) if k.key_code == KeyCode::Tab && !k.modifiers.shift && in_value => self.ask_take(cx, None),
            Event::KeyDown(k) if k.key_code == KeyCode::Escape && canvas && !in_value => self.ask_kept(cx),
            Event::TextInput(t) if canvas && !in_value && t.input.starts_with(|c: char| c.is_ascii_digit() || c == '.') => {
                let Some((_, key)) = field else { return self.reference_key(cx) };
                let input = self.ui.text_input(cx, &[key]);
                input.set_text(cx, &t.input);
                input.set_key_focus(cx);
                if let Some(mut text) = input.borrow_mut() { text.move_cursor_text_end(cx, false); };
                true
            }
            Event::KeyDown(k) if matches!(k.key_code, KeyCode::ReturnKey | KeyCode::NumpadEnter) && canvas && !in_value => self.reference_key(cx),
            _ => false,
        }
    }

    /// Law 7: a key that would type a value into a reference dimension selected alone says that
    /// it measures the part, and changes nothing. The words last until the next answer.
    fn reference_key(&mut self, cx: &mut Cx) -> bool {
        let Some(e) = &self.s.editor else { return false };
        let [Pick::Label(k)] = e.picked[..] else { return false };
        let id = e.id;
        let Some(sk) = features::sketch(&self.s.doc, id) else { return false };
        if !lookup(&sk.constraints, k).is_some_and(|c| sk.is_reference_dimension(c)) { return false; }
        let Some(label) = self.s.doc.sketch_constraint_name(id, k) else { return false };
        let name = label.split(" = ").next().unwrap_or_default().to_owned();
        self.status(cx, &format!("{name} is a reference dimension: it measures the part. Change the part to change its size"));
        true
    }
}
