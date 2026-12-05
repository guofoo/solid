//! What the window knows about the document and the work in flight: `State` and its small types.

use super::*;
use solid_engine::rotation;

/// A built body: the engine's mesh, and the same triangles in the view's form.
pub(crate) struct BuiltBody {
    /// A preview can stay visible during a rebuild. Picking and export require the current mesh.
    pub(crate) current: bool,
    pub(crate) mesh: Arc<Mesh>,
    pub(crate) view: Arc<MeshData>,
}

/// An item's placement when a handle drag began.
pub(crate) struct DragStart {
    pub(crate) id: ItemId,
    pub(crate) position: [f64; 3],
    pub(crate) rotation: [f64; 3],
}

/// A file dialog that is open, and what its answer is for.
pub(crate) enum Asked {
    Open(u64),
    Import(u64),
    OpenSelected(PathBuf),
    Save,
    Export(u64, export::EncodedExport),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Discard { New, Open, Import, Reload, Close, Quit, Recent(usize), Recover, Backup }

/// A quit asked for while a file is being written (N-078).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Closing {
    #[default]
    No,
    /// Close when the write is confirmed.
    AfterSave(Discard),
    /// The person asked again while the recovery copy asked for at the first request was
    /// still being written: end when it is written; say so and stay if it fails.
    AfterCopy(Discard),
    /// The person asked again: end now, without waiting for the file.
    Now,
}

/// User intent at the boundary shared by raw input, semantic actions and commands.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Interaction { Request(Discard), Canvas, FaceButton, Command, Escape, Key }

impl From<Command> for Interaction {
    fn from(command: Command) -> Self {
        if let Command::Discard(kind) = command { Self::Request(kind) } else { Self::Command }
    }
}

