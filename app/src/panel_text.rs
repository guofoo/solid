//! Edit state bound to the value each panel control edits.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Binding {
    /// The item, the field, and what the panel's other controls said the field meant when
    /// its text was published (`Meaning::of`).
    Property(ItemId, Field, u64),
    SketchPattern(ItemId, solid_model::SketchPatternMember),
    Section,
}

/// A typed value belongs to the field as it was when typed (draft2). What a property row
/// means is set by the controls of its panel that it depends on (`depends_on`): a row chosen
/// from a list (End, a Hole's Kind and screw Size, an Axis, a Plane, Measure as), a check box,
/// or the end a cylinder's Hole is measured from. When one of those changes, the row's
/// binding changes, so `publish_panel_text` drops the draft and shows what is now true; a
/// later Return, blur or Escape then commits nothing stale. A control the row does not depend
/// on leaves the draft alone, and Return commits it. A row that names no dependency falls back
/// to the whole panel: every caption and every control but itself. This is the one place a
/// draft is dropped for that.
#[derive(Default, Clone, PartialEq, Debug)]
pub(crate) struct Meaning {
    /// Each row's caption and what it depends on (None: the whole panel), in row order.
    pub(crate) rows: Vec<(String, Option<&'static [LiveId]>)>,
    /// Each control by its widget's key, and its value as shown.
    pub(crate) controls: Vec<(LiveId, String)>,
}

/// Law U (g), N-468: every text field the window declares that the panel's texts do not hold
/// all the time. The door (`open_panel_visit`) opens their visits from this list: never in
/// the texts (the sketch bar's size; the value and count of the form a command opens before its
/// picks, such as Fillet's Radius, a Cut's Depth, a pattern's Spacing and Count; the name for a
/// copy when the file changed on disk), and out of them at times (a
/// Sketch Row's fields while the row is being made; the placement of an attached sketch,
/// shown read only). Every other text field is published with a binding; `tests::sources`
/// holds that each declared field is in one of the two places.
pub(crate) const UNHELD: [LiveId; 15] = [
    live_id!(sketch_size),
    live_id!(feature_pick_value), live_id!(feature_pick_count),
    live_id!(conflict_name),
    live_id!(copy_count), live_id!(copy_spacing), live_id!(copy_direction),
    live_id!(copy_second_count), live_id!(copy_second_spacing),
    live_id!(pos_x), live_id!(pos_y), live_id!(pos_z),
    live_id!(rot_x), live_id!(rot_y), live_id!(rot_z),
];

/// Whether a field's typed text says what the field showed: the same words, or the same number
/// (a Return that changes nothing is no refusal, N-656 round 3).
pub(crate) fn reads_as(typed: &str, shown: &str) -> bool {
    let (typed, shown) = (typed.trim(), shown.trim());
    if typed.eq_ignore_ascii_case(shown) { return true; }
    [Quantity::Length, Quantity::Angle, Quantity::Scalar].into_iter().any(|quantity| {
        matches!((read_value(typed, quantity), read_value(shown, quantity)),
            (Ok(a), Ok(b)) if (a - b).abs() <= 1e-9 * a.abs().max(1.))
    })
}

/// The fields of `UNHELD` by form, for the forms' answers (`answer_fields`).
pub(crate) const SIZE_FIELD: &[LiveId] = &[live_id!(sketch_size)];
pub(crate) const PICK_FORM_FIELDS: &[LiveId] = &[live_id!(feature_pick_value), live_id!(feature_pick_count)];
pub(crate) const COPY_FIELDS: &[LiveId] = &[live_id!(copy_count), live_id!(copy_spacing), live_id!(copy_direction),
    live_id!(copy_second_count), live_id!(copy_second_spacing)];

const ROW_0: LiveId = live_id!(param0);
const BOTH: LiveId = live_id!(both_sides);
const REVERSE: LiveId = live_id!(reverse_direction);
const OTHER_END: LiveId = live_id!(cylinder_other_end);

/// The controls of its panel that a row depends on: those that change what the row means or
/// whether it applies. `None` is a row whose dependencies are not written down here; it is
/// taken to depend on the whole panel. `extrusion` is a Cut or a boss on a part (End in the
/// first row), `radial` a Hole on a cylinder.
pub(crate) fn depends_on(kind: &solid_model::Kind, field: Field, extrusion: bool, radial: bool) -> Option<&'static [LiveId]> {
    use solid_model::{Kind, PatternKind};
    const END_2: LiveId = live_id!(param2);
    const KIND: LiveId = live_id!(param4);
    const SIZE: LiveId = live_id!(param5);
    if extrusion {
        return match field {
            Field::ExtrusionEnd => Some(&[BOTH]),
            Field::Size(1) => Some(&[ROW_0, BOTH, REVERSE]),
            _ => None,
        };
    }
    match (kind, field) {
        (Kind::Extrude { .. }, Field::ExtrusionEnd) => Some(&[BOTH]),
        (Kind::Extrude { .. }, Field::Size(0)) => Some(&[END_2, BOTH, REVERSE]),
        (Kind::Extrude { .. }, Field::Size(1)) => Some(&[END_2, BOTH]),
        // A Hole's sizes are preset by its kind and screw size.
        (Kind::Hole { .. }, Field::Size(0 | 6 | 7)) => Some(&[KIND, SIZE]),
        (Kind::Hole { .. }, Field::Size(2 | 3)) if radial => Some(&[OTHER_END]),
        (Kind::Pattern { pattern: PatternKind::Linear { .. } | PatternKind::LinearGrid { .. }, .. }, Field::Size(1 | 2)) => Some(&[]),
        (Kind::Pattern { pattern: PatternKind::LinearGrid { .. }, .. }, Field::Size(4 | 5)) => Some(&[live_id!(pattern_second)]),
        (Kind::Revolve { .. }, Field::Size(0)) => Some(&[live_id!(param1)]),
        (Kind::Mirror { .. }, Field::Size(1)) => Some(&[ROW_0]),
        (Kind::Fillet { .. } | Kind::Chamfer { .. }, Field::Size(0)) => Some(&[]),
        (Kind::Sketch(_), Field::Dimension(_)) => Some(&[live_id!(param1)]),
        _ => None,
    }
}

