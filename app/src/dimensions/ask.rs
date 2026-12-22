//! N-357: a driving dimension asks for its value. N-393: the ask has one end and one text.
//!
//! Every placement of a driving dimension (by the tool, by picks and then the command, by a
//! double click on its label) opens an ask: the dimension selected alone, its Value field with
//! the focus and the whole value selected, and the bar's sentence ("Length 1 = 10 mm. Type its
//! value and press Return, or Escape to keep 10.", then the freedoms).
//!
//! **One end (law A).** The ask is held in one place, `App::ask`, and it ends once, through
//! `end_ask`, which takes it out of that place, for one of the reasons of `AskEnd`, a closed list
//! matched with no default arm. Nothing finds it again: after its end no key reaches its
//! dimension, and a digit on the canvas does what it did before the ask. A value refused does not
//! end it (law 3). Both paths of an answer end it: the one that settles at once (`ask_answered`)
//! and the one that comes back from the sketch worker (`ask_worker_answer`).
//!
//! **One text (law B).** While the ask is open there is one typed text, held by its Value field.
//! The bar's Size field shows the same text: what is typed in Size is typed into Value
//! (`ask_exit`), Size taking the focus shows what Value holds typed, and every exit of either
//! field is the ask's exit with that one text (`ask_exit`). Size supplies any draft at
//! opening. Only the end clears it. A refusal restores both copies and the sender's selection.
//!
//! **The displayed number (N-401, N-487).** The ask's sentences (the ask, reached, kept, stays) give the
//! stored number as the Value field does (`whole_label`); the label drawn in the view uses the
//! same six-place rule.
//!
//! **Law 5.** A click elsewhere takes the typed text first (`AskEnd::TakenByClick`); its own answer
//! begins with what became of it (`Said`), and where the click opens the next ask, that ask's
//! sentence begins with it.
//!
//! **Law S (N-422, N-423, N-434, N-450).** The ask's worker wait refuses new
//! presses, keys, text and accessibility edits and activations at the window.
//! Scroll and hover stay live. Close and Quit wait for the answer.
//! A gesture already in a field keeps its selection across the answer.
//! Makepad still counts taps. The bar names ignored input before the answer.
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

