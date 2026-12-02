//! Sketch editing sessions, feature commands and the world frame shared by drawing and input.
use super::*;
use solid_engine::{Job, Outline, Solid};
use solid_model::{Kind, OutlineId, Sketch};
use solid_viewport::{
    math::{IDENTITY, M34},
    SketchLook, SketchPlane,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Feature {
    Extrude,
    Cut,
    Revolve,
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
    pub pending_copy: Option<sketch_copies::CopyTool>,
    pub last_fillet: Option<(u32, f64)>,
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

fn loose_lines(sk: &Sketch) -> impl Iterator<Item = (u32, [u32; 2])> + '_ {
    loose_curves(sk).filter_map(|(id, curve)| match curve {
        solid_engine::Curve::Line { a, b } => Some((id, [a, b])),
        _ => None,
    })
}

pub fn axis_field(doc: &Document, kind: &Kind) -> Option<String> {
    let Kind::Revolve { sketch, axis, .. } = kind else { return None };
    Some(axis.and_then(|id| doc.sketch_curve_name(*sketch, id)).unwrap_or_else(|| "vertical".into()))
}

pub fn edit_axis(doc: &mut Document, feature: ItemId, sketch_id: ItemId, text: &str) -> String {
    let axis = if text.eq_ignore_ascii_case("vertical") {
        None
    } else {
        let found = loose_lines(sketch(doc, sketch_id).unwrap()).map(|(id, _)| id)
            .find(|&id| doc.sketch_curve_name(sketch_id, id).is_some_and(|n| n.eq_ignore_ascii_case(text)));
        if found.is_none() { return "Enter the name of a loose line of this sketch, or vertical".into(); }
        found
    };
    match doc.set_revolve_axis(feature, axis) {
        Ok(()) => format!("Axis {}", axis_field(doc, &doc.item(feature).unwrap().kind).unwrap()),
        Err(reason) => reason,
    }
}

pub fn world_matrix(doc: &Document, id: ItemId) -> M34 {
    world_matrix_from(doc,id,None)
}
fn world_matrix_from(doc:&Document, mut id:ItemId, mut frame:Option<&solid_engine::SketchFrame>) -> M34 {
    let mut world = IDENTITY;
    while let Some(item) = doc.item(id) {
        let (p,r)=frame.take().map_or((item.position,item.rotation),|f|(f.position,f.rotation));
        let parent = solid_engine::placement_matrix(p,r);
        world = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                (0..3).map(|k| parent[i][k] * world[k][j]).sum::<f64>() + if j == 3 { parent[i][3] } else { 0. }
            })
        });
        let Some(next) = doc.parent_of(id) else { break };
        id = next;
    }
    world
}
// Placement for a newly inserted world-space tool under the stock’s old parent.
pub(super) fn world_in_parent(doc: &Document, body: ItemId) -> Option<([f64;3], [f64;3])> {
    let m = world_matrix(doc, doc.parent_of(body)?);
    let inverse = std::array::from_fn(|i| std::array::from_fn(|j| if j < 3 { m[j][i] }
        else { -(0..3).map(|k| m[k][i]*m[k][3]).sum::<f64>() }));
    Some(solid_engine::placement_from_matrix(inverse))
}

pub fn sketch_plane(m: M34, plane: Plane) -> SketchPlane {
    let (u, v, _) = solid_engine::plane_axes(plane);
    let rotate = |p: [f64; 3]| std::array::from_fn(|i| (0..3).map(|k| m[i][k] * p[k]).sum());
    SketchPlane {
        origin: m.map(|row| row[3]),
        u: rotate(u),
        v: rotate(v),
    }
}

pub(super) fn extrude_warning(profile: &solid_engine::Profile) -> Option<String> {
    profile.overlap_reason().map(|reason| format!("{reason}: Extrude will refuse this sketch"))
}