/// The check boxes of the properties panel, each a control of the rows beside it.
pub(crate) const TOGGLES: [LiveId; 8] = [
    live_id!(both_sides),
    live_id!(reverse_direction),
    live_id!(pattern_second),
    live_id!(whole_body),
    live_id!(keep_original),
    live_id!(separate_body),
    live_id!(rib_flip),
    live_id!(suppressed),
];

/// The property rows, in panel order.
pub(crate) const ROWS: [LiveId; 8] = [
    live_id!(param0),
    live_id!(param1),
    live_id!(param2),
    live_id!(param3),
    live_id!(param4),
    live_id!(param5),
    live_id!(param6),
    live_id!(param7),
];

impl Meaning {
    /// What the row `key` means: its caption and the controls it depends on, or, for a row
    /// that names none, every caption and every control but the row itself. A field outside
    /// the rows (a name, a placement, a density) has no control and means itself.
    pub(crate) fn of(&self, key: LiveId) -> u64 {
        use std::hash::{Hash, Hasher};
        let Some(index) = ROWS.iter().position(|row| *row == key) else {
            return 0;
        };
        let mut hasher = std::hash::DefaultHasher::new();
        let depends = self.rows.get(index).and_then(|(_, depends)| *depends);
        match depends {
            Some(depends) => {
                self.rows[index].0.hash(&mut hasher);
                for (control, value) in self.controls.iter().filter(|(control, _)| depends.contains(control)) {
                    control.0.hash(&mut hasher);
                    value.hash(&mut hasher);
                }
            }
            None => {
                for (caption, _) in &self.rows {
                    caption.hash(&mut hasher);
                }
                for (control, value) in self.controls.iter().filter(|(control, _)| *control != key) {
                    control.0.hash(&mut hasher);
                    value.hash(&mut hasher);
                }
            }
        }
        hasher.finish()
    }
}