pub(crate) fn may_discard(pending: &mut Option<Discard>, command: Option<Discard>, modified: bool) -> bool {
    let previous = pending.take();
    if command.is_none() || previous == command || !modified {
        return true;
    }
    *pending = command;
    false
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Command {
    Discard(Discard),
    Save,
    SaveAs,
    ExportStl,
    ExportStep,
    Undo,
    Redo,
    Add(ShapeKind),
    Combine(CombineMode),
    Finish(Finish),
    Pattern(patterns::PatternTool),
    Suppress(bool),
    RemoveFeature,
    Rebuild(ItemId),
    /// Ctrl+B: the selected row's part built again afresh, or every part when nothing is selected.
    RebuildSelected,
    RollBack,
    RollForward,
    UsePick,
    Tool(Tool),
    Sketch(SketchCommand),
    Duplicate,
    Delete,
    DeletePart,
    /// The answer to Delete's question: yes removes every row it named.
    AnswerDelete(crate::delete_question::DeleteAnswer),
    /// Edges on a Fillet or a Chamfer: change which edges it has (N-091).
    EditEdges,
    FinishEdges,
    CancelEdges,
    /// Take Away Lost: an edge whose name is gone, taken out of the set by name (N-097).
    TakeAwayLostEdge,
    SelectAll,
    Visibility(ItemId, bool),
    Colour(ItemId, [u8; 3]),
    Pick(Option<ItemId>, bool),
    PickHeading(ItemId, bool),
    Part(Option<PickedPart>, bool),
    Section,
    Plane,
    Display(solid_viewport::Display),
    Fit,
    View(StandardView),
    Perspective,
}

pub(crate) enum FileResult {
    Imported(Document, Vec<String>),
    Opened(Document, solid_model::FileVersion, Option<Arc<disk::OpenDocument>>),
    Elsewhere(Elsewhere),
    SaveConflict(String, Result<disk::Observed, String>),
    Saved(u64, Option<String>, solid_model::FileVersion, Option<Arc<disk::OpenDocument>>),
    Recovered(Document, Option<solid_model::FileVersion>, Option<Arc<disk::OpenDocument>>, recovery::Record, Option<PathBuf>),
    Exported(String),
    ExportDestination(solid_model::CheckedOutput, export::Format),
    NewPath(Option<PathBuf>),
}

pub(crate) enum Elsewhere {
    Open(PathBuf),
    SaveAs(WriteMode, disk::Observed),
}

pub(crate) struct PendingFile {
    pub(crate) operation: FileOperation,
    pub(crate) path: PathBuf,
    pub(crate) receive: solid_worker::Reply<Result<FileResult, String>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileOperation { Save, Open, Import }

impl FileOperation {
    pub(crate) fn message(self) -> &'static str {
        match self { Self::Save => "Saving ...", Self::Open => "Opening ...", Self::Import => "Importing STEP ..." }
    }
}

pub(crate) struct State {
    pub(crate) doc: Document,
    pub(crate) path: Option<PathBuf>,
    pub(crate) initial_link_target: Option<PathBuf>,
    pub(crate) save_conflict: Option<(PathBuf, Result<disk::Observed, String>)>,
    pub(crate) disk_version: Option<solid_model::FileVersion>,
    pub(crate) open_document: Option<Arc<disk::OpenDocument>>,
    pub(crate) lease_warning_shown: bool,
    pub(crate) open_elsewhere: Option<(PathBuf, Elsewhere)>,
    pub(crate) selection: Vec<ItemId>,
    pub(crate) headings: std::collections::HashSet<ItemId>,
    pub(crate) lit_feature: Option<ItemId>,
    pub(crate) last_combination_notices: HashMap<ItemId, (u64, String)>,
    pub(crate) delete_hint_shown: bool,
    pub(crate) picks: Vec<PickedPart>,
    /// Changes on an explicit selection, independently of passive topology rebinding.
    pub(crate) pick_intent: u64,
    /// Root selections made through a subpart do not request an all-edge modifier.
    pub(crate) part_owners: std::collections::HashSet<ItemId>,
    // Body-only Select hits (for example a section cap) have no feature name for Delete.
    pub(crate) unmapped_view_rows: std::collections::HashSet<ItemId>,
    pub(crate) editor: Option<Editor>,
    pub(crate) feature_pick: Option<commands::picking::FeaturePick>,
    /// The open tool's visit: what was selected when it opened (`visit.rs`).
    pub(crate) visit: Option<crate::visit::Visit>,
    pub(crate) show_marks: bool,
    pub(crate) tool: Tool,
    pub(crate) section: inspect_view::SectionSettings,
    pub(crate) display: solid_viewport::Display,
    pub(crate) measurement: measurement::Measurement,
    pub(crate) worker: Option<DisplayWorker>,
    /// What the worker was last asked to build, so that a move alone asks for nothing.
    pub(crate) root_builds: combine::BuildList,
    pub(crate) nested_builds: combine::BuildList,
    pub(crate) nested_worker: Option<DisplayWorker>,
    pub(crate) failed_worker: Option<Worker>,
    pub(crate) history: history::History,
    pub(crate) modifier_worker: Option<TaskWorker<patterns::ModifierReply>>,
    pub(crate) modifier_request: u64,
    pub(crate) pending_modifier: Option<finish::PendingModifier>,
    pub(crate) repair_view: Option<ItemId>,
    pub(crate) rollback: Option<ItemId>,
    pub(crate) rollback_sketches: Vec<ItemId>,
    pub(crate) extrusion_worker: Option<TaskWorker<features::ExtrusionReply>>,
    pub(crate) revolve_worker: Option<TaskWorker<features::RevolveReply>>,
    pub(crate) pending_revolve: Option<(u64, ItemId)>,
    /// Revolve waits for its axis (N-088), and the axis chosen for it.
    pub(crate) revolve_ask: Option<revolve_axis::RevolveAsk>,
    pub(crate) revolve_chosen: Option<(u64, ItemId, solid_model::RevolveAxis)>,
    pub(crate) pending_extrusion: Option<features::PendingExtrusion>,
    pub(crate) pending_pattern: Option<patterns::Pending>,
    pub(crate) mirror_pick: Option<patterns::MirrorPick>,
    /// Delete asks before it removes what is built on the selection (N-091).
    pub(crate) delete_question: Option<solid_model::DeletePlan>,
    /// Edges pressed on a Fillet or a Chamfer (N-091).
    pub(crate) edge_edit: Option<crate::edge_edit::EdgeEdit>,
    /// Plane pressed with nothing picked waits for its reference (N-087, N-090): the revision.
    pub(crate) plane_pick: Option<u64>,
    pub(crate) section_worker: Option<TaskWorker<sections::SectionReply>>,
    pub(crate) section_request: u64,
    pub(crate) pending_sections: Option<sections::Pending>,
    pub(crate) hole_inputs: HashMap<ItemId, Arc<Mesh>>,
    pub(crate) hole_entries: HashMap<ItemId, (solid_engine::FacePick, solid_engine::FacePick)>,
    pub(crate) shown_hole_face: Option<finish::HoleFace>,
    pub(crate) hole_draft: Option<(ItemId, u64, [f64; 2])>,
    pub(crate) sketch_face_query: Option<finish::SketchFaceQuery>,
    pub(crate) last_face_sketch: Option<(ItemId, u64)>,
    pub(crate) nested_measures: HashMap<ItemId, mass_properties::BodyMeasures>,
    pub(crate) part_sketches: HashMap<ItemId, part_sketch::Support>,
    pub(crate) sketch_frames: HashMap<ItemId, solid_engine::SketchFrame>,
    pub(crate) sketch_pick_target: Option<ItemId>,
    pub(crate) edge_hole: Option<finish::EdgeHole>,
    pub(crate) sketch_readout: std::cell::RefCell<Option<(u64, ItemId, String)>>,
    /// What the status last said of a part that did not build (review I3, finding 11).
    pub(crate) wait_summary: Option<history::WaitSummary>,
    pub(crate) failures: HashMap<ItemId, solid_engine::BuildError>,
    pub(crate) bodies: HashMap<ItemId, BuiltBody>,
    /// Fit was pressed while the document's first part was being built (N-088).
    pub(crate) fit_when_shown: bool,
    /// Added or duplicated items awaiting their first build and visibility check.
    pub(crate) added: Vec<ItemId>,
    pub(crate) drag: Option<Vec<DragStart>>,
    pub(crate) drag_pivot: [f64; 3],
    pub(crate) panel_text: panel_text::PanelText,
    /// The newest committed text for each editable field of the displayed item.
    pub(crate) shown_fields: Vec<(LiveId, Field, String)>,
    pub(crate) props_item: Option<ItemId>,
    pub(crate) asked: Option<Asked>,
    pub(crate) file: Option<PendingFile>,
    pub(crate) export_destination: Option<(solid_model::CheckedOutput, export::Format)>,
    pub(crate) preparing_stl: Option<export::PendingExport>,
    /// A command that would throw away unsaved changes was clicked once; again does it.
    pub(crate) confirm_discard: Option<Discard>,
}

impl State {
    pub(crate) fn selected_repair(&self) -> Option<ItemId> {
        if let Some(edit) = self.edge_edit.as_ref().filter(|e| self.selection == [e.id]) { return Some(edit.id); }
        if self.rollback.is_some() { return None; }
        let [id] = self.selection[..] else { return None };
        if self.headings.contains(&id) { return None; }
        let item = self.doc.item(id)?;
        if self.repair_view == Some(id) && (self.repairs_on_stock(id) || !self.nested_plane_supports(id).is_empty()) { return Some(id); }
        if self.doc.sketch_attachment(id).is_some_and(|a|self.doc.item(a.target).is_some()) && self.failures.contains_key(&id) { return Some(id); }
        ((item.suppressed || self.failures.contains_key(&id) && self.failed_input(id).is_none()) && matches!(item.kind,
            solid_model::Kind::Hole {..} | solid_model::Kind::Shell {..} |
            solid_model::Kind::Fillet {..} | solid_model::Kind::Chamfer {..})).then_some(id)
    }

    /// Replace Reference on this sketch shows the body it may move on: a "(fixed)" sketch,
    /// and any sketch whose feature works on a body (the document says which).
    pub(crate) fn repairs_on_stock(&self, id: ItemId) -> bool {
        self.doc.item(id).is_some_and(|item| item.is_fixed_face_sketch()) || self.doc.sketch_feature_stock(id).is_some()
    }

    pub(crate) fn repair_input(&self) -> Option<ItemId> {
        // While two edges are picked the part is drawn as it is, with the hole in it (F11).
        let Some(id) = self.repair_view else { return self.rollback_body(); };
        if self.doc.item(id)?.reference_plane().is_some() {
            return self.nested_plane_supports(id).into_iter().next();
        }
        // A sketch whose feature works on a body is shown that body, as it stands where the
        // feature is (review I2, findings 6 and 18): attached or "(fixed)", one path.
        if let Some((stock, ..)) = self.doc.sketch_feature_stock(id) { return Some(stock); }
        if self.doc.item(id)?.is_fixed_face_sketch() {
            // An already joined boss cannot supply its own sketch. Show the stock
            // below it. A legacy sketch without a stock may pick any visible part.
            return self.doc.sketch_stock(id).map(|(stock, _)| stock).filter(|&stock| self.doc.parent_of(stock).is_some());
        }
        if let Some(a)=self.doc.sketch_attachment(id) { return Some(a.target); }
        if self.doc.item(id)?.suppressed { Some(id) }
        else { Some(self.doc.inputs_of(id).first()?.id) }
    }

    pub(crate) fn repair_inputs(&self) -> Vec<ItemId> {
        if let Some(id) = self.repair_view {
            if self.doc.item(id).is_some_and(|i| i.reference_plane().is_some()) {
                return self.nested_plane_supports(id);
            }
        }
        self.repair_input().into_iter().collect()
    }

    pub(crate) fn displayed_items(&self) -> Vec<&solid_model::Item> {
        let mut roots = self.doc.roots();
        let repair = self.repair_inputs();
        if self.rollback.is_some() && repair.len()==1 {
            let Some(stock) = self.doc.item(repair[0]) else { return roots };
            if let Some(root) = combine::root_of(&self.doc, stock.id) {
                if let Some(slot) = roots.iter_mut().find(|i| i.id == root.id) { *slot = stock; }
            }
            return roots;
        }
        if !repair.is_empty() {
            if self.repair_view.and_then(|id| self.doc.item(id)).is_some_and(|i| i.reference_plane().is_some()) {
                let owners: std::collections::HashSet<_> = repair.iter().filter_map(|&id| combine::root_of(&self.doc, id).map(|r| r.id)).collect();
                roots.retain(|r| !owners.contains(&r.id));
            } else {
                roots.clear();
            }
            roots.extend(repair.into_iter().filter_map(|id| self.doc.item(id)));
        }
        roots
    }

    pub(crate) fn scene_bodies(&self) -> Vec<SceneBody> {
        let repair = self.repair_inputs();
        self.displayed_items().into_iter()
            .filter(|item| item.visible || repair.contains(&item.id))
            .filter_map(|item| {
                let built = self.bodies.get(&item.id)?;

                Some(SceneBody {
                    id: item.id,
                    mesh: built.view.clone(),
                    matrix: self.scene_matrix(item),
                    color: item.color,
                })
            })
            .collect()
    }

    pub(crate) fn waiting_for_repair_input(&self) -> bool {
        self.repair_inputs().into_iter().any(|id| !self.bodies.get(&id).is_some_and(|body| body.current))
    }

    pub(crate) fn missing_input_notice(&self, id: ItemId) -> Option<String> {
        if self.bodies.get(&id).is_some_and(|body|body.current) || self.root_builds.pending.contains(&id) {
            return None;
        }
        self.failure_text(id).or_else(|| self.root_builds.finalized.contains(&id).then(||
            format!("{} could not supply a body to pick.", self.doc.item(id).map_or("The input", |i|i.name.as_str()))))
    }

    pub(crate) fn scene_to_publish(&self) -> Option<Vec<SceneBody>> {
        // Keep the installed GPU buffers until this selection has a pickable input.
        let history_view = self.rollback.is_some() && self.repair_view.is_none();
        (history_view || !self.waiting_for_repair_input()).then(|| self.scene_bodies())
    }

    /// The document has a part to show and none of its parts is shown yet.
    pub(crate) fn first_body_pending(&self) -> bool {
        let roots = self.doc.roots();
        roots.iter().any(|i| i.is_body() && i.visible)
            && !roots.iter().any(|i| i.is_body() && i.visible && self.bodies.contains_key(&i.id))
    }

    pub(crate) fn scene_matrix(&self, item:&solid_model::Item) -> solid_viewport::math::M34 {
        if self.repair_inputs().contains(&item.id) { self.doc.world_matrix(item.id) }
        else { solid_engine::placement_matrix(item.position,item.rotation) }
    }

    pub(crate) fn selection_pivot(&self) -> Option<[f64; 3]> {
        let bodies = self.scene_bodies();
        solid_viewport::view::selection_pivot(bodies.iter().filter(|b| self.selection.contains(&b.id)))
    }

    pub(crate) fn clear_builds(&mut self) {
        self.panel_text = Default::default();
        self.fit_when_shown = false;
        self.lit_feature = None;
        self.headings.clear();
        self.repair_view = None;
        self.rollback = None;
        self.rollback_sketches.clear();
        if let Some(worker) = &self.failed_worker { worker.cancel(); }
        self.history = Default::default();
        self.sketch_frames.clear();
        self.part_sketches.clear();
        self.sketch_pick_target = None;
        self.edge_hole=None;
        self.bodies.clear();
        self.picks.clear();
        self.part_owners.clear();
        self.unmapped_view_rows.clear();
        self.clear_measurement();
        self.section = Default::default();
        self.nested_measures.clear();
        self.last_combination_notices.clear();
        self.hole_inputs.clear();
        self.hole_entries.clear();
        self.hole_draft = None;
        self.shown_hole_face = None;
        self.failures.clear();
        self.preparing_stl = None;
        self.export_destination = None;
        self.asked = None;
        self.root_builds.clear();
        self.nested_builds.clear();
    }

    pub(crate) fn drag_begin(&mut self) {
        self.begin_interaction(Interaction::Canvas);
        self.drag_pivot = self.selection_pivot().unwrap_or_default();
        self.drag = Some(self.doc.roots().into_iter()
            .filter(|item| item.visible && self.selection.contains(&item.id) && self.bodies.contains_key(&item.id))
            .map(|item| DragStart { id: item.id, position: item.position, rotation: item.rotation })
            .collect());
        self.doc.begin_group();
    }

    pub(crate) fn restore_drag_placements(&mut self) {
        for start in self.drag.iter().flatten() {
            self.doc.set_position(start.id, start.position);
            self.doc.set_rotation(start.id, start.rotation);
        }
    }

    pub(crate) fn rotate_drag(&mut self, axis: usize, degrees: f64) {
        let Some(starts) = &self.drag else { return };
        if degrees % 360.0 == 0.0 {
            self.restore_drag_placements();
            return;
        }
        let turn = rotation::about_axis(axis, degrees);
        let pivot = self.drag_pivot;
        for start in starts {
            let rotation = rotation::angles_of(&rotation::mul(&turn, &rotation::matrix_of(start.rotation)));
            let arm = [start.position[0] - pivot[0], start.position[1] - pivot[1], start.position[2] - pivot[2]];
            let arm = rotation::apply(&turn, arm);
            self.doc.set_rotation(start.id, rotation);
            self.doc.set_position(start.id, [pivot[0] + arm[0], pivot[1] + arm[1], pivot[2] + arm[2]]);
        }
    }

    pub(crate) fn retain_visible_selection(&mut self) {
        self.lit_feature=self.lit_feature.filter(|id| self.selection==[*id]);
        self.selection
            .retain(|id| combine::root_of(&self.doc, *id).is_some_and(|root| root.visible || !root.is_body()));
        self.headings.retain(|id| self.selection.contains(id) && self.doc.parent_of(*id).is_none());
        self.part_owners.retain(|id| self.selection.contains(id));
        self.unmapped_view_rows.retain(|id| self.selection.contains(id));
        self.check_rollback_selection();
        if self.edge_edit.as_ref().is_some_and(|e| self.selection != [e.id] || self.doc.item(e.id).is_none()) { self.end_edge_edit(); }
        if self.edge_hole.as_ref().is_some_and(|p|self.selection!=[p.id]||p.revision!=self.doc.revision()||self.tool!=Tool::Select){self.edge_hole=None;}
        self.repair_view = self.selected_repair();
        let input = self.repair_input();
        let sketch_pick = self.sketch_pick_target.is_some_and(|id| self.selection == [id]);
        self.picks.retain(|p| sketch_pick || input == Some(p.body) || self.selection.contains(&p.body) && self.doc.parent_of(p.body).is_none());
    }

    pub(crate) fn set_visible(&mut self, id: ItemId, visible: bool) -> String {
        if self.doc.parent_of(id).is_some() {
            return "Show or hide the whole body in the list".into();
        }
        self.doc.set_visible(id, visible);
        self.retain_visible_selection();
        let Some(item) = self.doc.item(id) else { return "Object no longer exists".into() };
        format!("{} {}", if visible { "Shown" } else { "Hidden" }, self.doc.part_name(id).as_deref().unwrap_or(&item.name))
    }

    pub(crate) fn set_colour(&mut self, id: ItemId, colour: [u8; 3]) -> String {
        self.doc.set_color(id, colour);
        let Some(item) = self.doc.item(id) else { return "Object no longer exists".into() };
        let [r, g, b] = colour;
        let heading = self.headings.contains(&id).then(|| self.doc.part_name(id)).flatten();
        format!("Recoloured {} to #{r:02X}{g:02X}{b:02X}", heading.as_deref().unwrap_or(&item.name))
    }

    pub(crate) fn pending_feature_name(&self) -> Option<String> {
        if let Some(p) = &self.pending_modifier { return Some(format!("{:?}", p.tool())); }
        if let Some(p) = &self.pending_pattern { return Some(p.tool().label().into()); }
        if let Some(p) = &self.pending_sections { return Some(format!("{:?}", p.command)); }
        if let Some(pending) = &self.pending_extrusion { return Some(pending.name().into()); }
        self.pending_revolve.map(|_| "Revolve".into())
    }

    pub(crate) fn feature_pick_message(&self, message: String) -> String {
        let message = self.held_words(message);
        if let Some(pick) = self.feature_pick {
            format!("{}. {}", message.trim_end_matches('.'), pick.tool.next_pick(self))
        } else {
            message
        }
    }

    pub(crate) fn selection_status(&self) -> String {
        match self.selection.as_slice() {
            [] => "Nothing selected".into(),
            [id] => {
                if self.headings.contains(id) {
                    if let Some(name)=self.doc.part_name(*id) { return format!("Selected {name}"); }
                }
                if let Some(reason) = self.failure_text(*id) { return reason; }
                let name = &self.doc.item(*id).unwrap().name;
                self.change_notice(*id).map_or_else(|| format!("Selected {name}"), |note| format!("Selected {name}. {note}"))
            }
            ids => format!("Selected {} objects", ids.len()),
        }
    }

    pub(crate) fn select_all(&mut self) {
        self.lit_feature = None;
        self.headings.clear();
        self.pick_intent += 1;
        self.part_owners.clear();
        self.unmapped_view_rows.clear();
        self.selection = self.doc.roots().into_iter().filter(|i| i.visible || !i.is_body()).map(|i| i.id).collect();
    }

    pub(crate) fn file_refusal(&self, command: Command) -> Option<&'static str> {
        let file = self.file.as_ref()?;
        match command {
            Command::Fit | Command::View(_) | Command::Perspective | Command::Display(_) | Command::Section => None,
            _ => Some(file.operation.message()),
        }
    }

    pub(crate) fn is_modified(&self) -> bool {
        self.editor.as_ref().is_some_and(|e| e.drawing.in_progress()) || self.doc.is_modified()
    }

    /// Only a repeat can confirm discarding. The canvas and On Face still belong to
    /// the face picker until a command or Escape takes control.
    pub(crate) fn begin_interaction(&mut self, input: Interaction) -> bool {
        if self.confirm_discard.is_some_and(|kind| input != Interaction::Request(kind)) {
            self.confirm_discard = None;
            if matches!(self.asked, Some(Asked::OpenSelected(_))) { self.asked = None; }
        }
        matches!(input, Interaction::Request(_) | Interaction::Command | Interaction::Escape)
            && self.end_section_face()
    }

    pub(crate) fn command_allowed(&mut self, command: Command) -> bool {
        let ends_press = match command {
            Command::Tool(t) => self.drag.is_some() && t != self.tool,
            Command::Sketch(SketchCommand::Arc) => self.editor.as_ref().is_some_and(|e| e.drag.is_some()),
            Command::Sketch(SketchCommand::Tool(t)) =>
                self.editor.as_ref().is_some_and(|e| e.drag.is_some() && t != e.drawing.tool),
            _ => false,
        };
        if !self.accepts_commands() && !ends_press {
            return false;
        }
        if let Command::Discard(kind) = command {
            let modified = matches!(kind, Discard::Backup | Discard::Reload) || self.is_modified();
            return may_discard(&mut self.confirm_discard, Some(kind), modified);
        }
        true
    }

    pub(crate) fn current_result(&self, built: solid_engine::Built) -> Option<solid_engine::Built> {
        (built.revision == self.root_builds.revision).then_some(built)
    }

    pub(crate) fn sync_build_drag(&self) {
        let dragging = !self.accepts_commands();
        for worker in [&self.worker, &self.nested_worker].into_iter().flatten() {
            worker.set_dragging(dragging);
        }
    }

    pub(crate) fn accepts_commands(&self) -> bool {
        self.drag.is_none() && !self.editor.as_ref().is_some_and(|e| e.drag.is_some())
    }
}

