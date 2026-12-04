//! Sketch editing sessions, feature commands and the world frame shared by drawing and input.
use super::*;
use solid_engine::{BuildError, Engine, Outline, Solid};
use solid_model::{DEFAULT_EXTRUSION_DEPTH, Kind, OutlineId, PreparedExtrusion, RevolveAxis, Sketch};
use std::collections::HashSet;
use solid_viewport::{
    math::M34,
    SketchLook, SketchPlane,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Feature {
    Extrude,
    Cut,
    Revolve,
    /// A closed profile turned about an axis and removed from the part (decision N-093).
    RevolveCut,
}

impl Feature {
    /// Revolve and Revolve Cut ask for an axis.
    pub fn turns(self) -> bool { matches!(self, Self::Revolve | Self::RevolveCut) }
}
#[derive(Clone, Copy, Debug)]
pub enum SketchCommand {
    New(Plane),
    Edit,
    Finish,
    Tool(SketchTool),
    Arc,
    Fillet,
    Copy(sketch_copies::CopyTool),
    ApplyPattern(sketch_copies::CopyTool),
    Constrain(dimensions::Command),
    Part(part_sketch::Action),
    Feature(Feature),
    Sections(sections::Sections),
}

pub(super) const BODY_HINT: &str = "Extrude makes a body from it";
pub(super) const FACE_HINT: &str = "Extrude makes a separate body. Shift-click a body first to add or cut";

pub struct Editor {
    pub on_picked_face: bool,
    pub id: ItemId,
    pub drawing: Drawing,
    pub source_picks: Vec<solid_engine::ProjectedEdge>,
    pub choosing_reference: bool,
    pub source_point: Option<(solid_engine::P2, f64)>,
    pub face_snaps: Vec<solid_engine::P2>,
    pub picked: Vec<dimensions::Pick>,
    pub drag: Option<dimensions::Drag>,
    pub angle_corners: Option<(u64, HashMap<(u32, u32), [bool; 2]>)>,
    pub pick_session: Option<sketch_ui::picking::PickSession>,
    pub pending_copy: Option<sketch_copies::CopyTool>,
    pub shown_pattern: Option<(solid_model::SketchPatternMember, solid_model::SketchPatternLayout)>,
    pub last_fillet: Option<(u32, f64)>,
    /// The curve the pointer rests on, which the next click's point will be tied to (N-093).
    pub on_curve: Option<crate::sketch_tools::on_curve::OnCurve>,
    /// The history as the sketch was opened: Undo and Redo stay inside this visit (N-093).
    pub history_mark: u64,
}

impl Editor {
    pub fn picked_outline(&self, doc: &Document) -> Option<OutlineId> {
        let [pick] = self.picked.as_slice() else { return None };
        pick.outline(sketch(doc, self.id)?)
    }
}

pub fn sketch(doc: &Document, id: ItemId) -> Option<&Sketch> {
    if let Kind::Sketch(s) = &doc.item(id)?.kind {
        Some(s)
    } else {
        None
    }
}
pub fn loose_curves(sk: &Sketch) -> impl Iterator<Item = (u32, solid_engine::Curve)> + '_ {
    sk.curves.iter().copied().filter(|(id, _)| !sk.outlines.iter().any(|(_, edges)| edges.contains(id)))
}

pub fn axis_field(doc: &Document, kind: &Kind) -> Option<String> {
    let Kind::Revolve { sketch, axis, .. } = kind else { return None };
    Some(doc.revolve_axis_name(*sketch, doc.revolve_axis_named(*sketch, *axis)))
}

/// The axes a Revolve of this sketch can be given in its Axis field, in the list's order.
pub fn axis_choices(doc: &Document, sketch: ItemId) -> Vec<(String, RevolveAxis)> {
    let mut axes = vec![RevolveAxis::Vertical, RevolveAxis::Horizontal];
    axes.extend(doc.revolve_centrelines(sketch).into_iter().map(RevolveAxis::Line));
    axes.into_iter().map(|axis| (doc.revolve_axis_name(sketch, axis), axis)).collect()
}

pub fn edit_axis(doc: &mut Document, feature: ItemId, sketch_id: ItemId, text: &str) -> String {
    let text = text.trim();
    // "vertical" was the field's word before v0.32.1.
    let found = if text.eq_ignore_ascii_case("vertical") { Some(RevolveAxis::Vertical) } else {
        axis_choices(doc, sketch_id).into_iter().find(|(name, _)| name.eq_ignore_ascii_case(text)).map(|(_, axis)| axis)
    };
    let Some(axis) = found else {
        return "Enter Vertical axis, Horizontal axis or the name of a loose line of this sketch".into();
    };
    match doc.set_revolve_axis_to(feature, axis) {
        Ok(()) => format!("Axis {}", axis_field(doc, &doc.item(feature).unwrap().kind).unwrap()),
        Err(reason) => reason,
    }
}

pub fn sketch_plane(m: M34, plane: Plane) -> SketchPlane {
    let (u, v, _) = solid_engine::placed_plane_axes(m, plane);
    SketchPlane { origin: m.map(|row| row[3]), u, v }
}

pub(super) fn extrude_warning(profile: &solid_engine::Profile) -> Option<String> {
    profile.overlap_reason().map(|reason| format!("{reason}: Extrude will refuse this sketch"))
}

pub(super) struct PendingExtrusion {
    pub revision: u64,
    pub selection: Vec<ItemId>,
    pub mode: CombineMode,
    /// Extrude, Extrude Cut, Revolve Cut, or a Revolve that joins its part.
    pub feature: Feature,
    pub rollback: Option<ItemId>,
    pub omitted: HashSet<ItemId>,
}

pub(super) struct ExtrusionReply {
    pub revision: u64,
    pub result: Result<PreparedExtrusion, BuildError>,
}

pub(super) struct RevolveJob {
    pub revision: u64,
    pub sketch: ItemId,
    axis: RevolveAxis,
    recipe: Solid,
}

pub(super) struct RevolveReply {
    pub revision: u64,
    pub sketch: ItemId,
    axis: RevolveAxis,
    result: Result<(), BuildError>,
}

impl RevolveJob {
    pub(super) fn build(self, engine: &mut dyn Engine, stop: &dyn Fn() -> bool) -> RevolveReply {
        let result = engine.build_cancellable(&self.recipe, stop);
        self.finish(result)
    }

    fn finish(self, result: Result<Arc<Mesh>, BuildError>) -> RevolveReply {
        RevolveReply { revision: self.revision, sketch: self.sketch, axis: self.axis, result: result.map(|_| ()) }
    }
}

impl PendingExtrusion {
    pub fn feature(&self) -> Feature { self.feature }

    pub fn name(&self) -> &'static str {
        match self.feature {
            Feature::Cut => "Extrude Cut",
            Feature::RevolveCut => "Revolve Cut",
            Feature::Revolve => "Revolve",
            Feature::Extrude => "Extrude",
        }
    }

    pub fn current(&self, state: &State) -> bool {
        self.revision == state.doc.revision() && state.editor.is_none()
            && self.rollback == state.rollback && self.omitted == state.history.omitted_items()
            && state.selection == self.selection
    }
}

impl State {
    /// The feature whose build a second press would cancel: a Fillet, Chamfer, Shell or
    /// Hole, or a pattern or Mirror, sent to the worker and not yet answered.
    pub(super) fn feature_in_flight(&self) -> Option<String> {
        if let Some(pattern) = self.pending_pattern.as_ref().filter(|p| p.current(self)) {
            return Some(pattern.tool().label().to_owned());
        }
        self.pending_modifier.as_ref().filter(|m| m.current(self)).map(|m| format!("{:?}", m.tool()))
    }

