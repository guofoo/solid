//! Command-first sketch tools and the picks that complete an edit.
use super::*;
use dimensions::{Command as Relation, Pick};
use solid_model::SketchDatum;
use sketch_copies::CopyTool;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PickCommand {
    Fillet,
    Copy(CopyTool),
    Convert,
    Relation(Relation),
}

#[derive(Debug)]
pub(crate) struct PickSession {
    command: PickCommand,
    revision: u64,
}

impl PickSession {
    /// The command gathering these picks.
    pub(crate) fn command(&self) -> PickCommand {
        self.command
    }
}

impl PickCommand {
    fn from_sketch(command: SketchCommand) -> Option<Self> {
        Some(match command {
            SketchCommand::Fillet => Self::Fillet,
            SketchCommand::Copy(tool) => Self::Copy(tool),
            SketchCommand::Part(part_sketch::Action::Convert) => Self::Convert,
            SketchCommand::Constrain(r) if r != Relation::Dimension => Self::Relation(r),
            _ => return None,
        })
    }

    fn needs_picks(self, e: &Editor) -> bool {
        match self {
            Self::Convert => e.source_picks.is_empty(),
            Self::Fillet => !e.picked.iter().any(|pick| matches!(pick, dimensions::Pick::Point(_))),
            Self::Copy(CopyTool::Ring) => e.picked.len() < 2
                || !e.picked.iter().any(|pick| matches!(pick, dimensions::Pick::Point(_) |
                    dimensions::Pick::Datum(solid_model::SketchDatum::Origin))),
            Self::Relation(Relation::Horizontal | Relation::Vertical)
                if matches!(e.picked.as_slice(), [Pick::Point(_) | Pick::Datum(SketchDatum::Origin)]) => true,
            // Tangent at a point: the point both curves pass through first, then the two curves.
            Self::Relation(Relation::Tangent) if matches!(e.picked.first(), Some(Pick::Point(_))) => e.picked.len() < 3,
            Self::Copy(CopyTool::Mirror)
            | Self::Relation(Relation::Parallel | Relation::Perpendicular | Relation::Equal
                | Relation::Coincident | Relation::Midpoint | Relation::Tangent) => e.picked.len() < 2,
            _ => e.picked.is_empty(),
        }
    }

    pub(crate) fn pattern(self) -> Option<CopyTool> {
        match self {
            Self::Copy(tool @ (CopyTool::Row | CopyTool::Ring)) => Some(tool),
            _ => None,
        }
    }

    fn immediate(self) -> bool {
        self != Self::Copy(CopyTool::Mirror) && self.pattern().is_none()
    }

    fn is_pair(self, picks: &[Pick]) -> bool {
        matches!(self, Self::Relation(Relation::Parallel | Relation::Perpendicular | Relation::Equal
            | Relation::Coincident | Relation::Midpoint | Relation::Tangent))
            || matches!(self, Self::Relation(Relation::Horizontal | Relation::Vertical))
                && matches!(picks.first(), Some(Pick::Point(_) | Pick::Datum(SketchDatum::Origin)))
    }

    fn ready_on_pick(self, e: &Editor, sketch: &solid_model::Sketch) -> bool {
        match self {
            Self::Copy(CopyTool::Row | CopyTool::Ring) => false,
            Self::Copy(CopyTool::Mirror) => e.picked.len() >= 2 && match e.picked.last() {
                Some(Pick::Datum(SketchDatum::HorizontalAxis | SketchDatum::VerticalAxis)) => true,
                Some(Pick::Curve(id)) => sketch.is_construction(*id)
                    && matches!(dimensions::lookup(&sketch.curves, *id), Some(solid_engine::Curve::Line { .. })),
                _ => false,
            },
            Self::Convert => e.source_picks.len() == 1,
            _ => !self.needs_picks(e),
        }
    }