#[derive(Default)]
pub(crate) struct PanelText {
    // A form's initial values and those last accepted by Save. Neither
    // belongs to the document until the user applies the form.
    pub(crate) form: HashMap<LiveId, (String, String)>,
    texts: HashMap<LiveId, PanelValue>,
    pub(crate) meaning: Meaning,
    solved: Option<SolvedOutline>,
    /// Law U: the field of `texts` whose visit the door has opened (`open_panel_visit`).
    visit: std::cell::Cell<Option<LiveId>>,
    /// Law U (e) for the fields of `UNHELD` (N-457, fieldundo1 round 4): each field whose text a
    /// form's exit refused, with the text it refused. The field keeps its visit, wherever the
    /// focus went, until an exit takes the text (`answer_fields`), the app gives the field
    /// another text (a form that closes and opens again, `publish_panel_text`) or another
    /// binding: the door holds the visit only while the field still reads the refused text.
    refused: std::cell::RefCell<HashMap<LiveId, String>>,
    /// The field whose visit the door opened last, of the texts or of `UNHELD`. A refusal keeps
    /// the visit of this field alone: the form's other fields ended theirs when the focus left
    /// them, and the refusal does not give it back (law U (a), round 5).
    last: std::cell::Cell<Option<LiveId>>,
    /// N-656, law D: the field (of `UNHELD` or of the texts) whose visit the door opened last, kept when the focus
    /// leaves it (a press on the form's button moves the focus before the window sees the press)
    /// until its form takes its text or closes: the field a refusal gives the keys back to.
    held: std::cell::Cell<Option<LiveId>>,
}

/// What a form's exit did with the text of its fields (law U (b), (e)). Every exit of a form
/// whose fields the panel's texts may not hold answers with one of these (`answer_fields`):
/// `tests::sources` holds that each function reading such a field's text either answers or
/// is named there as one that applies nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Answer {
    /// The form used the text: the visit ends (law U (b)).
    Took,
    /// The exit left the text unapplied, even silently. The draft is the same visit and keeps
    /// its history, wherever the focus went (law U (e)).
    Refused,
    /// The form found nothing to change: it has taken the text and the visit ends (law U (b),
    /// ruled 2026-12-19).
    Unchanged,
    /// The form closed: a draft it refused goes with it, and the visit ends.
    Closed,
}

/// Law U: a field's Undo and Redo reach only what was typed in the present visit of the
/// present binding. The field's own text given back to it empties its history: Makepad's
/// `set_text` clears it whatever the text, sends no Changed and keeps the caret and the
/// selection on the same text. It is done where a visit opens (`open_panel_visit`, the door),
/// where an exit takes the text (`end_panel_input`) and where the field is given to another
/// binding (`publish_panel_text`).
fn break_history(cx: &mut Cx, input: &TextInputRef) {
    let text = input.text();
    input.set_text(cx, &text);
}

// A constrained outline stores the solved points. A second solve with
// identical targets can move them by roundoff or reject the former
// solution. Remember the actual numbers accepted for this revision,
// never a rounded reading of its geometry.
struct SolvedOutline {
    document: u64,
    revision: u64,
    owner: ItemId,
    field: Field,
    target: Target,
}

#[derive(PartialEq)]
enum Target {
    Length(f64),
    Corners(solid_engine::Outline),
}

impl Target {
    fn parse(text: &str) -> Option<Self> {
        if text.contains(';') {
            sketch_tools::parse_path(text).ok().map(Self::Corners)
        } else {
            read_value(text, Quantity::Length).ok().map(Self::Length)
        }
    }
}

