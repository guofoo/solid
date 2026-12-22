//! N-323: Edit Sketch takes an edit only on a pose solved against the part as it now is.
//!
//! A sketch that follows edges of the part is solved against the part by the display worker.
//! From Open, and from any change but an edit of the sketch alone, until that answer has been
//! taken, the editor holds no pose of the part as it now is: the file's, or one solved against
//! the part as it was. Until then the gate below is closed:
//!
//! - every input by which the editor could change its sketch (`Input`) is refused at its door
//!   in one sentence, with nothing changed and nothing queued (law 2);
//! - no figure of the pose the editor holds is said as a figure: the drawing's reference labels,
//!   the rows and fields of Properties and the selection's words in the bar say "updating..."
//!   in the number's place, or are not shown (law 3, N-322);
//! - when it opens, everything shown is redrawn from the solved pose without another pick
//!   (`App::edit_gate_opened`, law 4).
//!
//! The state is `BuildList::unchecked` of the nested builds (`combine.rs`): set by
//! `State::prepare_nested` when the sketch is asked for again for any change but an edit of
//! itself alone (the same judgement that keeps or forgets its support edges), cleared by the
//! request's final answer, a solved pose or a failure. The UI thread never waits on it.
//!
//! N-343: the gate is open only on a checked answer in hand; "nothing was asked" is not
//! "checked". A sketch rolled back is never asked for (its row is out of the request), so one
//! that follows the part's edges is closed for as long as it is rolled back, and says to roll
//! forward (`rolled_refusal`). And a refusal changes nothing, what is in hand included: the gate
//! is asked before an input reaches the tool (`Input::Key` in `sketch_key`), so a refused key
//! leaves the chain being drawn as it was.
//!
//! N-348: the gate is asked where an input enters the window's handling, before anything is
//! changed, and the input is taken whole or refused whole: the view's click, pick and drag as
//! `viewport_actions` receives them (`refuse_view_input`, which also has the view forget the
//! press, so that the next click is a single one), a key at the top of `sketch_key`
//! (`key_input`), a field's exit and every input that would take a field's text first at the
//! entry of the action batch (`refuse_field_entry`), the bar's Return and Apply at the top of
//! `size_action` (`size_return_input`), a copy's Apply in `sketch_pattern_actions`, and a
//! button's command (`dispatch_command`). A pick
//! while a command gathers picks is that command's input (`Input::Pick`). The inner doors stay,
//! but none of them is the first place the gate is asked.
use super::*;
use features::Editor;

/// The one sentence a refused input says (law 2), in the words of the window's own
/// "Checking support edges" (`refresh_part_ready`).
pub(crate) const CHECKING: &str = "Checking support edges: the sketch can be changed when they are checked";

/// What is said in a figure's place while the gate is closed (law 3): the window's word for a
/// figure not yet known (`MeasureState::Updating`).
pub(crate) const UPDATING: &str = "updating...";

/// Every input by which the editor can change its sketch, as it enters the window's handling.
/// The entries: a button's or a key's command (`dispatch_command`), the view's sketch click, pick
/// and drag (`viewport_actions`, `sketch_pick`, `pick_label`), the bar's Return and Apply
/// (`size_action`, `sketch_pattern_actions`), the keys (the top of `sketch_key`) and the fields
/// (`refuse_field_entry` at the action batch's entry, `commit_fields`). The inner doors
/// (`size_returned`, `begin_sketch_picks`, `apply_sketch_picks`, `apply_drawing_effect`,
/// `FieldExit::finish_displayed`, `start_dimension_edit`) ask again.
#[derive(Clone, Copy)]
pub(crate) enum Input {
    Command(SketchCommand),
    /// A click in the view with a tool other than Select in hand.
    Click(SketchTool),
    /// A pick in the view (a click with Select, or on a label): while a command gathers picks
    /// (a relation, Fillet, a copy, Convert) or a reference is being chosen (Replace), it is
    /// that command's input; with none waiting it is a selection (N-348).
    Pick,
    /// A sketch point pulled.
    Drag,
    /// A size typed in the sketch bar and taken.
    TypedSize,
    /// A pick command's picks taken (a relation, Fillet, a copy, Convert).
    Picks,
    Delete,
    /// A field of Properties left with a value to take.
    Field(fields::Field),
    /// A key the editor gives its drawing (`sketch_key`; `KEYS`).
    Key(KeyCode),
}

