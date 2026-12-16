//! World-frame patterns and mirror.

mod attached;

use super::{ensure_build_worker, read_value, show_number, App, Document, ItemId, PickedPart, Quantity, State, Tool};
use makepad_widgets::*;
use std::sync::Arc;
use solid_engine::{BuildError, Engine, Job, Mesh, PickName, RepeatReference, RepeatReferenceKind, Solid};
#[cfg(test)]
use solid_viewport::Part;
use solid_model::{Axis, Item, Kind, PatternDirection, PatternKind, Plane3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PatternTool {
    Linear,
    Circular,
    Mirror,
}

impl PatternTool {
    #[cfg(test)]
    pub(crate) const ALL: [Self; 3] = [Self::Linear, Self::Circular, Self::Mirror];

    pub(crate) fn reference_kind(self) -> RepeatReferenceKind {
        match self {
            Self::Linear => RepeatReferenceKind::LinearDirection,
            Self::Circular => RepeatReferenceKind::CircularAxis,
            Self::Mirror => RepeatReferenceKind::MirrorPlane,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Linear => "Linear Pattern",
            Self::Circular => "Circular Pattern",
            Self::Mirror => "Mirror",
        }
    }
}

pub(super) const LINEAR_COUNT: u32 = 3;
pub(super) const CIRCULAR_COUNT: u32 = 6;
const SWEEP: f64 = 360.;
#[derive(Clone, Copy)]
pub(super) struct PatternStart {
    pub count: u32,
    /// Spacing for a linear pattern, sweep angle for a circular one.
    pub step: Option<f64>,
}

const CHOOSE_MIRROR_PLANE: &str = "Pick a flat face or a reference plane, or choose Front, Top or Right for Mirror";

#[derive(Clone, Copy)]
pub(super) struct PatternPick {
    tool: PatternTool,
    start: Option<PatternStart>,
    revision: u64,
    row: ItemId,
    shown: ItemId,
    seed: ItemId,
    selector: Option<PickedPart>,
}

/// A row's count (`State::counted`): the tree's caption ("3 of 4 cut"), the words for its panel
/// and the status, and whether it says that something is missing (N-165).
pub(super) struct Counted {
    pub(super) caption: String,
    pub(super) words: String,
    pub(super) short: bool,
}

// With the original retained, copies of one seed can only add material or only remove it.
fn material_notice<'a>(doc: &'a Document, mut seed: &'a Item, before: f64, after: f64) -> Option<&'static str> {
    if (before - after).abs() > 64. * f64::EPSILON * before { return None; }
    while seed.kind.whole_body() == Some(false) { seed = doc.inputs_of(seed.id)[0]; }
    match seed.kind {
        Kind::Rib { .. } | Kind::Combine { mode: solid_model::CombineMode::Union, .. } => Some("The copies add no additional material"),
        Kind::Combine { mode: solid_model::CombineMode::Cut, .. } => Some("The copies remove no additional material"),
        _ => None,
    }
}

fn copy_notice<'a>(doc: &'a Document, mut seed: &'a Item, report: solid_engine::CombinationReport) -> Option<&'static str> {
    if report.separate_pieces {
        return Some("The repeated feature leaves pieces that do not touch");
    }
    if !report.ineffective_copy { return None; }
    while seed.kind.whole_body() == Some(false) { seed = doc.inputs_of(seed.id)[0]; }
    match seed.kind {
        Kind::Rib { .. } | Kind::Combine { mode: solid_model::CombineMode::Union, .. } => Some("A copy adds no additional material"),
        Kind::Combine { mode: solid_model::CombineMode::Cut, .. } => Some("A copy removes no additional material"),
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum WorldPattern {
    Linear,
    Circular(Axis),
    Mirror(Plane3),
}

#[derive(Clone)]
enum Creation {
    Linear { axis: Axis, spacing: f64, count: u32 },
    LinearEdge { edge: solid_engine::StraightEdge, spacing: f64, count: u32 },
    AlongCylinder { name: PickName, spacing: f64, count: u32 },
    Circular { axis: Axis, on_axis: bool, angle: f64, count: u32 },
    Mirror { plane: Plane3, whole_body: bool },
    OnFace(PickName),
    OnPlane(ItemId),
    AboutPick { name: PickName, angle: f64, count: u32 },
}

// Two names precede the sweep or the copy count. Keep both ends of
// each, leaving the number and its construction on the 483-point bar.
fn construction_names(name: &str, source: &str, word: &str) -> (String, String) {
    if word.is_empty() { return (name.into(), source.into()); }
    [name, source].map(|s| crate::refresh::direction_name(s, 20)).into()
}

impl Creation {
    fn from_source(world: WorldPattern, item: &Item, mesh: &Mesh, whole_body: bool) -> Self {
        // For whole-body copies the measured mesh includes rotation only. Feature rows use its width.
        let min = mesh.min.map(f64::from);
        let max = mesh.max.map(f64::from);
        match world {
            WorldPattern::Linear => {
                let width = max[0] - min[0];
                let spacing = if whole_body { (width + 10.).ceil() }
                    else { (width / 6.).round().max(1.) };
                Self::Linear { axis: Axis::X, spacing, count: LINEAR_COUNT }
            }
            WorldPattern::Circular(axis) => {
                let on_axis = [Axis::X, Axis::Y, Axis::Z].into_iter().enumerate().all(|(i, a)| {
                    let middle = (min[i] + max[i]) * 0.5 + item.position[i];
                    let tolerance = f64::from(f32::EPSILON) * min[i].abs().max(max[i].abs());
                    a == axis || middle.abs() <= tolerance
                });
                Self::Circular { axis, angle: SWEEP, count: CIRCULAR_COUNT, on_axis }
            }
            WorldPattern::Mirror(plane) => Self::Mirror { plane, whole_body },
        }
    }

    fn with_start(mut self, start: Option<PatternStart>) -> Self {
        if let Some(start) = start {
            match &mut self {
                Self::Linear { spacing, count, .. } | Self::LinearEdge { spacing, count, .. } | Self::AlongCylinder { spacing, count, .. } => {
                    *count = start.count;
                    if let Some(step) = start.step { *spacing = step; }
                }
                Self::Circular { angle, count, .. } | Self::AboutPick { angle, count, .. } => {
                    *count = start.count;
                    if let Some(step) = start.step { *angle = step; }
                }
                _ => {}
            }
        }
        self
    }

    /// `seed`: the chain's seed below `item` (`Document::feature_seed`), named to the engine.
    fn preview(&self, source: Solid, item: &Item, seed: ItemId, whole_body: bool, mut tag: solid_engine::NodeTag) -> Solid {
        let (kind, pick) = match *self {
            Self::OnPlane(_) => unreachable!("the document applies the reference plane"),
            Self::OnFace(ref name) => (Kind::Mirror {
                source: item.id, whole_body, plane: Plane3::Yz, offset: 0., keep: true,
            }, Some(name)),
            Self::AboutPick { ref name, angle, count } => (Kind::Pattern { source: item.id, whole_body,
                pattern: PatternKind::CircularPick { angle, count } }, Some(name)),
            Self::AlongCylinder { spacing, count, ref name } => (Kind::Pattern { source: item.id, whole_body,
                pattern: PatternKind::LinearCylinder { spacing, count } }, Some(name)),
            Self::LinearEdge { spacing, count, ref edge } => (Kind::Pattern { source: item.id, whole_body,
                pattern: PatternKind::LinearEdge { spacing, count } }, Some(edge.name())),
            Self::Linear { axis, spacing, count } => (Kind::Pattern { source: item.id, whole_body,
                pattern: PatternKind::Linear { axis, spacing, count } }, None),
            Self::Circular { axis, angle, count, .. } => (Kind::Pattern { source: item.id, whole_body,
                pattern: PatternKind::Circular { axis, center: [0.; 3], angle, count } }, None),
            Self::Mirror { plane, whole_body } => (Kind::Mirror { source: item.id, whole_body, plane, offset: 0., keep: true }, None),
        };
        tag.set_display_up([0.,1.,0.]);
        // The kind the row will be, read through the document's one maker, as its committed
        // recipe reads it (N-367).
        tag.repeat = kind.repeat_kind();
        kind.repeated_by(item, source, pick.cloned(), Some(tag.item), seed)
            .expect("pattern or mirror of a built body").tagged(tag)
    }

    fn insert(&self, doc: &mut Document, body: ItemId) -> Option<ItemId> {
        match *self {
            Self::OnFace(ref name) => doc.mirror_on_face(body, name.clone()),
            Self::OnPlane(plane) => doc.mirror_on_plane(body, plane),
            Self::AboutPick { ref name, angle, count } => doc.pattern_about_pick(body, angle, count, name.clone()),
            Self::AlongCylinder { ref name, spacing, count } => doc.pattern_along_cylinder(body, spacing, count, name.clone()),
            Self::LinearEdge { ref edge, spacing, count } => doc.pattern_on_edge(body, spacing, count, edge.clone()),
            Self::Linear { axis, spacing, count } => {
                doc.pattern(body, PatternKind::Linear { axis, spacing, count })
            }
            Self::Circular { axis, angle, count, .. } => doc.pattern(
                body,
                PatternKind::Circular { axis, center: [0.; 3], angle, count },
            ),
            Self::Mirror { plane, whole_body } => doc.mirror_with_mode(body, plane, 0., true, whole_body),
        }
    }

    fn status(&self, name: &str, source: &str) -> String {
        match *self {
            Self::OnPlane(_) => format!("{name}: {source} across the picked plane, keeping the original"),
            Self::OnFace(_) => format!("{name}: {source} across the picked face, keeping the original"),
            Self::AboutPick { count, angle, .. } => {
                let word = crate::fields::sweep_note(angle);
                let (name, source) = construction_names(name, source, word);
                crate::fields::qualified(
                    format!("{name}: {count} of {source} about the picked axis, over {} degrees", crate::fields::field_number(angle)),
                    word,
                )
            }
            Self::AlongCylinder { spacing, count, .. } => format!(
                "{name}: {count} of {source} along the cylinder axis, {} mm apart", crate::fields::field_number(spacing)
            ),
            Self::LinearEdge { spacing, count, .. } => format!(
                "{name}: {count} of {source} along the picked edge, {} mm apart", crate::fields::field_number(spacing)
            ),
            Self::Linear { axis, spacing, count } => {
                format!("{name}: {count} of {source} along {axis:?}, {} mm apart", crate::fields::field_number(spacing),)
            }
            Self::Circular { axis, on_axis, angle, count } => {
                let word = crate::fields::sweep_note(angle);
                let (name, source) = construction_names(name, source, word);
                let mut message = format!(
                    "{name}: {count} of {source} about {axis:?} through the world origin, over {} degrees", crate::fields::field_number(angle),
                );
                message = crate::fields::qualified(message, word);
                if on_axis {
                    message.push_str(&format!(
                        ". Copies turn in place about the middle of {source}. Move the body off the axis, or move the centre in the properties",
                    ));
                }
                message
            }
            Self::Mirror { plane, .. } => format!(
                "{name}: {source} across the world {} plane ({}), offset 0 mm, keeping the original",
                plane_name(plane), match plane { Plane3::Xy => "XY", Plane3::Xz => "XZ", Plane3::Yz => "YZ" },
            ),
        }
    }
}

struct ReferencePick {
    seed: PatternPick,
    hit: super::PickedPart,
    displayed: Arc<Mesh>,
}

enum Stage {
    Reference(ReferencePick),
    Source(WorldPattern),
    Feature(Creation, Option<Arc<Mesh>>),
}

pub(super) struct Pending {
    revision: u64,
    body: ItemId,
    stage: Stage,
    start: Option<PatternStart>,
    pick_intent: u64,
}


impl Pending {
    pub(super) fn tool(&self) -> PatternTool {
        match self.stage {
            Stage::Reference(ref pick) => pick.seed.tool,
            Stage::Source(WorldPattern::Linear) => PatternTool::Linear,
            Stage::Source(WorldPattern::Circular(_)) => PatternTool::Circular,
            Stage::Source(WorldPattern::Mirror(_)) => PatternTool::Mirror,
            Stage::Feature(Creation::Linear { .. } | Creation::LinearEdge { .. } | Creation::AlongCylinder { .. }, _) => PatternTool::Linear,
            Stage::Feature(Creation::Circular { .. } | Creation::AboutPick { .. }, _) => PatternTool::Circular,
            Stage::Feature(Creation::Mirror { .. } | Creation::OnFace(_) | Creation::OnPlane(_), _) => PatternTool::Mirror,
        }
    }
    pub(super) fn current(&self, s: &State) -> bool {
        self.revision == s.doc.revision()
            && self.pick_intent == s.pick_intent
            && s.editor.is_none()
            && s.drag.is_none()
    }
}

pub(super) enum ModifierReply {
    Finish(super::finish::FinishReply),
    Pattern(PatternReply),
}

impl ModifierReply {
    pub(super) fn request(&self) -> u64 {
        match self {
            Self::Finish(reply) => reply.request,
            Self::Pattern(reply) => reply.request,
        }
    }
}

type MeshResult = Result<Arc<Mesh>, BuildError>;

pub(super) struct PatternReply {
    request: u64,
    body: ItemId,
    result: PatternResult,
}

enum PatternResult {
    Body(MeshResult),
    Reference(Result<CheckedReference, BuildError>),
    HoleRow(Result<HoleRowSource, BuildError>),
}

struct CheckedReference {
    creation: Creation,
    built: MeshResult,
}

struct HoleRowSource {
    mesh: Arc<Mesh>,
    row: Option<(Axis, f64)>,
}

fn submit_body(worker: &super::TaskWorker<ModifierReply>, job: Job) {
    let request = job.revision;
    let (body, solid) = job.bodies.into_iter().next().expect("pattern job builds one body");
    worker.submit_task(move |engine, stop| ModifierReply::Pattern(PatternReply {
        request, body, result: PatternResult::Body(engine.build_cancellable(&solid, stop)),
    }));
}

enum Progress {
    Build(Job),
    Status(String),
}

impl App {
    pub(super) fn sync_pattern_pick(&self, cx: &mut Cx) {
        self.ui.view(cx, ids!(mirror_choice)).set_visible(cx, self.s.mirror_waiting());
        self.ui.view(cx, ids!(circular_choice)).set_visible(cx, self.s.circular_waiting());
        if let Some(prompt) = self.s.circular_prompt() {
            self.ui.label(cx, ids!(circular_prompt)).set_text(cx, &prompt);
        }
    }

    /// Leave the plane or axis question, keeping the user’s selection.
    pub(super) fn cancel_pattern_pick(&mut self, cx: &mut Cx) -> bool {
        let Some(_) = self.s.pattern_pick.take() else { return false };
        self.refresh_scene_selection(cx);
        true
    }

    pub(super) fn pattern_choice_actions(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        if self.s.circular_waiting() {
            if self.ui.button(cx, ids!(choose_circular_axis)).clicked(actions) {
                let rect = self.ui.widget(cx, ids!(choose_circular_axis)).area().rect(cx);
                self.open_choices(cx, rect.pos + dvec2(0., rect.size.y), crate::tree_menu::Target::CircularAxis,
                    ["X", "Y", "Z"].map(str::to_owned).to_vec(), String::new());
                return true;
            }
            for (button, axis) in [(ids!(axis_x), Axis::X), (ids!(axis_y), Axis::Y), (ids!(axis_z), Axis::Z)] {
                if self.ui.button(cx, button).clicked(actions) {
                    self.circular_chosen(cx, axis);
                    return true;
                }
            }
            if self.ui.button(cx, ids!(cancel_circular)).clicked(actions) { return self.end_visit(cx); }
        }
        if !self.s.mirror_waiting() { return false; }
        for (button, plane) in [(ids!(mirror_front), Plane3::Xy), (ids!(mirror_top), Plane3::Xz), (ids!(mirror_right), Plane3::Yz)] {
            if self.ui.button(cx, button).clicked(actions) {
                self.mirror_chosen(cx, Some(plane));
                return true;
            }
        }
        if self.ui.button(cx, ids!(cancel_mirror)).clicked(actions) {
            self.end_visit(cx);
            return true;
        }
        false
    }

    pub(super) fn mirror_reference(&mut self, cx: &mut Cx, id: ItemId) -> bool {
        let Some(pending) = self.s.pattern_pick.filter(|_| self.s.mirror_waiting()) else { return false; };
        if !self.s.doc.item(id).is_some_and(|i| i.reference_plane().is_some()) { return false; }
        self.s.set_tool_rows(vec![pending.row, id]);
        self.mirror_chosen(cx, None);
        true
    }

    pub(super) fn mirror_face(&mut self, cx: &mut Cx, hit: PickedPart) {
        let Some(pending) = self.s.pattern_pick.filter(|_| self.s.mirror_waiting()) else { return; };
        let mesh = self.s.bodies.get(&hit.body)
            .filter(|body| hit.body == pending.shown && body.current)
            .map(|body| body.mesh.as_ref());
        if let Err(reason) = RepeatReferenceKind::mirror_face_candidate(mesh, hit.mesh_hit().part) {
            self.status(cx, reason);
            return;
        }
        self.s.set_tool_parts(pending.selector.into_iter().collect());
        if pending.selector == Some(hit) {
            self.status(cx, "Pick a different flat face to set the mirror plane");
            return;
        }
        self.s.set_tool_parts(pending.selector.into_iter().chain([hit]).collect());
        self.mirror_chosen(cx, None);
    }

    pub(super) fn circular_chosen(&mut self, cx: &mut Cx, axis: Axis) {
        let Some(pick) = self.s.pattern_pick.filter(|_| self.s.circular_waiting()) else { return };
        let message = self.s.build_pattern(pick.tool, Some(WorldPattern::Circular(axis)), pick.start, None);
        self.status(cx, &message);
        self.document_changed(cx);
    }

    pub(super) fn circular_pick(&mut self, cx: &mut Cx, hit: PickedPart) {
        let Some(pick) = self.s.pattern_pick.filter(|_| self.s.circular_waiting()) else { return };
        let message = match self.s.reference_job(pick, hit) {
            Ok(job) => {
                self.s.pattern_pick = None;
                self.s.set_tool_parts(vec![hit]);
                self.s.submit_pattern(pick.tool, pick.start, job)
            }
            Err(reason) => format!("{reason}. {}", self.s.circular_prompt().unwrap()),
        };
        self.status(cx, &message);
        self.document_changed(cx);
    }

    pub(super) fn mirror_pick_prompt(&mut self, cx: &mut Cx) {
        self.status(cx, CHOOSE_MIRROR_PLANE);
    }

    pub(super) fn mirror_chosen(&mut self, cx: &mut Cx, plane: Option<Plane3>) {
        let message = self.s.start_mirror_on(plane);
        self.status(cx, &message);
        self.document_changed(cx);
    }
}

impl State {
    pub(super) fn mirror_waiting(&self) -> bool {
        self.pattern_waiting() && self.pattern_pick.unwrap().tool == PatternTool::Mirror
    }

    pub(super) fn circular_waiting(&self) -> bool {
        self.pattern_waiting() && self.pattern_pick.unwrap().tool == PatternTool::Circular
    }

    pub(super) fn circular_prompt(&self) -> Option<String> {
        let pick = self.pattern_pick.filter(|_| self.circular_waiting())?;
        let name = &self.doc.item(pick.seed)?.name;
        Some(format!("Circular Pattern of {name}: click a round face or a round edge to turn about its axis, a straight edge to turn about it, or choose X, Y or Z"))
    }

    pub(super) fn pattern_waiting(&self) -> bool {
        self.pattern_pick.is_some_and(|pick| pick.revision == self.doc.revision())
    }

    // The creation dialog and its saved recipe both put the repetition axes in the world frame.
    fn pattern_item(&self, body: ItemId) -> Option<std::borrow::Cow<'_, Item>> {
        let item = self.doc.item(body)?;
        if self.doc.parent_of(body).is_none() { return Some(std::borrow::Cow::Borrowed(item)); }
        let mut world = item.clone();
        (world.position, world.rotation) = solid_engine::placement_from_matrix(self.doc.world_matrix(body));
        Some(std::borrow::Cow::Owned(world))
    }

    pub(super) fn start_pattern(&mut self, tool: PatternTool) -> String {
        self.build_pattern(tool, None, None, None)
    }

    pub(super) fn start_configured_pattern(&mut self, tool: PatternTool, start: PatternStart, axis_click: Option<PickedPart>) -> String {
        self.build_pattern(tool, None, Some(start), axis_click)
    }

    pub(super) fn start_mirror_on(&mut self, plane: Option<Plane3>) -> String {
        self.build_pattern(PatternTool::Mirror, plane.map(WorldPattern::Mirror), None, None)
    }

    fn build_pattern(&mut self, tool: PatternTool, world: Option<WorldPattern>, start: Option<PatternStart>, axis_click: Option<PickedPart>) -> String {
        match self.configured_pattern_job(tool, world, start, axis_click) {
            Ok(job) => self.submit_pattern(tool, start, job),
            Err(reason) => reason,
        }
    }

    fn submit_pattern(&mut self, tool: PatternTool, start: Option<PatternStart>, job: Job) -> String {
        if let Err(reason) = ensure_build_worker(&mut self.modifier_worker) {
            self.pending_pattern = None;
            return reason;
        }
        let body = self.pending_pattern.as_ref().unwrap().body;
        let whole_body = self.doc.default_whole_repeat(body);
        let hole = self.pattern_item(body).unwrap();
        if let Stage::Reference(edge) = &self.pending_pattern.as_ref().unwrap().stage {
            let hit = edge.hit;
            let displayed = edge.displayed.clone();
            let item = hole.into_owned();
            let chain_seed = self.doc.feature_seed(item.id);
            let tag = self.doc.new_feature_tag(tool.label());
            let (_, seed) = job.bodies.into_iter().next().unwrap();
            self.modifier_worker.as_ref().unwrap().submit_task(move |engine, stop| {
                let result = (|| {
                    let faces = circular_seed_faces(&item, whole_body);
                    let reference = tool.reference_kind().resolve(&displayed, &seed, hit.mesh_hit(), &item.name, faces, stop)?;
                    let creation = match reference {
                        RepeatReference::AcrossFace(name) => Creation::OnFace(name),
                        RepeatReference::AboutAxis(name) =>
                            Creation::AboutPick { name, angle: SWEEP, count: CIRCULAR_COUNT },
                        RepeatReference::AlongEdge { edge, spacing } =>
                            Creation::LinearEdge { edge, spacing, count: LINEAR_COUNT },
                    };
                    let creation = creation.with_start(start);
                    let recipe = creation.preview(seed, &item, chain_seed, whole_body, tag);
                    let built = engine.build_cancellable(&recipe, stop);
                    Ok(CheckedReference { creation, built })
                })();
                ModifierReply::Pattern(PatternReply {
                    request: job.revision, body, result: PatternResult::Reference(result),
                })
            });
        } else if let (PatternTool::Linear, Kind::Hole { source, at, diameter, sketch: None, radial: None, .. }, false) = (tool,&hole.kind,hole.suppressed) {
            let input = self.doc.item(*source).unwrap();
            let matrix = solid_engine::placement_matrix(input.position,input.rotation);
            let Some(recipe) = self.displayed_solid(*source,true) else { self.pending_pattern = None; return "The hole input has no solid".into(); };
            let (at,diameter,rotation) = (*at,*diameter,hole.rotation);
            let name = hole.pick_names.first().cloned().flatten();
            let cached = self.hole_inputs.get(source)
                .filter(|m| name.is_none() || m.has_topology_for(*source)).cloned();
            self.modifier_worker.as_ref().unwrap().submit_task(move |engine,stop| {
                let (_,seed) = job.bodies.into_iter().next().unwrap();
                let result = engine.build_cancellable(&seed,stop).and_then(|seed_mesh| {
                    let input = match cached.or_else(|| seed_mesh.captured_hole_input(|| Some(recipe.clone())).cloned()) {
                        Some(input) => input,
                        None if name.is_some() => solid_engine::MeshEngine::new().build_cancellable(&recipe,stop)?,
                        None => engine.build_cancellable(&recipe,stop)?,
                    };
                    let choice = solid_engine::HolePlacement::new(&input,matrix,at,name.as_ref())
                        .and_then(|face| face.linear_row(rotation, diameter, start.map_or(LINEAR_COUNT, |s| s.count)));
                    let row = choice.map(|(axis, spacing)| ([Axis::X, Axis::Y, Axis::Z][axis], spacing));
                    Ok(HoleRowSource { mesh: seed_mesh, row })
                });
                ModifierReply::Pattern(PatternReply {
                    request: job.revision, body, result: PatternResult::HoleRow(result),
                })
            });
        } else { submit_body(self.modifier_worker.as_ref().unwrap(), job); }
        format!("Building {}", tool.label())
    }

    pub(super) fn modifier_reply(&mut self, reply: ModifierReply) -> Option<String> {
        let reply = match reply {
            ModifierReply::Finish(reply) => return self.finish_modifier(reply),
            ModifierReply::Pattern(reply) => reply,
        };
        match self.advance_pattern(reply)? {
            Progress::Build(job) => {
                submit_body(self.modifier_worker.as_ref()?, job);
                None
            }
            Progress::Status(message) => Some(message),
        }
    }

    #[cfg(test)]
    fn pattern_job(&mut self, tool: PatternTool, world: Option<WorldPattern>) -> Result<Job, String> {
        self.configured_pattern_job(tool, world, None, None)
    }

    fn configured_pattern_job(&mut self, tool: PatternTool, world: Option<WorldPattern>, start: Option<PatternStart>, axis_click: Option<PickedPart>) -> Result<Job, String> {
        self.pending_pattern = None;
        self.pending_modifier = None;
        let waiting = self.pattern_pick.take().filter(|pick| pick.tool == tool && pick.revision == self.doc.revision());
        let need = || format!("For {}, select a part of its own", tool.label());
        if matches!(tool, PatternTool::Mirror) {
            if let [a,b] = self.inputs().rows()[..] {
                let is_plane = |id| self.doc.item(id).and_then(Item::reference_plane).is_some();
                let (body, plane) = if is_plane(a) { (b,a) } else { (a,b) };
                if is_plane(plane) {
                    let (body, _) = self.attached_repeat_seed(body)?;
                    if !self.doc.item(body).is_some_and(Item::is_body) || !self.can_repeat(body) {
                        return Err("Select a body of its own and one plane for Mirror".into());
                    }
                    self.check_repeat_insertion(body)?;
                    self.doc.check_mirror_plane(body, plane)?;
                    self.doc.check_copy_count(body, 2, true)?;
                    let solid = self.doc.mirror_plane_in_history(body, plane, &self.history.omitted_items()).ok_or("This plane could not be resolved")?;
                    return Ok(self.stage_pattern(body, Stage::Feature(Creation::OnPlane(plane), None), solid, start));
                }
            }
        }
        // A later axis click supplies only the reference. Its face may itself belong to
        // a repeatable feature, so never infer the seed again from that click.
        let (row, body, selector) = if let Some(pick) = waiting {
            (pick.row, pick.seed, pick.selector)
        } else {
            let row = self.repeat_selection().ok_or_else(|| self.repeat_refusal(tool).unwrap_or_else(need))?;
            let (body, selector) = self.attached_repeat_seed(row)?;
            (row, body, selector)
        };
        let item = self.pattern_item(body).filter(|item| item.is_body() && self.can_repeat(body)).ok_or_else(need)?;
        self.check_repeat_insertion(body)?;
        let whole_body = self.doc.default_whole_repeat(body);
        let shown = if self.command_body(body) { body } else { super::combine::root_of(&self.doc, body).ok_or_else(need)?.id };
        let radial = (!whole_body && !item.suppressed).then(|| self.doc.cylinder_hole(body)).flatten();
        let count = start.map_or_else(|| match tool {
            PatternTool::Linear => LINEAR_COUNT,
            PatternTool::Circular if radial.is_some() => 4,
            PatternTool::Circular => CIRCULAR_COUNT,
            PatternTool::Mirror => 2,
        }, |s| s.count);
        let pick = PatternPick { tool, start, revision: self.doc.revision(), row, shown, seed: body, selector };
        let mut candidates = self.inputs().parts().iter().filter(|p| p.body == shown
            && Some(**p) != selector && tool.reference_kind().takes(p.mesh_hit().part));
        if let Some(hit) = axis_click.or_else(|| candidates.next().copied()).filter(|_| world.is_none()) {
            if candidates.next().is_some() {
                if tool == PatternTool::Circular {
                    let question = self.ask_pattern_reference(pick);
                    return Err(format!("Pick one round face or edge for the axis. {question}"));
                }
                return Err("Pick one part to set the plane or direction".into());
            }
            return match self.reference_job(pick, hit) {
                Err(reason) if tool == PatternTool::Circular => {
                    let question = self.ask_pattern_reference(pick);
                    Err(format!("{reason}. {question}"))
                }
                result => result,
            };
        }
        self.doc.check_copy_count(body, count, true)?;
        if self.inputs().subpart_owners().contains(&body) && !self.inputs().parts().iter().any(|p| p.body == body) {
            return Err("The picked part is no longer available. Pick again or select the body.".into());
        }
        if radial.is_some() && tool != PatternTool::Mirror && world.is_none() {
            let name = self.doc.cylinder_hole_name(body).ok_or("The Hole has lost its cylinder")?.clone();
            let creation = if tool == PatternTool::Circular {
                Creation::AboutPick { name, angle: SWEEP, count }
            } else {
                let guide = self.cylinder_hole_guide(body).ok_or("Wait for the Hole’s cylindrical face before making a row")?;
                let Kind::Hole { diameter, .. } = item.kind else { unreachable!() };
                let spacing = start.and_then(|s| s.step).or_else(||
                    guide.row_spacing(diameter, count))
                    .ok_or("There is no room for the copies along the cylinder. Change From end, Count or Size.")?;
                Creation::AlongCylinder { name, spacing, count }
            }.with_start(start);
            let source = self.displayed_solid(body, true).ok_or_else(need)?;
            let solid = creation.preview(source, &item, self.doc.feature_seed(item.id), whole_body, self.doc.new_feature_tag(tool.label()));
            return Ok(self.stage_pattern(body, Stage::Feature(creation, None), solid, None));
        }
        let immediate_mirror = matches!(tool, PatternTool::Mirror) && (!item.kind.repeatable() || radial.is_some());
        let world = if tool == PatternTool::Linear { Some(WorldPattern::Linear) } else { world };
        let Some(world) = world else {
            return Err(self.ask_pattern_reference(pick));
        };
        let source = self.displayed_solid(body, immediate_mirror).ok_or_else(need)?;
        let (stage, solid) = match world {
            WorldPattern::Mirror(plane) if immediate_mirror => {
                let creation = Creation::Mirror { plane, whole_body };
                let solid = creation.preview(source, &item, self.doc.feature_seed(item.id), whole_body, self.doc.new_feature_tag(tool.label()));
                (Stage::Feature(creation, None), solid)
            }
            world => {
                let position = if !matches!(world, WorldPattern::Mirror(_)) && whole_body { [0.; 3] } else { item.position };
                let solid = Solid::Placed { solid: Box::new(source), position, rotation: item.rotation };
                (Stage::Source(world), solid)
            }
        };
        Ok(self.stage_pattern(body, stage, solid, start))
    }

    fn ask_pattern_reference(&mut self, pick: PatternPick) -> String {
        self.begin_visit(false);
        self.pattern_pick = Some(pick);
        self.tool = Tool::Select;
        self.circular_prompt().unwrap_or_else(|| CHOOSE_MIRROR_PLANE.into())
    }

    fn reference_job(&mut self, pick: PatternPick, hit: PickedPart) -> Result<Job, String> {
        if hit.body != pick.shown { return Err("Click the part being patterned".into()); }
        let displayed = self.bodies.get(&hit.body).filter(|b| b.current
            && RepeatReferenceKind::can_use_displayed(&b.mesh, hit.body == pick.seed))
            .ok_or("Wait for the part to rebuild before choosing a plane or direction")?.mesh.clone();
        // A preview of the seed is refined and named by the worker. Refuse a known bad
        // pick now; if refinement refuses it, the same question reopens.
        if pick.tool != PatternTool::Circular || displayed.exact {
            pick.tool.reference_kind().candidate(Some(&displayed), hit.mesh_hit().part)?;
        }
        let count = pick.start.map_or(match pick.tool {
            PatternTool::Linear => LINEAR_COUNT, PatternTool::Circular => CIRCULAR_COUNT, PatternTool::Mirror => 2,
        }, |start| start.count);
        self.doc.check_copy_count(pick.seed, count, true)?;
        let source = self.displayed_solid(pick.seed, true).ok_or("The selected feature has no solid")?;
        let stage = Stage::Reference(ReferencePick { seed: pick, hit, displayed });
        Ok(self.stage_pattern(pick.seed, stage, source, pick.start))
    }

    fn stage_pattern(&mut self, body: ItemId, stage: Stage, solid: Solid, start: Option<PatternStart>) -> Job {
        self.modifier_request += 1;
        self.pending_pattern = Some(Pending { revision: self.doc.revision(), body, stage, start, pick_intent: self.pick_intent });
        Job { revision: self.modifier_request, bodies: vec![(body, solid)] }
    }

    pub(super) fn repeat_baseline(&self, item: &Item) -> Option<ItemId> {
        if item.kind.whole_body() != Some(false) { return None; }
        let mut seed = self.doc.inputs_of(item.id)[0];
        if matches!(item.kind, Kind::Mirror { keep: false, .. }) {
            // Only the replacement feature is applied. Compare it with the untouched stock.
            while seed.kind.whole_body() == Some(false) { seed = self.doc.inputs_of(seed.id)[0]; }
            seed = *self.doc.inputs_of(seed.id).first()?;
        }
        Some(seed.id)
    }

    /// What a row's last build says of it beside its volume, as the row's suffix and the words
    /// for its panel and the status ([`State::counted`]). Only tests ask it this way.
    #[cfg(test)]
    pub(super) fn row_notes(&self, id: ItemId) -> Option<(String, String)> {
        self.copies_cut(id)
    }

    /// The words for each stored edge of this row (a Fillet's, a Chamfer's, a sketch's line)
    /// that its build found with an end it was picked at no longer at it (N-162), from the
    /// row's own body or, for a sketch, from a body built on it. None while the row has failed
    /// (its failure speaks) or is switched off.
    pub(super) fn unheld_end_words(&self, id: ItemId) -> Option<String> {
        self.unheld_notice(id).map(|(_, words)| words)
    }

    /// [`State::unheld_end_words`], with the row's caption (N-180): "ends elsewhere" where an
    /// end of any of its edges has a face still made, else "end face gone", else "edge split"
    /// (a sketch's line following the nearer piece, N-294). The engine reports
    /// the kind.
    fn unheld_notice(&self, id: ItemId) -> Option<(&'static str, String)> {
        let item = self.doc.item(id)?;
        if item.suppressed || self.failures.contains_key(&id) { return None; }
        let own = match self.bodies.get(&id) {
            Some(body) if body.current => Some(&body.mesh.unheld_ends),
            Some(_) => return None,
            None => self.nested_measures.get(&id).map(|m| &m.unheld_ends),
        };
        let mine = |ends: &Vec<solid_engine::UnheldEnd>| ends.iter().any(|u| u.owner == id);
        let ends = own.or_else(|| {
            // A sketch has no body of its own: a body built on it carries its lines.
            self.bodies.values().filter(|b| b.current).map(|b| &b.mesh.unheld_ends)
                .chain(self.nested_measures.values().map(|m| &m.unheld_ends)).find(|e| mine(e))
        })?;
        // One record for each edge, said by the model's one function (N-223).
        let mine: Vec<_> = ends.iter().filter(|u| u.owner == id).cloned().collect();
        let words = self.doc.unheld_words(&mine, true);
        if words.sentences.is_empty() { return None; }
        // "edge split" (N-294): a sketch's line on an edge picked whole that has split, following
        // the nearer piece, with no end of either other kind.
        let kind = if words.elsewhere > 0 { "ends elsewhere" } else if words.gone > 0 { "end face gone" } else { "edge split" };
        // The door (N-171, 2; N-176, 2): a Fillet's or a Chamfer's is Return in Edges; a
        // sketch's, Replace Reference on its line with the same edge. Each keeps the edge as it
        // is now, and the row is plain after it. A split edge's: the piece to follow, clicked
        // (the nearer, to keep it as it is now). A sketch with both (N-316, review AL's
        // eleventh read, finding 4): each sentence is followed by its own door, the sentences
        // of one door together (each in its order) so that each door is said once.
        const SAME: &str = "Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now";
        const PIECE: &str = "Edit Sketch, click its line, press Replace Reference and click the piece it should follow";
        let text = match item.kind {
            Kind::Fillet { .. } | Kind::Chamfer { .. } => format!("{}. Open Edges and press Return to keep it as it is now", words.text()),
            Kind::Sketch(_) => {
                let of = |split: bool| words.sentences.iter().zip(&words.splits).filter(|(_, s)| **s == split)
                    .map(|(w, _)| w.as_str()).collect::<Vec<_>>();
                [(of(false), SAME), (of(true), PIECE)].into_iter().filter(|(said, _)| !said.is_empty())
                    .map(|(said, door)| format!("{}. {door}", said.join(". "))).collect::<Vec<_>>().join(". ")
            }
            _ => words.text(),
        };
        Some((kind, text))
    }

    /// The row's suffix and the words for its panel and the status ([`State::counted`]).
    pub(super) fn copies_cut(&self, id: ItemId) -> Option<(String, String)> {
        self.counted(id).map(|count| (count.caption, count.words))
    }

    /// The row's note as `copies_cut` makes it, classed where it is made (N-165): its count
    /// ([`State::counted_copies`]) and a stored edge it follows found with an end it was picked
    /// at no longer at it ("ends elsewhere", or "end face gone" where no face of that end is
    /// made any more: N-162, N-180). A row with both says both. An edge that ends elsewhere or
    /// whose end face is gone is health: `short` (N-165's first kind).
    pub(super) fn counted(&self, id: ItemId) -> Option<Counted> {
        let count = self.counted_copies(id);
        let unheld = self.unheld_notice(id);
        match (count, unheld) {
            (count, None) => count,
            (None, Some((kind, words))) => Some(Counted { caption: kind.into(), words, short: true }),
            (Some(count), Some((kind, words))) => Some(Counted {
                caption: format!("{}, {kind}", count.caption), words: format!("{}. {words}", count.words), short: true,
            }),
        }
    }

    /// The entries this row made that its last build left out because they have nothing to
    /// cut (`solid_engine::LeftOutCopy`): the row's suffix ("3 of 4 cut") and the words for
    /// its panel and the status ("3 of 4 copies cut. The copy at 90° lands in ..."); short when
    /// fewer were cut than the row makes or a copy was left out, from the counts, not the words.
    fn counted_copies(&self, id: ItemId) -> Option<Counted> {
        let item = self.doc.item(id)?;
        if item.suppressed || self.doc.repeats_nothing(id) { return None; }
        let failed = self.failures.get(&id);
        let (all, holes) = if let Some(error) = failed {
            let (count, left) = error.hole_failure.as_deref()?;
            (left, Some(*count))
        } else {
            let (left, counts) = match self.bodies.get(&id) {
                Some(body) if body.current => (&body.mesh.left_out, &body.mesh.hole_counts),
                Some(_) => return None,
                None => { let m = self.nested_measures.get(&id)?; (&m.left_out, &m.hole_counts) }
            };
            (left, counts.iter().copied().find(|c| c.owner == id))
        };
        let has_left = all.iter().any(|c| c.owner == id);
        let holes = holes.filter(|c| c.owner == id && (c.of > 1 || item.kind.whole_body() == Some(false) || has_left));
        if holes.is_none() {
            // A repeated Extrude Cut, Revolve Cut or Rib: its tools, counted by the build.
            let report = match self.bodies.get(&id) {
                Some(body) => body.mesh.combination,
                None => self.nested_measures.get(&id)?.combination,
            };
            let (cut, of) = report?.copies_cut.filter(|(cut, of)| cut < of)?;
            let unit = if matches!(item.kind, Kind::Hole { .. }) { "holes" } else { "copies" };
            return Some(Counted { caption: format!("{cut} of {of} cut"), words: format!("{cut} of {of} {unit} change the part"), short: true });
        }
        Some(self.hole_count_words(item, holes?, all))
    }

    fn hole_count_words(&self, item: &Item, count: solid_engine::HoleCount, all: &[solid_engine::LeftOutCopy]) -> Counted {
        let solid_engine::HoleCount { cut, of, .. } = count;
        let words = self.omission_words(item, all);
        let short = cut < of || !words.is_empty();
        let mut detail = format!("{cut} of {of} holes cut");
        if !words.is_empty() { detail.push_str(". "); detail.push_str(&words.join(". ")); }
        Counted { caption: format!("{cut} of {of} cut"), words: detail, short }
    }

    fn omission_words(&self, item: &Item, all: &[solid_engine::LeftOutCopy]) -> Vec<String> {
        let id = item.id;
        all.iter().filter(|c| c.owner == id).map(|c| {
            // A copy in an earlier entry's cut: that entry named as the window names it.
            let reason = match c.lands_on {
                Some((owner, slot)) if c.kind == solid_engine::LeftOutKind::Coincides && owner == id =>
                    c.coincides_with(&self.entry_name(item, slot)),
                _ => c.reason.clone(),
            };
            let copy = self.copy_words(item, c.slot);
            match c.point_description() {
                Some(drill) => format!("At {}, {drill} {reason}", copy.trim_end_matches(',').to_lowercase()),
                None => format!("{copy} {reason}"),
            }
        }).collect()
    }

    /// An entry of the row named inside a sentence: the seed by its own name, a copy as
    /// `copy_words` names it.
    fn entry_name(&self, item: &Item, slot: u32) -> String {
        if slot == 0 && !matches!(item.kind, Kind::Hole { .. }) {
            if let Some(seed) = self.doc.inputs_of(item.id).first() { return seed.name.clone(); }
        }
        let words = self.copy_words(item, slot);
        let words = words.trim_end_matches(',');
        let mut chars = words.chars();
        chars.next().map_or_else(String::new, |c| c.to_lowercase().chain(chars).collect())
    }

    fn copy_words(&self, item: &Item, slot: u32) -> String {
        match item.kind {
            Kind::Pattern { pattern: PatternKind::Circular { angle, count, .. } | PatternKind::CircularPick { angle, count }, .. } => {
                let step = angle / f64::from(if angle == 360. { count } else { count.saturating_sub(1).max(1) });
                let angle = step * f64::from(slot);
                // Preserve the ordinal near the seed at the original
                // half-thousandth boundary, independent of number formatting.
                if slot > 0 && (crate::fields::below_half_thousandth(angle) || show_number(angle) == "360") {
                    format!("Copy {}", slot + 1)
                } else {
                    format!("The copy turned {}°", solid_engine::drill_measure(angle))
                }
            }
            Kind::Pattern { pattern: PatternKind::LinearGrid { .. }, .. } => {
                let (row, column) = solid_engine::grid_place(slot);
                format!("The copy in row {}, column {},", row + 1, column + 1)
            }
            Kind::Pattern { .. } => format!("Copy {}", slot + 1),
            Kind::Mirror { .. } if slot == 0 => "The seed position".into(),
            Kind::Mirror { .. } => "The mirrored copy".into(),
            Kind::Hole { sketch: Some(sketch), .. } => {
                let point = match self.doc.item(sketch).map(|i| &i.kind) {
                    Some(Kind::Sketch(s)) => s.point_name(slot),
                    _ => format!("Point {slot}"),
                };
                format!("The hole at {point}")
            }
            _ => "An entry".into(),
        }
    }

    /// The panel's sentence for a feature repeat the tree marks "(X is suppressed)" (seed1,
    /// N-203): what it repeats is switched off, and it makes nothing until that is enabled. None
    /// for a row that is itself suppressed or failed: its own mark speaks.
    pub(crate) fn idle_words(&self, id: ItemId) -> Option<String> {
        let item = self.doc.item(id)?;
        if item.suppressed || self.failures.contains_key(&id) { return None; }
        let off = self.doc.item(self.doc.repeats_nothing_for(id)?)?;
        Some(format!("The repeated feature, {off}, is suppressed: {name} makes nothing until {off} is enabled",
            off = off.name, name = item.name))
    }

    /// The receipt's addition for an edit that left feature repeats with nothing to repeat
    /// (seed1, N-203): those idle now that were not in `before`, named by the row they wait on.
    /// "it" is `subject`, the row the receipt's own words name ("Cut 1 suppressed. Mirror 1
    /// repeats nothing while it is"); any other row is named. Up to three are named; more are
    /// counted.
    pub(crate) fn idle_receipt(&self, before: &[(ItemId, ItemId)], now: &[(ItemId, ItemId)], subject: Option<ItemId>) -> Option<String> {
        let mut groups: Vec<(ItemId, Vec<String>)> = Vec::new();
        for &(row, off) in now {
            if before.iter().any(|&(was, _)| was == row) { continue; }
            let name = self.doc.item(row).map_or(String::new(), |item| item.name.clone());
            match groups.iter_mut().find(|(o, _)| *o == off) {
                Some((_, names)) => names.push(name),
                None => groups.push((off, vec![name])),
            }
        }
        let said: Vec<String> = groups.into_iter().map(|(off, names)| {
            let rows = match names.as_slice() {
                [one] => format!("{one} repeats"),
                [one, two] => format!("{one} and {two} repeat"),
                [one, two, three] => format!("{one}, {two} and {three} repeat"),
                more => format!("{} rows repeat", more.len()),
            };
            let off = if subject == Some(off) { "it is".to_owned() }
                else { format!("{} is suppressed", self.doc.item(off).map_or("", |o| o.name.as_str())) };
            format!("{rows} nothing while {off}")
        }).collect();
        (!said.is_empty()).then(|| said.join(". "))
    }

    pub(super) fn repeat_notice(&self, id: ItemId) -> Option<&'static str> {
        let item = self.doc.item(id)?;
        if item.suppressed || self.failures.contains_key(&id) || item.kind.whole_body() != Some(false)
            || self.doc.repeats_nothing(id) { return None; }
        let (exact, volume, report) = match self.bodies.get(&id) {
            Some(body) if body.current => (body.mesh.exact, body.mesh.shown_volume(0.).value, body.mesh.combination),
            Some(_) => return None,
            None => {
                let m = self.nested_measures.get(&id)?;
                (m.exact, m.volume.value, m.combination)
            }
        };
        let seed = self.doc.inputs_of(id)[0];
        self.repeat_baseline(item).and_then(|baseline| self.nested_measures.get(&baseline))
            .filter(|measured| measured.exact == exact)
            .and_then(|measured| material_notice(&self.doc, seed, measured.volume.value, volume))
            .or_else(|| report.and_then(|report| copy_notice(&self.doc, seed, report)))
    }

    fn advance_pattern(&mut self, reply: PatternReply) -> Option<Progress> {
        if reply.request != self.modifier_request {
            return None;
        }
        let pending = self.pending_pattern.take()?;
        let body = reply.body;
        if body != pending.body || !pending.current(self) {
            return None;
        }
        let tool = pending.tool();
        let item = self.pattern_item(body)?;
        let whole_body = self.doc.default_whole_repeat(body);
        let (stage, result, hole_row) = match (pending.stage, reply.result) {
            (Stage::Reference(reference), PatternResult::Reference(result)) => {
                let CheckedReference { creation, built } = match result {
                    Ok(reference) => reference,
                    Err(error) if tool == PatternTool::Circular => {
                        let prompt = self.ask_pattern_reference(reference.seed);
                        return Some(Progress::Status(format!("{}. {prompt}", error.message.trim_end_matches('.'))));
                    }
                    Err(error) => return Some(Progress::Status(error.message)),
                };
                let fallback = (!matches!(tool, PatternTool::Linear) && !whole_body && reference.hit.body == body)
                    .then_some(reference.displayed);
                (Stage::Feature(creation, fallback), built, None)
            }
            (stage @ Stage::Source(..), PatternResult::HoleRow(result)) => {
                let HoleRowSource { mesh, row } = match result {
                    Ok(source) => source,
                    Err(error) => return Some(Progress::Status(error.message)),
                };
                let Some(row) = row else {
                    return Some(Progress::Status("There is no room for a row on the hole’s face".into()));
                };
                (stage, Ok(mesh), Some(row))
            }
            (stage @ (Stage::Source(..) | Stage::Feature(..)), PatternResult::Body(result)) => (stage, result, None),
            _ => return None,
        };
        // A part with no surviving drill is still stock for a finish, but
        // the designer cannot create a feature repeat of that empty row.
        if let Ok(mesh) = &result {
            if mesh.hole_counts.iter().any(|c| c.owner == body && c.cut == 0) {
                let mut reason = vec![format!("{} cuts no hole", item.name)];
                reason.extend(self.omission_words(&item, &mesh.left_out));
                // These words say the seed row's count themselves (status1, N-139 (a)).
                self.receipt_holds.set(crate::health::Holds { notice: Some(item.id), ..self.receipt_holds.get() });
                return Some(Progress::Status(format!("{} was not made: {}", tool.label(), reason.join(". "))));
            }
        }
        Some(match stage {
            Stage::Reference(_) => unreachable!(),
            Stage::Source(world) => {
                let mesh = match result {
                    Ok(mesh) => mesh,
                    Err(error) => return Some(Progress::Status(error.message)),
                };
                let creation = if let Some((axis, spacing)) = hole_row {
                    Creation::Linear { axis, spacing, count: LINEAR_COUNT }
                } else { Creation::from_source(world, &item, &mesh, whole_body) }.with_start(pending.start);
                let solid = creation.preview(self.displayed_solid(body, true)?, &item, self.doc.feature_seed(item.id), whole_body, self.doc.new_feature_tag(tool.label()));
                let feature_mode = !whole_body;
                let fallback = feature_mode.then_some(mesh);
                Progress::Build(self.stage_pattern(body, Stage::Feature(creation, fallback), solid, None))
            }
            Stage::Feature(creation, fallback) => {
                // Up to Next verifies every drill after the exact Boolean.
                // If a command has used its allowance, let the display worker
                // finish the new row under the normal exact build allowance.
                let wait_for_display = self.doc.cylinder_hole(body).is_some()
                    && result.as_ref().err().is_some_and(BuildError::gave_up_for_time);
                if fallback.is_none() && !wait_for_display {
                    if let Err(error) = result { return Some(Progress::Status(error.message)); }
                }
                let repeatable = item.kind.repeatable();
                let source = item.name.clone();
                let drilled = result.as_ref().ok().and_then(|mesh| mesh.hole_row);
                let coincidence = match (&creation, &item.kind) {
                    (Creation::Circular { .. }, Kind::Hole { .. }) if drilled.is_some_and(|row| row.all_coincide) =>
                        Some(format!("All copies coincide with {source} on the pattern axis")),
                    _ => fallback.as_ref().zip(result.as_ref().ok()).and_then(|(seed, row)|
                        material_notice(&self.doc, &item, seed.volume, row.volume))
                        .or_else(|| {
                            if whole_body { return None; }
                            copy_notice(&self.doc, &item, result.as_ref().ok()?.combination?)
                        }).map(str::to_owned),
                };
                let world = (item.position, item.rotation);
                let parent = self.doc.world_in_parent(body);
                let Some(id) = self.doc.wrap_body(body, |doc| {
                    if parent.is_some() { doc.set_position(body, world.0); doc.set_rotation(body, world.1); }
                    let id = creation.insert(doc, body)?;
                    if let Some((p,r)) = parent { doc.set_position(id,p); doc.set_rotation(id,r); }
                    Some(id)
                }) else {
                    return Some(Progress::Status("The feature could not be created".into()));
                };
                self.select_finished_feature(id);
                if wait_for_display {
                    return Some(Progress::Status(format!("Created {}. Its exact body is still being built",
                        self.doc.item(id)?.name)));
                }
                // A repeat inserted inside a part is measured as a feature, as a new extrusion
                // is: its preview is not the part's body and must not stand in for its own.
                let inner = self.doc.parent_of(id).is_some() && self.rollback_body() != Some(id);
                if let (true, Ok(mesh)) = (inner, &result) {
                    self.cache_measure(id, mesh);
                } else if let Some(error) = self.accept_body(id, result) {
                    if let Some(mesh) = fallback { self.accept_failed_preview(id, mesh); }
                    return Some(Progress::Status(format!("{}. Tick Whole body to copy the part", error.trim_end_matches('.'))));
                }
                let feature = self.doc.item(id)?;
                let mut message = creation.status(&feature.name, &source);
                if self.doc.repeats_nothing(id) {
                    // Made on a row that is off: no copy is claimed and no advice given; the
                    // receipt's addition says why it repeats nothing (seed1, N-242).
                    message = format!("Created {}", feature.name);
                } else if repeatable {
                    if feature.kind.whole_body() == Some(true) {
                        message.push_str(&format!(". Copied the whole body. Untick Whole body to repeat {source}"));
                    } else if let Some(notice) = coincidence {
                        let hint = match creation {
                            Creation::Circular { .. } | Creation::AboutPick { .. } => "Move the pattern centre to separate the copies",
                            Creation::Linear { .. } | Creation::LinearEdge { .. } | Creation::AlongCylinder { .. } => "Change the axis or spacing to move the copies",
                            Creation::Mirror { .. } | Creation::OnFace(_) | Creation::OnPlane(_) => "Change the mirror plane or offset to move the copy",
                        };
                        message = format!("{}: {notice}. {hint}", feature.name);
                    } else {
                        // In the terms the person set: the copies of the row the count they typed
                        // makes (one fewer than the count, which counts the original), whatever
                        // the row drills at each copy; a mirror makes one (review I2, finding 10).
                        // Said as copies, so the number is not read as the panel's Count beside
                        // the holes' count ("repeated 2 times ... 3 of 3 holes cut", smalls2 D.2).
                        let copies = match &feature.kind {
                            Kind::Pattern { pattern, .. } => pattern.count().saturating_sub(1).max(1),
                            _ => 1,
                        };
                        let copies = if copies == 1 { "1 copy".to_owned() } else { format!("{copies} copies") };
                        let word = crate::fields::construction(&feature.kind);
                        let (name, source) = construction_names(&feature.name, &source, word);
                        let what = crate::fields::qualified(format!("{name}: {copies} of {source}"), word);
                        message = format!("{what}. Tick Whole body to copy the part");
                    }
                }
                if self.doc.is_hole_repeater(id) {
                    if let Some((_, holes)) = self.copies_cut(id) {
                        message.push_str(". ");
                        message.push_str(&holes);
                        // The receipt holds this row's count (N-139, a).
                        self.receipt_holds.set(crate::health::Holds { notice: Some(id), ..self.receipt_holds.get() });
                    }
                }
                Progress::Status(message)
            }
        })
    }
}

pub(crate) fn circular_seed_faces(item: &Item, whole_body: bool) -> Option<&[ItemId]> {
    if whole_body { return None; }
    Some(match &item.kind {
        Kind::Hole { .. } => std::slice::from_ref(&item.id),
        Kind::Combine { inputs, .. } => &inputs[1..],
        _ => &[],
    })
}

fn axis_name(axis: Axis) -> &'static str {
    match axis {
        Axis::X => "X",
        Axis::Y => "Y",
        Axis::Z => "Z",
    }
}