impl State {
    pub(crate) fn remember_outline(&mut self, owner: ItemId, field: Field, text: &str) {
        if !matches!(field, Field::Outline(..)) { return; }
        self.panel_text.solved = Target::parse(text).map(|target| SolvedOutline {
            document: self.doc.identity(), revision: self.doc.revision(), owner, field, target,
        });
    }

    pub(crate) fn already_solved(&self, owner: ItemId, field: Field, text: &str) -> bool {
        self.panel_text.solved.as_ref().is_some_and(|last| {
            last.document == self.doc.identity() && last.revision == self.doc.revision()
                && last.owner == owner && last.field == field
                && Target::parse(text).as_ref() == Some(&last.target)
        })
    }
}

// N-428. A Changed action can mean an empty deletion. A successful
// replacement can also be silent. Decide while the operation is known,
// before Save, a worker or the next event can collect the field.
struct PanelValue {
    binding: Binding,
    given: String,
    edited: std::cell::Cell<bool>,
    // An offered Size is already user input, even if its digits match
    // the display. Returning to it by Undo restores that same offer.
    offered: std::cell::Cell<Option<(f64, Quantity)>>,
}

impl PanelValue {
    fn change(&self, before: &str, after: &str, inserted: bool) {
        if !inserted && before == after { return; }
        self.edited.set(match self.offered.get() {
            Some((stored, unit)) => read_value(after, unit).ok() != Some(stored),
            None => inserted || after != self.given,
        });
    }
}

// A full-state IME sync replaces the middle between the common prefix
// and suffix. A selection-only sync produces no Changed action.
fn sync_inserts(before: &str, after: &str) -> bool {
    let prefix: usize = before.chars().zip(after.chars())
        .take_while(|(a, b)| a == b).map(|(c, _)| c.len_utf8()).sum();
    !before[prefix..].ends_with(&after[prefix..])
}

impl PanelText {
    pub(crate) fn edited(&self, key: LiveId) -> bool {
        self.texts.get(&key).is_some_and(|value| value.edited.get())
    }

    pub(crate) fn adopt_size(&self, key: LiveId, draft: &str, stored: f64, unit: Quantity) {
        if let Some(value) = self.texts.get(&key) {
            value.offered.set(Some((stored, unit)));
            value.change("", draft, true);
        }
    }

    pub(crate) fn touch(&self, key: LiveId) {
        if let Some(value) = self.texts.get(&key) { value.edited.set(true); }
    }

    pub(crate) fn is_draft(
        &self,
        cx: &Cx,
        key: LiveId,
        binding: Binding,
        input: &TextInputRef,
    ) -> bool {
        let area = input.area();
        (cx.has_key_focus(area) || cx.next_key_focus() == area)
            && self
                .texts
                .get(&key)
                .is_some_and(|value| value.binding == binding && value.edited.get())
    }

    pub(crate) fn forget_pattern(&mut self) {
        self.texts
            .retain(|_, value| !matches!(value.binding, Binding::SketchPattern(..)));
    }

    pub(crate) fn forget(&mut self, key: LiveId) {
        self.texts.remove(&key);
    }

    /// The binding of a property row of `id` as the panel now describes it.
    pub(crate) fn property(&self, id: ItemId, key: LiveId, field: Field) -> Binding {
        Binding::Property(id, field, self.meaning.of(key))
    }
}

impl App {
    // Both controls report operations to the same record. A mirror
    // set by ask_exit is not an operation on either control.
    fn panel_inputs(&self) -> impl Iterator<Item = (LiveId, &PanelValue)> {
        let records = &self.s.panel_text.texts;
        let size = self.ask_field().and_then(|(_, key)| records.get(&key))
            .map(|record| (live_id!(sketch_size), record));
        records.iter().map(|(&key, value)| (key, value)).chain(size)
    }