/// The keys `sketch_key` gives the editor's drawing, each an input of the gate.
pub(crate) const KEYS: [KeyCode; 6] =
    [KeyCode::Escape, KeyCode::ReturnKey, KeyCode::NumpadEnter, KeyCode::Backspace, KeyCode::Delete, KeyCode::KeyA];

impl Input {
    /// Whether the input changes the sketch. What does not stays available while the gate is
    /// closed: picking, hover, the view, a change of tool, Undo and Redo, Finish Sketch.
    pub(crate) fn edits(self, e: &Editor) -> bool {
        use fields::Field;
        match self {
            Input::Command(command) => match command {
                SketchCommand::New(_) | SketchCommand::Edit | SketchCommand::Finish | SketchCommand::Tool(_)
                | SketchCommand::Arc | SketchCommand::Feature(_) | SketchCommand::Sections(_) => false,
                // Dimension with nothing picked takes the Dimension tool (`sketch_command`).
                SketchCommand::Constrain(dimensions::Command::Dimension) =>
                    !(e.picked.is_empty() && e.source_picks.is_empty()),
                SketchCommand::Constrain(_) | SketchCommand::Fillet | SketchCommand::Copy(_)
                | SketchCommand::ApplyPattern(_) | SketchCommand::Part(_) => true,
            },
            Input::Click(tool) => tool != SketchTool::Pick,
            Input::Pick => e.gathering_picks() || e.choosing_reference,
            Input::Drag | Input::TypedSize | Input::Picks | Input::Delete => true,
            Input::Field(field) => match field {
                Field::Outline(..) | Field::Point(..) | Field::Dimension(_) | Field::AxisMeasure(_) | Field::RoundMeasure(_) => true,
                Field::Name | Field::PartName | Field::Driving(..) | Field::Size(_) | Field::Position(_) | Field::Rotation(_)
                | Field::Density | Field::ExtrusionEnd => false,
            },
            // Escape and Return end, commit or drop the chain in hand: refused with one in hand
            // (N-343, 1). Delete removes picks. Backspace takes a corner back, as Undo takes a
            // step back; A arms an arc.
            Input::Key(key) => match key {
                KeyCode::Escape | KeyCode::ReturnKey | KeyCode::NumpadEnter => e.drawing.in_progress(),
                KeyCode::Delete => true,
                _ => false,
            },
        }
    }
}

impl State {
    /// Whether this sketch follows the part's edges and its answer for the part as it now is
    /// has not been taken.
    pub(crate) fn support_unchecked(&self, id: ItemId) -> bool {
        features::sketch(&self.doc, id).is_some_and(|s| !s.part_curves.is_empty())
            && (self.nested_builds.unchecked.contains(&id) || self.rolled_rows().contains(&id))
    }

    /// A sketch that follows the part's edges and is rolled back: no answer for it is coming
    /// while it is (N-343, 2). The sentence that says so and names the way out.
    pub(crate) fn rolled_refusal(&self, id: ItemId) -> Option<String> {
        let follows = features::sketch(&self.doc, id).is_some_and(|s| !s.part_curves.is_empty());
        (follows && self.rolled_rows().contains(&id)).then(|| {
            let name = self.doc.item(id).map_or("the sketch", |i| i.name.as_str());
            format!("Roll forward to change {name}: its support edges are checked when it is built")
        })
    }

    /// The sketch in Edit Sketch while its gate is closed.
    pub(crate) fn unchecked_editor(&self) -> Option<ItemId> {
        let id = self.editor.as_ref()?.id;
        self.support_unchecked(id).then_some(id)
    }

    /// The gate: the sentence that refuses the input, or None when it may go on.
    pub(crate) fn edit_refusal(&self, input: Input) -> Option<String> {
        let e = self.editor.as_ref()?;
        let refused = self.unchecked_editor().is_some() && input.edits(e);
        #[cfg(test)]
        if refused {
            REFUSED_WITH.with(|first| {
                first.borrow_mut().get_or_insert_with(|| (e.picked.clone(), e.drawing.tool, e.drawing.draft_for_tests()));
            });
        }
        refused.then(|| self.rolled_refusal(e.id).unwrap_or_else(|| CHECKING.into()))
    }