pub(super) fn read_axis(text: &str) -> Option<Axis> {
    [Axis::X, Axis::Y, Axis::Z].into_iter().find(|axis| axis_name(*axis).eq_ignore_ascii_case(text))
}

pub(super) fn plane_name(plane: Plane3) -> &'static str {
    match plane {
        Plane3::Xy => "Front",
        Plane3::Xz => "Top",
        Plane3::Yz => "Right",
    }
}

pub(super) fn read_plane(text: &str) -> Option<Plane3> {
    [Plane3::Xy, Plane3::Xz, Plane3::Yz]
        .into_iter()
        .find(|plane| plane_name(*plane).eq_ignore_ascii_case(text))
}

const CENTRE: [&str; 3] = ["Centre X", "Centre Y", "Centre Z"];

pub(super) fn params(item: &Item) -> Vec<(&'static str, String)> {
    match item.kind {
        Kind::Pattern { pattern: PatternKind::Linear { axis, spacing, count }, .. } => vec![
            ("Axis", axis_name(axis).into()),
            ("Spacing", crate::fields::field_number(spacing)),
            ("Count", count.to_string()),
        ],
        Kind::Pattern { pattern: PatternKind::LinearGrid { axis, spacing, count, second }, .. } => vec![
            (if axis.is_some() { "Axis" } else { "Direction" }, axis.map_or("Edge", axis_name).into()),
            ("Spacing", crate::fields::field_number(spacing)),
            ("Count", count.to_string()),
            ("Axis 2", axis_name(second.axis).into()),
            ("Second Spacing", crate::fields::field_number(second.spacing)),
            ("Second Count", second.count.to_string()),
        ],
        Kind::Pattern { pattern: PatternKind::LinearEdge { spacing, count }, .. } => vec![
            ("Direction", "Edge".into()),
            ("Spacing", crate::fields::field_number(spacing)),
            ("Count", count.to_string()),
        ],
        Kind::Pattern { pattern: PatternKind::LinearCylinder { spacing, count }, .. } => vec![
            ("Direction", "Cylinder axis".into()),
            ("Spacing", crate::fields::field_number(spacing)),
            ("Count", count.to_string()),
        ],
        Kind::Pattern { pattern: PatternKind::CircularPick { angle, count }, .. } => vec![
            ("Axis", item.pick_names.first().and_then(Option::as_ref).map_or_else(|| "Missing axis".into(), |n| format!("the axis of {}", n.description))),
            ("Angle", crate::fields::field_number(angle)),
            ("Count", count.to_string()),
        ],
        Kind::Pattern { pattern: PatternKind::Circular { axis, center, angle, count }, .. } => vec![
            ("Axis", axis_name(axis).into()),
            (CENTRE[0], crate::fields::field_number(center[0])),
            (CENTRE[1], crate::fields::field_number(center[1])),
            (CENTRE[2], crate::fields::field_number(center[2])),
            ("Angle", crate::fields::field_number(angle)),
            ("Count", count.to_string()),
        ],
        Kind::Mirror { plane, offset, .. } => {
            vec![("Plane", if item.pick_names.is_empty() { plane_name(plane) } else { "Picked face" }.into()), ("Offset", crate::fields::field_number(offset))]
        }
        _ => Vec::new(),
    }
}