    pub(super) fn sketch_matrix(&self,id:ItemId) -> M34 {
        let base = self.doc.base_plane_sketch_frame(id);
        let frame = base.as_ref().or_else(|| self.sketch_frames.get(&id).filter(|_| self.doc.sketch_has_support(id)));
        self.doc.world_matrix_with_sketch_frame(id, frame)
    }

    pub fn new_sketch(&mut self, plane: Plane) -> String {
        let id = self.doc.add_sketch(plane);
        if self.rollback.is_some() { self.rollback_sketches.push(id); }
        self.selection = vec![id];
        self.enter_editor(id, SketchTool::Line, Vec::new())
    }
    pub fn edit_sketch(&mut self) -> String {
        if let [id]=self.selection[..] {
            if self.doc.sketch_has_support(id) && sketch(&self.doc,id).is_some_and(|s| s.part_curves.is_empty()) {
                if let Some(reason)=self.failure_text(id) {
                    if let Some(plane) = self.doc.item(id).and_then(|i| i.plane_link).and_then(|link| self.doc.item(link.plane)) {
                        return format!("{reason} Select {} and press Use Pick.", plane.name);
                    }
                    return format!("{reason} Pick a flat face and press Use Pick.");
                }
            }
        }
        match self.selection.as_slice() {
            // A sketch whose part edge is gone says, as it opens, where to press (v0.34.1).
            &[id] if sketch(&self.doc, id).is_some_and(|s| !s.part_curves.is_empty()) && self.failure_text(id).is_some() => {
                let reason = self.failure_text(id).unwrap_or_default();
                self.enter_editor(id, SketchTool::Pick, Vec::new());
                format!("{} Click the lost curve, then press Release Reference to keep it as a sketch curve, or Shift-click a new edge and press Replace Reference",
                    reason.trim_end_matches(|c| c == '.' || c == ' ').to_string() + ".")
            }
            &[id] if sketch(&self.doc, id).is_some() => self.enter_editor(id, SketchTool::Pick, Vec::new()),
            _ => "Select a sketch in the tree to edit it".into(),
        }
    }
    pub(super) fn enter_editor(&mut self, id: ItemId, tool: SketchTool, face_snaps: Vec<solid_engine::P2>) -> String {
        self.sketch_pick_target=None;
        let mut drawing = Drawing::default();
        drawing.choose(tool);
        let status = drawing.status();
        self.editor = Some(Editor {
            id,
            drawing,
            face_snaps,
            source_picks: vec![],
            source_point: None,
            choosing_reference: false,
            on_picked_face: self.doc.item(id).is_some_and(|item| item.is_fixed_face_sketch()),
            picked: vec![],
            drag: None,
            last_fillet: None,
            pick_session: None,
            pending_copy: None,
            shown_pattern: None,
            angle_corners: None,
            on_curve: None,
            history_mark: self.doc.history_mark(),
        });
        status
    }
    pub fn finish_sketch(&mut self) -> String {
        self.sketch_face_query = None;
        let Some(mut e) = self.editor.take() else {
            return "Select a sketch to edit".into();
        };
        let chain = e.drawing.finish_chain(&mut self.doc, e.id);
        let summary = self.finished_sketch(&e);
        match chain {
            Some(message) => format!("{message}. {summary}"),
            None => summary,
        }
    }
    fn finished_sketch(&mut self, e: &Editor) -> String {
        let Some(s) = sketch(&self.doc, e.id) else {
            return "Sketch no longer exists".into();
        };
        let name = self.doc.item(e.id).unwrap().name.clone();
        let n = s.outlines.len();
        if n == 0 {
            let points = s.free_points().len();
            if points > 0 && s.curves.iter().all(|(id, _)| s.is_construction(*id)) {
                let noun = if points == 1 { "point" } else { "points" };
                return match self.doc.parent_of(e.id).filter(|&p| self.doc.hole_sketch(p) == Some(e.id)) {
                    Some(hole) => format!("{name}: {points} {noun}. {} drills at each", self.doc.item(hole).map_or("The Hole", |i| i.name.as_str())),
                    None => format!("{name}: {points} {noun}. Press Hole to drill at each"),
                };
            }
            if !s.points.is_empty() {
                let paths = self.doc.sketch_paths(e.id);
                if !paths.is_empty() && (e.drawing.tool == SketchTool::Path || paths.iter().any(|p| p.len() > 1)) {
                    let n = paths.len();
                    return format!("{name}: {n} path{}, no closed outline", if n == 1 { "" } else { "s" });
                }
                return format!("{name} has no closed outline to extrude");
            }
            if !self.doc.remove(&[e.id]).is_empty() {
                self.selection.clear();
                return format!("Removed empty {name}");
            }
            return format!("{name} is empty. Its feature needs this sketch");
        }
        let noun = if n == 1 { "outline" } else { "outlines" };
        let count = self.doc.sketch_paths(e.id).len();
        let paths = match count {
            0 => String::new(),
            1 => " and 1 path".into(),
            _ => format!(" and {count} paths"),
        };
        if let Some(warning) = extrude_warning(&self.doc.profile_of(e.id).unwrap()) {
            return format!("{name}: {n} closed {noun}{paths}. {warning}");
        }
        let next = if self.doc.parent_of(e.id).is_some() {
            "Its feature uses this sketch"
        } else if let Some((_, separate)) = self.doc.sketch_stock(e.id) {
            separate_body_note(separate)
        } else if e.on_picked_face || self.last_face_sketch == Some((e.id, self.doc.revision())) {
            self.last_face_sketch = Some((e.id, self.doc.revision()));
            FACE_HINT
        } else {
            self.sketch_face_query = self.sketch_face_query(e.id, s);
            BODY_HINT
        };
        format!("{name}: {n} closed {noun}{paths}. {next}")
    }
    pub fn blocks_in_sketch(&self, cmd: Command) -> bool {
        self.editor.is_some()
            && matches!(
                cmd,
                Command::Add(_)
                    | Command::RollBack | Command::RollForward
                    | Command::Plane
                    | Command::Combine(_)
                    | Command::Finish(_)
                    | Command::Pattern(_)
                    | Command::Sketch(SketchCommand::New(_))
                    | Command::Sketch(SketchCommand::Edit)
                    | Command::Tool(_)
                    | Command::Duplicate
                    | Command::SelectAll
                    | Command::Discard(Discard::New | Discard::Open | Discard::Recent(_) | Discard::Recover)
            )
    }