impl Default for State {
    fn default() -> Self {
        State {
            doc: Document::new(),
            path: None,
            initial_link_target: None,
            save_conflict: None,
            disk_version: None,
            open_document: None,
            lease_warning_shown: false,
            open_elsewhere: None,
            selection: Vec::new(),
            headings: Default::default(),
            lit_feature: None,
            last_combination_notices: HashMap::new(),
            delete_hint_shown: false,
            picks: Vec::new(),
            pick_intent: 0,
            part_owners: Default::default(),
            unmapped_view_rows: Default::default(),
            editor: None,
            feature_pick: None,
            show_marks: true,
            tool: Tool::Select,
            section: Default::default(),
            display: Default::default(),
            measurement: Default::default(),
            worker: None,
            root_builds: Default::default(),
            nested_builds: Default::default(),
            nested_worker: None,
            failed_worker: None,
            history: Default::default(),
            modifier_worker: None,
            modifier_request: 0,
            pending_modifier: None,
            repair_view: None,
            rollback: None,
            rollback_sketches: Vec::new(),
            extrusion_worker: None,
            revolve_worker: None,
            pending_revolve: None,
            revolve_ask: None,
            visit: None,
            revolve_chosen: None,
            pending_extrusion: None,
            pending_pattern: None,
            mirror_pick: None,
            delete_question: None,
            edge_edit: None,
            plane_pick: None,
            section_worker: None,
            section_request: 0,
            pending_sections: None,
            hole_inputs: HashMap::new(),
            hole_entries: HashMap::new(),
            shown_hole_face: None,
            hole_draft: None,
            sketch_face_query: None,
            last_face_sketch: None,
            nested_measures: HashMap::new(),
            sketch_frames: HashMap::new(),
            part_sketches: HashMap::new(),
            sketch_pick_target: None,
            edge_hole: None,
            sketch_readout: Default::default(),
            wait_summary: None,
            failures: HashMap::new(),
            bodies: HashMap::new(),
            fit_when_shown: false,
            added: Vec::new(),
            drag: None,
            drag_pivot: [0.; 3],
            panel_text: Default::default(),
            shown_fields: Vec::new(),
            props_item: None,
            asked: None,
            file: None,
            export_destination: None,
            preparing_stl: None,
            confirm_discard: None,
        }
    }
}

#[cfg(test)]
mod tests;

/// What Fit says when it waits for the document's first part.
pub(crate) const FIT_WHEN_SHOWN: &str = "Fit to view when the part is shown";
