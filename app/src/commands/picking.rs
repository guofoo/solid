//! Collect feature operands before handing the existing command worker a request.
use super::*;
use crate::finish::Obstacle;
use crate::panel_text::{Answer, PICK_FORM_FIELDS as FORM_FIELDS};
use patterns::{PatternStart, PatternTool};
use solid_viewport::Part;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FeaturePicker {
    Finish(Finish),
    Pattern(PatternTool),
    Rib,
    Cut,
    Hole,
    Revolve,
    /// Revolve Cut picks its sketch as Revolve does (decision N-093).
    RevolveCut,
    Sections(sections::Sections),
}

#[derive(Clone, Copy)]
pub(crate) struct FeaturePick {
    pub(crate) tool: FeaturePicker,
    revision: u64,
}

impl FeaturePicker {
    pub(crate) fn from_command(command: Command) -> Option<Self> {
        match command {
            Command::Finish(Finish::Hole) => Some(Self::Hole),
            Command::Finish(tool) => Some(Self::Finish(tool)),
            Command::Pattern(tool) => Some(Self::Pattern(tool)),
            Command::Sketch(SketchCommand::Sections(sections::Sections::Rib)) => Some(Self::Rib),
            Command::Sketch(SketchCommand::Feature(Feature::Cut)) => Some(Self::Cut),
            Command::Sketch(SketchCommand::Feature(Feature::Revolve)) => Some(Self::Revolve),
            Command::Sketch(SketchCommand::Feature(Feature::RevolveCut)) => Some(Self::RevolveCut),
            Command::Sketch(SketchCommand::Sections(tool @ (sections::Sections::Sweep | sections::Sections::Loft))) =>
                Some(Self::Sections(tool)),
            _ => None,
        }
    }

    fn needs_picks(self, state: &State) -> Result<bool, Obstacle> {
        let rows = state.inputs().rows();
        Ok(match self {
            // Fillet and Chamfer act at once only on picked edges. With a part, a feature's row
            // or nothing selected the tool opens and asks (smalls1 item 1: Chamfer pressed with
            // a new Box still selected bevelled all 12 edges at once); Return then takes every
            // edge of the part.
            Self::Finish(Finish::Fillet | Finish::Chamfer) =>
                rows.len() <= 1 && !state.inputs().parts().iter().any(|pick| matches!(pick.part, Part::Edge(_))),
            Self::Finish(Finish::SketchOnFace) => {
                if state.doc.remaining_item_ids() == 0 { return Ok(false); }
                state.sketch_support()?;
                false
            }
            Self::Finish(Finish::Shell) => rows.len() <= 1 &&
                !state.inputs().parts().iter().any(|pick| matches!(pick.part, Part::Face(_))),
            Self::Pattern(PatternTool::Mirror) => rows.is_empty() ||
                matches!(rows, [id] if state.doc.item(*id).is_some_and(|item| item.reference_plane().is_some())),
            Self::Rib | Self::Cut => rows.is_empty() ||
                matches!(rows, [id] if state.doc.item(*id).is_some_and(|item| item.is_body())),
            Self::Sections(_) => rows.is_empty() && state.doc.remaining_item_ids() > 0,
            // Hole pressed first with only a body selected (a part's row, or the body shown
            // while rolled back) asks for the face, as with nothing selected (by-hand 8: it
            // was refused while rolled back, though select-first worked).
            Self::Hole => state.inputs().parts().is_empty() && (rows.is_empty() ||
                matches!(rows, [id] if state.bodies.contains_key(id) || state.doc.item(*id).is_some_and(|item| item.is_body()))),
            _ => rows.is_empty() && state.inputs().parts().is_empty(),
        })
    }