    /// A Changed action alone establishes a write when the text differs.
    /// Only the operation can tell why the given text came back (N-437).
    pub(crate) fn note_panel_changes(&self, cx: &Cx, actions: &Actions) {
        for action in actions.iter().filter_map(|a| a.as_widget_action()) {
            let Some(TextInputAction::Changed(text)) = action.action.downcast_ref::<TextInputAction>() else { continue };
            for (&key, value) in &self.s.panel_text.texts {
                if self.ui.text_input(cx, &[key]).widget_uid() == action.widget_uid {
                    if value.offered.get().is_none() && *text != value.given { value.edited.set(true); }
                    break;
                }
            }
        }
    }

    /// Observe the focused control's own change alongside the event that
    /// caused it. The original actions still reach the normal event loop.
    pub(crate) fn dispatch_panel_event(&self, cx: &mut Cx, event: &Event) {
        self.open_panel_visit(cx, event);
        let dispatch = |cx: &mut Cx| self.ui.handle_event(cx, event, &mut Scope::empty());
        if matches!(event, Event::TextInput(_) | Event::TextRangeReplace(_)
            | Event::TextCut(_) | Event::KeyDown(_)) && cx.key_focus_takes_text()
        {
            for (key, value) in self.panel_inputs() {
                let input = self.ui.text_input(cx, &[key]);
                if !cx.has_key_focus(input.area()) { continue; }
                let before = input.text();
                return cx.map_actions(dispatch, |_, actions| {
                    if let Some(after) = input.changed(&actions) {
                        let inserted = match event {
                            Event::TextInput(t) if t.full_state_sync.is_some() => sync_inserts(&before, &after),
                            Event::TextInput(t) => !t.input.is_empty(),
                            Event::TextRangeReplace(t) => !t.text.is_empty(),
                            // A cut, Backspace, Delete, Undo or Redo.
                            _ => false,
                        };
                        value.change(&before, &after, inserted);
                    }
                    actions
                });
            }
        }
        dispatch(cx);
    }

    /// Law U at the door, before the event reaches the widgets. Every event sees whether the
    /// visit's field still has the focus, so a visit ends when the focus leaves, also when it
    /// comes back with no key between (the leaving's own `KeyFocus` passes here). An event
    /// that can reach a field's history (the focus arriving, a key, text, a cut) opens the
    /// visit of the focused field first, and a field that holds no draft begins it with an
    /// empty history; a refused draft is the same visit and keeps its own (law U (a), (e)).
    fn open_panel_visit(&self, cx: &mut Cx, event: &Event) {
        let text = &self.s.panel_text;
        if let Some(key) = text.visit.get() {
            if !cx.has_key_focus(self.ui.text_input(cx, &[key]).area()) { text.visit.set(None); }
        }
        if !matches!(event, Event::KeyFocus(_) | Event::KeyDown(_) | Event::KeyUp(_) | Event::TextInput(_)
            | Event::TextRangeReplace(_) | Event::TextCut(_)) || !cx.key_focus_takes_text()
        {
            return;
        }
        for (&key, value) in &text.texts {
            let input = self.ui.text_input(cx, &[key]);
            if !cx.has_key_focus(input.area()) { continue; }
            if text.visit.get() != Some(key) {
                text.visit.set(Some(key));
                text.last.set(Some(key));
                // Law D: a form whose fields the texts hold at times (an existing Sketch Row's)
                // gives the keys back to the field it refuses, as a form of `UNHELD` does.
                text.held.set(Some(key));
                if !value.edited.get() { break_history(cx, &input); }
            }
            return;
        }
        // Law U (g): a field the texts do not hold begins its visit with an empty history too,
        // and a text waiting in its form stays. A refused Return lets the focus go as every
        // Return does, a press on a form's button takes it: a refused draft keeps its visit by
        // what its form answered (`answer_fields`), not by where the focus went.
        for key in UNHELD {
            let input = self.ui.text_input(cx, &[key]);
            if !cx.has_key_focus(input.area()) { continue; }
            if text.visit.get() != Some(key) {
                text.visit.set(Some(key));
                text.last.set(Some(key));
                text.held.set(Some(key));
                // Law U (e): a draft its form refused, still in the field, is the same visit.
                let refused = text.refused.borrow().get(&key).is_some_and(|draft| *draft == input.text());
                if !refused {
                    text.refused.borrow_mut().remove(&key);
                    break_history(cx, &input);
                }
            }
            return;
        }
    }