    /// Hole pressed in an open sketch: finish it and select it, so the Hole drills at its
    /// free-standing points (N-093). Refused, with the sketch left open, when it has none.
    pub(super) fn finish_sketch_for_hole(&mut self) -> Result<(), String> {
        let Some(e) = self.editor.as_mut() else { return Ok(()); };
        let id = e.id;
        let name = self.doc.item(id).ok_or("The sketch no longer exists.")?.name.clone();
        if self.doc.parent_of(id).is_some() {
            return Err(format!("{name} is already used by a feature. Finish its edit or start a new sketch."));
        }
        if self.doc.sketch_hole_points(id).is_empty() {
            return Err(format!("{name} has no point for a Hole. Place points with Point, then press Hole."));
        }
        if e.drawing.in_progress() {
            let message = e.drawing.finish_chain(&mut self.doc, id);
            if e.drawing.in_progress() {
                return Err(message.unwrap_or_else(|| "Finish drawing the sketch before making the Hole.".into()));
            }
        }
        self.finish_sketch();
        self.sketch_face_query = None;
        self.selection = vec![id];
        self.picks.clear();
        Ok(())
    }
    /// A solid feature cannot close an unfinished contour on the person's behalf.
    /// A path is a valid input for a rib, or the path side of a sweep.
    pub(super) fn finish_sketch_for_feature(&mut self, allow_path: bool, need_path: bool) -> Result<(), String> {
        let Some(e) = self.editor.as_mut() else { return Ok(()); };
        let id = e.id;
        let item = self.doc.item(id).ok_or("The sketch no longer exists.")?;
        let name = item.name.clone();
        if self.doc.parent_of(id).is_some() {
            return Err(format!("{name} is already used by a feature. Finish its edit or start a new sketch."));
        }
        if e.drawing.in_progress() {
            if !allow_path {
                return Err(format!("{name} has an unfinished outline. Close it before making the feature."));
            }
            let message = e.drawing.finish_chain(&mut self.doc, id);
            if e.drawing.in_progress() {
                return Err(message.unwrap_or_else(|| "Finish drawing the sketch before making the feature.".into()));
            }
        }
        let closed = sketch(&self.doc, id).is_some_and(Sketch::has_closed_profile);
        let path = allow_path && self.doc.sketch_paths(id).len() == 1;
        if need_path && !path {
            return Err(format!("{name} needs one connected open path for Rib. Draw or repair the path."));
        }
        if !closed && !path {
            return Err(format!("{name} has no closed outline. Close the outline before making the feature."));
        }
        if closed && !need_path {
            self.doc.sketch_buildable(id)?;
        }
        self.finish_sketch();
        self.sketch_face_query = None;
        self.selection = vec![id];
        Ok(())
    }
    pub fn sketch_look(&self, id: ItemId) -> Option<SketchLook> {
        sketch(&self.doc, id)?;
        if self.failures.contains_key(&id) && sketch(&self.doc,id)?.part_curves.is_empty() { return None; }
        if self.editor.as_ref().is_some_and(|e| e.id == id) {
            return Some(SketchLook::Active);
        }
        // While the feature built from it has failed or waits, its body is not drawn: show the
        // sketch, so the person sees what there is to fix.
        // A Cut or Union made by Extrude is the feature of the tool's sketch.
        let unbuilt = |feature| self.build_failure(feature).is_some()
            || self.history.row(feature).is_some_and(|row| row.waiting_for.is_some());
        let feature_unbuilt = |tool| unbuilt(tool) || self.doc.parent_of(tool)
            .is_some_and(|cut| self.doc.extrusion_settings(cut).is_some_and(|s| s.tool == tool) && unbuilt(cut));
        (self.doc.parent_of(id).is_none_or(feature_unbuilt) || self.selection.contains(&id))
            .then_some(SketchLook::Idle)
    }
    fn root_sketch(&self, id: ItemId) -> Option<&Sketch> {
        sketch(&self.doc, id).filter(|s| !s.outlines.is_empty() && self.doc.parent_of(id).is_none())
    }
    fn start_extrusion(&mut self, mode: CombineMode, draft: Result<solid_model::DraftExtrusion, String>) -> String {
        let feature = if mode == CombineMode::Cut { Feature::Cut } else { Feature::Extrude };
        self.start_feature_build(feature, draft)
    }

    /// Hand a drafted Cut or Union to the worker: an extrusion's, or a turn's (Revolve Cut,
    /// or a Revolve that joins its part).
    fn start_feature_build(&mut self, feature: Feature, draft: Result<solid_model::DraftExtrusion, String>) -> String {
        let mode = if matches!(feature, Feature::Cut | Feature::RevolveCut) { CombineMode::Cut } else { CombineMode::Union };
        let draft = match draft {
            Ok(draft) => draft,
            Err(reason) => return reason,
        };
        if let Err(reason) = ensure_build_worker(&mut self.extrusion_worker) { return reason; }
        let revision = self.doc.revision();
        let omitted = self.history.omitted_items();
        let draft = draft.with_history(omitted.clone());
        let pending = PendingExtrusion { revision, selection: self.selection.clone(),
            mode, feature, rollback: self.rollback, omitted };
        let status = format!("Building {}", pending.name());
        self.pending_extrusion = Some(pending);
        self.extrusion_worker.as_ref().unwrap().submit_task(move |_, stop| {
            let mut engine = if draft.needs_exact() { MeshEngine::new() } else { MeshEngine::for_command() };
            ExtrusionReply { revision, result: draft.build(&mut engine, stop) }
        });
        status
    }

    pub(super) fn finish_extrusion(&mut self, reply: ExtrusionReply) -> Option<String> {
        if self.pending_extrusion.as_ref()?.revision != reply.revision { return None; }
        let pending = self.pending_extrusion.take()?;
        if !pending.current(self) { return None; }
        let edit = match reply.result { Ok(edit) => edit, Err(error) => return Some(error.message) };
        let mesh = edit.mesh().clone();
        let (result, tool) = match self.doc.commit_extrusion(edit) {
            Ok(ids) => ids,
            Err(reason) => return Some(reason),
        };
        self.selection = vec![if pending.mode == CombineMode::Union && pending.feature == Feature::Extrude { tool } else { result }];
        if self.doc.parent_of(result).is_none() || self.rollback_body() == Some(result) {
            self.accept_body(result, Ok(mesh));
        } else {
            self.cache_measure(result, &mesh);
        }
        let mut note = if pending.feature.turns() { self.turn_note(result, tool) } else { self.extrusion_height_note(result, tool) };
        if let Some(notice) = self.change_notice(result) {
            note.push_str(&format!(". {notice}"));
        }
        Some(note)
    }

    /// What a Revolve Cut, or a Revolve that joined its part, made: the row, its angle and axis.
    fn turn_note(&self, result: ItemId, tool: ItemId) -> String {
        let result_name = &self.doc.item(result).unwrap().name;
        let Some(Kind::Revolve { sketch, angle, .. }) = self.doc.item(tool).map(|i| &i.kind) else { return format!("Created {result_name}") };
        let axis = self.doc.revolve_axis(tool).map(|axis| self.doc.revolve_axis_name(*sketch, axis)).unwrap_or_default();
        let made = if self.doc.item(result).is_some_and(|i| matches!(i.kind, Kind::Combine { mode: CombineMode::Cut, .. })) { "cuts" } else { "adds" };
        format!("{result_name} {made} {} degrees about {axis}. Change Angle or Axis on the right", show_number(*angle))
    }

    fn extrusion_height_note(&self, result: ItemId, tool: ItemId) -> String {
        let result_name = &self.doc.item(result).unwrap().name;
        let settings = self.doc.extrusion_settings(result).unwrap();
        if settings.mode == CombineMode::Cut {
            return format!("{result_name} is Blind at {} mm. Change End or Depth on the right",
                show_number(settings.height.abs()));
        }
        let name = &self.doc.item(tool).unwrap().name;
        format!("{result_name} made from {name}. Change Depth on the right")
    }

    #[cfg(test)]
    pub(super) fn build_cut_for_test(&mut self) -> String {
        self.build_extrusion_for_test(Feature::Cut)
    }

