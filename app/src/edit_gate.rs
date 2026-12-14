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
use super::*;
use features::Editor;

/// The one sentence a refused input says (law 2), in the words of the window's own
/// "Checking support edges" (`refresh_part_ready`).
pub(crate) const CHECKING: &str = "Checking support edges: the sketch can be changed when they are checked";

/// What is said in a figure's place while the gate is closed (law 3): the window's word for a
/// figure not yet known (`MeasureState::Updating`).
pub(crate) const UPDATING: &str = "updating...";

/// Every input by which the editor can change its sketch, as its door hands it to the gate.
/// The doors: `begin_sketch_picks` (every sketch command), `apply_sketch_picks` (a pick
/// command's picks taken), the view's sketch click and drag (`viewport_actions`, `sketch_pick`),
/// the typed size (`size_returned`), the drawing's keys (`sketch_key`, before the tool has the
/// key), Delete (`apply_drawing_effect`) and the fields (`FieldExit::finish_displayed`,
/// `start_dimension_edit`).
#[derive(Clone, Copy)]
pub(crate) enum Input {
    Command(SketchCommand),
    /// A click in the view with a tool other than Select in hand.
    Click(SketchTool),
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
        self.status(cx, &words);
        true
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
mod tests;