    /// A relation's words as shown: of the pose drawn, and while the gate is closed with
    /// "updating..." in place of a reference dimension's figure (laws 3 and 4).
    pub(crate) fn shown_constraint_label(&self, id: ItemId, key: u32, c: solid_engine::Constraint) -> Option<String> {
        let label = self.doc.sketch_constraint_label(id, key, c)?;
        let reference = features::sketch(&self.doc, id).is_some_and(|sk| sk.is_reference_dimension(c));
        Some(if reference && self.support_unchecked(id) { updating_label(&label) } else { label })
    }

    /// An outline of the editor's sketch as drawn: of the solved pose where there is one, of the
    /// file otherwise (law 4: the rectangle's Width is the drawn one's).
    pub(crate) fn shown_outline(&self, id: ItemId, key: solid_model::OutlineId) -> Option<solid_engine::Outline> {
        let stored = self.doc.sketch_outline(id, key)?;
        let Some(pose) = self.display_pose(id) else { return Some(stored) };
        let curves = &features::sketch(&self.doc, id)?.outlines.iter().find(|(k, _)| *k == key)?.1;
        let drawn = pose.outline(curves).ok()?;
        Some(match stored {
            solid_engine::Outline::Rect { .. } => {
                let [[l, b], [r, t]] = drawn.bounds();
                solid_engine::Outline::Rect { center: [l + (r - l) / 2., b + (t - b) / 2.], size: [r - l, t - b] }
            }
            _ => drawn,
        })
    }

    /// While the gate is closed, a reference dimension's label on the drawing says "updating..."
    /// in place of its figure (law 3). The drawing itself stands as a picture.
    pub(crate) fn mask_unchecked_labels(&self, id: ItemId, labels: &mut [solid_viewport::SceneLabel]) {
        if let Some(sk) = features::sketch(&self.doc, id).filter(|_| self.support_unchecked(id)) {
            for label in labels.iter_mut() {
                let reference = u32::try_from(label.id).ok()
                    .and_then(|key| dimensions::lookup(&sk.constraints, key))
                    .is_some_and(|c| sk.is_reference_dimension(c));
                if reference { label.text = format!("({UPDATING})"); }
            }
        }
        #[cfg(test)]
        DRAWN_LABELS.with(|drawn| *drawn.borrow_mut() = labels.iter().map(|l| (l.id, l.text.clone())).collect());
    }
}

/// "Length 2 = 45 mm (reference)" said while its pose is unchecked: "Length 2 = updating...
/// (reference)".
pub(crate) fn updating_label(label: &str) -> String {
    match label.split_once(" = ") {
        Some((name, rest)) => {
            let note = if rest.ends_with(" (reference)") { " (reference)" } else { "" };
            format!("{name} = {UPDATING}{note}")
        }
        None => label.into(),
    }
}

impl App {
    /// The gate at a door: refuses the input in one sentence, changing nothing, when it would
    /// change a sketch whose support is unchecked. True when refused.
    pub(crate) fn refuse_unchecked_edit(&mut self, cx: &mut Cx, input: Input) -> bool {
        let Some(words) = self.s.edit_refusal(input) else { return false };
        // The gate refuses the text of the field the input would have taken: a refused draft
        // keeps its visit (law U (e)).
        use crate::panel_text::{Answer, COPY_FIELDS, SIZE_FIELD};
        // Classify the input being stopped, before any tool has had
        // the chance to read its field. A first Dimension pick (unlike
        // a drawing click) has no Size. A pattern only applies on Apply.
        let pattern = self.s.editor.as_ref().is_some_and(|e|
            matches!(e.pending_copy, Some(sketch_copies::CopyTool::Row | sketch_copies::CopyTool::Ring)));
        let session = self.s.editor.as_ref().and_then(|e| e.pick_session.as_ref());
        let fields: &[LiveId] = match input {
            Input::TypedSize => SIZE_FIELD,
            Input::Pick => match session {
                Some(s) if s.command().pattern().is_none() => SIZE_FIELD,
                _ => &[],
            },
            Input::Picks => if pattern { COPY_FIELDS } else { SIZE_FIELD },
            Input::Click(tool) => match tool {
                SketchTool::Pick | SketchTool::Dimension => &[],
                SketchTool::Line | SketchTool::Rectangle | SketchTool::CentreRectangle | SketchTool::Circle
                | SketchTool::Centreline | SketchTool::Slot | SketchTool::Path | SketchTool::Trim | SketchTool::Point => SIZE_FIELD,
            },
            Input::Command(command) => match command {
                SketchCommand::ApplyPattern(_) => COPY_FIELDS,
                SketchCommand::Fillet | SketchCommand::Copy(_) => SIZE_FIELD,
                SketchCommand::New(_) | SketchCommand::Edit | SketchCommand::Finish | SketchCommand::Tool(_)
                | SketchCommand::Arc | SketchCommand::Constrain(_) | SketchCommand::Part(_)
                | SketchCommand::Feature(_) | SketchCommand::Sections(_) => &[],
            },
            // A Return with typed text was classified above by key_input.
            Input::Drag | Input::Delete | Input::Key(_) | Input::Field(_) => &[],
        };
        self.answer_fields(cx, fields, Answer::Refused);
        self.status(cx, &words);
        true
    }