    #[cfg(test)]
    pub(super) fn build_extrusion_for_test(&mut self, feature: Feature) -> String {
        let status = self.make_feature(feature);
        if self.pending_extrusion.is_none() { return status; }
        let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        loop {
            if let Some(reply) = self.extrusion_worker.as_ref().unwrap().poll() { return self.finish_extrusion(reply).unwrap(); }
            assert!(std::time::Instant::now() < until);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    pub fn make_feature(&mut self, feature: Feature) -> String {
        self.make_feature_at_depth(feature, DEFAULT_EXTRUSION_DEPTH)
    }

    pub(super) fn make_feature_at_depth(&mut self, feature: Feature, depth: f64) -> String {
        let axis_pick = self.editor.as_ref().and_then(|e| {
            let axis = feature.turns().then(|| e.picked.last()).flatten()?;
            self.picked_revolve_axis(e.id, *axis).map(|axis| (e.id, axis))
        });
        if let Err(reason) = self.finish_sketch_for_feature(false, false) { return reason; }
        if feature.turns() {
            if let Some((id, axis)) = axis_pick {
                self.revolve_chosen = Some((self.doc.revision(), id, axis));
            }
            let profile = self.selection.iter().copied().find(|&id| self.root_sketch(id).is_some());
            if let Some(id) = profile.filter(|_| self.selection.len() == 1 || feature == Feature::RevolveCut && self.selection.len() == 2) {
                if self.revolve_axis_given(id).is_none() {
                    return self.ask_revolve_axis(id, feature);
                }
            }
            if feature == Feature::RevolveCut {
                return self.revolve_cut();
            }
            return match self.revolve_job() {
                Ok(job) => {
                    if let Err(reason) = ensure_build_worker(&mut self.revolve_worker) { return reason; }
                    self.pending_revolve = Some((job.revision, job.sketch));
                    self.revolve_worker.as_ref().unwrap().submit_task(move |engine, stop| job.build(engine, stop));
                    "Building revolve".into()
                }
                Err(reason) => reason,
            };
        }
        let mode = if feature == Feature::Cut { CombineMode::Cut } else { CombineMode::Union };
        if mode == CombineMode::Cut {
            if let [profile] = self.selection[..] {
                if self.root_sketch(profile).is_some() && self.doc.sketch_stock(profile).is_none()
                    && (self.doc.base_plane_sketch_frame(profile).is_some() || self.doc.has_projected_part_references(profile)
                        || !self.doc.sketch_has_support(profile))
                {
                    let draft = self.doc.draft_automatic_cut(profile, self.rollback_body()).and_then(|draft| draft.with_depth(depth));
                    return self.start_extrusion(mode, draft);
                }
            }
        }
        match self.doc.extrusion_inputs(mode, &self.selection, self.rollback_body()) {
            Err(reason) => return reason,
            Ok(Some((profile, stock))) => return self.start_extrusion(mode, self.doc.draft_extrusion(mode, stock, profile).and_then(|draft| draft.with_depth(depth))),
            Ok(None) => {}
        }
        let &[id] = self.selection.as_slice() else {
            return "Select an unused sketch with a closed outline".into();
        };
        let Some(result) = self.doc.extrude(id, depth) else {
            return "Select an unused sketch with a closed outline".into();
        };
        self.selection = vec![result];
        self.added.push(result);
        format!("Created {}", self.doc.item(result).unwrap().name)
    }

    /// Revolve Cut: the part Extrude Cut would cut for the same selection, the turn about the
    /// axis Revolve would take, the same checks on the worker (decision N-093).
    fn revolve_cut(&mut self) -> String {
        let named = |reason: String| reason.replace("an Extrude Cut", "a Revolve Cut").replace("Extrude Cut", "Revolve Cut");
        let Some(profile) = self.selection.iter().copied().find(|&id| self.root_sketch(id).is_some()) else {
            return "For Revolve Cut, select an unused sketch with a closed outline".into();
        };
        let Some(axis) = self.revolve_axis_given(profile) else {
            return "Revolve Cut needs an axis. Press Revolve Cut to choose one".into();
        };
        self.revolve_chosen = None;
        let draft = if self.selection.len() == 1 && self.doc.sketch_stock(profile).is_none()
            && (self.doc.base_plane_sketch_frame(profile).is_some() || !self.doc.sketch_has_support(profile))
        {
            self.doc.draft_automatic_cut(profile, self.rollback_body())
        } else {
            match self.doc.extrusion_inputs(CombineMode::Cut, &self.selection, self.rollback_body()) {
                Ok(Some((profile, stock))) => self.doc.draft_extrusion(CombineMode::Cut, stock, profile),
                Ok(None) => Err("For Extrude Cut, select an unused sketch with a closed outline and a part of its own".into()),
                Err(reason) => Err(reason),
            }
        };
        let draft = draft.and_then(|draft| draft.with_turn(axis, 360.)).map_err(|reason| outline_error(named(reason)));
        self.start_feature_build(Feature::RevolveCut, draft)
    }

    // Validate the turn on a worker before recording any undo step. A reply belongs
    // only to that revision, selected sketch and editing mode.
    pub(super) fn revolve_job(&self) -> Result<RevolveJob, String> {
        let need = "To revolve, select an unused sketch with a closed outline".to_string();
        let &[id] = self.selection.as_slice() else {
            return Err(need);
        };
        let s = self.root_sketch(id).ok_or(need)?;
        self.doc.check_feature_inputs(&[id])?;
        let profile = self.doc.profile_of(id).unwrap();
        let axis = self.revolve_axis_given(id).ok_or_else(|| "Revolve needs an axis. Press Revolve to choose one".to_string())?;
        let turn = match axis {
            RevolveAxis::Vertical => Solid::Revolve { profile, plane: s.plane, angle: 360. },
            axis => Solid::RevolveAbout { profile, plane: s.plane, angle: 360., axis: self.doc.revolve_axis_line(id, axis)? },
        };
        let solid = self.doc.placed_sketch_feature(id, turn).ok_or("The sketch has lost its support face.")?;
        Ok(RevolveJob { revision: self.doc.revision(), sketch: id, axis, recipe: solid })
    }
    pub(super) fn finish_revolve(&mut self, reply: RevolveReply) -> Option<String> {
        let id = reply.sketch;
        if self.doc.revision() != reply.revision || self.selection != [id] || self.editor.is_some() {
            return None;
        }
        self.pending_revolve = None;
        self.root_sketch(id)?;
        let axis = reply.axis;
        let chosen = self.revolve_chosen.take().is_some();
        let name = self.doc.revolve_axis_name(id, axis);
        if let Err(e) = reply.result {
            return Some(if chosen { format!("{} (axis: {name})", e.message) } else { e.message });
        }
        let result = match self.doc.revolve_from_sketch(id, axis, 360.) {
            Ok(result) => result,
            Err(reason) => return Some(outline_error(reason)),
        };
        self.selection = vec![result];
        self.added.push(result);
        let created = format!("Created {}", self.doc.item(result)?.name);
        Some(if chosen { format!("{created} about {name}") } else { created })
    }
}
/// Why an outline of a revolved sketch cannot go where it was put: the same words as the engine's
/// refusal of a new revolve, without the "u" of the sketch's coordinates.
pub const REVOLVE_SIDE: &str = "The outline must lie on one side of the axis it turns about (the sketch's vertical axis)";

/// What Extrude will do with a sketch on a part's face or plane, as Separate body says.
pub fn separate_body_note(separate: bool) -> &'static str {
    if separate {
        "Extrude makes a separate body. Untick Separate body to add to the support body"
    } else {
        "Extrude adds to the support body. Choose Separate body for a new part"
    }
}

pub fn outline_error(reason: String) -> String {
    if reason == "A revolved outline must stay on one side of its axis." {
        REVOLVE_SIDE.into()
    } else {
        reason
    }
}

pub fn edit_outline(doc: &mut Document, id: ItemId, key: OutlineId, index: usize, text: &str) -> String {
    let Some(old) = doc.sketch_outline(id, key) else {
        return "Outline no longer exists".into();
    };
    let mut outline = old.clone();
    if matches!(outline, Outline::Path { .. }) {
        outline = match sketch_tools::parse_path(text) {
            Ok(path) => path,
            Err(reason) => return reason,
        };
    } else {
        let v = match read_value(text, Quantity::Length) {
            Ok(value) => value,
            Err(error) => return error.explain(text, || format!("'{text}' is not a number")),
        };
        match (&mut outline, index) {
            (Outline::Rect { center, .. } | Outline::Circle { center, .. }, 0 | 1) => center[index] = v,
            (Outline::Rect { size, .. }, 2 | 3) => size[index - 2] = v,
            (Outline::Circle { radius, .. }, 2) => *radius = v / 2.,
            _ => return "Unknown outline field".into(),
        }
        if let Err(error) = outline.validate() {
            return error.message;
        }
    }
    if outline == old {
        return "Outline unchanged".into();
    }
    match doc.try_sketch_set(id, key, outline) {
        Ok(true) => "Updated outline".into(),
        Ok(false) => "The constraints kept the outline at its current values".into(),
        Err(reason) => outline_error(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::Engine;
    fn circle(s: &mut State, x: f64) -> ItemId {
        let id = s.doc.add_sketch(Plane::Xy);
        s.doc
            .sketch_add(
                id,
                Outline::Circle {
                    center: [x, 10.],
                    radius: 4.,
                },
            )
            .unwrap();
        s.selection = vec![id];
        id
    }
    #[test]
    fn a_cut_on_a_low_ledge_goes_into_the_material_under_its_outline() {
        let mut s = State::default();
        let floor = s.doc.add(ShapeKind::Box);
        s.doc.set_shape(floor, Shape::Box { width: 40., height: 4., depth: 20. });
        s.doc.set_position(floor, [0., 2., 0.]);
        let post = s.doc.add(ShapeKind::Box);
        s.doc.set_shape(post, Shape::Box { width: 8., height: 20., depth: 10. });
        s.doc.set_position(post, [14., 12., 0.]);
        let stepped = s.doc.combine(CombineMode::Union, &[floor, post]).unwrap();
        let mut engine = solid_engine::MeshEngine::new();
        s.accept_body(stepped, engine.build(&s.doc.solid_of(stepped).unwrap()));
        let profile = s.doc.add_sketch(Plane::Xz);
        s.doc.sketch_add(profile, Outline::Circle { center: [-10., 0.], radius: 2. }).unwrap();
        s.doc.set_position(profile, [0., 4., 0.]);
        s.selection = vec![profile, stepped];
        let before = s.bodies[&stepped].mesh.volume;
        s.build_cut_for_test();
        let tool = s.doc.inputs_of(s.selection[0])[1];
        assert!(matches!(tool.kind, Kind::Extrude { height: -10., .. }));
        let after = engine.build(&s.doc.solid_of(s.selection[0]).unwrap()).unwrap().volume;
        assert!((before - after - 16. * std::f64::consts::PI).abs() < 0.2);
    }

    #[test]
    fn extrude_cut_finds_the_material_under_a_mirrored_pattern_instance() {
        use solid_model::{Axis, PatternKind, Plane3};
        let mut s = State::default();
        let slab = s.doc.add(ShapeKind::Box);
        s.doc.set_shape(slab, Shape::Box { width: 10., height: 4., depth: 10. });
        s.doc.set_position(slab, [20., 2., 0.]);
        let stack = s.doc.pattern(slab, PatternKind::Linear { axis: Axis::Y, spacing: 20., count: 4 }).unwrap();
        let reflected = s.doc.mirror(stack, Plane3::Yz, 0., false).unwrap();
        let mut engine = solid_engine::MeshEngine::new();
        s.accept_body(reflected, engine.build(&s.doc.solid_of(reflected).unwrap()));

        // The second slab ends at y=24. The center of the whole stack is above it.
        let profile = s.doc.add_sketch(Plane::Xz);
        s.doc.sketch_add(profile, Outline::Circle { center: [-20., 0.], radius: 2. }).unwrap();
        s.doc.set_position(profile, [0., 24., 0.]);
        s.selection = vec![profile, reflected];
        let before = s.bodies[&reflected].mesh.volume;
        s.build_cut_for_test();
        let tool = s.doc.inputs_of(s.selection[0])[1];
        assert!(matches!(tool.kind, Kind::Extrude { height: -10., .. }));
        let after = engine.build(&s.doc.solid_of(s.selection[0]).unwrap()).unwrap().volume;
        assert!((before - after - 16. * std::f64::consts::PI).abs() < 0.2);
    }

    #[test]
    fn outline_fields_edit_the_picked_id_preserve_other_outlines_and_reject_bad_values() {
        let mut s = State::default();
        let id = circle(&mut s, 10.);
        let key = sketch(&s.doc, id).unwrap().outlines[0].0;
        let circle = s.doc.sketch_outline(id, key).unwrap();
        for (i, v) in [(0, "1.25"), (1, "-9"), (2, "7")] {
            edit_outline(&mut s.doc, id, key, i, v);
        }
        assert_eq!(
            s.doc.profile_of(id).unwrap().outlines,
            [Outline::Circle {
                center: [1.25, -9.],
                radius: 3.5
            }]
        );
        let rev = s.doc.revision();
        for bad in ["0", "nan", "-3"] {
            edit_outline(&mut s.doc, id, key, 2, bad);
        }
        assert_eq!(s.doc.revision(), rev);
        let path = sketch_tools::parse_path("0,0; 10,0; 10,8").unwrap();
        let path_id = s.doc.sketch_add(id, path.clone()).unwrap();
        let rev = s.doc.revision();
        edit_outline(&mut s.doc, id, path_id, 0, "invalid");
        assert_eq!(s.doc.revision(), rev);
        edit_outline(&mut s.doc, id, path_id, 0, "0,0; 20,0; 10,8");
        assert_ne!(s.doc.profile_of(id).unwrap().outlines[1], path);
        assert_ne!(s.doc.profile_of(id).unwrap().outlines[0], circle);
        assert!(s.doc.undo());
        assert_eq!(s.doc.profile_of(id).unwrap().outlines[1], path);
    }

    #[test]
    fn starting_a_base_plane_sketch_selects_it_and_finishing_an_empty_root_removes_it() {
        for plane in [Plane::Xy, Plane::Xz, Plane::Yz] {
            let mut s = State::default();
            s.new_sketch(plane);
            let id = s.editor.as_ref().unwrap().id;
            assert_eq!(s.selection, [id]);
            assert_eq!(sketch(&s.doc, id).unwrap().plane, plane);
            assert!(s.finish_sketch().contains("empty"));
            assert!(s.selection.is_empty() && s.editor.is_none() && s.doc.items().is_empty());
            assert!(s.doc.undo() && s.doc.item(id).is_some());
            assert!(s.doc.undo() && s.doc.item(id).is_none());
        }
    }
    #[test]
    fn editing_keeps_history_save_tree_and_views_available_and_guards_model_commands() {
        let mut s = State::default();
        let id = circle(&mut s, 10.);
        s.edit_sketch();
        for cmd in [
            Command::Add(ShapeKind::Box),
            Command::Combine(CombineMode::Cut),
            Command::Sketch(SketchCommand::New(Plane::Xz)),
            Command::Tool(Tool::Move),
            Command::Tool(Tool::Rotate),
            Command::Discard(Discard::New),
            Command::Discard(Discard::Open),
        ] {
            assert!(s.blocks_in_sketch(cmd), "{cmd:?}");
        }
        for cmd in [
            Command::Save,
            Command::Undo,
            Command::Redo,
            Command::Pick(Some(id), true),
            Command::Fit,
            Command::View(StandardView::Front),
            Command::Sketch(SketchCommand::Feature(Feature::Extrude)),
            Command::Sketch(SketchCommand::Feature(Feature::Revolve)),
        ] {
            assert!(!s.blocks_in_sketch(cmd));
        }
        assert_eq!(
            s.finish_sketch(),
            "Sketch 1: 1 closed outline. Extrude makes a body from it"
        );
        assert_eq!(s.selection, [id]);
    }
    #[test]
    fn only_root_selected_or_edited_sketches_are_shown_and_only_the_editor_is_active() {
        let mut s = State::default();
        let a = circle(&mut s, 5.);
        let f = s.doc.extrude(a, 10.).unwrap();
        let b = circle(&mut s, 10.);
        assert_eq!(s.sketch_look(a), None);
        assert_eq!(s.sketch_look(b), Some(SketchLook::Idle));
        s.selection = vec![f];
        assert_eq!(s.sketch_look(a), None, "the selected extrusion hides its absorbed profile");
        s.headings.insert(f);
        assert_eq!(s.sketch_look(a), None, "the part heading also hides its absorbed profile");
        s.headings.clear();
        s.selection = vec![a, b];
        assert_eq!(s.sketch_look(a), Some(SketchLook::Idle));
        assert_eq!(s.sketch_look(b), Some(SketchLook::Idle));
        s.selection = vec![a];
        s.edit_sketch();
        assert_eq!(s.sketch_look(a), Some(SketchLook::Active));
        assert_eq!(s.sketch_look(b), Some(SketchLook::Idle));
    }
    // Review E, S4: while the feature built from a sketch has failed or waits, its body is
    // not drawn; the sketch is, so the person sees what there is to fix. It is hidden again
    // when the feature builds.
    #[test]
    fn a_sketch_is_shown_while_its_feature_has_failed_or_waits_and_hidden_once_it_builds() {
        use solid_engine::{BuildError, FaceGrid};
        let mut s = State::default();
        let profile = circle(&mut s, 0.);
        s.selection.clear();
        let f = s.doc.extrude(profile, 10.).unwrap();
        assert_eq!(s.sketch_look(profile), None);
        s.failures.insert(f, BuildError::new("injected failure"));
        assert_eq!(s.sketch_look(profile), Some(SketchLook::Idle));
        s.failures.clear();
        assert_eq!(s.sketch_look(profile), None);
        // A boss on a block waits while the block has failed; its sketch is shown too.
        let block = s.doc.add(ShapeKind::Box);
        let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(block).unwrap()).unwrap();
        let face = mesh.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
        let grid = FaceGrid { origin: [0., 10., 0.], u: [1., 0., 0.], normal: [0., 1., 0.] };
        let sketch = s.doc.add_sketch(Plane::Xz);
        s.doc.attach_sketch(sketch, block, mesh.face_name(face).unwrap().clone(),
            grid, Plane::Xz, (grid.origin, [0.; 3])).unwrap();
        s.doc.try_sketch_add(sketch, Outline::Rect { center: [0., 0.], size: [4., 4.] }).unwrap();
        let (boss, _) = s.doc.extrude_on_body(CombineMode::Union, block, sketch, 5.).unwrap();
        s.selection.clear();
        assert_eq!(s.sketch_look(sketch), None);
        s.failures.insert(block, BuildError::new("injected failure"));
        assert_eq!(s.sketch_look(sketch), None, "the boss has not been told yet");
        s.failures.insert(boss, BuildError::new("waiting"));
        assert!(s.build_failure(boss).unwrap().message.contains("injected failure"), "the boss waits for the block");
        assert_eq!(s.sketch_look(sketch), Some(SketchLook::Idle));
        s.failures.clear();
        assert_eq!(s.sketch_look(sketch), None);
        // The profile of the failed feature's input is not shown: only the feature's own sketch.
        s.failures.insert(boss, BuildError::new("injected failure"));
        assert_eq!(s.sketch_look(profile), None);
    }
    #[test]
    fn undoing_and_redoing_the_feature_restores_and_hides_the_unselected_sketch() {
        let mut s = State::default();
        let profile = circle(&mut s, 5.);
        s.selection.clear();
        s.doc.extrude(profile, 10.).unwrap();
        assert_eq!(s.sketch_look(profile), None);
        assert!(s.doc.undo());
        assert_eq!(s.sketch_look(profile), Some(SketchLook::Idle));
        assert!(s.doc.redo());
        assert_eq!(s.sketch_look(profile), None);
    }
    #[test]
    fn a_nested_sketch_plane_carries_the_rotation_and_translation_of_each_ancestor() {
        let mut s = State::default();
        let a = circle(&mut s, 5.);
        let f = s.doc.extrude(a, 10.).unwrap();
        let b = s.doc.add(ShapeKind::Box);
        let cut = s.doc.combine(CombineMode::Cut, &[b, f]).unwrap();
        s.doc.set_position(a, [2., 0., 0.]);
        s.doc.set_rotation(a, [90., 0., 0.]);
        s.doc.set_position(f, [0., 3., 0.]);
        s.doc.set_rotation(f, [0., 0., 90.]);
        s.doc.set_position(cut, [7., 0., 0.]);
        let plane = sketch_plane(s.doc.world_matrix(a), Plane::Xy);
        for (got, want) in [
            (plane.origin, [7., 5., 0.]),
            (plane.u, [0., 1., 0.]),
            (plane.v, [0., 0., 1.]),
        ] {
            for i in 0..3 {
                assert!((got[i] - want[i]).abs() < 1e-9);
            }
        }
    }
    #[test]
    fn extrude_cut_accepts_either_selection_order_as_one_undo_step() {
        for reversed in [true, false] {
            let mut s = State::default();
            let body = s.doc.add(ShapeKind::Box);
            let a = circle(&mut s, 5.);
            s.selection = if reversed { vec![a, body] } else { vec![body, a] };
            let before = s.doc.items().to_vec();
            assert_eq!(s.build_cut_for_test(), "Cut 1 is Blind at 10 mm. Change End or Depth on the right");
            let cut = s.selection[0];
            let inputs = s.doc.inputs_of(cut);
            assert_eq!(inputs[0].id, body);
            assert_eq!(
                inputs[1].kind,
                Kind::Extrude {
                    sketch: a,
                    height: 10.,
                    both: false,
                    draft: 0.
                }
            );
            assert!(s.doc.undo());
            assert_eq!(s.doc.items(), before);
            assert!(s.doc.redo());
            assert!(s.doc.item(cut).is_some());
        }
    }

    #[test]
    fn a_reference_plane_cut_finds_one_part_and_names_two_candidates() {
        use solid_model::{PlaneSupport, ReferencePlane};
        for other_x in [None, Some(45.), Some(0.)] {
            let mut s = State::default();
            let stock = s.doc.add(ShapeKind::Box);
            let shape = Shape::Box { width: 25., height: 10., depth: 25. };
            s.doc.set_shape(stock, shape.clone());
            s.doc.set_position(stock, [0., 5., 0.]);
            let other = other_x.map(|x| {
                let id = s.doc.add(ShapeKind::Box);
                s.doc.set_shape(id, shape.clone());
                s.doc.set_position(id, [x, 5., 0.]);
                id
            });
            let plane = s.doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset: 11. }, vec![]).unwrap();
            let sketch = s.doc.add_sketch_on_plane(plane).unwrap();
            s.doc.sketch_add(sketch, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
            s.selection = vec![sketch];
            let before = s.doc.items().to_vec();
            let status = s.build_cut_for_test();
            if other_x == Some(0.) {
                assert!(status.contains("Part 1") && status.contains("Part 2") && status.contains("Shift-select"), "{status}");
                assert_eq!(s.doc.items(), &before);
                assert_eq!(s.selection, [sketch]);
                s.selection.push(other.unwrap());
                let status = s.build_cut_for_test();
                assert!(status.starts_with("Cut 1 is Blind"), "{status}");
                assert_eq!(s.doc.inputs_of(s.selection[0])[0].id, other.unwrap());
            } else {
                assert!(status.starts_with("Cut 1 is Blind"), "{status}");
                assert_eq!(s.doc.inputs_of(s.selection[0])[0].id, stock);
            }
            assert!(s.doc.undo());
            assert_eq!(s.doc.items(), &before);
        }
    }

    #[test]
    fn an_automatic_cut_with_no_part_in_reach_keeps_the_unused_sketch_selected() {
        let mut s = State::default();
        let sketch = circle(&mut s, 500.);
        assert_eq!(s.make_feature(Feature::Cut), "Add a part before making an Extrude Cut.");
        s.doc.add(ShapeKind::Box);
        for expected in ["The cut removes no material", "The cut does not reach any part"] {
            let before = s.doc.revision();
            let status = s.build_cut_for_test();
            assert!(status.starts_with(expected), "{status}");
            assert_eq!(s.doc.revision(), before);
            assert_eq!(s.selection, [sketch]);
            s.doc.add(ShapeKind::Box);
        }
    }
    #[test]
    fn feature_commands_refuse_missing_empty_body_and_nested_sketch_selections_without_edits() {
        let mut s = State::default();
        let empty = s.doc.add_sketch(Plane::Xz);
        let a = circle(&mut s, 5.);
        let f = s.doc.extrude(a, 10.).unwrap();
        for sel in [vec![], vec![empty], vec![f], vec![a], vec![a, f], vec![empty, f]] {
            s.selection = sel;
            let rev = s.doc.revision();
            for feature in [Feature::Extrude, Feature::Cut] {
                assert!(s.make_feature(feature).contains("sketch"));
            }
            assert!(s.revolve_job().is_err());
            assert_eq!(s.doc.revision(), rev);
        }
    }
    #[test]
    fn moving_a_revolved_outline_across_its_axis_is_refused_in_plain_words() {
        let mut doc = Document::new();
        let sketch_id = doc.add_sketch(Plane::Yz);
        let rect = Outline::Rect { center: [10., 5.], size: [10., 10.] };
        let key = doc.sketch_add(sketch_id, rect).unwrap();
        doc.revolve(sketch_id, 360.).unwrap();
        // Centre u 0 puts the rectangle across the axis (seen on the window).
        let message = edit_outline(&mut doc, sketch_id, key, 0, "0");
        assert_eq!(message, REVOLVE_SIDE);
        assert!(!message.contains("u side"), "{message}");
    }

    #[test]
    fn revolve_commits_only_a_successful_engine_turn_of_the_current_sketch() {
        let mut s = State::default();
        let mut engine = MeshEngine::new();
        for x in [0., 10.] {
            let a = circle(&mut s, x);
            let rev = s.doc.revision();
            // No centreline: the person chose the sketch's vertical axis (N-088).
            s.revolve_chosen = Some((rev, a, RevolveAxis::Vertical));
            let job = s.revolve_job().unwrap();
            let result = engine.build(&job.recipe);
            let reason = result.as_ref().err().map(ToString::to_string);
            let msg = s
                .finish_revolve(job.finish(result))
                .unwrap();
            if let Some(reason) = reason {
                assert!(msg.contains(&reason));
                assert_eq!(rev, s.doc.revision());
            } else {
                assert_eq!(
                    s.doc.item(s.selection[0]).unwrap().kind,
                    Kind::Revolve { sketch: a, angle: 360., axis: None }
                );
            }
        }
    }
    #[test]
    fn editing_the_original_l_rebuilds_the_same_cut_with_a_larger_volume() {
        let mut s = State::default();
        s.new_sketch(Plane::Xy);
        let a = s.selection[0];
        let path = sketch_tools::parse_path("0,0; 60,0; 60,20; 20,20; 20,40; 0,40").unwrap();
        let outline = s.doc.sketch_add(a, path).unwrap();
        s.finish_sketch();
        s.make_feature(Feature::Extrude);
        let base = s.selection[0];
        assert_eq!(s.doc.volume_of(base), Some(16000.));
        let hole = circle(&mut s, 10.);
        s.selection = vec![base, hole];
        s.build_cut_for_test();
        let cut = s.selection[0];
        let mut engine = MeshEngine::new();
        let mut build = |s: &mut State| {
            let job = s.next_job().unwrap();
            assert_eq!(job.bodies.len(), 1);
            assert_eq!(job.bodies[0].0, cut);
            engine.build(&job.bodies[0].1).unwrap().volume
        };
        let before = build(&mut s);
        assert!((before - 15498.).abs() < 1.);
        s.selection = vec![a];
        s.edit_sketch();
        assert!(s.editor.is_some());
        let wider = sketch_tools::parse_path("0,0; 80,0; 80,20; 20,20; 20,40; 0,40").unwrap();
        assert!(s.doc.sketch_set(a, outline, wider));
        assert!((build(&mut s) - before - 4000.).abs() < 1.);
    }
}

#[cfg(test)]
mod drawn_axis_tests {
    use super::*;
    use solid_engine::Engine;
    use solid_model::{LooseCurve, SketchPoint::At};