pub(super) fn cut_tool(doc: &Document, id: ItemId) -> bool {
    doc.parent_of(id).and_then(|p| doc.item(p)).is_some_and(|p|
        matches!(&p.kind, Kind::Combine { mode: CombineMode::Cut, inputs } if inputs[1..].contains(&id)))
}

fn removes_material(before:&solid_engine::Mesh,after:&solid_engine::Mesh,cutter_volume:f64) -> bool {
    before.exact==after.exact && before.volume-after.volume>(cutter_volume*1e-9).max(8.*f64::EPSILON*before.volume)
}

impl State {
    pub(super) fn sketch_matrix(&self,id:ItemId) -> M34 {
        let base = self.doc.base_plane_sketch_frame(id);
        let frame = base.as_ref().or_else(|| self.sketch_frames.get(&id).filter(|_| self.doc.sketch_has_support(id)));
        world_matrix_from(&self.doc,id,frame)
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
            on_picked_face: false,
            picked: vec![],
            drag: None,
            last_fillet: None,
            pending_copy: None,
            angle_corners: None,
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
        } else if self.doc.sketch_stock(e.id).is_some() {
            "Extrude adds to the support body. Choose Separate body for a new part"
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
                    | Command::Sketch(SketchCommand::Feature(_) | SketchCommand::Sections(_))
                    | Command::Sketch(SketchCommand::New(_))
                    | Command::Sketch(SketchCommand::Edit)
                    | Command::Tool(_)
                    | Command::Duplicate
                    | Command::SelectAll
                    | Command::Discard(Discard::New | Discard::Open)
            )
    }
    pub fn sketch_look(&self, id: ItemId) -> Option<SketchLook> {
        sketch(&self.doc, id)?;
        if self.failures.contains_key(&id) && sketch(&self.doc,id)?.part_curves.is_empty() { return None; }
        if self.editor.as_ref().is_some_and(|e| e.id == id) {
            return Some(SketchLook::Active);
        }
        let parent = self.doc.parent_of(id);
        (parent.is_none() || self.selection.contains(&id) || parent.is_some_and(|f| self.selection.contains(&f)))
            .then_some(SketchLook::Idle)
    }
    fn root_sketch(&self, id: ItemId) -> Option<&Sketch> {
        sketch(&self.doc, id).filter(|s| !s.outlines.is_empty() && self.doc.parent_of(id).is_none())
    }
    pub(super) fn cut_selection(&self, profile: ItemId, base: ItemId) -> bool {
        self.selection == [profile, base]
            || self.selection == [base, profile]
            || self.selection == [profile] && self.doc.sketch_stock(profile).is_some_and(|(id, _)| id == base)
    }

    // Validate the actual attached cutter after resolving its plane on the worker.
    fn start_face_cut(&mut self, profile: ItemId, base: ItemId) -> String {
        let doc = self.doc.build_snapshot();
        let omitted = self.history.omitted_items();
        let revision = self.doc.revision();
        self.pending_cut = Some((revision, profile, base));
        self.cut_worker
            .get_or_insert_with(build_worker)
            .submit_task(move |_, stop| {
                use solid_engine::{BuildError, Engine};
                let validate = || {
                    let mut engine = MeshEngine::new();
                    let stock = doc.history_recipe(base, false, &omitted).ok_or_else(|| BuildError {
                        message: "Select a body for Extrude Cut".into(),
                    })?;
                    let mut reason = BuildError {
                        message: "Extrude Cut would not remove any material. Move the sketch onto the body.".into(),
                    };
                    let inward = doc.sketch_stock(profile).is_some_and(|(id, _)| id == base);
                    let directions: &[bool] = if inward { &[true] } else { &[false, true] };
                    for &below in directions {
                        let mut candidate = doc.build_snapshot();
                        let (root, _) = candidate
                            .extrude_on_body(CombineMode::Cut, base, profile, if below { -10. } else { 10. })
                            .map_err(|message| BuildError { message })?;
                        let cut = candidate.history_recipe(root, false, &omitted).unwrap();
                        let after = match engine.build_cancellable(&cut, stop) {
                            Ok(mesh) => mesh,
                            Err(err) => {
                                reason = err;
                                continue;
                            }
                        };
                        let before = if after.exact {
                            engine.build_cancellable(&stock, stop)?
                        } else {
                            MeshEngine::mesh_only().build_cancellable(&stock, stop)?
                        };
                        let cutter = 10.
                            * solid_engine::sketch_mesh(
                                &doc.profile_of(profile).unwrap(),
                                features::sketch(&doc, profile).unwrap().plane,
                            )
                            .map_or(0., |s| s.area);
                        if removes_material(&before, &after, cutter) {
                            return Ok((u64::from(below), after));
                        }
                    }
                    Err(reason)
                };
                let answer = match validate() {
                    Ok((below, mesh)) => (below, Ok(mesh)),
                    Err(e) => (u64::MAX, Err(e)),
                };
                solid_engine::Built {
                    revision,
                    bodies: vec![answer],
                }
            });
        "Building Extrude Cut".into()
    }
    fn start_cut(&mut self, profile: ItemId, base: ItemId) -> String {
        if self.doc.sketch_has_support(profile) { return self.start_face_cut(profile,base); }
        use solid_viewport::math::{cross, dot, sub};
        let sk = self.doc.item(profile).unwrap();
        let matrix = world_matrix(&self.doc, base);
        let base_placement = solid_engine::placement_from_matrix(matrix);
        let sketch_placement = (sk.position, sk.rotation);
        let plane = self.root_sketch(profile).unwrap().plane;
        let frame = sketch_plane(world_matrix(&self.doc, profile), plane);
        let origin = sub(matrix.map(|row| row[3]), frame.origin);
        let to_plane = [frame.u, frame.v, cross(frame.u, frame.v)].map(|axis| {
            std::array::from_fn(|j| if j == 3 { dot(axis, origin) } else { dot(axis, matrix.map(|row| row[j])) })
        });
        let Some(source) = self.displayed_solid(base, false) else { return "The selected body has no solid".into() };
        let cached = self.bodies.get(&base).filter(|b| b.current).map(|b| b.mesh.clone());
        let outline = self.doc.profile_of(profile).unwrap();
        let revision = self.doc.revision();
        self.pending_cut = Some((revision, profile, base));
        self.cut_worker.get_or_insert_with(build_worker).submit_task(move |engine, stop| {
            let material = cached.map(Ok).unwrap_or_else(|| engine.build_cancellable(&source, stop));
            let mesh = match material {
                Ok(mesh) => mesh,
                Err(error) => return solid_engine::Built { revision, bodies: vec![(u64::MAX, Err(error))] },
            };
            let material = solid_engine::material_sides(&mesh, to_plane, &outline);
            let directions: &[bool] = match material {
                Some([true, false]) => &[true],
                Some([false, true]) => &[false],
                // On an ambiguous section, test actual subtraction beneath
                // this outline. Prefer the sketch normal when both sides cut.
                _ => &[false, true],
            };
            let placed = |solid, (position, rotation)| Solid::Placed { solid: Box::new(solid), position, rotation };
            let base = placed(source, base_placement);
            let depth = 10.;
            let cutter_volume = solid_engine::sketch_mesh(&outline, plane).map_or(0., |s| s.area * depth);
            let mut validator = MeshEngine::new();
            let mut failure = solid_engine::BuildError {
                message: "Extrude Cut would not remove any material. Move the sketch onto the body.".into()
            };
            for &below in directions {
                if stop() { break; }
                let tool = Solid::Extrude { profile: outline.clone(), plane, height: if below { -depth } else { depth }, both: false };
                let cut = Solid::Boolean { mode: solid_engine::BoolMode::Difference,
                    a: Box::new(base.clone()), tools: vec![placed(placed(tool, sketch_placement), ([0.;3], [0.;3]))] };
                let result = match solid_engine::Engine::build_cancellable(&mut validator, &cut, stop) {
                    Ok(result) => result,
                    Err(e) => { failure = e; continue; }
                };
                // A difference between exact and faceted mass is not material
                // removed. Compare like with like even during refinement.
                let reference = if mesh.exact == result.exact { Ok(mesh.clone()) }
                    else if result.exact { solid_engine::Engine::build_cancellable(&mut validator, &base, stop) }
                    else { solid_engine::Engine::build_cancellable(&mut MeshEngine::mesh_only(), &base, stop) };
                match reference {
                    Ok(before) if removes_material(&before,&result,cutter_volume) => {
                        return solid_engine::Built { revision, bodies: vec![(u64::from(below), Ok(result))] };
                    }
                    Err(e) => failure = e,
                    _ => {}
                }
            }
            solid_engine::Built { revision, bodies: vec![(u64::MAX, Err(failure))] }
        });
        "Building Extrude Cut".into()
    }

    pub(super) fn finish_cut(&mut self, reply: solid_engine::Built) -> Option<String> {
        let (revision, profile, base) = self.pending_cut?;
        if revision != reply.revision { return None; }
        self.pending_cut = None;
        if self.doc.revision() != revision || self.editor.is_some() ||
            !self.cut_selection(profile,base) { return None; }
        let (below, built) = reply.bodies.into_iter().next()?;
        let mesh = match built { Ok(mesh) => mesh, Err(error) => return Some(error.message) };
        let (result,tool)=match self.combine_extrusion(profile,base,CombineMode::Cut,if below==1 {-10.} else {10.}) {Ok(ids)=>ids,Err(e)=>return Some(e)};
        if self.doc.parent_of(result).is_none() { self.accept_body(result, Ok(mesh)); }
        Some(self.extrusion_height_note(result, tool))
    }

    fn extrusion_height_note(&self, result: ItemId, tool: ItemId) -> String {
        let name = &self.doc.item(tool).unwrap().name;
        let field = if cut_tool(&self.doc, tool) { "Depth" } else { "Height" };
        let next = if self.selection == [tool] { format!("Change {field} on the right") }
            else { format!("Select {name} in the tree to change {field}") };
        format!("{} made from {name}. {next}", self.doc.item(result).unwrap().name)
    }

    fn combine_extrusion(&mut self, profile: ItemId, base: ItemId, mode: CombineMode, height: f64) -> Result<(ItemId,ItemId),String> {
        let (result,tool)=self.doc.extrude_on_body(mode,base,profile,height)?;
        self.selection = vec![if mode == CombineMode::Union { tool } else { result }];
        Ok((result, tool))
    }

    #[cfg(test)]
    pub(super) fn build_cut_for_test(&mut self) -> String {
        let status = self.make_feature(Feature::Cut);
        if self.pending_cut.is_none() { return status; }
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            if let Some(reply) = self.cut_worker.as_ref().unwrap().poll() { return self.finish_cut(reply).unwrap(); }
            assert!(std::time::Instant::now() < until);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    pub fn make_feature(&mut self, feature: Feature) -> String {
        if feature == Feature::Revolve {
            return match self.revolve_job() {
                Ok(job) => {
                    self.pending_revolve = Some((job.revision, job.bodies[0].0));
                    self.revolve_worker.get_or_insert_with(build_worker).submit_first(job);
                    "Building revolve".into()
                }
                Err(reason) => reason,
            };
        }
        let attached = match self.selection.as_slice() {
            [sk] => self.doc.sketch_stock(*sk).filter(|(_, separate)| feature==Feature::Cut || !separate).map(|(body, _)|(*sk,body)),
            _ => None,
        };
        if feature == Feature::Cut || self.selection.len()==2 || attached.is_some() {
            let needs = if feature == Feature::Cut {
                "For Extrude Cut, select an unused sketch with a closed outline and a part of its own"
            } else {
                "For Extrude, select an unused sketch with a closed outline and a part of its own"
            };
            let pair = match self.selection.as_slice() {
                &[a,b] if self.root_sketch(a).is_some() => Some((a,b)),
                &[a,b] => Some((b,a)),
                _ => attached,
            };
            let Some((profile,base))=pair else { return needs.into(); };
            if self.root_sketch(profile).is_none()
                || (!self.command_body(base) && (attached.is_none() || self.rollback.is_some()))
                || !self.doc.item(base).is_some_and(|i| i.is_body())
            {
                return needs.into();
            }
            if let Some(reason) = self.doc.seed_insertion_refusal(base) { return reason; }
            if let Err(reason) = self.doc.check_feature_inputs(&[base]) { return reason; }
            if self.doc.remaining_item_ids() < 2 { return "There are not enough item ids for this edit".into(); }
            if feature == Feature::Cut { return self.start_cut(profile, base); }
            let (result,tool)=match self.combine_extrusion(profile,base,CombineMode::Union,10.) {Ok(ids)=>ids,Err(e)=>return e};
            return self.extrusion_height_note(result, tool);
        }
        let &[id] = self.selection.as_slice() else {
            return "Select an unused sketch with a closed outline".into();
        };
        let Some(result) = self.doc.extrude(id, 10.) else {
            return "Select an unused sketch with a closed outline".into();
        };
        self.selection = vec![result];
        self.added.push(result);
        format!("Created {}", self.doc.item(result).unwrap().name)
    }

    // Validate the turn on a worker before recording any undo step. A reply belongs
    // only to that revision, selected sketch and editing mode.
    pub fn revolve_job(&self) -> Result<Job, String> {
        let need = "To revolve, select an unused sketch with a closed outline".to_string();
        let &[id] = self.selection.as_slice() else {
            return Err(need);
        };
        let s = self.root_sketch(id).ok_or(need)?;
        self.doc.check_feature_inputs(&[id])?;
        let profile = self.doc.profile_of(id).unwrap();
        let mut bodies = Vec::new();
        let candidate = |turn| (id,self.doc.placed_sketch_feature(id,turn).expect("selected sketch"));
        for (_, ends) in loose_lines(s) {
            bodies.push(candidate(Solid::RevolveAbout {
                profile: profile.clone(), plane: s.plane, angle: 360.,
                axis: ends.map(|p| dimensions::lookup(&s.points, p).unwrap()),
            }));
        }
        if bodies.is_empty() {
            bodies.push(candidate(Solid::Revolve {profile,plane:s.plane,angle:360.}));
        }
        Ok(Job { revision: self.doc.revision(), bodies })
    }
    pub fn finish_revolve(&mut self, built: solid_engine::Built) -> Option<String> {
        let id = built.bodies.first()?.0;
        if self.doc.revision() != built.revision || self.selection != [id] || self.editor.is_some() {
            return None;
        }
        self.pending_revolve = None;
        let sketch = self.root_sketch(id)?;
        let axes: Vec<_> = loose_lines(sketch).map(|(axis, _)| axis).collect();
        let successful = built.bodies.iter().position(|(_, result)| result.is_ok());
        let axis = axes.get(successful.unwrap_or(0)).copied();
        let mut message = if successful.is_some() {
            let result = if let Some(axis) = axis { self.doc.revolve_about(id, axis, 360.).ok()? }
                else { self.doc.revolve(id, 360.)? };
            self.selection = vec![result];
            self.added.push(result);
            format!("Created {}", self.doc.item(result)?.name)
        } else {
            built.bodies.into_iter().next()?.1.err()?.message
        };
        if axes.len() > 1 {
            let name = self.doc.sketch_curve_name(id, axis?)?;
            if successful.unwrap_or(0) == 0 { message.push_str(&format!(" (first centreline: {name})")); }
            else { message.push_str(&format!(" (centreline: {name})")); }
        }
        Some(message)
    }
}
/// Why an outline of a revolved sketch cannot go where it was put: the same words as the engine's
/// refusal of a new revolve, without the "u" of the sketch's coordinates.
pub const REVOLVE_SIDE: &str = "The outline must lie on one side of the axis it turns about (the sketch's vertical axis)";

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
            Command::Sketch(SketchCommand::Feature(Feature::Extrude)),
            Command::Sketch(SketchCommand::Feature(Feature::Revolve)),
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
        for id in [a, f] {
            s.selection = vec![id];
            assert_eq!(s.sketch_look(a), Some(SketchLook::Idle));
        }
        s.selection = vec![a];
        s.edit_sketch();
        assert_eq!(s.sketch_look(a), Some(SketchLook::Active));
        assert_eq!(s.sketch_look(b), Some(SketchLook::Idle));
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
        let plane = sketch_plane(world_matrix(&s.doc, a), Plane::Xy);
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
            assert!(s.build_cut_for_test().contains("Extrude 1"));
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
            let job = s.revolve_job().unwrap();
            let result = engine.build(&job.bodies[0].1);
            let reason = result.as_ref().err().map(ToString::to_string);
            let msg = s
                .finish_revolve(solid_engine::Built {
                    revision: job.revision,
                    bodies: vec![(a, result)],
                })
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
            let job = s.revolve_job().unwrap();
            let built = MeshEngine::new().build(&job.bodies[0].1).unwrap();
            let r = if n == 0 { 0. } else { 2. };
            let volume = std::f64::consts::PI * ((20_f64-r).powi(2) - (10_f64-r).powi(2)) * 10.;
            assert!((built.volume / volume - 1.).abs() < 0.002);
            let msg = s.finish_revolve(solid_engine::Built { revision: job.revision, bodies: vec![(id, Ok(built))] }).unwrap();
            if n > 1 { assert!(msg.contains("Line 5"), "{msg}"); }
            let f = s.selection[0];
            assert_eq!(s.doc.item(f).unwrap().kind, Kind::Revolve { sketch: id, angle: 360., axis: axes.first().copied() });
            app.document_changed(&mut cx);
            assert_eq!(app.ui.label(&cx, ids!(param1_label)).text(), "Axis");
            let field = |app: &App, cx: &mut Cx| app.ui.text_input(cx, ids!(param1)).text();
            assert_eq!(field(&app, &mut cx), if n == 0 { "vertical" } else { "Line 5" });
            for invalid in ["Line 1", "Circle 1", "Line 42", "3"] {
                let rev = app.s.doc.revision();
                assert!(apply_field(&mut app.s.doc, f, Field::Size(1), invalid).contains("loose line"));
                assert_eq!(rev, app.s.doc.revision());
            }
            if n == 2 {
                for name in ["Line 6", "vertical", "Line 5"] {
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
        let job = s.revolve_job().unwrap();
        let rev = s.doc.revision();
        let result = MeshEngine::new().build(&job.bodies[0].1);
        let msg = s.finish_revolve(solid_engine::Built { revision: rev, bodies: vec![(id, result)] }).unwrap();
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
    assert_eq!(s.make_feature(Feature::Revolve), "Building revolve");
    assert_eq!(s.doc.revision(), revision);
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
    assert!(message.contains("remove any material"), "{message}");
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
    assert!(status.contains("Cut 1 made"), "{status}");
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
        for input in ["3", "-3"] {
            assert_eq!(apply_field(&mut app.s.doc, tool, Field::Size(0), input), "Depth 3 mm");
            assert!(matches!(app.s.doc.item(tool).unwrap().kind, Kind::Extrude { height, .. } if height == sign*3.));
        }
        assert_eq!(apply_field(&mut app.s.doc, tool, Field::Size(0), "0"), "Depth must be positive");
    }
}