    // Accessibility replacements, including replay after a solve, can
    // replace the selection with itself without emitting Changed.
    pub(crate) fn apply_panel_request(
        &self, cx: &mut Cx, key: LiveId, request: &a11y_tree::ActionRequest,
    ) -> a11y_tree::ActionResult {
        use a11y_tree::{ActionArg, ActionResult};
        let input = self.ui.text_input(cx, &[key]);
        // Law U: an edit that does not come through the door opens its own visit.
        let text = &self.s.panel_text;
        if text.visit.get() != Some(key) {
            if !text.edited(key) { break_history(cx, &input); }
            if cx.has_key_focus(input.area()) { text.visit.set(Some(key)); }
        }
        let before = input.text();
        let Some(mut field) = input.borrow_mut() else { return ActionResult::Unhandled };
        let result = field.handle_action(cx, request, &mut Scope::empty());
        drop(field);
        if result == ActionResult::Handled {
            if let (Some(value), ActionArg::Text(text) | ActionArg::Replace(_, _, text)) =
                (self.panel_inputs().find(|(id, _)| *id == key).map(|(_, record)| record), &request.arg)
            {
                value.change(&before, &input.text(), !text.is_empty());
            }
        }
        result
    }

    pub(crate) fn panel_replacement(&self, cx: &mut Cx, event: &Event) -> bool {
        use a11y_tree::Actions as A;
        let Event::A11yAction(request) = event else { return false };
        if !matches!(request.action, A::SET_VALUE | A::REPLACE_TEXT) { return false; }
        let uid = cx.a11y.action_owner(request.node).uid();
        for (key, _) in self.panel_inputs() {
            if self.ui.text_input(cx, &[key]).widget_uid().0 != uid { continue; }
            let result = self.apply_panel_request(cx, key, request);
            cx.a11y.record_action(request.req, result);
            return true;
        }
        false
    }

    /// A refresh can advance the committed value in shown_fields while the user
    /// still owns the widget's text, caret and selection. A re-bound widget
    /// always takes its new owner's value.
    pub(crate) fn publish_panel_text(
        &mut self,
        cx: &mut Cx,
        path: &[LiveId],
        binding: Option<Binding>,
        value: &str,
    ) {
        let input = self.ui.text_input(cx, path);
        // Law U (c): a field given to another binding starts with an empty history, also when
        // its text happens to be the same.
        let rebound = self.s.panel_text.texts.get(&path[0]).map(|v| v.binding) != binding;
        if let Some(binding) = binding {
            if self.s.panel_text.is_draft(cx, path[0], binding, &input) {
                return;
            }
            self.s
                .panel_text
                .texts
                .insert(path[0], PanelValue { binding, given: value.into(), edited: Default::default(), offered: Default::default() });
        } else {
            self.s.panel_text.texts.remove(&path[0]);
        }
        if rebound || input.text() != value {
            input.set_text(cx, value);
            self.s.panel_text.refused.borrow_mut().remove(&path[0]);
        }
    }

    /// A refusal may arrive after blur (on button release). It can still
    /// speak for that visit, but a *later* input cannot resurrect it.
    /// Already refused drafts live independently in refused. A copy's
    /// file worker answers after the press, while the window is busy.
    pub(crate) fn end_field_departure(&self, cx: &Cx) {
        if !cx.key_focus_takes_text() && self.s.file.is_none() {
            self.s.panel_text.last.set(None);
        }
    }