    /// The gate where the view's click, pick or drag enters (N-348): refused, and the view
    /// forgets the press, so that the next click is a single one and not the second of a double
    /// click. True when refused.
    pub(crate) fn refuse_view_input(&mut self, cx: &mut Cx, input: Input) -> bool {
        if !self.refuse_unchecked_edit(cx, input) { return false; }
        self.ui.solid_viewport(cx, ids!(viewport)).forget_tap();
        true
    }

    /// What a key given to `sketch_key` would be, asked as it enters, before any of its steps
    /// (N-348): Return takes a pick command's picks, applies a Row or Ring copy or takes the size
    /// typed; the keys of `KEYS` are the drawing's. None for a key that is none of these (A, a
    /// key during a drag or with Dimension in hand, Escape taking back a typed size).
    pub(crate) fn key_input(&self, cx: &Cx, key: KeyCode) -> Option<Input> {
        let e = self.s.editor.as_ref()?;
        if self.s.feature_pick.is_some() { return None; }
        let enter = matches!(key, KeyCode::ReturnKey | KeyCode::NumpadEnter);
        if enter && e.gathering_picks() { return Some(Input::Picks); }
        if let (true, Some(tool @ (sketch_copies::CopyTool::Row | sketch_copies::CopyTool::Ring))) = (enter, e.pending_copy) {
            return Some(Input::Command(SketchCommand::ApplyPattern(tool)));
        }
        if key == KeyCode::KeyA || e.drag.is_some() || e.drawing.tool == SketchTool::Dimension { return None; }
        let typed = e.drawing.reads_field() && !self.ui.text_input(cx, ids!(sketch_size)).text().trim().is_empty();
        if enter && typed && e.pending_copy.is_none() { return Some(Input::TypedSize); }
        if key == KeyCode::Escape && typed { return None; }
        KEYS.contains(&key).then_some(Input::Key(key))
    }

    /// What the sketch bar's Return would be, asked as it enters (`size_action`, N-348): a pick
    /// command's picks, a copy's form, or the size typed.
    pub(crate) fn size_return_input(&self) -> Option<Input> {
        let e = self.s.editor.as_ref()?;
        Some(if e.gathering_picks() { Input::Picks }
            else if let Some(tool) = e.pending_copy { Input::Command(SketchCommand::Copy(tool)) }
            else { Input::TypedSize })
    }

    /// A Properties field of the editor's sketch whose typed text is in hand (not what it shows
    /// from the document) while the gate is closed (N-348).
    pub(crate) fn field_in_hand(&self, _cx: &Cx) -> Option<(LiveId, fields::Field)> {
        let e = self.s.editor.as_ref()?;
        self.s.unchecked_editor()?;
        self.s.props_item?;
        self.s.shown_fields.iter()
            .find(|(key, field, _)| Input::Field(*field).edits(e) && self.s.panel_text.edited(*key))
            .map(|(key, field, _)| (*key, *field))
    }

    /// The entry of an action batch (N-348): with a field's typed text in hand while the gate is
    /// closed, its exit (Return or a blur) and every input of the batch that would take the text
    /// first, as the field's blur, are refused whole (`refuse_field`). Escape puts the field back
    /// and is not refused.
    pub(crate) fn refuse_field_entry(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        let Some((key, field)) = self.field_in_hand(cx) else { return false };
        let input = self.ui.text_input(cx, &[key]);
        if input.escaped(actions) { return false; }
        let exit = input.returned(actions).is_some() || input.key_focus_lost(actions);
        if !exit && !takes_the_field(actions) { return false; }
        self.refuse_field(cx, key, field)
    }