// Declare each closed list once. Adding a variant extends its table and requires a
// decision in the exhaustive matches for both the dispatch and the table's inputs.
macro_rules! choices {
    ($name:ident { $($(#[$attr:meta])* $choice:ident),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(crate) enum $name { $($(#[$attr])* $choice),+ }
        #[cfg(test)]
        impl $name {
            pub(crate) const ALL: &'static [Self] = &[$(Self::$choice),+];
        }
    };
}

choices! { EditPath { AtOnce, Worker } }
choices! { Source { Value, Size, Canvas } }
choices! { Click { Empty, Curve, LabelOnce, LabelTwice, Button, TreeRow } }

choices! {
    AskEnd {
        /// Return or Tab, the value reached: at once, or by the sketch worker's answer.
        Answered,
        /// Escape: the value kept as it is.
        Kept,
        /// The typed text taken by a click elsewhere (a field's blur in the click's batch).
        TakenByClick,
        /// The typed text taken by Save.
        TakenBySave,
        /// The typed text taken by a command that takes the fields first (a close of the window, a
        /// menu's command).
        TakenByCommand,
        /// The dimension no longer selected alone.
        Deselected,
        /// The dimension deleted.
        Deleted,
        /// The dimension undone (or redone) away.
        Undone,
        /// The sketch left.
        SketchLeft,
        /// Another dimension's ask opened.
        AnotherAsk,
    }
}

#[cfg(test)]
thread_local! {
    /// The ends, in order, for the table.
    pub(crate) static ENDS: std::cell::RefCell<Vec<AskEnd>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What a field exit needs from its worker answer. This controls the
/// receipt and focus only. Ownership is determined from the submitted field.
#[derive(Clone, Copy)]
pub(crate) enum WorkerExit {
    Return(Source),
    Blur(AskEnd),
    // Save, replay and reply have their own completion paths.
    Independent,
    /// Return in a field no ask owns: a text the worker refuses leaves the keys in it (N-656
    /// law D, round 3).
    Keys(LiveId),
}

#[derive(Clone, Copy)]
pub(crate) struct Waiting {
    pub ask: Ask,
    pub exit: WorkerExit,
}

/// What a click elsewhere took from the ask, said at the head of the click's own answer.
#[derive(Clone, Debug, Default)]
pub(crate) struct Said {
    pub words: String,
    /// Its first sentence (what became of the value), which heads the sentence of an ask the
    /// click opens.
    pub receipt: String,
    /// A mouse button was released since: the next press ends the words if no answer took them.
    pub released: bool,
}

impl Said {
    fn new(words: &str) -> Said {
        Said { words: words.to_owned(), receipt: words.split(". ").next().unwrap_or(words).trim_end_matches('.').to_owned(), released: false }
    }
}

/// Single formatting choice for the Value row and every sentence about it (N-405).
pub(crate) fn value_text(number: f64) -> String {
    solid_model::field_number(number)
}

/// A dimension's label with its figure as the Value field shows it, up to six decimals
/// (law C): "Length 1 = 12.345679 mm" on the label and in the field. The name, the
/// sign before the figure (Ø) and the unit after it are the label's.
fn whole_label(label: &str, number: &str) -> String {
    let Some((name, rest)) = label.split_once(" = ") else { return label.into() };
    let start = rest.find(|c: char| c.is_ascii_digit() || c == '-').unwrap_or(0);
    let end = rest[start..].find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).map_or(rest.len(), |e| start + e);
    format!("{name} = {}{}{}", &rest[..start], number, &rest[end..])
}

/// A dimension's label with the displayed value.
fn whole_name(doc: &Document, id: ItemId, k: u32) -> Option<String> {
    let label = doc.sketch_constraint_name(id, k)?;
    let v = features::sketch(doc, id).and_then(|sk| lookup(&sk.constraints, k)).and_then(value)?;
    Some(whole_label(&label, &value_text(v)))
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

/// The answer to a dimension value, made once at the edit, before its
/// caller (including Save) can publish it or append another command's words.
pub(crate) fn receipt(doc: &Document, id: ItemId, k: u32, refusal: Option<&str>) -> String {
    let words = match refusal {
        Some(reason) => stays(doc, id, k, reason),
        None => whole_name(doc, id, k).expect("the dimension just edited"),
    };
    with_state(doc, id, words)
}

/// N-352's second sentence for a dimension's typed value that is not taken: the value it stays
/// at, as displayed (law C), what holds it, and why ("Length 1 stays 10 mm. Related constraints: ….
/// Refused: …"). A reference dimension keeps its own words.
fn stays(doc: &Document, id: ItemId, k: u32, reason: &str) -> String {
    let Some(sk) = features::sketch(doc, id) else { return reason.into() };
    if lookup(&sk.constraints, k).is_none_or(|c| sk.is_reference_dimension(c)) { return reason.into(); }
    let Some(label) = whole_name(doc, id, k) else { return reason.into() };
    crate::fields::stays(&label.replacen(" = ", " stays ", 1), &dimension_holds(sk, k), reason)
}

impl App {
    /// The open ask: held in one place until `end_ask` takes it out.
    pub(crate) fn ask(&self) -> Option<Ask> { self.ask }

    /// The Value field of the open ask, as Properties shows it.
    pub(crate) fn ask_field(&self) -> Option<(Ask, LiveId)> {
        let ask = self.ask()?;
        if self.s.props_item != Some(ask.sketch) { return None; }
        let key = self.s.shown_fields.iter().find(|(_, f, _)| *f == Field::Dimension(ask.label))?.0;
        Some((ask, key))
    }

    pub(crate) fn on_ask_field(&self, cx: &Cx, at: DVec2) -> bool {
        self.ask_field().is_some_and(|(_, key)| [key,live_id!(sketch_size)].iter()
            .any(|id| self.ui.text_input(cx, &[*id]).area().rect(cx).contains(at)))
    }

    /// Whether `field` is the open ask's Value field.
    pub(crate) fn ask_owns(&self, field: Field) -> bool {
        self.ask.is_some_and(|a| self.s.props_item == Some(a.sketch) && field == Field::Dimension(a.label))
    }

    /// The current click can replace the bar with another ask. A label's
    /// first click also carries its receipt over to the second. Other targets
    /// break that pair. The ordinary answer still takes ask_said in publish_answer.
    pub(crate) fn click_receipt(&mut self, target: Click) -> Option<String> {
        let prior = self.ask_receipt.take();
        let current = || self.ask_said.as_ref().map(|said| said.receipt.clone());
        match target {
            Click::LabelOnce => {
                self.ask_receipt = current();
                self.ask_receipt.clone()
            }
            Click::LabelTwice => prior.or_else(current),
            Click::Curve | Click::Button => current(),
            Click::TreeRow | Click::Empty => None,
        }
    }

    /// The one end of an ask (law A): taken out of its place, then what its reason does. The
    /// Size field is emptied and the Value field shows the stored value (law B). None when no ask
    /// was open.
    pub(crate) fn end_ask(&mut self, cx: &mut Cx, reason: AskEnd) -> Option<Ask> {
        let ask = self.ask.take()?;
        #[cfg(test)]
        ENDS.with(|ends| ends.borrow_mut().push(reason));
        self.clear_size(cx);
        // A value on the sketch worker keeps its text until the answer shows the stored one
        // (`ask_worker_answer`): the old value put back now would be taken again as typed.
        let solving = self.dimension_edit.as_ref().and_then(|p| p.submitted.as_ref()).is_some_and(|(_, f, _)| *f == Field::Dimension(ask.label));
        if !solving { self.show_stored(cx, ask); }
        match reason {
            // The value reached, or kept: the canvas has the focus, the tool still in hand.
            AskEnd::Answered => if !self.presses.field_moved {
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            },
            AskEnd::Kept => {
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
                if let Some(label) = whole_name(&self.s.doc, ask.sketch, ask.label) {
                    self.status(cx, &with_state(&self.s.doc, ask.sketch, label.replacen(" = ", " kept at ", 1)));
                }
            }
            // The text went where its taker sent it, which says what became of it.
            AskEnd::TakenByClick | AskEnd::TakenBySave | AskEnd::TakenByCommand => {}
            // Nothing was typed, or nothing is left to take it: nothing to say.
            AskEnd::Deselected | AskEnd::Deleted | AskEnd::Undone | AskEnd::SketchLeft | AskEnd::AnotherAsk => {}
        }
        Some(ask)
    }

    fn clear_size(&mut self, cx: &mut Cx) {
        let size = self.ui.text_input(cx, ids!(sketch_size));
        if size.text().is_empty() { return; }
        size.set_text(cx, "");
        if let Some(e) = &mut self.s.editor { e.drawing.set_field(""); }
    }

    /// The ask's state checked against the document and the selection (law A): its sketch left,
    /// its dimension gone (`missing`: deleted, or undone), or no longer selected alone, it ends.
    /// Asked at every window event and after every sketch pick and history step.
    pub(crate) fn ask_check(&mut self, cx: &mut Cx, missing: AskEnd) {
        let Some(ask) = self.ask else { return };
        let reason = match &self.s.editor {
            Some(e) if e.id == ask.sketch => {
                let driving = features::sketch(&self.s.doc, ask.sketch)
                    .and_then(|sk| lookup(&sk.constraints, ask.label).map(|c| value(c).is_some() && !sk.is_reference_dimension(c)));
                match driving {
                    None | Some(false) => Some(missing),
                    Some(true) if e.picked != [Pick::Label(ask.label)] => Some(AskEnd::Deselected),
                    Some(true) => None,
                }
            }
            _ => Some(AskEnd::SketchLeft),
        };
        if let Some(reason) = reason { self.end_ask(cx, reason); }
    }

    /// Law 1: the dimension selected alone asks for its value, if it is a driving one. Its Value
    /// field is given the keys at the next frame (`give_field_keys_next_frame`) and the bar says what
    /// the keys do, until the next answer, after `receipt` (what a click that places it took from
    /// the ask before, law 5). An ask still open ends (`AskEnd::AnotherAsk`). While the part's
    /// edges are checked (the gate of Edit Sketch) nothing asks; the Value field takes the focus
    /// as it did.
    pub(crate) fn open_ask(&mut self, cx: &mut Cx, receipt: Option<String>) {
        self.end_ask(cx, AskEnd::AnotherAsk);
        let Some(e) = &self.s.editor else { return };
        let [Pick::Label(k)] = e.picked[..] else { return };
        let id = e.id;
        let Some(sk) = features::sketch(&self.s.doc, id) else { return };
        let Some(c) = lookup(&sk.constraints, k) else { return };
        let Some(v) = value(c) else { return };
        if sk.is_reference_dimension(c) { return; }
        self.give_field_keys_next_frame(cx, live_id!(param0), crate::field_keys::Caret::All, App::value_still_asked);
        if self.s.support_unchecked(id) { return; }
        let Some(label) = self.s.shown_constraint_label(id, k, c) else { return };
        self.ask = Some(Ask { sketch: id, label: k });
        let stored = value_text(v);
        let name = whole_label(&label, &stored);
        let draft = self.ui.text_input(cx, ids!(sketch_size)).text();
        let asked = if draft.is_empty() {
            format!("{name}. {ASK} {stored}")
        } else {
            // This is an edit of the rendered Value, never its stored baseline.
            if let Some((_, key)) = self.ask_field() {
                let unit = if matches!(c, Constraint::Angle(..)) { Quantity::Angle } else { Quantity::Length };
                self.s.panel_text.adopt_size(key, &draft, v, unit);
                self.ui.text_input(cx, &[key]).set_text(cx, &draft);
            }
            format!("{name}. Size has “{draft}”. Press Return to use it, or Escape to keep {stored}")
        };
        let words = with_state(&self.s.doc, id, receipt.map_or(asked.clone(), |r| format!("{}. {asked}", r.trim_end_matches('.'))));
        self.status(cx, &words);
    }

    /// Resolve the sender before Return or Tab gives focus to the canvas. Canvas
    /// digits are handed on to Value at the first digit.
    pub(crate) fn ask_source(&self, cx: &Cx, key: LiveId) -> Source {
        if cx.has_key_focus(self.ui.text_input(cx, ids!(sketch_size)).area()) {
            Source::Size
        } else if cx.has_key_focus(self.ui.text_input(cx, &[key]).area()) {
            Source::Value
        } else {
            Source::Canvas
        }
    }

    // Both kinds of completion run this after Properties has been refreshed.
    // Do not change shown_fields: the stored number is still the old one.
    fn retry_ask(&mut self, cx: &mut Cx, source: Source, text: &str) {
        let Some((_, key)) = self.ask_field() else { return };
        let value = self.ui.text_input(cx, &[key]);
        let size = self.ui.text_input(cx, ids!(sketch_size));
        self.s.panel_text.touch(key);
        value.set_text(cx, text);
        size.set_text(cx, text);
        if self.presses.field_moved { return; }
        let sender = match source {
            Source::Size => live_id!(sketch_size),
            Source::Value | Source::Canvas => key,
        };
        self.give_field_keys(cx, sender, crate::field_keys::Caret::All);
    }

    /// Whether an answer is the ask's value reached: it begins with the dimension's name and
    /// value, and not with what it stays at.
    fn reached(&self, ask: Ask, said: Option<&str>) -> bool {
        let Some(label) = self.s.doc.sketch_constraint_name(ask.sketch, ask.label) else { return false };
        let name = label.split(" = ").next().unwrap_or_default();
        said.is_none_or(|s| s.starts_with(&format!("{name} = ")))
    }

    /// Laws 3 to 5, after the ask's exit was taken at its door (`commit_fields`) and settled at
    /// once: `said` is what the exit answered. Return or Tab: reached, the ask ends; not reached,
    /// the text stays in Value, selected, with the focus, and the ask stays open. Escape keeps the
    /// value. A blur with a typed text is a click's (or a command's, `by_click` false): the ask
    /// ends and the click's own answer begins with what became of the text.
    pub(crate) fn ask_answered(&mut self, cx: &mut Cx, source: Source, exit: &FieldExit, said: Option<&str>, by_click: bool) {
        let Some(ask) = self.ask else { return };
        match exit {
            FieldExit::Escape => { self.end_ask(cx, AskEnd::Kept); }
            FieldExit::Return(_) if self.reached(ask, said) => {
                // A Return with the value as it was: the value is the one asked for.
                if said.is_none() {
                    if let Some(label) = whole_name(&self.s.doc, ask.sketch, ask.label) {
                        self.field_answer(cx, &with_state(&self.s.doc, ask.sketch, label));
                    }
                }
                self.end_ask(cx, AskEnd::Answered);
            }
            FieldExit::Return(text) => self.retry_ask(cx, source, text),
            FieldExit::Blur(_) => {
                if let Some(words) = said { self.ask_said = Some(Said::new(words)); }
                self.end_ask(cx, if by_click { AskEnd::TakenByClick } else { AskEnd::TakenByCommand });
            }
        }
    }

    /// The pending edit already owns this ask. A blur ends it now,
    /// while Return keeps it open for the worker's answer.
    pub(crate) fn ask_on_worker(&mut self, cx: &mut Cx, exit: WorkerExit) {
        match exit {
            WorkerExit::Return(source) => {
                // If Return interrupts a press, give the drag the same
                // starting anchor as a refusal delivered before its move.
                // Once the pointer moves, only the field owns the selection.
                if self.field_down() {
                    if let Some((_, key)) = self.ask_field() {
                        let key = if source == Source::Size { live_id!(sketch_size) } else { key };
                        self.give_field_keys(cx, key, crate::field_keys::Caret::All);
                    }
                }
            }
            WorkerExit::Blur(reason) => { self.end_ask(cx, reason); }
            WorkerExit::Independent | WorkerExit::Keys(_) => {}
        }
    }

    /// The sketch worker's answer to a value an ask took (`finish_dimension_edit`, once the answer
    /// is said and the value is in): reached, the ask ends (law A, the worker's path) and its
    /// receipt uses the displayed value (law C); refused, the ask stays open. An answer to a click's
    /// text heads the click's own answer, which the window gives after it (law 5).
    pub(crate) fn ask_worker_answer(&mut self, cx: &mut Cx, waiting: Waiting, message: &str, text: &str) {
        match waiting.exit {
            WorkerExit::Return(source) => {
                let ask = waiting.ask;
                if self.ask != Some(ask) { return; }
                if self.reached(ask, Some(message)) {
                    self.end_ask(cx, AskEnd::Answered);
                } else {
                    self.retry_ask(cx, source, text);
                }
            }
            // The click already ended the ask. Properties has refreshed
            // from the document. Only the receipt belongs to this reply.
            WorkerExit::Blur(_) => self.ask_said = Some(Said::new(message)),
            WorkerExit::Independent | WorkerExit::Keys(_) => {}
        }
    }

    /// The Value field of `ask`'s dimension shows the stored value (law B), when Properties shows it.
    fn show_stored(&mut self, cx: &mut Cx, ask: Ask) {
        if self.s.props_item != Some(ask.sketch) { return; }
        if let Some((key, _, shown)) = self.s.shown_fields.iter().find(|(_, f, _)| *f == Field::Dimension(ask.label)).cloned() {
            self.end_panel_input(cx, key);
            self.ui.text_input(cx, &[key]).set_text(cx, &shown);
        }
    }

    /// Law 4: the first Escape on the canvas ends the ask at the value it has, the tool still in
    /// hand and the dimension still selected; the next Escape is the tool's. True when there was
    /// an ask.
    pub(crate) fn ask_kept(&mut self, cx: &mut Cx) -> bool {
        self.end_ask(cx, AskEnd::Kept).is_some()
    }

    /// The ask's text taken as its Return takes it, through the Value field's door
    /// (`commit_fields`, which asks the editor's gate first): Tab in Value or Size (law 3).
    fn ask_take(&mut self, cx: &mut Cx) -> bool {
        let Some((_, key)) = self.ask_field() else { return false };
        let input = self.ui.text_input(cx, &[key]);
        let uid = input.widget_uid();
        let text = input.text();
        let actions = cx.capture_actions(|cx| cx.widget_action(uid, TextInputAction::Returned(text, Default::default())));
        if self.commit_fields(cx, Some(&actions)) == FieldCommit::Refused {
            // The gate keeps the text in Value, with the focus and its sentence.
            return true;
        }
        true
    }

    /// Law B in a batch of the window's actions: the one text of the open ask, held by its Value
    /// field (`key`, showing `shown`) and shown by Size. What is typed in Size goes into Value;
    /// what is typed in Value is shown in Size; Size taking the focus shows Value's typed text.
    /// Then the exit of the one text, from either field: Escape, Return (the text Value holds), or
    /// a blur to anything but the other field. None when the text does not leave.
    pub(crate) fn ask_exit(&mut self, cx: &mut Cx, key: LiveId, shown: &str, actions: &Actions) -> Option<FieldExit> {
        let value = self.ui.text_input(cx, &[key]);
        let size = self.ui.text_input(cx, ids!(sketch_size));
        let focused = |input: &TextInputRef, cx: &Cx| cx.has_key_focus(input.area());
        if let Some(text) = size.changed(actions) {
            // Size edits the same panel binding. Clearing Size restores
            // the stored value without submitting its rounded spelling.
            if text.is_empty() {
                self.end_panel_input(cx, key);
                value.set_text(cx, shown);
            } else {
                value.set_text(cx, &text);
            }
        }
        if let Some(text) = value.changed(actions) { size.set_text(cx, &text); }
        let size_focus = actions.filter_widget_actions_cast::<TextInputAction>(size.widget_uid()).any(|a| matches!(a, TextInputAction::KeyFocus));
        if size_focus {
            let text = value.text();
            if self.s.panel_text.edited(key) { size.set_text(cx, &text); }
            if let Some(mut field) = size.borrow_mut() { field.select_all(cx); };
        }
        if value.escaped(actions) || size.escaped(actions) { return Some(FieldExit::Escape); }
        if value.returned(actions).is_some() || size.returned(actions).is_some() { return Some(FieldExit::Return(value.text())); }
        let left = value.key_focus_lost(actions) && !focused(&size, cx) || size.key_focus_lost(actions) && !focused(&value, cx);
        left.then(|| FieldExit::Blur(value.text()))
    }

    /// Whether this batch's actions are the open ask's in the Size field (law B), which the bar's
    /// own Size handling then leaves alone.
    pub(crate) fn ask_holds_size(&self, cx: &Cx, actions: &Actions) -> bool {
        self.ask_field().is_some() && actions.filter_widget_actions_cast::<TextInputAction>(self.ui.text_input(cx, ids!(sketch_size)).widget_uid()).next().is_some()
    }

    /// The keys of an ask and of a reference dimension, as the window gets them and before the
    /// drawing's keys: Tab in Value takes the text as Return does (law 3); Escape with the focus
    /// on the canvas ends the ask (law 4); a value begun on the canvas while the ask is open goes to
    /// Value, and Size shows them (laws 2 and B); digits or Return on the canvas after a reference
    /// dimension say that it measures the part (law 7). A key ends the words a click took (law 5).
    /// True when taken.
    pub(crate) fn ask_window_event(&mut self, cx: &mut Cx, event: &Event) -> bool {
        match event {
            Event::KeyDown(_) | Event::TextInput(_) => { self.ask_said = None; self.ask_receipt = None; }
            Event::MouseDown(_) if self.ask_said.as_ref().is_some_and(|s| s.released) => self.ask_said = None,
            Event::MouseUp(_) => if let Some(said) = &mut self.ask_said { said.released = true; },
            // A touch presses and lifts as the mouse does.
            Event::TouchUpdate(t) if self.ask_said.as_ref().is_some_and(|s| s.released) && t.touches.iter().any(|p| p.state == TouchState::Start) => self.ask_said = None,
            Event::TouchUpdate(t) if t.touches.iter().any(|p| p.state == TouchState::Stop) => if let Some(said) = &mut self.ask_said { said.released = true; },
            _ => {}
        }
        if self.s.file.is_some() || self.s.editor.is_none() { return false; }
        let field = self.ask_field();
        let source = field.map(|(_, key)| self.ask_source(cx, key));
        let canvas = !cx.key_focus_takes_text() && source != Some(Source::Value);
        match event {
            Event::KeyDown(k) if k.key_code == KeyCode::Tab && !k.modifiers.shift && matches!(source, Some(Source::Value | Source::Size)) => self.ask_take(cx),
            Event::KeyDown(k) if k.key_code == KeyCode::Escape && canvas => self.ask_kept(cx),
            // N-408. While the label asks, plain A has no drawing to
            // extend with an arc. Leave the selection for the next digit.
            Event::KeyDown(k) if canvas && field.is_some() && k.key_code == KeyCode::KeyA
                && !k.modifiers.logo && !k.modifiers.control && !k.modifiers.alt => true,
            Event::TextInput(t) if canvas && field.is_none() && t.input.starts_with(|c: char| c.is_ascii_digit() || c == '.') => self.reference_key(cx),
            Event::TextInput(t) if canvas && t.input.starts_with(crate::field_number::starts_value) => {
                let Some((_, key)) = field else { return false };
                let input = self.ui.text_input(cx, &[key]);
                self.s.panel_text.touch(key);
                input.set_text(cx, &t.input);
                self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, &t.input);
                self.give_field_keys(cx, key, crate::field_keys::Caret::End);
                true
            }
            Event::KeyDown(k) if matches!(k.key_code, KeyCode::ReturnKey | KeyCode::NumpadEnter) && canvas => self.reference_key(cx),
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