    /// A form's exit answers for the text of its fields (law U (b), (e)). A refusal keeps the
    /// visit of the field it ended (the last one the door opened): a field of the texts holds
    /// its draft as edited; another is remembered with the text it refused, for the door. A
    /// take, an exit that found nothing to change, or the form closing ends the visit: the
    /// field's history is emptied and nothing typed before can come back.
    ///
    /// N-656, law D: a refusal keeps the keys in the field it refuses. The field whose text was
    /// refused (the last of `UNHELD` the door opened, `held`), still drawn where the person typed in it, takes
    /// the keys back when its exit let them go: the focus on nothing (a Return lets it go) or on
    /// the form's button that was pressed. The view, the tree or another field the person or
    /// the form gave the focus to keeps it.
    pub(crate) fn answer_fields(&mut self, cx: &mut Cx, keys: &[LiveId], answer: Answer) {
        let mut keep = None;
        let text = &self.s.panel_text;
        for &key in keys {
            let input = self.ui.text_input(cx, &[key]);
            match answer {
                Answer::Refused => {
                    if !text.texts.contains_key(&key) && text.last.get() == Some(key) {
                        text.refused.borrow_mut().insert(key, input.text());
                    }
                    if text.held.get() == Some(key) { keep = Some(key); }
                }
                Answer::Took | Answer::Closed => {
                    if text.held.get() == Some(key) { text.held.set(None); }
                    // A field of the texts is ended by its own commit (`end_panel_input`).
                    if !text.texts.contains_key(&key) {
                        text.refused.borrow_mut().remove(&key);
                        break_history(cx, &input);
                    }
                }
                Answer::Unchanged => {
                    if text.held.get() == Some(key) { text.held.set(None); }
                    text.refused.borrow_mut().remove(&key);
                    self.end_panel_input(cx, key);
                }
            }
        }
        // A form of one field refuses that field, whether or not the door saw it visited.
        if answer == Answer::Refused && keep.is_none() && keys.len() == 1 { keep = Some(keys[0]); }
        if let Some(key) = keep.filter(|key| self.refusal_let_the_keys_go(cx, *key)) {
            self.give_field_keys(cx, key, crate::field_keys::Caret::Keep);
        }
    }

    /// The text field drawn under a point of the window: of `UNHELD`, of the panel's texts, or
    /// the section's.
    pub(crate) fn text_field_at(&self, cx: &Cx, at: DVec2) -> Option<LiveId> {
        let section = [live_id!(section_plane), live_id!(section_offset)];
        UNHELD.into_iter().chain(self.s.shown_fields.iter().map(|(k, _, _)| *k)).chain(section).find(|&key| {
            let area = self.ui.text_input(cx, &[key]).area();
            area.is_valid(cx) && area.rect(cx).contains(at)
        })
    }

    /// Law D for the panel's fields and the section's (N-656, round 3): Return in `key` was
    /// refused, the field is still shown, and it keeps the keys. Where it reads again what it
    /// read before, that text is selected whole, so the next typing replaces it; where it still
    /// reads what was typed, the caret stays where it was.
    pub(crate) fn keep_refused_field(&mut self, cx: &mut Cx, key: LiveId, typed: &str) {
        let input = self.ui.text_input(cx, &[key]);
        if !input.area().is_valid(cx) { return; }
        let caret = if input.text() == typed { crate::field_keys::Caret::Keep } else { crate::field_keys::Caret::All };
        self.give_field_keys(cx, key, caret);
    }

    /// Law D: the refused field is drawn, and the keys are going to nothing (a Return lets them
    /// go after its answer) or to a control that is not the part's (the view, the tree) and takes
    /// no text (the form's button that was pressed). Where they are going is the platform's next
    /// focus: the focus that this input's own answers set, and else the focus as it is.
    fn refusal_let_the_keys_go(&self, cx: &Cx, key: LiveId) -> bool {
        let area = self.ui.text_input(cx, &[key]).area();
        let rect = area.rect(cx);
        if !area.is_valid(cx) || rect.size.x <= 0. || rect.size.y <= 0. { return false; }
        let going = cx.next_key_focus();
        if going == area { return false; }
        if going.is_empty() { return true; }
        if self.ui.widget(cx, ids!(viewport)).area() == going { return false; }
        if going == cx.key_focus() && cx.key_focus_takes_text() { return false; }
        let fields = UNHELD.iter().copied().chain(self.s.shown_fields.iter().map(|(k, _, _)| *k));
        if fields.into_iter().any(|k| self.ui.text_input(cx, &[k]).area() == going) { return false; }
        !self.ui.widget(cx, ids!(object_list)).area().rect(cx).contains(going.rect(cx).center())
    }