pub(super) fn edit_size(doc: &mut Document, id: ItemId, index: usize, text: &str) -> String {
    match doc.item(id).map(|item| &item.kind) {
        Some(Kind::Pattern { pattern, .. }) => {
            let mut pattern = *pattern;
            match edit_pattern(&mut pattern, index, text) {
                Ok(message) => {
                    if let Some(reason) = pattern.too_close() { return reason; }
                    if let Err(reason) = doc.check_copy_count(id, pattern.count(), false) { return reason; }
                    doc.set_pattern(id, pattern);
                    message
                }
                Err(reason) => reason,
            }
        }
        Some(&Kind::Mirror { mut plane, mut offset, keep, .. }) => {
            let message = match index {
                0 => {
                    let Some(value) = read_plane(text) else {
                        return "Plane must be Front, Top or Right".into();
                    };
                    plane = value;
                    format!("Plane {}", plane_name(plane))
                }
                1 => {
                    let value = match read_value(text, Quantity::Length) {
                        Ok(value) => value,
                        Err(error) => return error.explain(text, || "Offset must be a finite number".into()),
                    };
                    offset = value;
                    format!("Offset {} mm", crate::fields::field_number(offset))
                }
                _ => return "Unknown feature field".into(),
            };
            if index == 0 { doc.set_mirror_plane(id, plane, offset, keep); }
            else { doc.set_mirror(id, plane, offset, keep); }
            message
        }
        _ => "Unknown feature field".into(),
    }
}