    #[test]
    fn revolve_uses_the_first_loose_line_and_the_axis_field_reads_and_writes_display_names() {
        for n in 0..=2 {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            let s = &mut app.s;
            let id = s.doc.add_sketch(Plane::Xy);
            s.doc.sketch_add(id, Outline::Rect { center: [15., 5.], size: [10., 10.] }).unwrap();
            // Curve IDs and per-kind names differ after this construction circle.
            s.doc.sketch_add_curve(id, LooseCurve::Circle { center: At([30., 15.]), radius: 2. }).unwrap();
            let mut axes = vec![];
            for x in [2., 4.].into_iter().take(n) {
                axes.push(s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([x, 0.]), b: At([x, 1.]) }).unwrap());
            }
            s.selection = vec![id];
            // With none or two centrelines the person chose the axis when Revolve asked (N-088).
            if n != 1 {
                s.revolve_chosen = Some((s.doc.revision(), id, axes.first().map_or(RevolveAxis::Vertical, |&l| RevolveAxis::Line(l))));
            }
            let job = s.revolve_job().unwrap();
            let built = MeshEngine::new().build(&job.recipe).unwrap();
            let r = if n == 0 { 0. } else { 2. };
            let volume = std::f64::consts::PI * ((20_f64-r).powi(2) - (10_f64-r).powi(2)) * 10.;
            assert!((built.volume / volume - 1.).abs() < 0.002);
            let msg = s.finish_revolve(job.finish(Ok(built))).unwrap();
            if n > 1 { assert!(msg.contains("Line 5"), "{msg}"); }
            let f = s.selection[0];
            assert_eq!(s.doc.item(f).unwrap().kind, Kind::Revolve { sketch: id, angle: 360., axis: axes.first().copied() });
            app.document_changed(&mut cx);
            assert_eq!(app.ui.label(&cx, ids!(param1_label)).text(), "Axis");
            let field = |app: &App, cx: &mut Cx| app.ui.text_input(cx, ids!(param1)).text();
            assert_eq!(field(&app, &mut cx), if n == 0 { "Vertical axis" } else { "Line 5" });
            for invalid in ["Line 1", "Circle 1", "Line 42", "3"] {
                let rev = app.s.doc.revision();
                assert!(apply_field(&mut app.s.doc, f, Field::Size(1), invalid).contains("loose line"));
                assert_eq!(rev, app.s.doc.revision());
            }
            if n == 2 {
                for name in ["Line 6", "Vertical axis", "Horizontal axis", "Line 5"] {
                    assert_eq!(apply_field(&mut app.s.doc, f, Field::Size(1), name), format!("Axis {name}"));
                    app.document_changed(&mut cx);
                    assert_eq!(field(&app, &mut cx), name);
                }
            }
        }
    }

    #[test]
    fn an_axis_crossing_refuses_creation_and_edit_without_an_undo_step() {
        let mut s = State::default();
        let id = s.doc.add_sketch(Plane::Xy);
        s.doc.sketch_add(id, Outline::Rect { center: [10., 0.], size: [5., 5.] }).unwrap();
        s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([10., 0.]), b: At([10., 1.]) }).unwrap();
        s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([1., 0.]), b: At([1., 1.]) }).unwrap();
        s.selection = vec![id];
        // Two centrelines: the person chose Line 5, which the outline crosses (N-088).
        s.revolve_chosen = Some((s.doc.revision(), id, RevolveAxis::Line(s.doc.revolve_centrelines(id)[0])));
        let job = s.revolve_job().unwrap();
        let rev = s.doc.revision();
        let result = MeshEngine::new().build(&job.recipe);
        let msg = s.finish_revolve(job.finish(result)).unwrap();
        assert!(msg.contains("one side") && msg.contains("Line 5"), "{msg}");
        assert_eq!(s.doc.revision(), rev);
        assert_eq!(s.selection, [id]);
        let f = s.doc.revolve(id, 360.).unwrap();
        let before = s.doc.to_json();
        let msg = apply_field(&mut s.doc, f, Field::Size(1), "Line 5");
        assert!(msg.contains("one side"), "{msg}");
        assert_eq!(s.doc.to_json(), before);
    }
}