    pub(crate) fn prompt(self) -> &'static str {
        match self {
            Self::Finish(Finish::Fillet) => "Pick edges on one body to round, or select the body for all sharp edges. Press Return or Apply.",
            Self::Finish(Finish::Chamfer) => "Pick edges on one body to bevel, or select the body for all sharp edges. Press Return or Apply.",
            Self::Finish(Finish::SketchOnFace) => "Click a flat face or a plane to start a sketch on it.",
            Self::Finish(Finish::Shell) => "Pick flat faces to leave open on one body. Press Return or Apply.",
            Self::Pattern(PatternTool::Mirror) => "Pick the body or feature to mirror, then a plane or flat face. Press Return or Apply.",
            Self::Pattern(PatternTool::Linear) => "Pick the body or feature to copy and, optionally, a direction edge. Press Return or Apply.",
            Self::Pattern(PatternTool::Circular) => "Pick the body or feature to copy. Press Return or Apply to choose its axis.",
            Self::Rib => "Pick the Rib line sketch and its body. Press Return or Apply.",
            Self::Revolve => "Pick an unused closed sketch in the tree to revolve it.",
            Self::RevolveCut => "Pick an unused closed sketch in the tree to cut a revolve from the part.",
            Self::Hole => "Click a flat or cylindrical face to drill there, or pick a sketch with points",
            Self::Cut => "Pick an unused closed sketch. Pick the part too if several parts could be cut. Press Return or Apply.",
            Self::Sections(sections::Sections::Sweep) => "Pick the closed profile and one path for Sweep. Press Return or Apply.",
            Self::Sections(sections::Sections::Loft) => "Pick two or more closed sketch sections for Loft. Press Return or Apply.",
            Self::Sections(sections::Sections::Rib) => unreachable!(),
            Self::Finish(_) => unreachable!(),
        }
    }

    pub(crate) fn next_pick(self, state: &State) -> &'static str {
        let rows = state.inputs().rows();
        let body = rows.iter().any(|&id| state.doc.item(id).is_some_and(|i| i.is_body()));
        let sketch = rows.iter().any(|&id| features::sketch(&state.doc, id).is_some());
        match self {
            Self::Pattern(PatternTool::Mirror) if body => "Pick a reference plane or flat face to mirror across. Press Return or Apply.",
            Self::Pattern(PatternTool::Linear) if body => "Pick a direction edge, or press Return or Apply to use the default direction.",
            Self::Pattern(PatternTool::Circular) if body => "Pick a round face, a round edge or a straight edge, or press Return or Apply to choose the axis.",
            Self::Rib if sketch && !body => "Pick the part for the rib. Press Return or Apply.",
            Self::Rib if body && !sketch => "Pick the open sketch for the rib. Press Return or Apply.",
            Self::Rib if body && sketch => "Press Return or Apply to build the rib.",
            Self::Cut if sketch && !body => "Press Return or Apply to cut the part, or pick the part if several could be cut.",
            Self::Cut if body && !sketch => "Pick the unused closed sketch to cut from. Press Return or Apply.",
            Self::Cut if sketch && body => "Press Return or Apply to cut the selected part.",
            Self::Sections(sections::Sections::Sweep) if rows.len() == 1 => {
                if state.doc.profile_of(rows[0]).is_some_and(|p| !p.outlines.is_empty()) {
                    "Pick the sketch path for Sweep. Press Return or Apply."
                } else {
                    "Pick the closed profile for Sweep. Press Return or Apply."
                }
            }
            Self::Sections(sections::Sections::Sweep) if rows.len() == 2 => "Press Return or Apply to make the Sweep.",
            Self::Sections(sections::Sections::Loft) if rows.is_empty() => "Pick the first closed sketch section for Loft.",
            Self::Sections(sections::Sections::Loft) if rows.len() == 1 => "Pick another closed sketch section for Loft.",
            Self::Sections(sections::Sections::Loft) => "Pick another section or press Return or Apply to make the Loft.",
            _ => self.prompt(),
        }
    }

    /// What Fillet or Chamfer asks while no edge is picked, and what Return would do: take
    /// every edge of the part selected when the tool opened (smalls1 item 1), named from the
    /// row Return uses, by its part's name ("Part 1"), not by the part's last row (review AJ F3).
    pub(crate) fn next_pick_words(self, state: &State) -> String {
        let Self::Finish(finish @ (Finish::Fillet | Finish::Chamfer)) = self else { return self.next_pick(state).into() };
        let tool = if finish == Finish::Fillet { "Fillet" } else { "Chamfer" };
        if !state.inputs().parts().is_empty() { return self.next_pick(state).into(); }
        match state.inputs().rows() {
            [body] if state.doc.item(*body).is_some_and(|i| i.is_body()) => {
                let part = state.doc.part_name(*body).unwrap_or_else(|| state.doc.item(*body).unwrap().name.clone());
                format!("{tool}: click the edges. Return takes every edge of {part}")
            }
            // With nothing selected the tool's own prompt says it: pick edges, or select the body.
            _ => self.next_pick(state).into(),
        }
    }

    pub(crate) fn field(self) -> (&'static str, String) {
        match self {
            Self::Finish(Finish::SketchOnFace) => ("", String::new()),
            Self::Finish(tool) => {
                let (name, value) = tool.starting_size().unwrap();
                (name, crate::fields::field_number(value))
            }
            Self::Rib => ("Thickness", "6".into()),
            Self::Hole | Self::Revolve | Self::RevolveCut | Self::Sections(_) => ("", String::new()),
            Self::Cut => ("Depth", crate::fields::field_number(solid_model::DEFAULT_EXTRUSION_DEPTH)),
            Self::Pattern(PatternTool::Linear) => ("Spacing", String::new()),
            Self::Pattern(PatternTool::Circular) => ("Angle", "360".into()),
            Self::Pattern(PatternTool::Mirror) => ("Plane", String::new()),
        }
    }

    fn opens_form(self) -> bool {
        !matches!(self, Self::Hole | Self::Revolve | Self::RevolveCut | Self::Finish(Finish::SketchOnFace))
    }

    pub(crate) fn count(self) -> Option<u32> {
        match self {
            Self::Pattern(PatternTool::Linear) => Some(patterns::LINEAR_COUNT),
            Self::Pattern(PatternTool::Circular) => Some(patterns::CIRCULAR_COUNT),
            _ => None,
        }
    }
}