    pub(crate) fn has_focused_property_draft(&self, cx: &Cx) -> bool {
        let Some(owner) = self.s.props_item else {
            return false;
        };
        // A selection click may already have left this item before Makepad
        // delivers its blur. In that case commit to the rendered owner.
        if self.s.properties_row().map(|row| row.0) != Some(owner) {
            return false;
        }
        self.s.shown_fields.iter().any(|(key, field, _)| {
            let input = self.ui.text_input(cx, &[*key]);
            let binding = self.s.panel_text.property(owner, *key, *field);
            self.s.panel_text.is_draft(cx, *key, binding, &input)
        })
    }

    /// The exit now owns the edit. A later keystroke, even on the
    /// same binding while the first one solves, starts a fresh edit.
    /// Law U (b): the exit empties the field's history, also when the focus stays (Save,
    /// Cmd+S, where the door sees no new visit); nothing typed before it can be brought back to
    /// be written again. A Size offered to a dimension is forgotten with it.
    pub(crate) fn end_panel_input(&self, cx: &mut Cx, key: LiveId) {
        if let Some(value) = self.s.panel_text.texts.get(&key) {
            value.edited.set(false);
            value.offered.set(None);
        }
        break_history(cx, &self.ui.text_input(cx, &[key]));
    }

    pub(crate) fn start_field_edit(
        &mut self, cx: &mut Cx,
        key: LiveId, owner: ItemId, field: Field, exit: &FieldExit, response: dimensions::ask::WorkerExit,
    ) -> bool {
        if !matches!(exit, FieldExit::Escape) { self.end_visit(cx); }
        self.enter_field(cx, key, owner, field, exit, response)
    }

    // Save uses the same blur and solve as an ordinary click without ending a visit.
    pub(crate) fn enter_field(
        &mut self, cx: &mut Cx, key: LiveId, owner: ItemId, field: Field, exit: &FieldExit, response: dimensions::ask::WorkerExit,
    ) -> bool {
        self.end_panel_input(cx, key);
        if field == Field::ExtrusionEnd && self.start_end_pick(cx, owner, exit)
            || self.defer_hole_coordinate(owner, key, field, exit)
        { return true; }
        self.start_dimension_edit(cx, owner, field, exit, response)
    }

    pub(crate) fn forget_hidden_properties(&mut self) {
        self.s
            .panel_text
            .texts
            .retain(|key, value| match &value.binding {
                Binding::Property(id, field, _) => {
                    self.s.props_item == Some(*id)
                        && self
                            .s
                            .shown_fields
                            .iter()
                            .any(|(k, f, _)| k == key && f == field)
                }
                _ => true,
            });
    }
}

#[cfg(test)]
impl App {
    pub(crate) fn type_into_field(&self, input: &TextInputRef, cx: &mut Cx, text: &str) {
        let before = input.text();
        input.set_text(cx, text);
        for (&key, value) in &self.s.panel_text.texts {
            if self.ui.text_input(cx, &[key]).widget_uid() == input.widget_uid() {
                value.change(&before, text, !text.is_empty());
                break;
            }
        }
    }
}

#[cfg(test)]
impl PanelText {
    pub(crate) fn field_refused(&self, key: LiveId) -> bool {
        self.refused.borrow().contains_key(&key)
    }

    pub(crate) fn size_refused(&self) -> bool {
        self.field_refused(SIZE_FIELD[0])
    }
}