#[cfg(test)]
#[test]
fn revolve_feature_entry_validates_before_changing_the_sketch() {
    let mut s = State::default();
    let id = s.doc.add_sketch(Plane::Xy);
    s.doc.try_sketch_add(id, Outline::Circle { center: [10., 0.], radius: 2. }).unwrap();
    s.selection = vec![id];
    let revision = s.doc.revision();
    // No centreline: Revolve asks for its axis (N-088) and changes nothing.
    assert!(s.make_feature(Feature::Revolve).starts_with("Revolve needs an axis"));
    assert_eq!(s.doc.revision(), revision);
    assert_eq!(s.choose_revolve_axis(RevolveAxis::Vertical), "Building revolve");
    assert_eq!(s.doc.revision(), revision);
}

#[cfg(test)]
#[test]
fn a_stocked_extrude_reports_a_boss_that_adds_nothing_or_does_not_touch() {
    for (z, warning, volume) in [
        (0., "The tool adds no material", 80000.),
        (200., "The bodies do not touch", 80160.),
    ] {
        let mut s = State::default();
        let body = s.doc.add(ShapeKind::Box);
        s.doc.set_shape(body, solid_model::Shape::Box { width: 40., height: 20., depth: 100. });
        s.doc.set_position(body, [0.; 3]);
        let sketch = s.doc.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
        s.doc.try_sketch_add(sketch, Outline::Rect { center: [0.; 2], size: [4.; 2] }).unwrap();
        s.selection = vec![sketch, body];
        let message = s.build_extrusion_for_test(Feature::Extrude);
        let result = s.doc.parent_of(s.selection[0]).unwrap();
        assert_eq!(s.bodies[&result].mesh.volume, volume);
        assert!(message.contains(warning), "{message}");
    }
}