fn edit_pattern(pattern: &mut PatternKind, index: usize, text: &str) -> Result<String, String> {
    use PatternKind::{Circular, CircularPick, Linear, LinearCylinder, LinearEdge, LinearGrid};
    if let (CircularPick { angle, count }, 0) = (*pattern, index) {
        let axis = read_axis(text).ok_or("Enter X, Y or Z to replace the picked axis")?;
        *pattern = Circular { axis, center: [0.; 3], angle, count };
        return Ok(format!("Axis {}", axis_name(axis)));
    }
    if let (LinearEdge { spacing, count } | LinearCylinder { spacing, count }, 0) = (*pattern, index) {
        let axis = read_axis(text).ok_or("Enter X, Y or Z to replace the picked edge")?;
        *pattern = Linear { axis, spacing, count };
        return Ok(format!("Axis {}", axis_name(axis)));
    }
    if let (LinearGrid { spacing, count, second, .. }, 0) = (*pattern, index) {
        let axis = read_axis(text).ok_or("Axis must be X, Y or Z")?;
        *pattern = LinearGrid { axis: Some(axis), spacing, count, second };
        return Ok(format!("Axis {}", axis_name(axis)));
    }
    let second_count = matches!(pattern, LinearGrid { .. }) && index == 5;
    Ok(match (pattern, index) {
        (Linear { axis, .. } | Circular { axis, .. }, 0) => {
            *axis = read_axis(text).ok_or("Axis must be X, Y or Z")?;
            format!("Axis {}", axis_name(*axis))
        }
        (LinearGrid { second, .. }, 3) => {
            second.axis = read_axis(text).ok_or("Axis 2 must be X, Y or Z")?;
            format!("Axis 2 {}", axis_name(second.axis))
        }
        (Linear { spacing, .. } | LinearEdge { spacing, .. } | LinearCylinder { spacing, .. } | LinearGrid { spacing, .. }, 1)
        | (LinearGrid { second: PatternDirection { spacing, .. }, .. }, 4) => {
            let message = "Spacing must be a finite, nonzero number";
            let value = read_value(text, Quantity::Length).map_err(|error| error.explain(text, || message.into()))?;
            if value == 0. { return Err(message.into()); }
            *spacing = value;
            format!("Spacing {} mm", crate::fields::field_number(*spacing))
        }
        (Circular { center, .. }, 1..=3) => {
            let coordinate = &mut center[index - 1];
            let label = CENTRE[index - 1];
            *coordinate = read_value(text, Quantity::Length)
                .map_err(|error| error.explain(text, || format!("{label} must be a finite number")))?;
            format!("{label} {} mm", crate::fields::field_number(*coordinate))
        }
        (Circular { angle, .. }, 4) | (CircularPick { angle, .. }, 1) => {
            let message = "Angle must be greater than zero and at most 360 degrees";
            let value = read_value(text, Quantity::Angle).map_err(|error| error.explain(text, || message.into()))?;
            if !(0. < value && value <= SWEEP) { return Err(message.into()); }
            *angle = value;
            crate::fields::qualified(format!("Angle {} degrees", crate::fields::field_number(*angle)), crate::fields::sweep_note(*angle))
        }
        (Linear { count, .. } | LinearEdge { count, .. } | LinearCylinder { count, .. } | LinearGrid { count, .. } | CircularPick { count, .. }, 2)
        | (Circular { count, .. }, 5)
        | (LinearGrid { second: PatternDirection { count, .. }, .. }, 5) => {
            let message = "Count must be a whole number from 2 to 200";
            let value = read_value(text, Quantity::Count).map_err(|error| error.explain(text, || message.into()))?;
            if !(2. ..=200.).contains(&value) { return Err(message.into()); }
            *count = value as u32;
            let label = if second_count { "Second Count" } else { "Count" };
            format!("{label} {count}")
        }
        _ => return Err("Unknown feature field".into()),
    })
}