impl App {
    pub(super) fn feature_pick_command(&mut self, cx: &mut Cx, command: Command, omissions: &str) -> bool {
        let request = FeaturePicker::from_command(command);
        if self.s.editor.is_some() && self.s.feature_pick.is_none() || request.is_some() && self.s.pending_feature_name().is_some() {
            return false;
        }
        if let Some(current) = self.s.feature_pick {
            if request == Some(current.tool) {
                return self.cancel_feature_pick(cx);
            }
            if matches!(command, Command::Pick(..) | Command::PickHeading(..) | Command::Part(..)
                | Command::Fit | Command::View(_) | Command::Display(_) | Command::Perspective) {
                return false;
            }
            // Another command has already ended the visit (`command`); this leaves what is left.
            self.end_visit(cx);
            self.s.feature_pick = None;
        }
        let Some(tool) = request else { return false; };
        let reason = match tool.needs_picks(&self.s) {
            Ok(false) => return false,
            Ok(true) => None,
            Err(Obstacle::Empty) => self.edit_status.as_ref()
                .filter(|edit| edit.revision == self.s.doc.revision())
                .and_then(|edit| edit.refused_hidden_row)
                .and_then(|id| self.s.hidden_part(id))
                .map(|(_, name)| Obstacle::Hidden(name)),
            Err(reason) => Some(reason),
        };
        self.open_picker(cx, tool, omissions, reason);
        true
    }

    pub(crate) fn begin_feature_pick(&mut self, cx: &mut Cx, tool: FeaturePicker) {
        self.begin_feature_pick_with_note(cx, tool, "");
    }

    pub(crate) fn begin_feature_pick_with_note(&mut self, cx: &mut Cx, tool: FeaturePicker, omissions: &str) {
        self.open_picker(cx, tool, omissions, None);
    }