    fn prompt(self, picks: &[Pick], sketch: &solid_model::Sketch) -> &'static str {
        let first_is_line = match picks.first() {
            Some(Pick::Curve(id)) => matches!(dimensions::lookup(&sketch.curves, *id), Some(solid_engine::Curve::Line { .. })),
            Some(Pick::Datum(SketchDatum::HorizontalAxis | SketchDatum::VerticalAxis)) => true,
            _ => false,
        };
        let has_centre = picks.iter().any(|p| match p {
            Pick::Datum(SketchDatum::Origin) => true,
            Pick::Point(p) => !sketch.free_points().iter().any(|(id, _)| id == p),
            _ => false,
        });
        match self {
            Self::Fillet => "Pick a corner to round it. Enter a Radius to change the size.",
            Self::Copy(CopyTool::Mirror) => "Pick curves or free-standing points to mirror, then click a centreline or sketch axis. For a drawing line, pick it last and press Return or Apply.",
            Self::Copy(CopyTool::Offset) if !picks.is_empty() => "Enter the signed distance in Size and press Return to offset the chain.",
            Self::Copy(CopyTool::Offset) => "Enter a signed distance in Size. Click a curve to offset its chain.",
            Self::Copy(CopyTool::Row) => "Pick curves to copy or free-standing points. For Line, pick the direction line last. Press Return or Apply Row.",
            Self::Copy(CopyTool::Ring) if has_centre && picks.len() > 1 => "Pick more curves or free-standing points to copy, or press Return or Apply Ring.",
            Self::Copy(CopyTool::Ring) if has_centre => "Pick the curves or free-standing points to copy around the centre.",
            Self::Copy(CopyTool::Ring) if !picks.is_empty() => "Pick more seeds, then click the origin or a curve point as the centre.",
            Self::Copy(CopyTool::Ring) => "Pick curves or free-standing points to copy, then click the origin or a curve point as the centre.",
            Self::Convert => "Click an edge of the support to convert it.",
            Self::Relation(Relation::Horizontal) if !picks.is_empty() => "Click the second point to put them level.",
            Self::Relation(Relation::Vertical) if !picks.is_empty() => "Click the second point to line them up vertically.",
            Self::Relation(Relation::Horizontal) => "Click a line to make it horizontal, or click two points to put them level.",
            Self::Relation(Relation::Vertical) => "Click a line to make it vertical, or click two points to put one above the other.",
            Self::Relation(Relation::Parallel | Relation::Perpendicular) if !picks.is_empty() => "Click the second line to add the relation.",
            Self::Relation(Relation::Parallel | Relation::Perpendicular) => "Click the first of two lines.",
            Self::Relation(Relation::Equal) if !picks.is_empty() && first_is_line => "Click another line to make their lengths equal.",
            Self::Relation(Relation::Equal) if !picks.is_empty() => "Click another round curve to make their radii equal.",
            Self::Relation(Relation::Equal) => "Click the first of two lines or two round curves.",
            Self::Relation(Relation::Coincident) if !picks.is_empty() && matches!(picks[0], Pick::Point(_) | Pick::Datum(SketchDatum::Origin)) =>
                "Click another point or a curve to make them coincident.",
            Self::Relation(Relation::Coincident) if !picks.is_empty() => "Click a point to put it on the curve.",
            Self::Relation(Relation::Coincident) => "Click a point or a curve for the Coincident relation.",
            Self::Relation(Relation::Midpoint) if !picks.is_empty() && first_is_line => "Click the point to put at the line's midpoint.",
            Self::Relation(Relation::Midpoint) if !picks.is_empty() => "Click a line to put the point at its midpoint.",
            Self::Relation(Relation::Midpoint) => "Click a point or a line for the Midpoint relation.",
            Self::Relation(Relation::Tangent) if matches!(picks, [Pick::Point(_)]) => "Click the first of the two curves to make tangent at this point.",
            Self::Relation(Relation::Tangent) if matches!(picks.first(), Some(Pick::Point(_))) => "Click the second curve to make them tangent at the point.",
            Self::Relation(Relation::Tangent) if !picks.is_empty() && first_is_line => "Click a round curve to make it tangent to the line.",
            Self::Relation(Relation::Tangent) if !picks.is_empty() => "Click a line or another round curve to make them tangent.",
            Self::Relation(Relation::Tangent) => "Click a line or a round curve for the Tangent relation, or first the point where they touch.",
            Self::Relation(Relation::Fix) => "Click a point or a curve to fix it where it is.",
            Self::Relation(_) => unreachable!(),
        }
    }

    fn accepts_first(self, pick: Pick, sketch: &solid_model::Sketch) -> bool {
        let point = matches!(pick, Pick::Point(_) | Pick::Datum(SketchDatum::Origin));
        let line = match pick {
            Pick::Datum(SketchDatum::HorizontalAxis | SketchDatum::VerticalAxis) => true,
            Pick::Curve(id) => matches!(dimensions::lookup(&sketch.curves, id), Some(solid_engine::Curve::Line { .. })),
            _ => false,
        };
        match self {
            Self::Fillet => matches!(pick, Pick::Point(_)),
            Self::Copy(CopyTool::Offset) => matches!(pick, Pick::Curve(id) if !sketch.is_construction(id)),
            Self::Relation(Relation::Horizontal | Relation::Vertical) => point || line,
            Self::Relation(Relation::Parallel | Relation::Perpendicular) => line,
            Self::Relation(Relation::Midpoint) => point || line,
            Self::Relation(Relation::Coincident) => point || line || matches!(pick, Pick::Curve(_)),
            Self::Relation(Relation::Equal) => line || matches!(pick, Pick::Curve(_)),
            Self::Relation(Relation::Tangent) => line || matches!(pick, Pick::Curve(_) | Pick::Point(_)),
            Self::Relation(Relation::Fix) => matches!(pick, Pick::Point(_) | Pick::Curve(_)),
            _ => true,
        }
    }
}