#[cfg(test)]
#[test]
fn a_cut_out_in_air_leaves_selection_history_and_geometry_untouched() {
    let mut s = State::default();
    let body = s.doc.add(ShapeKind::Box);
    let sketch = s.doc.add_sketch(Plane::Xy);
    s.doc.sketch_add(sketch, Outline::Circle { center: [120.,0.], radius: 2. }).unwrap();
    s.selection = vec![sketch,body];
    let revision = s.doc.revision();
    let message = s.build_cut_for_test();
    assert_eq!(s.doc.revision(), revision, "{message}");
    assert_eq!(s.selection, [sketch,body]);
    assert!(message.contains("The cut removes no material"), "{message}");
}

#[cfg(test)]
#[test]
fn the_notched_cut_over_a_stepped_plate_removes_the_same_material_after_reopening() {
    use solid_engine::Engine;
    let mut state = State::default();
    let slab = state.doc.add(ShapeKind::Box);
    state.doc.set_shape(slab, Shape::Box { width: 20., height: 20., depth: 4. });
    state.doc.set_position(slab, [0., 0., 2.]);
    let post = state.doc.add(ShapeKind::Box);
    state.doc.set_shape(post, Shape::Box { width: 10., height: 20., depth: 30. });
    state.doc.set_position(post, [12., 0., -11.]);
    let base = state.doc.combine(CombineMode::Union, &[slab, post]).unwrap();
    let sketch = state.doc.add_sketch(Plane::Xy);
    state.doc.sketch_add(sketch, Outline::Rect { center: [0.; 2], size: [10.; 2] }).unwrap();
    state.doc.sketch_add(sketch, Outline::Circle { center: [5., 0.], radius: 2. }).unwrap();
    state.selection = vec![sketch, base];
    let original = state.doc.to_json();
    let status = state.build_cut_for_test();
    assert!(status.starts_with("Cut 1 is Blind at 10 mm."), "{status}");
    let cut = state.selection[0];
    assert!(matches!(state.doc.inputs_of(cut)[1].kind, Kind::Extrude { height: 10., .. }));
    let reopened = Document::from_json(&state.doc.to_json()).unwrap();
    let mesh = MeshEngine::new().build(&reopened.solid_of(cut).unwrap()).unwrap();
    let expected = 7360. - 4. * (100. - 2. * std::f64::consts::PI);
    assert!(mesh.exact && (mesh.volume - expected).abs() < 1e-5);
    assert!(state.doc.undo());
    // IDs are never recycled by undo, but the entire previous feature tree is restored.
    assert_eq!(state.doc.items(), Document::from_json(&original).unwrap().items());
}