    fn open_picker(&mut self, cx: &mut Cx, tool: FeaturePicker, omissions: &str, reason: Option<Obstacle>) {
        self.begin_visit(false);
        self.s.choose_tool(Tool::Select);
        // A finish that still needs its first edge or face starts an empty operand list.
        // The face selected before pressing the command remains blue (review V3).
        if tool == FeaturePicker::Finish(Finish::SketchOnFace) {
            self.s.take_tool_row(None, false, false);
        } else if matches!(tool, FeaturePicker::Finish(_)) && !self.s.inputs().parts().is_empty() {
            self.s.set_tool_rows(Vec::new());
            self.s.clear_tool_topology();
        }
        // A feature's row stands for its part: Return takes every edge of the part, and the
        // pick is the part's heading, named as the part ("Picked: Part 1", review AJ F3), not
        // as the part's last row. The part's last row itself is the part too (review AN: with
        // Hole 1 selected the panel said "Picked: Hole 1" where Return rounds all of Part 1).
        if matches!(tool, FeaturePicker::Finish(Finish::Fillet | Finish::Chamfer)) && self.s.rollback.is_none() {
            if let [row] = self.s.inputs().rows()[..] {
                if let Some(root) = crate::combine::root_of(&self.s.doc, row).filter(|r| r.is_body()).map(|r| r.id) {
                    self.s.set_tool_rows(vec![root]);
                    // Taken as the heading once: a second additive pick of a heading lets it go.
                    let heading = self.s.inputs().heading_ids().contains(&root);
                    if self.s.doc.part_name(root).is_some() && !heading { self.s.take_tool_row(Some(root), true, true); }
                }
            }
        }
        if let Some(visit) = &mut self.s.visit { visit.set_tool(tool); }
        self.s.feature_pick = Some(FeaturePick { tool, revision: self.s.doc.revision() });
        let (_, text) = tool.field();
        self.ui.text_input(cx, ids!(feature_pick_value)).set_text(cx, &text);
        self.ui.text_input(cx, ids!(feature_pick_count)).set_text(cx, &tool.count().map(|n| n.to_string()).unwrap_or_default());
        self.remember_form(cx, &[live_id!(feature_pick_value), live_id!(feature_pick_count)]);
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        let words = reason.map(Obstacle::words).unwrap_or_else(|| tool.next_pick_words(&self.s));
        self.status(cx, &crate::refresh::join_status(&[&words, omissions]));
        self.document_changed(cx);
    }

    /// A single support completes the pick. Use the same selection checks and
    /// sketch placement as a press made after selecting the support.
    pub(super) fn accept_sketch_support(&mut self, cx: &mut Cx, command: Command) -> bool {
        if !self.s.picking_sketch_support() { return false; }
        match command {
            Command::Part(Some(hit), _) => {
                self.s.take_tool_part(Some(hit), false);
                if self.s.inputs().parts() != [hit] {
                    self.status(cx, &self.s.unavailable_support(hit.body).words());
                    return true;
                }
            }
            Command::Pick(id, _) => self.s.take_tool_row(id, false, false),
            Command::PickHeading(id, _) => self.s.take_tool_row(Some(id), false, true),
            Command::Part(None, _) => (),
            _ => return false,
        }
        if let Err(reason) = self.s.sketch_support() {
            self.s.take_tool_row(None, false, false);
            self.status(cx, &reason.words());
        } else {
            self.s.feature_pick = None;
            self.execute_command(cx, Command::Finish(Finish::SketchOnFace));
        }
        true
    }

    pub(super) fn accept_hole_pick(&mut self, cx: &mut Cx, command: Command) -> bool {
        if !self.s.hole_picking() || !matches!(command, Command::Pick(..) | Command::PickHeading(..) | Command::Part(..)) {
            return false;
        }
        let prompt = FeaturePicker::Hole.prompt();
        if let Some(feature) = self.s.feature_in_flight() {
            self.status(cx, &format!("{feature} is still being built. Wait for it to finish before picking again"));
            return true;
        }
        if self.s.doc.remaining_item_ids() == 0 {
            self.status(cx, "There are not enough item ids to make another Hole.");
            return true;
        }
        let before = self.s.inputs().clone();
        let revision = self.s.doc.revision();
        let message = match command {
            Command::Pick(Some(id), _) | Command::PickHeading(id, _)
                if self.s.doc.parent_of(id).is_none() && features::sketch(&self.s.doc, id).is_some() => {
                    self.pick(cx, Some(id), false);
                    self.s.hole_at_selected_sketch().unwrap_or_else(|| prompt.into())
                }
            Command::Pick(Some(id), true) | Command::PickHeading(id, true)
                if self.s.selected_hole_sketch().is_some() && self.s.doc.item(id).is_some_and(|item| item.is_body()) => {
                    self.pick_item(cx, Some(id), true, matches!(command, Command::PickHeading(..)));
                    self.s.hole_at_selected_sketch().unwrap_or_else(|| prompt.into())
                }
            Command::Part(Some(hit), _) if matches!(hit.part, Part::Face(_)) => {
                self.s.sketch_pick_target = None;
                let picked = self.s.take_tool_part(Some(hit), false);
                if self.s.inputs().parts() == [hit] { self.submit_modifier(Finish::Hole, None) } else { picked }
            }
            _ => prompt.into(),
        };
        let building = self.s.feature_in_flight().is_some();
        if self.s.editor.is_some() && self.s.doc.revision() != revision {
            return self.finish_picked_hole(cx, message, building);
        }
        // A refused pick selects nothing and changes no selection (review I2, finding 1): only a
        // sketch held while the person chooses which part to drill stays picked.
        let held = self.s.selected_hole_sketch().is_some_and(|sketch| self.s.hole_sketch_waits_for_its_part(sketch));
        if !building && !held && self.s.doc.revision() == revision {
            if let Some(visit) = &mut self.s.visit { visit.refuse(before); }
        }
        self.report_hole_pick(cx, message, building || held)
    }