pub(super) fn set_second_direction(doc: &mut Document, id: ItemId, enabled: bool) -> Option<String> {
    let Kind::Pattern { pattern, .. } = doc.item(id)?.kind else { return None; };
    let (axis, spacing, count) = match pattern {
        PatternKind::Linear { axis, spacing, count } if enabled => (Some(axis), spacing, count),
        PatternKind::LinearEdge { spacing, count } if enabled => (None, spacing, count),
        PatternKind::LinearGrid { axis, spacing, count, .. } if !enabled => (axis, spacing, count),
        _ => return None,
    };
    let pattern = if enabled {
        let axis2 = if axis == Some(Axis::Z) { Axis::X } else { Axis::Z };
        PatternKind::LinearGrid { axis, spacing, count, second: PatternDirection {
            axis: axis2, spacing: spacing.abs(), count: 2,
        } }
    } else if let Some(axis) = axis {
        PatternKind::Linear { axis, spacing, count }
    } else {
        PatternKind::LinearEdge { spacing, count }
    };
    if let Err(reason) = doc.check_copy_count(id, pattern.count(), false) { return Some(reason); }
    if !doc.set_pattern(id, pattern) { return Some("The pattern direction could not be changed.".into()); }
    Some(if enabled { "Set Axis 2, Second Spacing and Second Count for the grid." }
        else { "The pattern now has one direction." }.into())
}

pub(super) fn set_keep_original(doc: &mut Document, id: ItemId, keep: bool) -> Option<String> {
    let Kind::Mirror { plane, offset, whole_body, .. } = doc.item(id)?.kind else { return None };
    if let Err(reason) = doc.check_copy_count(id, if keep { 2 } else { 1 }, false) { return Some(reason); }
    doc.set_mirror(id, plane, offset, keep);
    Some(match (whole_body, keep) {
        (true, true) => "Keep the original body",
        (true, false) => "Only the mirrored body",
        (false, true) => "Keep the original feature",
        (false, false) => "Only the mirrored feature",
    }.into())
}

#[cfg(test)]
impl From<solid_engine::Built> for PatternReply {
    fn from(batch: solid_engine::Built) -> Self {
        let (body, result) = batch.bodies.into_iter().next().expect("test pattern job builds one body");
        Self { request: batch.revision, body, result: PatternResult::Body(result) }
    }
}

#[cfg(test)]
mod tests;
