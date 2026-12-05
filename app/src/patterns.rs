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
pub(super) struct MirrorPick {
    revision: u64,
    row: ItemId,
    shown: ItemId,
    selector: Option<PickedPart>,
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

#[derive(Clone)]
enum Creation {
    Linear { axis: Axis, spacing: f64, count: u32 },
    LinearEdge { edge: solid_engine::StraightEdge, spacing: f64, count: u32 },
    AlongCylinder { name: PickName, spacing: f64, count: u32 },
    Circular { on_axis: bool, angle: f64, count: u32 },
    Mirror { plane: Plane3, whole_body: bool },
    OnFace(PickName),
    OnPlane(ItemId),
    AboutPick { name: PickName, angle: f64, count: u32 },
}

impl Creation {
    fn from_source(tool: PatternTool, item: &Item, mesh: &Mesh, whole_body: bool, mirror_plane: Option<Plane3>) -> Self {
        // For whole-body copies the measured mesh includes rotation only. Feature rows use its width.
        let min = mesh.min.map(f64::from);
        let max = mesh.max.map(f64::from);
        match tool {
            PatternTool::Linear => {
                let width = max[0] - min[0];
                let spacing = if whole_body { (width + 10.).ceil() }
                    else { (width / 6.).round().max(1.) };
                Self::Linear { axis: Axis::X, spacing, count: LINEAR_COUNT }
            }
            PatternTool::Circular => Self::Circular {
                angle: SWEEP, count: CIRCULAR_COUNT,
                on_axis: [0, 2].into_iter().all(|i| {
                    let middle = (min[i] + max[i]) * 0.5 + item.position[i];
                    let tolerance = f64::from(f32::EPSILON) * min[i].abs().max(max[i].abs());
                    middle.abs() <= tolerance
                }),
            },
            PatternTool::Mirror => Self::Mirror { plane: mirror_plane.expect("chosen mirror plane"), whole_body },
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

    fn preview(&self, source: Solid, item: &Item, whole_body: bool, mut tag: solid_engine::NodeTag) -> Solid {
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
            Self::Circular { angle, count, .. } => (Kind::Pattern { source: item.id, whole_body,
                pattern: PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle, count } }, None),
            Self::Mirror { plane, whole_body } => (Kind::Mirror { source: item.id, whole_body, plane, offset: 0., keep: true }, None),
        };
        tag.set_display_up([0.,1.,0.]);
        kind.repeated_by(item, source, pick.cloned(), Some(tag.item))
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
            Self::Circular { angle, count, .. } => doc.pattern(
                body,
                PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle, count },
            ),
            Self::Mirror { plane, whole_body } => doc.mirror_with_mode(body, plane, 0., true, whole_body),
        }
    }

    fn status(&self, name: &str, source: &str) -> String {
        match *self {
            Self::OnPlane(_) => format!("{name}: {source} across the picked plane, keeping the original"),
            Self::OnFace(_) => format!("{name}: {source} across the picked face, keeping the original"),
            Self::AboutPick { count, .. } => format!("{name}: {count} of {source} about the picked axis"),
            Self::AlongCylinder { spacing, count, .. } => format!(
                "{name}: {count} of {source} along the cylinder axis, {} mm apart", show_number(spacing)
            ),
            Self::LinearEdge { spacing, count, .. } => format!(
                "{name}: {count} of {source} along the picked edge, {} mm apart", show_number(spacing)
            ),
            Self::Linear { axis, spacing, count } => {
                format!("{name}: {count} of {source} along {axis:?}, {} mm apart", show_number(spacing),)
            }
            Self::Circular { on_axis, angle, count } => {
                let mut message = format!(
                    "{name}: {count} of {source} about Y through the world origin, over {angle} degrees",
                );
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

#[derive(Clone)]
struct ReferencePick {
    tool: PatternTool,
    hit: super::PickedPart,
    displayed: Arc<Mesh>,
}

enum Stage {
    Reference(ReferencePick),
    Source(PatternTool, Option<Plane3>),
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
            Stage::Reference(ref pick) => pick.tool,
            Stage::Source(tool, _) => tool,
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

impl ReferencePick {
    fn build(&self, seed: Solid, item: &Item, whole: bool, tag: solid_engine::NodeTag,
        start: Option<PatternStart>, engine: &mut dyn Engine, stop: &dyn Fn() -> bool,
    ) -> Result<CheckedReference, BuildError> {
        let reference = self.tool.reference_kind().resolve(&self.displayed, &seed, self.hit.mesh_hit(), whole, stop)?;
        let creation = match reference {
            RepeatReference::AcrossFace(name) => Creation::OnFace(name),
            RepeatReference::AboutAxis(name) => Creation::AboutPick { name, angle: SWEEP, count: CIRCULAR_COUNT },
            RepeatReference::AlongEdge { edge, spacing } => Creation::LinearEdge { edge, spacing, count: LINEAR_COUNT },
        }.with_start(start);
        let recipe = creation.preview(seed, item, whole, tag);
        let built = engine.build_cancellable(&recipe, stop);
        Ok(CheckedReference { creation, built })
    }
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
    pub(super) fn sync_mirror_pick(&self, cx: &mut Cx) {
        self.ui.view(cx, ids!(mirror_choice)).set_visible(cx, self.s.mirror_waiting());
    }

    /// Leaves the wait for a mirror plane. True when there was one.
    pub(super) fn cancel_mirror_pick(&mut self, cx: &mut Cx) -> bool {
        let Some(_) = self.s.mirror_pick.take() else { return false };
        self.refresh_scene_selection(cx);
        true
    }

    pub(super) fn mirror_choice_actions(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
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
        let Some(pending) = self.s.mirror_pick.filter(|_| self.s.mirror_waiting()) else { return false; };
        if !self.s.doc.item(id).is_some_and(|i| i.reference_plane().is_some()) { return false; }
        self.s.set_tool_rows(vec![pending.row, id]);
        self.mirror_chosen(cx, None);
        true
    }

    pub(super) fn mirror_face(&mut self, cx: &mut Cx, hit: PickedPart) {
        let Some(pending) = self.s.mirror_pick.filter(|_| self.s.mirror_waiting()) else { return; };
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

    pub(super) fn mirror_pick_prompt(&mut self, cx: &mut Cx) {
        self.status(cx, CHOOSE_MIRROR_PLANE);
    }

    pub(super) fn mirror_chosen(&mut self, cx: &mut Cx, plane: Option<Plane3>) {
        let message = self.s.start_pattern_on(PatternTool::Mirror, plane);
        self.status(cx, &message);
        self.document_changed(cx);
    }
}

impl State {
    pub(super) fn mirror_waiting(&self) -> bool {
        self.mirror_pick.is_some_and(|pick| pick.revision == self.doc.revision())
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
        self.start_pattern_on(tool, None)
    }

    pub(super) fn start_configured_pattern(&mut self, tool: PatternTool, start: PatternStart) -> String {
        self.build_pattern(tool, None, Some(start))
    }

    pub(super) fn start_pattern_on(&mut self, tool: PatternTool, plane: Option<Plane3>) -> String {
        self.build_pattern(tool, plane, None)
    }

    fn build_pattern(&mut self, tool: PatternTool, plane: Option<Plane3>, start: Option<PatternStart>) -> String {
        let job = if let Some(start) = start { self.configured_pattern_job(tool, plane, Some(start)) }
            else { self.pattern_job(tool, plane) };
        match job {
            Ok(job) => {
                if let Err(reason) = ensure_build_worker(&mut self.modifier_worker) {
                    self.pending_pattern = None;
                    return reason;
                }
                let body = self.pending_pattern.as_ref().unwrap().body;
                let whole_body = self.doc.default_whole_repeat(body);
                let hole = self.pattern_item(body).unwrap();
                let stage = &self.pending_pattern.as_ref().unwrap().stage;
                if let Stage::Reference(edge) = stage {
                    let reference = edge.clone();
                    let item = hole.into_owned();
                    let tag = self.doc.new_feature_tag(tool.label());
                    let (_, seed) = job.bodies.into_iter().next().unwrap();
                    self.modifier_worker.as_ref().unwrap().submit_task(move |engine, stop| {
                        let result = reference.build(seed, &item, whole_body, tag, start, engine, stop);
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
            Err(reason) => reason,
        }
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

    fn pattern_job(&mut self, tool: PatternTool, mirror_plane: Option<Plane3>) -> Result<Job, String> {
        self.configured_pattern_job(tool, mirror_plane, None)
    }

    fn configured_pattern_job(&mut self, tool: PatternTool, mirror_plane: Option<Plane3>, start: Option<PatternStart>) -> Result<Job, String> {
        self.pending_pattern = None;
        self.pending_modifier = None;
        self.mirror_pick = None;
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
        let row = self.repeat_selection().ok_or_else(|| self.repeat_refusal(tool).unwrap_or_else(need))?;
        let (body, selector) = self.attached_repeat_seed(row)?;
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
        self.doc.check_copy_count(body, count, true)?;
        let mut candidates = self.inputs().parts().iter().filter(|pick| pick.body == shown
            && Some(**pick) != selector && tool.reference_kind().takes(pick.mesh_hit().part));
        if let Some(&hit) = candidates.next().filter(|_| mirror_plane.is_none()) {
            if candidates.next().is_some() { return Err("Pick one part to set the plane or direction".into()); }
            let displayed = self.bodies.get(&shown).filter(|built| built.current && (RepeatReferenceKind::can_use_displayed(&built.mesh, shown == body)))
                .ok_or("Wait for the part to rebuild before choosing a plane or direction")?.mesh.clone();
            tool.reference_kind().candidate(Some(&displayed), hit.mesh_hit().part)?;
            let source = self.displayed_solid(body, true).ok_or_else(need)?;
            let stage = Stage::Reference(ReferencePick { tool, hit, displayed });
            return Ok(self.stage_pattern(body, stage, source, start));
        }
        if self.inputs().subpart_owners().contains(&body) && !self.inputs().parts().iter().any(|p| p.body == body) {
            return Err("The picked part is no longer available. Pick again or select the body.".into());
        }
        if radial.is_some() && tool != PatternTool::Mirror {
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
            let solid = creation.preview(source, &item, whole_body, self.doc.new_feature_tag(tool.label()));
            return Ok(self.stage_pattern(body, Stage::Feature(creation, None), solid, None));
        }
        let immediate_mirror = matches!(tool, PatternTool::Mirror) && (!item.kind.repeatable() || radial.is_some());
        if matches!(tool, PatternTool::Mirror) && mirror_plane.is_none() {
            self.begin_visit(false);
            self.mirror_pick = Some(MirrorPick { revision: self.doc.revision(), row, shown, selector });
            self.tool = Tool::Select;
            return Err(CHOOSE_MIRROR_PLANE.into());
        }
        let source = self.displayed_solid(body, immediate_mirror).ok_or_else(need)?;
        let (stage, solid) = match tool {
            PatternTool::Mirror if immediate_mirror => {
                let creation = Creation::Mirror { plane: mirror_plane.unwrap(), whole_body };
                let solid = creation.preview(source, &item, whole_body, self.doc.new_feature_tag(tool.label()));
                (Stage::Feature(creation, None), solid)
            }
            tool => {
                let position = if !matches!(tool, PatternTool::Mirror) && whole_body { [0.; 3] } else { item.position };
                let solid = Solid::Placed { solid: Box::new(source), position, rotation: item.rotation };
                (Stage::Source(tool, mirror_plane), solid)
            }
        };
        Ok(self.stage_pattern(body, stage, solid, start))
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

    /// The entries this row made that its last build left out because they have nothing to
    /// cut (`solid_engine::LeftOutCopy`): the row's suffix ("3 of 4 cut") and the words for
    /// its panel and the status ("3 of 4 copies cut. The copy at 90° lands in ...").
    pub(super) fn copies_cut(&self, id: ItemId) -> Option<(String, String)> {
        let item = self.doc.item(id)?;
        if item.suppressed { return None; }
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
            return Some((format!("{cut} of {of} cut"), format!("{cut} of {of} {unit} change the part")));
        }
        Some(self.hole_count_words(item, holes?, all))
    }

    fn hole_count_words(&self, item: &Item, count: solid_engine::HoleCount, all: &[solid_engine::LeftOutCopy]) -> (String, String) {
        let solid_engine::HoleCount { cut, of, .. } = count;
        let words = self.omission_words(item, all);
        let mut detail = format!("{cut} of {of} holes cut");
        if !words.is_empty() { detail.push_str(". "); detail.push_str(&words.join(". ")); }
        (format!("{cut} of {of} cut"), detail)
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
                // Use the ordinal when the panel displays the seed angle.
                if slot > 0 && matches!(show_number(angle).as_str(), "0" | "360") {
                    format!("Copy {}", slot + 1)
                } else {
                    format!("The copy turned {}°", solid_engine::drill_measure(angle))
                }
            }
            Kind::Pattern { pattern: PatternKind::LinearGrid { .. }, .. } => format!("The copy in row {}, column {},", slot / 200 + 1, slot % 200 + 1),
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

    pub(super) fn repeat_notice(&self, id: ItemId) -> Option<&'static str> {
        let item = self.doc.item(id)?;
        if item.suppressed || self.failures.contains_key(&id) || item.kind.whole_body() != Some(false) { return None; }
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
        let item = self.pattern_item(body)?;
        let whole_body = self.doc.default_whole_repeat(body);
        let tool = pending.tool();
        let (stage, result, hole_row) = match (pending.stage, reply.result) {
            (Stage::Reference(reference), PatternResult::Reference(result)) => {
                let CheckedReference { creation, built } = match result {
                    Ok(reference) => reference,
                    Err(error) => return Some(Progress::Status(error.message)),
                };
                let fallback = (!matches!(reference.tool, PatternTool::Linear) && !whole_body && reference.hit.body == body)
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
                return Some(Progress::Status(format!("{} was not made: {}", tool.label(), reason.join(". "))));
            }
        }
        Some(match stage {
            Stage::Reference(_) => unreachable!(),
            Stage::Source(tool, plane) => {
                let mesh = match result {
                    Ok(mesh) => mesh,
                    Err(error) => return Some(Progress::Status(error.message)),
                };
                let creation = if let Some((axis, spacing)) = hole_row {
                    Creation::Linear { axis, spacing, count: LINEAR_COUNT }
                } else { Creation::from_source(tool, &item, &mesh, whole_body, plane) }.with_start(pending.start);
                let seed = self.displayed_solid(body, true)?;
                let solid = creation.preview(seed, &item, whole_body, self.doc.new_feature_tag(tool.label()));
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
                if repeatable {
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
                        let repeats = match &feature.kind {
                            Kind::Pattern { pattern, .. } if pattern.count() > 2 => format!("{} times", pattern.count() - 1),
                            _ => "once".into(),
                        };
                        message = format!("{}: {source} repeated {repeats}. Tick Whole body to copy the part", feature.name);
                    }
                }
                if self.doc.is_hole_repeater(id) {
                    if let Some((_, holes)) = self.copies_cut(id) {
                        message.push_str(". ");
                        message.push_str(&holes);
                    }
                }
                Progress::Status(message)
            }
        })
    }
}

fn axis_name(axis: Axis) -> &'static str {
    match axis {
        Axis::X => "X",
        Axis::Y => "Y",
        Axis::Z => "Z",
    }
}

fn read_axis(text: &str) -> Option<Axis> {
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
            ("Spacing", show_number(spacing)),
            ("Count", count.to_string()),
        ],
        Kind::Pattern { pattern: PatternKind::LinearGrid { axis, spacing, count, second }, .. } => vec![
            (if axis.is_some() { "Axis" } else { "Direction" }, axis.map_or("Edge", axis_name).into()),
            ("Spacing", show_number(spacing)),
            ("Count", count.to_string()),
            ("Axis 2", axis_name(second.axis).into()),
            ("Second Spacing", show_number(second.spacing)),
            ("Second Count", second.count.to_string()),
        ],
        Kind::Pattern { pattern: PatternKind::LinearEdge { spacing, count }, .. } => vec![
            ("Direction", "Edge".into()),
            ("Spacing", show_number(spacing)),
            ("Count", count.to_string()),
        ],
        Kind::Pattern { pattern: PatternKind::LinearCylinder { spacing, count }, .. } => vec![
            ("Direction", "Cylinder axis".into()),
            ("Spacing", show_number(spacing)),
            ("Count", count.to_string()),
        ],
        Kind::Pattern { pattern: PatternKind::CircularPick { angle, count }, .. } => vec![
            ("Axis", "Picked axis".into()),
            ("Angle", show_number(angle)),
            ("Count", count.to_string()),
        ],
        Kind::Pattern { pattern: PatternKind::Circular { axis, center, angle, count }, .. } => vec![
            ("Axis", axis_name(axis).into()),
            (CENTRE[0], show_number(center[0])),
            (CENTRE[1], show_number(center[1])),
            (CENTRE[2], show_number(center[2])),
            ("Angle", show_number(angle)),
            ("Count", count.to_string()),
        ],
        Kind::Mirror { plane, offset, .. } => {
            vec![("Plane", if item.pick_names.is_empty() { plane_name(plane) } else { "Picked face" }.into()), ("Offset", show_number(offset))]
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
                    format!("Offset {} mm", show_number(offset))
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
            format!("Spacing {} mm", show_number(*spacing))
        }
        (Circular { center, .. }, 1..=3) => {
            let coordinate = &mut center[index - 1];
            let label = CENTRE[index - 1];
            *coordinate = read_value(text, Quantity::Length)
                .map_err(|error| error.explain(text, || format!("{label} must be a finite number")))?;
            format!("{label} {} mm", show_number(*coordinate))
        }
        (Circular { angle, .. }, 4) | (CircularPick { angle, .. }, 1) => {
            let message = "Angle must be greater than zero and at most 360 degrees";
            let value = read_value(text, Quantity::Angle).map_err(|error| error.explain(text, || message.into()))?;
            if !(0. < value && value <= SWEEP) { return Err(message.into()); }
            *angle = value;
            format!("Angle {} degrees", show_number(*angle))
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