    // The pick already took effect. Resume only the remaining finish.
    pub(crate) fn finish_picked_hole(&mut self, cx: &mut Cx, message: String, building: bool) -> bool {
        let words = message.clone();
        if self.defer_chain(cx, move |app, cx| { app.finish_picked_hole(cx, words, building); }) { return true; }
        self.s.finish_sketch();
        let held = self.s.selected_hole_sketch().is_some_and(|sketch| self.s.hole_sketch_waits_for_its_part(sketch));
        self.report_hole_pick(cx, message, building || held)
    }

    fn report_hole_pick(&mut self, cx: &mut Cx, message: String, picked: bool) -> bool {
        let answer = if picked { format!("{}. {message}", self.s.picked_status()) }
            else if message == FeaturePicker::Hole.prompt() { message } else { self.s.feature_pick_message(message) };
        self.status(cx, &answer);
        self.document_changed(cx);
        true
    }

    pub(super) fn accept_revolve_pick(&mut self, cx: &mut Cx, command: Command) -> bool {
        let Some(tool) = self.s.feature_pick.map(|pick| pick.tool).filter(|tool| matches!(tool, FeaturePicker::Revolve | FeaturePicker::RevolveCut)) else {
            return false;
        };
        let feature = if tool == FeaturePicker::RevolveCut { Feature::RevolveCut } else { Feature::Revolve };
        match command {
            Command::Pick(Some(id), _) | Command::PickHeading(id, _)
                if self.s.doc.parent_of(id).is_none()
                    && features::sketch(&self.s.doc, id).is_some_and(|sketch| !sketch.outlines.is_empty()) =>
            {
                let before = self.s.inputs().clone();
                let revision = self.s.doc.revision();
                self.pick(cx, Some(id), false);
                if self.s.inputs().rows() == [id] {
                    let pick = self.s.feature_pick.take();
                    self.execute_command(cx, Command::Sketch(SketchCommand::Feature(feature)));
                    // A refused sketch selects nothing, and the tool still asks (review I2, finding 1).
                    let staged = self.s.pending_feature_name().is_some();
                    // Asking which axis to turn about is not a refusal: the sketch stays picked.
                    if self.s.doc.revision() == revision && !staged && self.s.editor.is_none() && !self.s.revolve_waiting() {
                        if let Some(visit) = &mut self.s.visit { visit.refuse(before); }
                        self.s.feature_pick = pick;
                        self.document_changed(cx);
                    } else if self.s.revolve_waiting() || staged {
                        self.status(cx, &format!("{}. {}", self.s.picked_status(), self.status_said.0));
                    }
                }
            }
            Command::Pick(..) | Command::PickHeading(..) | Command::Part(..) => {
                self.status(cx, tool.prompt());
            }
            _ => return false,
        }
        true
    }