    /// A field's exit refused (N-348): the field keeps its text, the focus is given back to it,
    /// the view drops the press that took the focus (its click is refused with the blur) and
    /// forgets it as a tap. True when refused.
    pub(crate) fn refuse_field(&mut self, cx: &mut Cx, key: LiveId, field: fields::Field) -> bool {
        let Some(words) = self.s.edit_refusal(Input::Field(field)) else { return false };
        self.status(cx, &words);
        self.give_field_keys(cx, key, crate::field_keys::Caret::Keep);
        let view = self.ui.solid_viewport(cx, ids!(viewport));
        view.end_press(cx);
        view.forget_tap();
        true
    }

    /// The door's verdict asked first (N-366) by a place that takes a field's text without
    /// passing `commit_fields` (Save, a file dialog's answer, a feature's reply): a field's typed
    /// text in hand while the gate is closed is refused (`refuse_field`), and that place stops.
    /// True when refused.
    pub(crate) fn refuse_field_in_hand(&mut self, cx: &mut Cx) -> bool {
        let Some((key, field)) = self.field_in_hand(cx) else { return false };
        self.refuse_field(cx, key, field)
    }

    /// The door's verdict for an exit taken out of its field (N-366): held for the queue, or
    /// replayed from it. A typed exit refused while the gate is closed goes back into its field,
    /// with the focus and the bar's sentence (`refuse_field`). True when refused.
    pub(crate) fn refuse_typed_exit(&mut self, cx: &mut Cx, key: LiveId, field: fields::Field, exit: &fields::FieldExit) -> bool {
        let (fields::FieldExit::Return(text) | fields::FieldExit::Blur(text)) = exit else { return false };
        if self.s.edit_refusal(Input::Field(field)).is_none() { return false; }
        self.ui.text_input(cx, &[key]).set_text(cx, text);
        self.s.panel_text.touch(key);
        self.refuse_field(cx, key, field)
    }

    /// The gate has opened (law 4): the drawing, Properties and the bar's selected words are
    /// made again from the solved pose, with no pick.
    pub(crate) fn edit_gate_opened(&mut self, cx: &mut Cx) {
        if self.s.editor.is_none() { return; }
        self.refresh_edited_sketch(cx);
        self.refresh_selection_panels(cx);
        let shown = self.status_text();
        if shown == CHECKING || shown.contains(UPDATING) {
            let e = self.s.editor.as_ref().unwrap();
            let words = if e.picked.is_empty() { e.drawing.status() } else { self.s.picked_words() };
            self.status(cx, &words);
        }
    }
}

/// Whether the batch carries an input that takes a field's text first, as the field's blur: a
/// button pressed, a click, pick, drag or menu in the view, a row of the tree.
fn takes_the_field(actions: &Actions) -> bool {
    actions.iter().filter_map(|a| a.downcast_ref::<WidgetAction>()).any(|w| {
        matches!(w.action.downcast_ref::<ButtonAction>(), Some(ButtonAction::Clicked(_)))
            || matches!(w.action.downcast_ref::<PortalListAction>(),
                Some(PortalListAction::ItemClicked { .. } | PortalListAction::ItemContextMenu { .. }))
            || matches!(w.action.downcast_ref::<ViewportAction>(), Some(
                ViewportAction::SketchClick { .. } | ViewportAction::SketchPick { .. } | ViewportAction::LabelClick { .. }
                | ViewportAction::Pick { .. } | ViewportAction::PickPart { .. } | ViewportAction::PickSurface { .. }
                | ViewportAction::Inspect(_) | ViewportAction::Context { .. } | ViewportAction::SketchDragBegin { .. }
                | ViewportAction::DragBegin | ViewportAction::SectionDragBegin))
    })
}

#[cfg(test)]
thread_local! {
    /// The editor's labels as last handed to the view (tests read the drawing's words here).
    static DRAWN_LABELS: std::cell::RefCell<Vec<(u64, String)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The editor's picks, tool and draft when the gate first refused, since this was cleared.
    pub(crate) static REFUSED_WITH: std::cell::RefCell<Option<(Vec<dimensions::Pick>, SketchTool, String)>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn tests_drawn_label(id: u64) -> Option<String> {
    DRAWN_LABELS.with(|drawn| drawn.borrow().iter().find(|l| l.0 == id).map(|l| l.1.clone()))
}

#[cfg(test)]
pub(crate) mod tests;