impl App {
    pub(super) fn begin_sketch_picks(&mut self, cx: &mut Cx, command: SketchCommand) -> bool {
        // Every sketch command passes here first (`sketch_command`): the editor's gate (N-323).
        if self.refuse_unchecked_edit(cx, edit_gate::Input::Command(command)) { return true; }
        if let SketchCommand::ApplyPattern(tool) = command {
            if self.s.editor.as_ref().and_then(|e| e.pick_session.as_ref())
                .and_then(|s| s.command.pattern()) == Some(tool)
            {
                return self.apply_sketch_picks(cx);
            }
            return false;
        }
        let request = PickCommand::from_sketch(command);
        let mut omissions = String::new();
        // The point just typed must be in the sketch before Coincident starts
        // picking. Choosing Pick directly would discard the entire draft.
        if request == Some(PickCommand::Relation(Relation::Coincident)) {
            if let Some(answer) = self.s.editor.as_mut().and_then(|e| e.drawing.take_path_answer()) {
                match answer {
                    Ok(receipt) => omissions = receipt.omissions,
                    Err(reason) => {
                        self.sketch_status(cx, &reason, None);
                        return true;
                    }
                }
            } else if self.s.editor.as_ref().is_some_and(|e| e.drawing.takes_line_size() && e.drawing.corner_count() > 1) {
                if self.defer_chain(cx, move |app, cx| app.sketch_command(cx, command)) { return true; }
                let effect = self.s.editor.as_mut().unwrap().drawing.escape();
                omissions = self.apply_drawing_effect(cx, effect);
                if self.input_is_held() || self.s.editor.as_ref().is_none_or(|e| e.drawing.in_progress()) {
                    return true;
                }
            }
        }
        let Some(e) = &mut self.s.editor else { return false; };
        if let Some(previous) = &e.pick_session {
            let same = request == Some(previous.command);
            self.cancel_sketch_picks(cx);
            if same { return true; }
        }
        let e = self.s.editor.as_mut().unwrap();
        let Some(command) = request.filter(|cmd| cmd.needs_picks(e)) else { return false; };
        if command == PickCommand::Convert
            && self.s.part_sketches.get(&e.id).is_none_or(|s| s.edges.is_empty())
            && !self.s.nested_builds.pending.contains(&e.id) {
            return false;
        }
        self.ui.solid_viewport(cx, ids!(viewport)).end_press(cx);
        e.choosing_reference = false;
        e.drawing.choose(SketchTool::Pick);
        if command != PickCommand::Convert { e.source_picks.clear(); }
        if command == PickCommand::Fillet {
            e.picked.retain(|pick| matches!(pick, dimensions::Pick::Point(_)));
        }
        e.pending_copy = None;
        e.pick_session = Some(PickSession { command, revision: self.s.doc.revision() });
        if let Some(tool) = command.pattern() {
            self.open_sketch_copy(cx, tool, None);
        } else if matches!(command, PickCommand::Fillet | PickCommand::Copy(CopyTool::Offset)) {
            self.remember_form(cx, ids!(sketch_size));
        }
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        let prompt = self.sketch_pick_prompt().unwrap();
        self.status(cx, &crate::refresh::join_status(&[prompt, &omissions]));
        self.document_changed(cx);
        true
    }

