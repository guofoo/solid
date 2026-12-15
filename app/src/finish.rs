//! The finishing commands validate against the selected root's local geometry.
use super::*;
use solid_engine::{
    compose_placements, placement_matrix, sketch_placement_on_face, BuildError, FacePick, Job, PickName, Solid, P2, P3,
};
use solid_viewport::{
    math::{add, cross, dot, scale, sub},
    Part, SketchPlane,
};

use super::patterns::ModifierReply;

pub(super) struct FinishReply {
    pub request: u64,
    body: ItemId,
    result: Result<CheckedFinish, BuildError>,
}

struct CheckedFinish {
    mesh: Arc<Mesh>,
    names: Vec<Option<PickName>>,
    hole_entry: Option<(FacePick, bool)>,
}

impl FinishReply {
    fn new(request: u64, body: ItemId, result: Result<Arc<Mesh>, BuildError>) -> Self {
        let result = result.map(|mesh| CheckedFinish {
            names: mesh.captured_picks().to_vec(),
            hole_entry: mesh.repaired_hole_entry,
            mesh,
        });
        Self { request, body, result }
    }
}

/// The names a finishing feature keeps after its worker's answer (review I3, finding 14): the
/// answer's name for each pick where it found one, and the name sent with the pick where it
/// found none. An answer without names (an approximate body, a mesh-only build) is no
/// evidence about names, so a name already held is never dropped for it.
fn kept_names(sent: &[Option<solid_engine::PickName>], answer: Vec<Option<solid_engine::PickName>>) -> Vec<Option<solid_engine::PickName>> {
    let count = sent.len().max(answer.len());
    let mut answer = answer.into_iter();
    (0..count).map(|i| answer.next().flatten().or_else(|| sent.get(i).cloned().flatten())).collect()
}