    pub(super) fn feature_pick_selection(&mut self, cx: &mut Cx, command: Command) -> Option<Command> {
        let Some(FeaturePick { tool, .. }) = self.s.feature_pick else { return Some(command); };
        if matches!(tool, FeaturePicker::Sections(_)) {
            let id = match command {
                Command::Pick(Some(id), _) | Command::PickHeading(id, _) => id,
                _ => {
                    self.status(cx, tool.next_pick(&self.s));
                    return None;
                }
            };
            if self.s.doc.parent_of(id).is_some() || features::sketch(&self.s.doc, id).is_none() {
                self.status(cx, tool.next_pick(&self.s));
                return None;
            }
        }
        let command = match command {
            Command::Pick(Some(id), _) => Command::Pick(Some(id), true),
            Command::PickHeading(id, _) => Command::PickHeading(id, true),
            Command::Pick(None, _) | Command::Part(None, _) => {
                self.status(cx, tool.next_pick(&self.s));
                return None;
            }
            Command::Part(Some(hit), _) => match tool {
                FeaturePicker::Rib | FeaturePicker::Cut => Command::Pick(Some(hit.body), true),
                FeaturePicker::Finish(Finish::Fillet | Finish::Chamfer) if !matches!(hit.part, Part::Edge(_)) => {
                    self.status(cx, tool.next_pick(&self.s));
                    return None;
                }
                FeaturePicker::Finish(Finish::Shell) if self.s.bodies.get(&hit.body)
                    .and_then(|b| b.mesh.flat_face_normal(hit.mesh_hit().part)).is_none() => {
                    self.status(cx, tool.next_pick(&self.s));
                    return None;
                }
                FeaturePicker::Pattern(PatternTool::Mirror) => {
                    let mesh = self.s.bodies.get(&hit.body).map(|b| b.mesh.as_ref());
                    if solid_engine::RepeatReferenceKind::mirror_face_candidate(mesh, hit.mesh_hit().part).is_err() {
                        if self.s.inputs().rows().contains(&hit.body) {
                            self.status(cx, "Pick a flat face or reference plane to mirror across.");
                            return None;
                        }
                        Command::Pick(Some(hit.body), true)
                    } else {
                        let replace = matches!(self.s.inputs().rows(), [body] if *body == hit.body)
                            && matches!(self.s.inputs().parts(), [old] if old.body == hit.body && old.part != hit.part);
                        Command::Part(Some(hit), !replace)
                    }
                }
                FeaturePicker::Pattern(PatternTool::Circular) => {
                    if self.s.inputs().rows().is_empty() { return Some(Command::Pick(Some(hit.body), true)); }
                    if !self.s.bodies.get(&hit.body).is_some_and(|body| body.current
                        && body.mesh.pattern_axis_name(hit.mesh_hit()).is_ok()) {
                        self.status(cx, tool.next_pick(&self.s));
                        return None;
                    }
                    self.apply_feature_pick_with_axis(cx, Some(hit));
                    return None;
                }
                FeaturePicker::Pattern(pattern @ PatternTool::Linear) if matches!(hit.part, Part::Edge(_)) => {
                    let mesh = self.s.bodies.get(&hit.body).map(|b| b.mesh.as_ref());
                    match pattern.reference_kind().candidate(mesh, hit.mesh_hit().part) {
                        Ok(()) => Command::Part(Some(hit), true),
                        // With nothing picked yet, the click picks the part to copy.
                        Err(_) if self.s.inputs().rows().is_empty() => Command::Pick(Some(hit.body), true),
                        Err(reason) => {
                            self.status(cx, &format!("{reason} {}", tool.next_pick(&self.s)));
                            return None;
                        }
                    }
                }
                _ => Command::Part(Some(hit), true),
            },
            other => other,
        };
        Some(command)
    }

    pub(crate) fn sync_feature_pick(&self, cx: &mut Cx) {
        self.ui.button(cx, ids!(sketch_on_face)).set_open_with(cx, self.s.picking_sketch_support(), Animate::No);
        let pick = self.s.feature_pick.filter(|p| p.tool.opens_form() && p.revision == self.s.doc.revision());
        self.ui.widget(cx, ids!(feature_pick_panel)).set_visible(cx, pick.is_some());
        if let Some(pick) = pick {
            let (caption, _) = pick.tool.field();
            let hint = match pick.tool {
                FeaturePicker::Pattern(PatternTool::Linear) => "Automatic",
                FeaturePicker::Pattern(PatternTool::Mirror) => "Pick or choose later",
                _ => "",
            };
            self.ui.label(cx, ids!(feature_pick_caption)).set_text(cx, caption);
            self.ui.widget(cx, ids!(feature_pick_caption)).set_visible(cx, !caption.is_empty());
            self.ui.label(cx, ids!(feature_pick_help)).set_text(cx, &pick.tool.next_pick_words(&self.s));
            let input = self.ui.text_input(cx, ids!(feature_pick_value));
            input.set_visible(cx, !caption.is_empty());
            if input.empty_text() != hint { input.set_empty_text(cx, hint.into()); }
            self.ui.widget(cx, ids!(feature_pick_count_row)).set_visible(cx, pick.tool.count().is_some());
        }
    }