    pub(crate) fn sketch_pick_prompt(&self) -> Option<&'static str> {
        let e = self.s.editor.as_ref()?;
        let command = e.pick_session.as_ref()?.command;
        let sketch = features::sketch(&self.s.doc, e.id)?;
        Some(command.prompt(&e.picked, sketch))
    }

    pub(crate) fn complete_sketch_pick(&mut self, cx: &mut Cx, message: String, picked: bool) {
        let Some(command) = self.s.editor.as_ref().and_then(|e| e.pick_session.as_ref()).map(|s| s.command) else {
            self.status(cx, &message);
            self.document_changed(cx);
            return;
        };
        self.pick_exit(cx, command, Some((message, picked)));
    }

    pub(crate) fn apply_sketch_picks(&mut self, cx: &mut Cx) -> bool {
        let Some(command) = self.s.editor.as_ref().and_then(|e| e.pick_session.as_ref()).map(|s| s.command) else {
            return false;
        };
        self.pick_exit(cx, command, None);
        true
    }

    /// One answer for a press of Apply, Return, or a pick that can apply
    /// the command. Row and Ring have their own form and answer there.
    fn pick_exit(&mut self, cx: &mut Cx, command: PickCommand, pick: Option<(String, bool)>) {
        if command.pattern().is_some() {
            // No Size submission here. Apply uses the pattern fields.
            self.pick_result(cx, command, pick, "");
        } else {
            let size = self.ui.text_input(cx, ids!(sketch_size)).text();
            let answer = self.pick_result(cx, command, pick, &size);
            self.answer_fields(cx, SIZE, answer);
        }
    }

    fn pick_result(&mut self, cx: &mut Cx, command: PickCommand, pick: Option<(String, bool)>, size: &str) -> Answer {
        if let Some((message, picked)) = pick {
            let e = self.s.editor.as_ref().unwrap();
            let sketch = features::sketch(&self.s.doc, e.id).unwrap();
            let rejected = matches!(e.picked.as_slice(), [first] if !command.accepts_first(*first, sketch));
            if rejected {
                self.s.editor.as_mut().unwrap().picked.clear();
            } else if picked && command.ready_on_pick(e, sketch) {
                let waiting_distance = command == PickCommand::Copy(CopyTool::Offset)
                    && size.trim().is_empty();
                if !waiting_distance {
                    return self.apply_pick_session(cx, size);
                }
                self.give_field_keys(cx, live_id!(sketch_size), crate::field_keys::Caret::Keep);
            }
            let prompt = self.sketch_pick_prompt().unwrap();
            let message = if rejected { "That pick does not fit this command" }
                else { message.split(". Press Delete").next().unwrap_or(&message).trim_end_matches('.') };
            self.status(cx, &format!("{message}. {prompt}"));
            self.document_changed(cx);
            return Answer::Refused;
        }
        self.apply_pick_session(cx, size)
    }

    fn apply_pick_session(&mut self, cx: &mut Cx, size: &str) -> Answer {
        if self.refuse_unchecked_edit(cx, edit_gate::Input::Picks) { return Answer::Refused; }
        let mut session = self.s.editor.as_mut().unwrap().pick_session.take().unwrap();
        let revision = self.s.doc.revision();
        if session.revision != revision {
            let e = self.s.editor.as_mut().unwrap();
            e.pending_copy = None;
            e.picked.clear();
            e.source_picks.clear();
            self.status(cx, "The sketch changed. Start the command and pick its geometry again.");
            self.document_changed(cx);
            return Answer::Closed;
        }
        let command = session.command;
        let e = self.s.editor.as_ref().unwrap();
        if command.immediate() && command.needs_picks(e) {
            self.s.editor.as_mut().unwrap().pick_session = Some(session);
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            let prompt = self.sketch_pick_prompt().unwrap();
            self.status(cx, prompt);
            return Answer::Refused;
        }
        let message = match command {
            PickCommand::Fillet => self.s.sketch_fillet(size),
            PickCommand::Copy(tool) if command.pattern().is_some() => self.apply_pattern_fields(cx, tool, true),
            PickCommand::Copy(CopyTool::Offset) => self.s.offset_picked_chain(size),
            PickCommand::Copy(tool) => self.s.copy_sketch_picks(tool, size),
            PickCommand::Convert => self.s.part_command(part_sketch::Action::Convert),
            PickCommand::Relation(Relation::Fix) => {
                // A curve clicked with Fix pressed first is fixed by its points (N-087, N-093).
                let e = self.s.editor.as_mut().unwrap();
                if let Some(sketch) = features::sketch(&self.s.doc, e.id) {
                    let mut points = Vec::new();
                    for pick in &e.picked {
                        match *pick {
                            Pick::Curve(id) => if let Some(curve) = dimensions::lookup(&sketch.curves, id) {
                                let ends = curve.ends().map_or(vec![], |(a, b)| vec![a, b]);
                                points.extend(ends.into_iter().chain(curve.center()).filter(|p| !sketch.is_datum_point(*p)).map(Pick::Point));
                            },
                            other => points.push(other),
                        }
                    }
                    points.dedup();
                    e.picked = points;
                }
                self.s.constrain_picked(Relation::Fix)
            }
            PickCommand::Relation(relation) => self.s.constrain_picked(relation),
        };
        let edited = self.s.doc.revision() != revision;
        let e = self.s.editor.as_mut().unwrap();
        if !edited || command.immediate() {
            if command.pattern().is_none() { e.pending_copy = None; }
            if command.immediate() {
                if !edited && command.is_pair(&e.picked) {
                    e.picked.truncate(1);
                } else if edited || command != PickCommand::Copy(CopyTool::Offset) {
                    e.picked.clear();
                }
                e.source_picks.clear();
            }
            session.revision = self.s.doc.revision();
            e.pick_session = Some(session);
            let prompt = self.sketch_pick_prompt().unwrap();
            let answer = match (edited, command) {
                (true, PickCommand::Fillet) => message.split_once(". Change Value").map_or(message.as_str(), |(s, _)| s),
                (false, _) if message.is_empty() => prompt,
                _ => message.trim_end_matches('.'),
            };
            self.status(cx, &if answer == prompt { prompt.into() } else { format!("{answer}. {prompt}") });
        } else {
            self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
            self.status(cx, &message);
        }
        if edited { self.ui.widget(cx, ids!(viewport)).set_key_focus(cx); }
        self.document_changed(cx);
        // Convert and relations may edit the sketch but never with Size.
        match command {
            PickCommand::Fillet | PickCommand::Copy(_) if edited => Answer::Took,
            _ => Answer::Refused,
        }
    }

    pub(crate) fn cancel_sketch_picks(&mut self, cx: &mut Cx) -> bool {
        let Some(e) = self.s.editor.as_mut() else { return false; };
        if e.pick_session.take().is_none() { return false; }
        let pattern = matches!(e.pending_copy, Some(CopyTool::Row | CopyTool::Ring));
        e.pending_copy = None;
        e.picked.clear();
        e.source_picks.clear();
        // A Row or a Ring gathering its picks closes its form: a draft it refused goes with it.
        if pattern { self.answer_fields(cx, crate::panel_text::COPY_FIELDS, Answer::Closed); }
        self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        self.status(cx, "Sketch command cancelled");
        self.document_changed(cx);
        true
    }

    pub(super) fn sync_pick_command(&self, cx: &mut Cx) {
        let command = self.s.editor.as_ref().and_then(|e| e.pick_session.as_ref()).map(|s| s.command);
        let panel = command.filter(|cmd| cmd.pattern().is_none());
        self.ui.widget(cx, ids!(sketch_pick_task)).set_visible(cx, panel.is_some());
        if let Some(cmd) = panel {
            self.ui.label(cx, ids!(sketch_pick_help)).set_text(cx, self.sketch_pick_prompt().unwrap_or_default());
            self.ui.widget(cx, ids!(sketch_pick_apply)).set_visible(cx, !cmd.immediate());
        }
    }
}

impl Editor {
    pub(crate) fn gathering_picks(&self) -> bool {
        self.pick_session.is_some()
    }

    pub(crate) fn reset_picks_after_history(&mut self, revision: u64) {
        if let Some(session) = &mut self.pick_session {
            session.revision = revision;
            self.picked.clear();
            self.source_picks.clear();
        }
    }

    pub(crate) fn extends_pick_set(&self) -> bool {
        self.pick_session.as_ref().is_some_and(|s| s.command != PickCommand::Copy(CopyTool::Offset))
    }

    pub(crate) fn coincident_first(&self) -> Option<Pick> {
        match (self.pick_session.as_ref()?.command, self.picked.as_slice()) {
            (PickCommand::Relation(Relation::Coincident), [first]) => Some(*first),
            _ => None,
        }
    }

    pub(crate) fn gathering_support(&self) -> bool {
        self.pick_session.as_ref().is_some_and(|s| s.command == PickCommand::Convert)
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod click_table;