pub(super) fn submit_finish(worker: &TaskWorker<ModifierReply>, job: Job) {
    let request = job.revision;
    let (body, recipe) = job.bodies.into_iter().next().expect("finish job builds one body");
    worker.submit_task(move |engine, stop| ModifierReply::Finish(
        FinishReply::new(request, body, engine.build_cancellable(&recipe, stop))
    ));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Finish {
    Fillet,
    Chamfer,
    Shell,
    Hole,
    SketchOnFace,
}

const RADIUS: f64 = 2.;
const SIZE: f64 = 1.;
const THICKNESS: f64 = 2.;
mod radial_hole;
pub(crate) use radial_hole::edit_position as edit_cylinder_hole_position;

const DIAMETER: f64 = 5.;
/// What a Hole's Depth list shows for a hole through the part.
pub(super) const THROUGH_ALL: &str = "Through All";
/// What it shows for a hole through the first wall it enters (N-082).
pub(super) const UP_TO_NEXT: &str = "Up to Next";
/// What Hole says to a person who picked a round face (N-083).
pub(super) const ROUND_FACE_HOLE: &str = solid_engine::ROUND_HOLE_HELP;
/// A Hole made Blind from Through All starts this deep.
const BLIND_DEPTH: f64 = 10.;

impl Finish {
    pub(super) fn starting_size(self) -> Option<(&'static str, f64)> {
        match self {
            Self::Fillet => Some(("Radius", RADIUS)),
            Self::Chamfer => Some(("Size", SIZE)),
            Self::Shell => Some(("Thickness", THICKNESS)),
            _ => None,
        }
    }
}

enum Modifier {
    Fillet(Vec<P3>),
    Chamfer(Vec<P3>),
    Shell(Vec<FacePick>),
    Hole(FacePick),
}

impl Modifier {
    fn pick(&self) -> solid_model::FinishPick {
        match self {
            Self::Fillet(e) | Self::Chamfer(e) => solid_model::FinishPick::Edges(e.clone()),
            Self::Shell(faces) if faces.len() == 1 => solid_model::FinishPick::Face(faces[0]),
            Self::Shell(faces) => solid_model::FinishPick::Faces(faces.clone()),
            Self::Hole(f) => solid_model::FinishPick::Face(*f),
        }
    }

    fn solid(&self, source: Solid, size: Option<f64>) -> Solid {
        // The modifier takes the old root placement. Its input sits at identity in the new root.
        let solid = Box::new(Solid::Placed { solid: Box::new(source), position: [0.; 3], rotation: [0.; 3] });
        match self {
            Self::Fillet(edges) => Solid::Fillet { solid, radius: size.unwrap_or(RADIUS), edges: edges.clone() },
            Self::Chamfer(edges) => Solid::Chamfer { solid, size: size.unwrap_or(SIZE), edges: edges.clone() },
            Self::Shell(face) => Solid::Shell { solid, thickness: size.unwrap_or(THICKNESS), open: face.clone() },
            Self::Hole(at) => Solid::Hole { shape: Default::default(), solid, diameter: DIAMETER, depth: None, at: *at },
        }
    }

    fn insert(self, doc: &mut Document, body: ItemId, size: Option<f64>) -> Option<ItemId> {
        match self {
            Self::Fillet(edges) => doc.fillet(body, size.unwrap_or(RADIUS), edges),
            Self::Chamfer(edges) => doc.chamfer(body, size.unwrap_or(SIZE), edges),
            Self::Shell(face) => doc.shell_faces(body, size.unwrap_or(THICKNESS), face),
            Self::Hole(at) => doc.hole(body, DIAMETER, None, at),
        }
    }
}

pub(super) struct PendingModifier {
    revision: u64,
    body: ItemId,
    pick_intent: u64,
    repair: bool,
    modifier: Modifier,
    size: Option<f64>,
    /// The names of the picks on the exact body shown when the command was pressed: what the
    /// row keeps when the command's own check is given up for time (N-088).
    names: Vec<Option<solid_engine::PickName>>,
    /// How far a new Fillet or Chamfer runs, read on the body it is made on as it was drawn
    /// when the command was given: its receipt says it (N-339, law 2).
    reach: Option<solid_model::FinishReach>,
    /// A Fillet's or a Chamfer's input as drawn when the command was given, with its recipe:
    /// kept for the row once it is made (`State::finish_inputs`).
    input: Option<(solid_engine::Solid, Arc<Mesh>)>,
}

impl PendingModifier {
    pub(super) fn command(&self) -> Command {
        if self.repair { Command::UsePick } else { Command::Finish(self.tool()) }
    }
    pub(super) fn tool(&self) -> Finish {
        match self.modifier {
            Modifier::Fillet(_) => Finish::Fillet, Modifier::Chamfer(_) => Finish::Chamfer,
            Modifier::Shell(_) => Finish::Shell, Modifier::Hole(_) => Finish::Hole,
        }
    }
    pub(super) fn current(&self, s: &State) -> bool {
        self.revision == s.doc.revision()
            && self.pick_intent == s.pick_intent
            && s.editor.is_none()
    }
}

fn face_frame(face: FacePick) -> SketchPlane {
    let (plane, p, r) = sketch_placement_on_face(face);
    features::sketch_plane(placement_matrix(p, r), plane)
}

fn face_coordinates(frame: &SketchPlane, p: P3) -> P2 {
    let delta = sub(p, frame.origin);
    [dot(delta, frame.u), dot(delta, frame.v)]
}

fn rounded_on_face(face: FacePick) -> FacePick {
    let frame = face_frame(face);
    let [u, v] = face_coordinates(&frame, face.point).map(f64::round);
    FacePick { point: add(frame.origin, add(scale(frame.u, u), scale(frame.v, v))), ..face }
}

fn face_corners(mesh: &Mesh, frame: SketchPlane) -> Vec<P2> {
    let normal = cross(frame.u, frame.v);
    // Display vertices are f32. Allow their rounding error when testing coplanarity.
    let magnitude = mesh.min.into_iter().chain(mesh.max).map(f32::abs).fold(1., f32::max);
    let tolerance = f64::from(4. * f32::EPSILON * magnitude);
    let mut corners = Vec::new();
    for segment in &mesh.edges {
        let points = segment.map(|p| p.map(f64::from));
        if points.iter().all(|&p| dot(sub(p, frame.origin), normal).abs() <= tolerance) {
            corners.extend(points.map(|p| face_coordinates(&frame, p)));
        }
    }
    corners.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    corners.dedup();
    corners
}

pub(super) fn edit_size(doc: &mut Document, id: ItemId, index: usize, text: &str, face: Option<&solid_engine::HolePlacement>) -> String {
    use solid_model::Kind;
    let kind = &doc.item(id).expect("displayed modifier").kind.clone();
    if let Kind::Hole { diameter, depth, spec, .. } = kind {
        if index >= 4 { return hole_spec::edit(doc, id, index, text, face); }
        // Depth is a list (N-077): Blind, a length; Through All. A number is Blind at it,
        // and the typed word "through" of older scripts still means Through All.
        let word = text.trim();
        if index == 1 && word.eq_ignore_ascii_case(UP_TO_NEXT) {
            doc.set_hole_to_next(id, true);
            return format!("Depth {UP_TO_NEXT}: through the wall the hole first enters");
        }
        if index == 1 && (word.is_empty() || word.eq_ignore_ascii_case("through") || word.eq_ignore_ascii_case(THROUGH_ALL)) {
            doc.begin_group();
            doc.set_hole_to_next(id, false);
            doc.set_hole_on_face(id, *diameter, None, face);
            doc.end_group();
            return format!("Depth {THROUGH_ALL}");
        }
        if index == 1 && word.eq_ignore_ascii_case("blind") {
            let blind = depth.unwrap_or(BLIND_DEPTH);
            if let Err(e) = spec.shape.validate(*diameter, Some(blind)) { return e.message; }
            doc.begin_group();
            doc.set_hole_to_next(id, false);
            doc.set_hole_on_face(id, *diameter, Some(blind), face);
            doc.end_group();
            return format!("Depth Blind {} mm. Type a number to change it", crate::fields::field_number(blind));
        }
    }
    let value = match read_value(text, Quantity::Length) {
        Ok(value) => value,
        Err(error) => return error.message(text),
    };
    if value <= 0. {
        return "Feature sizes must be greater than zero".into();
    }
    let label = match (kind, index) {
        (Kind::Fillet { .. }, 0) => {
            doc.set_fillet(id, value);
            "Radius"
        }
        (Kind::Chamfer { .. }, 0) => {
            doc.set_chamfer(id, value);
            "Size"
        }
        (Kind::Shell { .. }, 0) => {
            doc.set_shell(id, value);
            "Thickness"
        }
        (Kind::Hole { spec, depth, .. }, 0) => {
            if let Err(e) = spec.shape.validate(value, *depth) { return e.message; }
            doc.set_hole_on_face(id, value, *depth, face);
            "Diameter"
        }
        (Kind::Hole { spec, diameter, .. }, 1) => {
            if let Err(e) = spec.shape.validate(*diameter, Some(value)) { return e.message; }
            doc.begin_group();
            doc.set_hole_to_next(id, false);
            doc.set_hole_on_face(id, *diameter, Some(value), face);
            doc.end_group();
            "Depth"
        }
        _ => return "Unknown feature field".into(),
    };
    format!("{label} {} mm", crate::fields::field_number(value))
}

impl State {
    pub(super) fn suppress_selected(&mut self, value: bool) -> String {
        let [id] = self.inputs().rows()[..] else { return "Select one finishing feature".into() };
        let Some(item) = self.doc.item(id).filter(|i| i.kind.is_modifier() || i.kind.repeatable()) else {
            return "Select one finishing feature".into();
        };
        let message = format!("{} {}", item.name, if value { "suppressed" } else { "enabled" });
        if !value {
            if let Err(reason) = self.doc.check_enable_copies(id) { return reason; }
        }
        self.doc.set_suppressed(id, value);
        // The receipt's own row (N-165, point 4).
        self.receipt_holds.set(crate::health::Holds { own: Some(id), ..self.receipt_holds.get() });
        message
    }

    pub(super) fn remove_feature(&mut self) -> String {
        let [id] = self.inputs().rows()[..] else { return "Select one finishing feature".into() };
        if let Some(reason) = self.doc.repeated_feature_refusal(id, true) {
            return reason;
        }
        let Some(item) = self.doc.item(id).filter(|i| i.kind.is_modifier()) else {
            return match self.doc.item(id) {
                Some(item) => format!("{} was not removed: it is not a finishing feature. Select a finishing feature on it", item.name),
                None => "Select one finishing feature".into(),
            };
        };
        let source = self.doc.inputs_of(id)[0];
        let message = format!("{} removed. {} is back", item.name, source.name);
        let body = source.id;
        if !self.doc.release(id) {
            return "The feature could not be removed".into();
        }
        self.select_result(vec![body]);
        message
    }

    fn require_built_input(&self, body: ItemId) -> Result<(), String> {
        if let Some(reason) = self.failure_text(body).filter(|_| !self.history.has_body(body)) {
            return Err(format!("The selected body could not be built: {reason}"));
        }
        if self.bodies.get(&body).is_some_and(|b| !b.current) {
            return Err("Wait for the selected body to rebuild, then try the command again".into());
        }
        Ok(())
    }

    fn flat_pick(&self, pick: &PickedPart) -> Option<FacePick> {
        let body = self.bodies.get(&pick.body).filter(|b| b.current)?;
        Some(FacePick { point: pick.point, normal: body.mesh.flat_face_normal(pick.mesh_hit().part)? })
    }

    pub(crate) fn sketch_support(&self) -> Result<(), String> {
        if let Some(id) = self.selected_plane() {
            return self.plane_frame(id).map(|_| ()).ok_or_else(|| crate::planes::WAIT_FOR_PLANE.into());
        }
        self.picked_face(Finish::SketchOnFace).map(|_| ())
    }

    fn picked_face(&self, tool: Finish) -> Result<(ItemId, FacePick), String> {
        let need = match tool {
            Finish::Shell => "Pick flat faces to leave open on one part of its own",
            Finish::Hole => "Pick a flat or cylindrical face for the hole on a part of its own, or select a sketch with points",
            Finish::SketchOnFace => "To sketch on a face, pick a flat face of a part of its own",
            Finish::Fillet | Finish::Chamfer => unreachable!("edge tools use edge_modifier"),
        };
        if let [id] = self.inputs().rows() {
            let target = if tool == Finish::SketchOnFace { self.inputs().parts().first().map(|p|p.body) } else {None};
            self.require_built_input(target.or_else(||self.repair_input()).unwrap_or(*id))?;
        }
        let [pick] = self.inputs().parts() else {
            if tool == Finish::Hole && self.inputs().parts().is_empty() && self.inputs().rows().len() == 1
                && self.bodies.contains_key(&self.inputs().rows()[0]) {
                return Err("Hole needs a selected flat or cylindrical face, or a sketch with points. Click the face, then press Hole".into());
            }
            return Err(need.into());
        };
        if tool == Finish::Hole && matches!(pick.part, Part::Face(_)) && self.flat_pick(pick).is_none()
            && self.bodies.get(&pick.body).is_some_and(|b| b.current) {
            return Err(ROUND_FACE_HOLE.into());
        }
        Ok((pick.body, self.flat_pick(pick).ok_or(need)?))
    }

    fn edge_modifier(&self, tool: Finish) -> Result<(ItemId, Modifier), String> {
        let need = "Pick edges on one body, or select the body for all sharp edges. Choose a part of its own";
        let body = match (self.inputs().parts().first(), self.inputs().rows()) {
            (Some(p), _) => p.body,
            (None, [body]) if !self.inputs().subpart_owners().contains(body) => *body,
            _ => return Err(need.into()),
        };
        if (self.doc.parent_of(body).is_some() && self.repair_input() != Some(body)) || !self.doc.item(body).is_some_and(|i| i.is_body()) {
            return Err(need.into());
        }
        self.require_built_input(body)?;
        let mut edges = Vec::new();
        for pick in self.inputs().parts() {
            let Part::Edge(i) = pick.part else { return Err(need.into()) };
            if pick.body != body {
                return Err(need.into());
            }
            let edge = self
                .bodies
                .get(&body)
                .filter(|b| b.current)
                .and_then(|b| b.mesh.edge(i))
                .ok_or(need)?;
            edges.push(edge.middle);
        }
        Ok((body, if tool == Finish::Fillet { Modifier::Fillet(edges) } else { Modifier::Chamfer(edges) }))
    }

    pub(super) fn modifier_job(&mut self, tool: Finish) -> Result<Job, String> {
        self.finish_job(tool, false, None)
    }

    pub(super) fn modifier_job_sized(&mut self, tool: Finish, size: f64) -> Result<Job, String> {
        self.finish_job(tool, false, Some(size))
    }

    /// `body` as it is drawn now, current and exact, with the recipe of `row`, the row it draws:
    /// the body a finish picked on it is made on.
    fn drawn_input(&self, body: ItemId, row: ItemId) -> Option<(solid_engine::Solid, Arc<Mesh>)> {
        let mesh = self.bodies.get(&body).filter(|b| b.current && b.mesh.exact)?.mesh.clone();
        Some((self.displayed_solid(row, true)?, mesh))
    }

    fn keep_finish_input(&mut self, id: ItemId, input: Option<(solid_engine::Solid, Arc<Mesh>)>) {
        match input {
            Some(input) => { self.finish_inputs.insert(id, input); }
            None => { self.finish_inputs.remove(&id); }
        }
    }

    /// The body Fillet or Chamfer `id` is made on (`input`), where the window holds it as it is
    /// now: the part's history (a part that failed), or the body the finish was made on, kept
    /// when it was made or given new edges, while that body's recipe is unchanged (N-339). None
    /// otherwise: then no figure read on it is said.
    pub(crate) fn finish_input_mesh(&self, id: ItemId, input: ItemId) -> Option<Arc<Mesh>> {
        if let Some(mesh) = self.history.row(input).and_then(|row| row.mesh.clone()) { return Some(mesh); }
        let (recipe, mesh) = self.finish_inputs.get(&id)?;
        (self.displayed_solid(input, true).as_ref() == Some(recipe)).then(|| mesh.clone())
    }

    /// What the window holds of Fillet or Chamfer `id`'s build (N-340): failed; the build's
    /// count of its run; a body that is approximate, as its measure finally says; or no answer
    /// yet (the body still building, or checking for its exact form).
    pub(crate) fn finish_answer(&self, id: ItemId) -> solid_model::FinishAnswer {
        use solid_model::FinishAnswer;
        if self.failures.contains_key(&id) { return FinishAnswer::Failed; }
        if let Some(run) = self.finish_run(id) { return FinishAnswer::Ran(run); }
        let Some(item) = self.doc.item(id) else { return FinishAnswer::Waiting };
        // The row's own body, or the part's that holds it, whose measure is final.
        let shown = if self.bodies.contains_key(&id) || self.nested_measures.contains_key(&id) { item }
            else { super::combine::root_of(&self.doc, id).unwrap_or(item) };
        match self.measure_readout(shown).state {
            super::combine::MeasureState::About(_) => FinishAnswer::Approximate,
            _ => FinishAnswer::Waiting,
        }
    }

    /// The receipt of a finish made at once said how far it runs on: once the build has
    /// answered with a body that is approximate, or the finish failed, the receipt is said
    /// again without the run, and with why it is not known (N-340). Kept until the answer.
    pub(crate) fn unsaid_run(&mut self) -> Option<(ItemId, u64, String)> {
        let (id, revision) = self.said_run?;
        let edges = self.doc.finish_edges(id).filter(|_| self.doc.revision() == revision);
        let Some(edges) = edges else { self.said_run = None; return None };
        let answer = self.finish_answer(id);
        if answer == solid_model::FinishAnswer::Waiting { return None; }
        self.said_run = None;
        let why = match answer {
            solid_model::FinishAnswer::Approximate => "on an approximate body",
            solid_model::FinishAnswer::Failed => "while the feature fails",
            solid_model::FinishAnswer::Waiting | solid_model::FinishAnswer::Ran(_) => return None,
        };
        let picks = if edges.points.len() == 1 { "pick" } else { "picks" };
        Some((id, revision, format!("Created {}. The run round the edges tangent to the {picks} is not known {why}", edges.name)))
    }

    pub(super) fn repick_job(&mut self) -> Result<Job,String> {
        use solid_model::Kind;
        let [body] = self.inputs().rows()[..] else { return Err("Select a failed or suppressed finishing feature".into()) };
        let item = self.doc.item(body).filter(|_| self.repairable(body).is_some()).ok_or("Select a failed or suppressed finishing feature")?;
        let tool = match item.kind {
            Kind::Hole {..} => Finish::Hole, Kind::Shell {..} => Finish::Shell,
            Kind::Fillet {..} => Finish::Fillet, Kind::Chamfer {..} => Finish::Chamfer,
            _ => return Err("Select a failed or suppressed finishing feature".into()),
        };
        if self.inputs().parts().is_empty() { return Err("Pick the replacement face or edges first".into()); }
        self.doc.check_enable_copies(body)?;
        self.finish_job(tool, true, None)
    }

    /// Edges' new set (N-091, N-097): the edges exactly as the feature will store them, points
    /// in its frame and lasting names, checked and built as a repair of the feature. A name is
    /// found by name or the feature fails; it is never bound to what lies at its point.
    pub(super) fn edge_set_job(&mut self, id: ItemId, points: Vec<P3>, names: Vec<Option<solid_engine::PickName>>) -> Result<Job, String> {
        self.pending_modifier = None;
        let item = self.doc.item(id).ok_or("Select a Fillet or a Chamfer")?;
        let modifier = match item.kind {
            solid_model::Kind::Fillet { .. } => Modifier::Fillet(points.clone()),
            solid_model::Kind::Chamfer { .. } => Modifier::Chamfer(points.clone()),
            _ => return Err("Select a Fillet or a Chamfer".into()),
        };
        let mut tag = solid_engine::NodeTag::new(id, &item.name);
        self.doc.check_enable_copies(id)?;
        let source = self.doc.inputs_of(id).first().and_then(|input| self.displayed_solid(input.id, true))
            .ok_or("The selected feature has no stock to repair")?;
        let feature = self.doc.repick_on(id, &modifier.pick(), source).ok_or("The feature could not use those edges")?;
        let [x, y, z, _] = self.doc.world_matrix(id)[1];
        tag.set_display_up([x, y, z]);
        tag.capture = true;
        tag.set_edge_hits(points.iter().copied());
        tag.picks.clone_from(&names);
        let solid = feature.tagged(tag);
        let input = self.edge_edit.as_ref().filter(|e| e.id == id).and_then(|e| e.lit_on.clone())
            .zip(self.doc.inputs_of(id).first().and_then(|input| self.displayed_solid(input.id, true)))
            .filter(|(mesh, _)| mesh.exact).map(|(mesh, recipe)| (recipe, mesh));
        self.modifier_request += 1;
        self.pending_modifier = Some(PendingModifier {
            revision: self.doc.revision(), body: id, pick_intent: self.pick_intent, repair: true, modifier, size: None, names, reach: None, input,
        });
        Ok(Job { revision: self.modifier_request, bodies: vec![(id, solid)] })
    }

    fn finish_job(&mut self, tool: Finish, repair: bool, size: Option<f64>) -> Result<Job, String> {
        self.pending_modifier = None;
        let (picked, mut modifier) = match tool {
            Finish::Fillet | Finish::Chamfer => self.edge_modifier(tool)?,
            Finish::Shell if self.inputs().parts().len() > 1 => {
                let body = self.inputs().parts()[0].body;
                self.require_built_input(body)?;
                let mut faces = Vec::with_capacity(self.inputs().parts().len());
                for pick in self.inputs().parts() {
                    if pick.body != body { return Err("Pick shell openings on one part".into()); }
                    faces.push(self.flat_pick(pick).ok_or("Every shell opening must be a flat face")?);
                }
                (body, Modifier::Shell(faces))
            }
            Finish::Shell | Finish::Hole => {
                let (body, face) = self.picked_face(tool)?;
                (
                    body,
                    if tool == Finish::Shell { Modifier::Shell(vec![face]) } else { Modifier::Hole(if repair {face} else {rounded_on_face(face)}) },
                )
            }
            Finish::SketchOnFace => unreachable!("placed sketches need no worker"),
        };
        let mut raw_hit = self.inputs().parts().first().map(|p| p.point);
        let body = if repair { self.inputs().rows()[0] } else { picked };
        if repair && picked != body {
            let source = self.doc.item(picked).filter(|_| self.repair_input() == Some(picked))
                .ok_or("Pick the replacement on this feature’s input")?;
            let matrix = placement_matrix(source.position, source.rotation);
            let place = |p| solid_viewport::math::apply(&matrix,p);
            let place_face = |f: &mut FacePick| {
                f.point = place(f.point);
                f.normal = sub(place(f.normal), place([0.;3]));
            };
            match &mut modifier {
                Modifier::Shell(faces) => faces.iter_mut().for_each(place_face),
                Modifier::Hole(f) => place_face(f),
                Modifier::Fillet(points) | Modifier::Chamfer(points) => {
                    for p in points { *p=place(*p); }
                }
            }
            raw_hit=raw_hit.map(place);
        }
        let feature = if repair {
            let source = self.doc.inputs_of(body).first().and_then(|item| self.displayed_solid(item.id, true))
                .ok_or("The selected feature has no stock to repair")?;
            self.doc.repick_on(body,&modifier.pick(),source).ok_or("Pick a replacement on this feature's input")?
        } else {
            self.check_insertion(body)?;
            modifier.solid(self.displayed_solid(body, true).ok_or("Select a part of its own")?, size)
        };
        let label = match tool {
            Finish::Fillet => "Fillet", Finish::Chamfer => "Chamfer", Finish::Shell => "Shell",
            Finish::Hole => "Hole", Finish::SketchOnFace => unreachable!(),
        };
        let mut tag = if repair { solid_engine::NodeTag::new(body, &self.doc.item(body).unwrap().name) }
            else { self.doc.new_feature_tag(label) };
        let [x,y,z,_] = self.doc.world_matrix(body)[1];
        tag.set_display_up([x,y,z]);
        tag.capture = !self.inputs().parts().is_empty();
        if matches!(tool, Finish::Fillet | Finish::Chamfer) {
            let matrix = self.doc.item(picked).filter(|_| repair && picked != body)
                .map(|item| placement_matrix(item.position, item.rotation));
            tag.set_edge_hits(self.inputs().parts().iter().map(|p| {
                let mesh = &self.bodies[&picked].mesh;
                let Part::Edge(id) = p.part else { unreachable!("validated edge selection") };
                // A selection from the tree or keyboard may have no cursor on
                // the edge. Its selected display member still has a verified point.
                let hit = mesh.edge_pick_point(id as usize,p.point).unwrap_or(p.point);
                matrix.map_or(hit, |m| solid_viewport::math::apply(&m,hit))
            }));
        }
        if matches!(tool, Finish::Hole) {
            tag.set_face_hit(raw_hit);
            if let Some(item) = self.doc.item(body).filter(|_| repair) {
                if let solid_model::Kind::Hole {at,..} = item.kind {
                    let (entry, owner) = self.hole_repair_place(body, at);
                    tag.prefer_hole_entry(entry.point, owner);
                }
            }
        }
        if let Some(mesh) = self.bodies.get(&picked).map(|b| &b.mesh).filter(|m|m.exact) {
            tag.picks = self.inputs().parts().iter().map(|p| mesh.pick_name(p.mesh_hit())).collect();
        }
        let names = tag.picks.clone();
        let edged = matches!(tool, Finish::Fillet | Finish::Chamfer);
        let reach = (!repair && edged).then(|| self.reach_of_picks(picked)).flatten();
        // The row the finish is made on: the picked body, or, for Use Pick on the feature drawn
        // as the body it passes on, the feature's input.
        let made_on = if repair && picked == body { self.doc.inputs_of(body).first().map(|i| i.id) } else { Some(picked) };
        let input = made_on.filter(|_| edged).and_then(|row| self.drawn_input(picked, row));
        let solid = feature.tagged(tag);
        self.modifier_request += 1;
        self.pending_modifier = Some(PendingModifier {
            revision: self.doc.revision(),
            body,
            pick_intent: self.pick_intent,
            repair,
            modifier,
            size,
            names,
            reach,
            input,
        });
        Ok(Job { revision: self.modifier_request, bodies: vec![(body, solid)] })
    }

    pub(super) fn finish_modifier(&mut self, reply: FinishReply) -> Option<String> {
        if reply.request != self.modifier_request {
            return None;
        }
        let pending = self.pending_modifier.take()?;
        let FinishReply { body, result, .. } = reply;
        if body != pending.body || !pending.current(self) {
            // A stale answer cannot close Edges: Finish is pressed again (N-097).
            if let Some(edit) = self.edge_edit.as_mut().filter(|e| e.id == pending.body) { edit.submitted = false; }
            return None;
        }
        // Edges on a Fillet or a Chamfer (N-091): the new set is applied as one edit even when it
        // cannot be built; the feature then fails with its reason and passes its body on (N-050).
        if pending.repair && self.edge_edit.as_ref().is_some_and(|e| e.id == body && e.submitted) {
            let edges = self.doc.finish_edges(body)?;
            let solid_model::FinishPick::Edges(set) = pending.modifier.pick() else { return None };
            let count = set.len();
            let (names, failure) = match result {
                Ok(checked) => (kept_names(&pending.names, checked.names), None),
                Err(err) => (pending.names, Some(err.message)),
            };
            let applied = self.doc.apply_repick(body, &pending.modifier.pick(), names);
            if applied { self.keep_finish_input(body, pending.input); }
            // Every answer ends the edit, a refusal too: left submitted, Edges would wait for an
            // answer that has come (the architect's ruling (b) on N-176's F4).
            self.edge_edit = None;
            self.clear_tool_topology();
            self.repair_view = None;
            if !applied { return Some("The feature could not use those edges".into()); }
            return Some(match failure {
                None => edges.applied(count),
                // The receipt says the row's failure: the health does not say it again (N-290).
                Some(reason) => self.says_failure(body, edges.applied_failed(count, &reason)),
            });
        }
        let checked = match result {
            Ok(checked) => Some(checked),
            // Time never decides whether a feature exists (N-088): a check given up for time
            // still makes the row, and the part builds in the background as after any edit.
            Err(err) if err.gave_up_for_time() && !pending.repair => None,
            Err(err) => return Some(err.message),
        };
        let Some(checked) = checked else { return self.insert_modifier(pending, None) };
        if pending.repair {
            let CheckedFinish { mesh, names: picks, hole_entry } = checked;
            let picks = kept_names(&pending.names, picks);
            let pick = hole_entry.map(|(at, _)| solid_model::FinishPick::Face(at)).unwrap_or_else(||pending.modifier.pick());
            let mut notice = self.doc.repick_notice(body, &pick, &picks)?;
            if let Some((_, kept)) = hole_entry {
                if !notice.ends_with('.') { notice.push('.'); }
                notice.push_str(if kept { " Kept the hole centre on the new face." } else { " Placed the hole centre at your click." });
            }
            if !self.doc.apply_repick(body, &pick, picks) { return Some("The feature could not use that pick".into()); }
            self.keep_finish_input(body, pending.input);
            self.set_tool_parts(Vec::new());
            self.repair_view = None;
            if self.doc.parent_of(body).is_some() {
                self.bodies.remove(&body);
                self.accept_measure(body,Ok(mesh));
            } else { self.accept_body(body,Ok(mesh)); }
            return Some(notice);
        }
        self.insert_modifier(pending, Some(checked))
    }

    /// The new row in one undo step, with the command's checked body when there is one.
    fn insert_modifier(&mut self, pending: PendingModifier, checked: Option<CheckedFinish>) -> Option<String> {
        let body = pending.body;
        let hole = matches!(pending.modifier, Modifier::Hole(_));
        let (mesh, names) = match checked {
            Some(checked) => (Some(checked.mesh), kept_names(&pending.names, checked.names)),
            None => (None, pending.names),
        };
        self.doc.begin_group();
        let id = self.doc.wrap_body(body, |doc| pending.modifier.insert(doc, body, pending.size));
        if let Some(id) = id { self.doc.set_pick_names(id, names); }
        self.doc.end_group();
        let Some(id) = id else { return Some("The feature could not be inserted here".into()) };
        self.keep_finish_input(id, pending.input);
        // Wrapping the picked body changes its parent, but its local face geometry is identical.
        if let Some(mesh) = mesh.as_ref().filter(|_| hole && self.root_builds.finalized.contains(&body)) {
            if let Some(source) = self.bodies.get(&body).filter(|b| b.current) {
                let input = self.named_hole_input(body, &source.mesh, mesh);
                self.hole_inputs.insert(body, input);
            }
        }
        self.select_finished_feature(id);
        let name = self.doc.item(id)?.name.clone();
        // One receipt whichever way the feature was made: where it runs on round the edges
        // tangent to its picks, it says how far (N-339, law 2).
        let created = match pending.reach.filter(solid_model::FinishReach::runs_on) {
            Some(reach) => {
                self.said_run = Some((id, self.doc.revision()));
                let picks = if reach.picked == 1 { "pick" } else { "picks" };
                format!("Created {name}, which runs on round the edges tangent to the {picks}: {} edges, {} mm in all",
                    reach.edges, show_number(reach.length))
            }
            None => format!("Created {name}"),
        };
        let Some(mesh) = mesh else {
            return Some(format!("{created}. Its exact body is still being built"));
        };
        self.accept_body(id, Ok(mesh));
        Some(created)
    }

    pub(super) fn sketch_face_query(&self, id: ItemId, sketch: &solid_model::Sketch) -> Option<SketchFaceQuery> {
        use solid_engine::Curve;
        use solid_viewport::math::{to_local_dir, to_local_point};
        let curve = sketch.outlines.first().and_then(|(_, edges)| edges.first())
            .and_then(|edge| dimensions::lookup(&sketch.curves, *edge))?;
        let (p, offset) = match curve {
            Curve::Line { a, .. } => (a, 0.),
            Curve::Arc { start, .. } => (start, 0.),
            Curve::Circle { center, radius } => (center, radius),
        };
        let [u, v] = dimensions::lookup(&sketch.points, p)?;
        let frame = features::sketch_plane(self.doc.world_matrix(id), sketch.plane);
        let sample = add(frame.origin, add(scale(frame.u, u + offset), scale(frame.v, v)));
        let normal = cross(frame.u, frame.v);
        let candidates: Vec<_> = self.displayed_items().into_iter().filter_map(|root| {
            let body = self.bodies.get(&root.id).filter(|b| b.current)?;
            let m = self.scene_matrix(root);
            let at = FacePick { point: to_local_point(&m, sample), normal: to_local_dir(&m, normal) };
            let scale = body.mesh.min.into_iter().chain(body.mesh.max).map(f32::abs).fold(1., f32::max);
            let tolerance = f64::from(4. * f32::EPSILON * scale);
            if (0..3).any(|i| at.point[i] < f64::from(body.mesh.min[i]) - tolerance ||
                              at.point[i] > f64::from(body.mesh.max[i]) + tolerance) { return None; }
            Some((body.mesh.clone(), at, tolerance))
        }).collect();
        (!candidates.is_empty()).then_some(SketchFaceQuery(candidates))
    }


}

pub(super) struct SketchFaceQuery(Vec<(Arc<Mesh>, FacePick, f64)>);

impl SketchFaceQuery {
    pub(super) fn on_face(self) -> bool {
        self.0.into_iter().any(|(mesh, at, tolerance)| {
            #[cfg(test)]
            HINT_FACE_SCANS.with(|count| count.set(count.get() + 1));
            mesh.hole_entry(at).is_some_and(|(face, entry)|
                dot(sub(entry.point, at.point), at.normal).abs() <= tolerance &&
                mesh.face(face).and_then(|face| face.normal).is_some_and(|n| dot(n, at.normal) > 1. - 1e-10))
        })
    }
}

#[cfg(test)]
thread_local! { static HINT_FACE_SCANS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

pub(super) mod hole_spec;
mod edge_hole;
pub(crate) use edge_hole::{EdgeHole,EdgeReply};
mod hole_position;
mod hole_points;
pub(super) use hole_position::HoleFace;

#[cfg(test)]
impl From<solid_engine::Built> for FinishReply {
    fn from(batch: solid_engine::Built) -> Self {
        let (body, result) = batch.bodies.into_iter().next().expect("test finish job builds one body");
        Self::new(batch.revision, body, result)
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod reach_table;

mod face_sketch;
pub(super) use face_sketch::PendingFaceSketch;
pub(super) use hole_points::PendingHolePoints;