    pub(crate) fn feature_pick_actions(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        let Some(pick) = self.s.feature_pick.filter(|p| p.tool.opens_form()) else { return false; };
        let value = self.ui.text_input(cx, ids!(feature_pick_value));
        let count = self.ui.text_input(cx, ids!(feature_pick_count));
        if self.ui.button(cx, ids!(feature_pick_cancel)).clicked(actions) || value.escaped(actions) || count.escaped(actions) {
            return self.cancel_feature_pick(cx);
        }
        if value.returned(actions).is_some() {
            if pick.tool.count().is_some() {
                count.set_key_focus(cx);
                if let Some(mut field) = count.borrow_mut() { field.select_all(cx); }
                return true;
            }
            return self.apply_feature_pick(cx);
        }
        if self.ui.button(cx, ids!(feature_pick_apply)).clicked(actions) || count.returned(actions).is_some() {
            return self.apply_feature_pick(cx);
        }
        false
    }

    pub(crate) fn feature_pick_key(&mut self, cx: &mut Cx, key: KeyCode) -> bool {
        match key {
            KeyCode::Escape => self.cancel_feature_pick(cx),
            KeyCode::ReturnKey | KeyCode::NumpadEnter => self.apply_feature_pick(cx),
            _ => false,
        }
    }

    /// Escape, Cancel or the command pressed again: the visit ends (`visit.rs`).
    fn cancel_feature_pick(&mut self, cx: &mut Cx) -> bool {
        if self.s.feature_pick.is_none() || !self.end_visit(cx) { return false; }
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);

        true
    }

    pub(crate) fn apply_feature_pick(&mut self, cx: &mut Cx) -> bool {
        self.apply_feature_pick_with_axis(cx, None)
    }

    fn apply_feature_pick_with_axis(&mut self, cx: &mut Cx, axis_click: Option<PickedPart>) -> bool {
        if let Some(pick) = self.s.feature_pick.filter(|pick| !pick.tool.opens_form()) {
            self.status(cx, pick.tool.prompt());
            return true;
        }
        let Some(pick) = self.s.feature_pick.take() else { return false; };
        if pick.revision != self.s.doc.revision() {
            self.status(cx, "The document changed. Start the feature again.");
            self.document_changed(cx);
            return true;
        }
        if let Some(answer) = self.feature_pick_answer(cx, pick, axis_click) {
            self.answer_fields(cx, FORM_FIELDS, answer);
        }
        true
    }

    // None only for a deferred Sweep. Its continuation submits the form.
    fn feature_pick_answer(&mut self, cx: &mut Cx, pick: FeaturePick, axis_click: Option<PickedPart>) -> Option<Answer> {
        if self.s.inputs().rows().is_empty() && self.s.inputs().parts().is_empty() {
            // Nothing picked yet: the tool asks once for its first pick and stays open; the
            // form has not taken its text (law U (e)).
            self.s.feature_pick = Some(pick);
            self.status(cx, &pick.tool.next_pick_words(&self.s));
            return Some(Answer::Refused);
        }
        if matches!(pick.tool, FeaturePicker::Sections(sections::Sections::Sweep))
            && self.s.editor.as_ref().is_some_and(|e| self.s.doc.parent_of(e.id).is_none())
            && self.defer_chain(cx, move |app, cx| {
                app.s.feature_pick = Some(FeaturePick { revision: app.s.doc.revision(), ..pick });
                app.apply_feature_pick_with_axis(cx, axis_click);
                // A picker left open on refusal belongs to the press's
                // original revision, as it does for a synchronous path.
                if app.s.feature_pick.is_some() { app.s.feature_pick = Some(pick); }
            }) {
            return None;
        }
        let value = self.ui.text_input(cx, ids!(feature_pick_value)).text();
        let count = self.ui.text_input(cx, ids!(feature_pick_count)).text();
        let message = self.start_picked_feature(pick.tool, &value, &count, axis_click);
        let answer = if self.s.pending_feature_name().is_none() && !self.s.pattern_waiting() {
            self.s.feature_pick = Some(pick);
            self.status(cx, &format!("{}. {}", message.trim_end_matches('.'), pick.tool.next_pick(&self.s)));
            Answer::Refused
        } else {
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            self.status(cx, &message);
            Answer::Took
        };
        self.document_changed(cx);
        Some(answer)
    }

    fn start_picked_feature(&mut self, tool: FeaturePicker, text: &str, count: &str, axis_click: Option<PickedPart>) -> String {
        let ids = if tool == FeaturePicker::Cut { 2 } else { 1 };
        if self.s.doc.remaining_item_ids() < ids { return "There are not enough item ids for this edit".into(); }
        match tool {
            FeaturePicker::Pattern(PatternTool::Mirror) => {
                let plane = if text.trim().is_empty() { None } else {
                    let Some(plane) = patterns::read_plane(text.trim()) else {
                        return "Enter Front, Top or Right, or pick a mirror plane".into();
                    };
                    Some(plane)
                };
                self.s.start_mirror_on(plane)
            }
            FeaturePicker::Pattern(pattern) => {
                let count = match read_value(count, Quantity::Count) {
                    Ok(n) if (2. ..=200.).contains(&n) => n as u32,
                    _ => return "Count must be a whole number from 2 to 200".into(),
                };
                let step = if text.trim().is_empty() && pattern == PatternTool::Linear { None } else {
                    let quantity = if pattern == PatternTool::Linear { Quantity::Length } else { Quantity::Angle };
                    let step = match read_value(text, quantity) {
                        Ok(n) => n,
                        Err(reason) => return reason.message(text),
                    };
                    if pattern == PatternTool::Linear && step.abs() < solid_engine::SMALLEST_LENGTH {
                        return "Enter nonzero spacing of at least 0.000001 mm".into();
                    }
                    if pattern == PatternTool::Circular && (!(0. ..=360.).contains(&step) ||
                        step / f64::from(if step == 360. { count } else { count - 1 }) < solid_engine::SMALLEST_ANGLE) {
                        return "Enter a sweep of at most 360 degrees with distinct copy angles".into();
                    }
                    Some(step)
                };
                self.s.start_configured_pattern(pattern, PatternStart { step, count }, axis_click)
            }
            FeaturePicker::Sections(tool) => self.s.build_picked_sections(tool),
            FeaturePicker::Hole | FeaturePicker::Revolve | FeaturePicker::RevolveCut => unreachable!(),
            _ => {
                let size = match read_value(text, Quantity::Length) {
                    Ok(value) if value > 0. => value,
                    Ok(_) => return format!("{} must be positive", tool.field().0),
                    Err(reason) => return reason.message(text),
                };
                match tool {
                    FeaturePicker::Finish(finish) => self.submit_modifier(finish, Some(size)),
                    FeaturePicker::Rib => self.s.start_sized_rib(size),
                    FeaturePicker::Cut => self.s.make_feature_at_depth(Feature::Cut, size),
                    FeaturePicker::Pattern(_) | FeaturePicker::Hole | FeaturePicker::Revolve | FeaturePicker::RevolveCut | FeaturePicker::Sections(_) => unreachable!(),
                }
            }
        }
    }
}