#[cfg(test)]
#[test]
fn a_one_millimetre_pocket_removes_ten_cubic_millimetres_from_four_metres_of_stock() {
    use solid_engine::Engine;
    let mut s=State::default();
    let stock=s.doc.add(ShapeKind::Box);
    s.doc.set_shape(stock,Shape::Box{width:4000.,height:4000.,depth:4000.});
    s.doc.set_position(stock,[0.;3]);
    let sketch=s.doc.add_sketch(Plane::Xz);
    s.doc.sketch_add(sketch,Outline::Rect{center:[0.;2],size:[1.;2]}).unwrap();
    s.doc.set_position(sketch,[0.,2000.,0.]);
    s.selection=vec![stock,sketch];
    let status=s.build_cut_for_test();
    assert_eq!(s.selection.len(),1,"{status}");
    let mesh=MeshEngine::new().build(&s.doc.solid_of(s.selection[0]).unwrap()).unwrap();
    assert!((4000_f64.powi(3)-mesh.volume-10.).abs()<0.001);
}

#[cfg(test)]
#[test]
fn a_cut_tool_reads_as_positive_depth_and_preserves_either_drilling_direction() {
    use crate::*;
    for sign in [-1., 1.] {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let base = app.s.doc.add(ShapeKind::Box);
        let sk = app.s.doc.add_sketch(solid_engine::Plane::Xy);
        app.s.doc.sketch_add(sk, solid_engine::Outline::Rect { center: [0.;2], size: [3.;2] }).unwrap();
        let tool = app.s.doc.extrude(sk, sign*10.).unwrap();
        app.s.doc.combine(CombineMode::Cut, &[base,tool]).unwrap();
        app.s.selection = vec![tool];
        app.refresh_panels(&mut cx);
        assert_eq!(app.ui.label(&cx, ids!(param0_label)).text(), "Depth");
        assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "10");
        assert_eq!(apply_field(&mut app.s.doc, tool, Field::Size(0), "3"), "Depth 3 mm");
        let reason = apply_field(&mut app.s.doc, tool, Field::Size(0), "-3");
        assert_eq!(reason, "Depth must be positive. Use Reverse Direction to change sides.");
        assert!(matches!(app.s.doc.item(tool).unwrap().kind, Kind::Extrude { height, .. } if height == sign*3.));
        assert_eq!(apply_field(&mut app.s.doc, tool, Field::Size(0), "0"), "Depth must be positive");
    }
}

#[cfg(test)]
#[path = "features/revolve_cut_tests.rs"]
mod revolve_cut_tests;