impl State {
    pub(crate) fn picking_sketch_support(&self) -> bool {
        self.feature_pick.is_some_and(|p| p.tool == FeaturePicker::Finish(Finish::SketchOnFace))
    }

    pub(crate) fn hole_picking(&self) -> bool {
        self.feature_pick.is_some_and(|p| p.tool == FeaturePicker::Hole)
    }

}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod hole_first {
    use super::*;
    use solid_model::ShapeKind;

    /// By-hand 8: Hole pressed first asks for the face in every state of the part: nothing
    /// selected, the part's row selected, rolled back (the body shown is selected), with a
    /// suppressed or a failed feature above it. A picked face or a sketch is used at once.
    #[test]
    fn hole_pressed_first_asks_for_the_face_whatever_body_is_selected() {
        let mut s = State::default();
        let plate = s.doc.add(ShapeKind::Box);
        let hole = s.doc.hole(plate, 3., Some(2.), solid_model::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
        for (state, selection) in [("nothing selected", vec![]), ("the part selected", vec![hole]), ("rolled back to the plate", vec![plate])] {
            for (above, suppressed) in [("", false), (", the hole suppressed", true)] {
                s.doc.set_suppressed(hole, suppressed);
                s.rollback = (state == "rolled back to the plate").then_some(hole);
                s.set_input_rows(selection.clone());
                assert!(FeaturePicker::Hole.needs_picks(&s).unwrap(), "{state}{above}");
            }
        }
        let sketch = s.doc.add_sketch(solid_engine::Plane::Xy);
        s.set_input_rows(vec![sketch]);
        assert!(!FeaturePicker::Hole.needs_picks(&s).unwrap(), "a sketch with points is used at once");
    }
}

mod cancel;
