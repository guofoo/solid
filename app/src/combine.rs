//! Document decisions for combinations and their display in the window.

use super::{
    mass_properties::BodyMeasures, object_list::ObjectRow, show_number, view_mesh,
    BuiltBody, State,
};
use solid_engine::{BuildError, Job, Mesh, Solid};
use solid_model::{CombineMode, Document, Item, ItemId, Kind};
use std::sync::Arc;

pub(super) const EAGER_DEPTH: usize = 128;

#[cfg(test)]
thread_local! { static SKETCH_AREA_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

pub(super) fn sketch_area_note(profile: &solid_engine::Profile, area: Option<f64>) -> String {
    if area == Some(0.) {
        if let Some(warning) = super::features::extrude_warning(profile) { return warning; }
    }
    let n = profile.outlines.len();
    let area = area.map(show_number).unwrap_or_else(|| "unknown".into());
    format!("{n} closed outline{}, area {area} mm2", if n == 1 { "" } else { "s" })
}

// Tests only: what a take costs (refreshflake2, S4): walks of the document to say the parts'
// failures, takes that changed the window, walks the tree's rows made, failing rows looked at.
#[cfg(test)]
thread_local! {
    pub(crate) static TAKES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(crate) static TREES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(super) fn root_of(doc: &Document, mut id: ItemId) -> Option<&Item> {
    while let Some(parent) = doc.parent_of(id) {
        id = parent;
    }
    doc.item(id)
}

// A sweep rail can be open by design. A sketch used as a section needs a profile.
fn any_input(doc: &Document, root: &Item, matches: impl Fn(&Item, bool) -> bool) -> bool {
    let mut pending = vec![(root, false)];
    while let Some((input, rail)) = pending.pop() {
        if matches(input, rail) { return true; }
        for child in doc.inputs_of(input.id) {
            // A sweep's rail, a Rib's line and a Hole's points are not profiles (v0.34.1: a part
            // whose Hole lost its points no longer keeps drawing its last body).
            let rail = matches!(input.kind, Kind::Sweep { path, .. } if path == child.id)
                || matches!(input.kind, Kind::Rib { sketch, .. } | Kind::Hole { sketch: Some(sketch), .. } if sketch == child.id);
            pending.push((child, rail));
        }
    }
    false
}

fn open_profile(item: &Item, rail: bool) -> bool {
    !rail && matches!(&item.kind, Kind::Sketch(s) if !s.has_closed_profile())
}

pub(super) fn has_open_profile(doc: &Document, item: &Item) -> bool {
    any_input(doc, item, open_profile)
}

fn retains_last_body(doc: &Document, item: &Item) -> bool {
    any_input(doc, item, |i, rail| open_profile(i, rail) || doc.sketch_has_support(i.id)
        || i.kind.is_modifier() || matches!(i.kind, Kind::Extrude { draft, .. } if draft != 0.))
}

// A failed drafted base still has a display-only preview of its straight extrusion.
fn draft_preview(doc: &Document, root: ItemId, engine: &mut dyn solid_engine::Engine,
    stop: &dyn Fn() -> bool) -> Option<Arc<Mesh>> {
    let Kind::Extrude { sketch, height, both, draft } = doc.item(root)?.kind else { return None };
    if draft == 0. { return None; }
    let input = doc.item(sketch)?;
    let Kind::Sketch(profile) = &input.kind else { return None };
    let plane = profile.plane;
    let straight = Solid::Extrude { profile: doc.profile_of(sketch)?, plane, height, both };
    let placed = Solid::Placed { solid: Box::new(straight), position: input.position, rotation: input.rotation };
    engine.build_cancellable(&placed, stop).ok()
}

#[cfg(test)]
pub(super) fn surviving_body(doc: &Document, root: ItemId, engine: &mut dyn solid_engine::Engine,
    stop: &dyn Fn() -> bool) -> Option<Arc<Mesh>> {
    doc.build_history(root, engine, stop)?.rows.remove(&root)?.mesh
        .or_else(|| draft_preview(doc, root, engine, stop))
}

#[derive(Default)]
pub(super) struct MeasureReadout {
    pub numbers: Option<String>,
    pub state: MeasureState,
}

#[derive(Default)]
pub(super) enum MeasureState {
    #[default]
    Ready,
    RolledBack,
    Building,
    Updating,
    Checking,
    Rechecking,
    About(String),
    Failed(String),
}

const EXACT_BUILDING: &str = "checking exact geometry: the exact body is still being built";

impl MeasureReadout {
    fn with_state(state: MeasureState) -> Self { Self { numbers: None, state } }

    pub fn state_text(&self) -> std::borrow::Cow<'_, str> {
        use MeasureState::*;
        match &self.state {
            Ready => "".into(),
            RolledBack => super::history::ROLLED_MEASURE.into(),
            Building => "building".into(),
            Updating => "updating...".into(),
            Checking => "(checking exact geometry)".into(),
            Rechecking if self.numbers.is_some() => format!("({EXACT_BUILDING})").into(),
            Rechecking => EXACT_BUILDING.into(),
            About(reason) => format!("approximate: {reason}").into(),
            Failed(reason) => reason.as_str().into(),
        }
    }
}

enum FailureNote<'a> {
    CheckingHistory,
    CheckingInput(&'a str),
    Waiting { item: &'a str, input: &'a str, error: Option<&'a BuildError> },
    Reported(&'a BuildError),
}

impl FailureNote<'_> {
    fn into_error(self) -> BuildError {
        match self {
            Self::CheckingHistory => BuildError::new("Checking feature history"),
            Self::CheckingInput(item) => BuildError::new(format!("Checking the input to {item}")),
            Self::Waiting { item, input, error } => BuildError::waiting_for(item, input, error),
            Self::Reported(error) => error.clone(),
        }
    }
}

impl State {
    /// Preserve pick order: the document uses the first selected root as the base.
    pub(super) fn view_selection(&self) -> (Vec<ItemId>, Vec<ItemId>) {
        let mut selected = Vec::new();
        let mut marked = Vec::new();
        for &id in self.inputs().rows() {
            if let Some(root) = root_of(&self.doc, id).filter(|root| root.visible || !root.is_body()) {
                if root.id == id || self.rollback_body() == Some(id) {
                    selected.push(id);
                } else if !marked.contains(&root.id) {
                    marked.push(root.id);
                }
            }
        }
        (selected, marked)
    }

    pub(super) fn combine_selected(&mut self, mode: CombineMode) -> String {
        let rolled_stock = self.rollback_body();
        for &id in self.inputs().rows() {
            if Some(id) == rolled_stock && self.inputs().rows().first() == Some(&id) { continue; }
            if let Some(parent) = self.doc.parent_of(id) {
                return format!(
                    "Choose separate bodies to combine. {} is part of {}",
                    self.doc.item(id).unwrap().name,
                    self.doc.item(parent).unwrap().name
                );
            }
        }
        let (roots, _) = self.view_selection();
        let id = match self.doc.combine_at(mode, &roots) {
            Ok(id) => id,
            Err(reason) => return reason,
        };
        self.select_result(vec![id]);
        let name = &self.doc.item(id).unwrap().name;
        let made = if mode == CombineMode::Cut {
            let base = &self.doc.item(roots[0]).unwrap().name;
            let tools = roots.len() - 1;
            let noun = if tools == 1 { "body" } else { "bodies" };
            format!("{name}: {base} minus {tools} {noun}")
        } else {
            format!("{name} of {} bodies", roots.len())
        };
        // Bodies of different densities were just joined: which one the result takes is part
        // of the answer, after what was made.
        match self.combination_density_notice(id) {
            Some(notice) => format!("{made}. {notice}"),
            None => made,
        }
    }

    /// What the panel says about a combination: the density its mass uses, and what the last
    /// build of it found. Lasting, so not repeated in the status after every edit.
    pub(super) fn combination_notice(&self, id: ItemId) -> Option<String> {
        // A repeat whose chain has a row switched off says why it makes nothing (seed1, N-203).
        self.idle_words(id).or_else(|| self.notices(id, true))
    }

    /// What the status says of a combination after it is built or selected: only what the
    /// build found (a cut that removes nothing, bodies that do not touch, a copy that misses).
    /// A density is a lasting property of the part and stays in the panel (README tour, 2026-12-03).
    pub(super) fn change_notice(&self, id: ItemId) -> Option<String> {
        self.row_notice(id).map(|notice| notice.words)
    }

    /// The row's notice, classed where it is made, by values (N-165): `short` when it says that
    /// something is missing or did nothing (a count short of its total, a copy left out, a
    /// repeat or a combination that adds or removes nothing, bodies that do not touch); a full
    /// count says that all is well.
    pub(crate) fn row_notice(&self, id: ItemId) -> Option<crate::health::Notice> {
        // failure_text already includes this row's measured omissions.
        if self.failures.contains_key(&id) { return None; }
        let item = self.doc.item(id)?;
        if !matches!(item.kind, Kind::Combine { .. }) {
            let count = self.counted(id);
            let repeat = self.repeat_notice(id);
            let short = count.as_ref().is_some_and(|c| c.short) || repeat.is_some();
            let notes: Vec<String> = count.map(|c| c.words).into_iter().chain(repeat.map(str::to_owned)).collect();
            #[cfg(test)]
            let short = short || crate::health::out("STATUS1_OUT_CLASS");
            return (!notes.is_empty()).then(|| crate::health::Notice { words: notes.join(". "), short });
        }
        // Every notice a combination's build makes says that something did nothing or is apart.
        self.notices(id, false).map(|words| crate::health::Notice { words, short: true })
    }

    fn notices(&self, id: ItemId, density: bool) -> Option<String> {
        let item = self.doc.item(id)?;
        let Kind::Combine { mode, inputs, .. } = &item.kind else {
            let notes: Vec<_> = self.copies_cut(id).map(|(_, words)| words).into_iter()
                .chain(self.repeat_notice(id).map(str::to_owned)).collect();
            return (!notes.is_empty()).then(|| notes.join(". "));
        };
        if item.suppressed || self.failures.contains_key(&id) { return None; }
        let report = self.shown_measures(item)?.combination?;
        let mut notes: Vec<_> = self.combination_density_notice(id).filter(|_| density).into_iter().collect();
        if let Some(index) = report.unchanged_tool {
            if *mode == CombineMode::Cut { notes.push("The cut removes no material".into()); }
            else if inputs.len() == 2 { notes.push("The tool adds no material".into()); }
            else { notes.push(format!("{} adds no material", self.doc.item(*inputs.get(index+1)?)?.name)); }
        }
        if report.separate_pieces { notes.push("The bodies do not touch".into()); }
        // A cut that leaves its part in more pieces than it had says so, on its row's panel
        // for as long as it is true (N-093).
        if let Some(pieces) = report.split_pieces.filter(|_| *mode == CombineMode::Cut) {
            notes.push(format!("The cut leaves the part in {pieces} pieces that do not touch"));
        }
        (!notes.is_empty()).then(|| notes.join(". "))
    }

    // Only evaluated input failures propagate. Suppressing a combination passes
    // through its stock, so a broken tool cannot block that branch.
    fn evaluated_inputs(&self, id: ItemId) -> Vec<&Item> {
        let mut inputs = self.doc.inputs_of(id);
        // A sketch's face or plane and a plane's faces are supports: a failure under one is
        // waited for, not the sketch's or the plane's own (review I, finding 7; Law V (a), (c)).
        let rolled = self.rolled_rows();
        for support in self.doc.evaluated_support_ids(id, &rolled).into_iter().filter_map(|s| self.doc.item(s)) {
            if !inputs.iter().any(|i| i.id == support.id) { inputs.push(support); }
        }
        if self.doc.item(id).is_some_and(|i| i.suppressed) { inputs.truncate(1); }
        inputs
    }

    pub(super) fn failed_input(&self, id: ItemId) -> Option<&Item> {
        if let Some(row) = self.history.row(id) { return self.doc.item(row.waiting_for?); }
        if self.failures.is_empty() { return None; }
        let item = self.doc.item(id)?;
        // Law V (h) (N-524): what a sketch or reference plane waits for is answered in one
        // place, the model's, from the installed histories (their rows and left-out sets).
        if matches!(item.kind, Kind::Sketch(_)) || item.reference_plane().is_some() {
            let rolled = self.rolled_rows();
            let cause = self.doc.failed_support_in(
                id,
                &rolled,
                |k| self.history.row(k),
                |k| self.history.is_omitted(k),
                |k| self.failures.contains_key(&k),
            )?;
            return self.doc.item(cause).filter(|c| self.failures.contains_key(&c.id));
        }
        let mut input = self.evaluated_inputs(id).into_iter().find(|i| self.failures.contains_key(&i.id))?;
        loop {
            if let Some(row) = self.history.row(input.id) {
                return self.doc.item(row.waiting_for.unwrap_or(input.id))
                    .filter(|c| self.failures.contains_key(&c.id));
            }
            if matches!(input.kind, Kind::Sketch(_)) || input.reference_plane().is_some() {
                return Some(self.failed_input(input.id).unwrap_or(input));
            }
            let Some(next) = self.evaluated_inputs(input.id).into_iter().find(|i| self.failures.contains_key(&i.id)) else {
                return Some(input);
            };
            input = next;
        }
    }

    /// An input of this feature, at any depth, is still being built in this round. The nested
    /// worker answers a part's features in no fixed order, so a feature's build that contains
    /// a failing input can come back first; until that input has answered, the failure is not
    /// known to be this feature's own (N-090, the seventh by-hand session's finding 3).
    pub(super) fn input_being_built(&self, id: ItemId) -> bool {
        if self.history.row(id).is_some() { return false; }
        let mut seen = std::collections::HashSet::new();
        let mut inputs = self.evaluated_inputs(id);
        while let Some(input) = inputs.pop() {
            if !seen.insert(input.id) { continue; }
            if input.shape().is_none() && (self.nested_builds.pending.contains(&input.id)
                || self.root_builds.pending.contains(&input.id)) {
                return true;
            }
            inputs.extend(self.evaluated_inputs(input.id));
        }
        false
    }

    /// The part this row belongs to is still in its round: its body is being built, or it
    /// failed and its history is still to say what failed and what is left out.
    pub(super) fn part_round_running(&self, id: ItemId) -> bool {
        let Some(root) = root_of(&self.doc, id).map(|r| r.id) else { return false };
        self.root_builds.pending.contains(&root) || self.failures.contains_key(&root)
            && !self.history.parts.contains_key(&root)
            && self.root_builds.submitted.iter().flatten().any(|(id, _)| *id == root)
    }

    fn checking_input_history(&self, id: ItemId) -> bool {
        if self.history.receive.is_none() { return false; }
        let Some((revision, document, roots)) = &self.history.request else { return false };
        if *revision != self.root_builds.revision || *document != self.doc.revision()
            || self.history.row(id).is_some() || self.failed_input(id).is_none() { return false; }
        let pending = |id| {
            let mut next = Some(id);
            while let Some(item) = next {
                if roots.contains(&item) && !self.history.parts.contains_key(&item) { return true; }
                next = self.doc.parent_of(item);
            }
            false
        };
        if pending(id) { return true; }
        // A free sketch or plane has no owning part. Ask the same support walk
        // (including planes and walked-up edges) only about outstanding requests.
        self.doc.failed_support_in(id, &self.rolled_rows(), |_| None, |_| false, pending).is_some()
    }

    pub(super) fn build_failure(&self, id: ItemId) -> Option<BuildError> {
        self.failure_note(id).map(FailureNote::into_error)
    }

    fn failure_note(&self, id: ItemId) -> Option<FailureNote<'_>> {
        if let Some(row) = self.history.row(id) { return row.failure.as_ref().map(FailureNote::Reported); }
        let own = self.failures.get(&id)?;
        if self.checking_input_history(id) { return Some(FailureNote::CheckingHistory); }
        let item = self.doc.item(id)?;
        if self.input_being_built(id) {
            return Some(FailureNote::CheckingInput(&item.name));
        }
        if let Some(cause) = self.failed_input(id) {
            // A repair preview can replace the display error with another row's.
            let error = match self.history.row(cause.id) {
                Some(row) => row.failure.as_ref(),
                None => self.failures.get(&cause.id),
            };
            return Some(FailureNote::Waiting { item: &item.name, input: &cause.name, error });
        }
        Some(FailureNote::Reported(own))
    }

    /// What this row waits for, when the tree reads "(waiting for X)": a failure that is not
    /// its own, the round over for its part. The tree's rows and the status's count both
    /// ask this one function (review I3, finding 11).
    pub(super) fn waits_for(&self, item: &Item) -> Option<&Item> {
        if item.suppressed || !self.failures.contains_key(&item.id)
            || self.checking_input_history(item.id) || self.input_being_built(item.id) { return None; }
        let cause = self.failed_input(item.id)?;
        (self.history.row(item.id).is_some() || !self.part_round_running(item.id)).then_some(cause)
    }

    pub(super) fn feature_building(&self, item: &Item) -> bool {
        item.is_body() && !item.suppressed && item.shape().is_none()
            && !matches!(item.kind, Kind::Imported(_))
            && self.root_builds.pending.contains(&item.id)
    }

    /// Why the exact build of this row's body was given up for time, if it was (N-088).
    pub(super) fn exact_given_up(&self, id: ItemId) -> Option<&'static str> {
        self.bodies.get(&id).filter(|b| b.current).and_then(|b| b.mesh.exact_given_up())
            .or_else(|| self.failures.get(&id).and_then(solid_engine::BuildError::given_up))
    }

    /// Whether the exact build of this row's body ended because its worker could not start or
    /// stopped: Rebuild tries again (workersay1).
    pub(super) fn exact_worker_failed(&self, id: ItemId) -> bool {
        self.bodies.get(&id).filter(|b| b.current).is_some_and(|b| b.mesh.exact_worker_failed())
    }

    pub(super) fn panel_rebuild_target(&self) -> Option<ItemId> {
        let id = self.props_item?;
        if self.exact_given_up(id).is_none() && !self.exact_worker_failed(id) {
            return None;
        }
        let root = root_of(&self.doc, id)?;
        (!self.root_builds.pending.contains(&root.id) && !self.rolled_rows().contains(&id))
            .then_some(root.id)
    }

    /// Rebuild: the part of this row is built again afresh, with a new allowance (N-088).
    pub(super) fn rebuild_part(&mut self, id: ItemId) -> String {
        let Some(root) = root_of(&self.doc, id).map(|r| r.id) else { return "Select a row of a part to rebuild".into() };
        self.root_builds.submitted = None;
        self.root_builds.finalized.remove(&root);
        if let Some(body) = self.bodies.get_mut(&root) { body.current = false; }
        // The verdict "given up for time" is withdrawn while the part is built again: the tree
        // and the status say it is being built, not that it failed (status1).
        let doc = &self.doc;
        self.failures.retain(|id, error| error.given_up().is_none() || root_of(doc, *id).is_none_or(|r| r.id != root));
        let name = self.doc.part_name(root).unwrap_or_else(|| self.doc.item(root).unwrap().name.clone());
        format!("Rebuilding {name}")
    }

    pub(super) fn duplicate_selection(&mut self) -> String {
        if self.inputs().rows().is_empty() {
            return "Select something to duplicate".into();
        }
        let (roots, _) = self.view_selection();
        if roots.is_empty() {
            return "Select the whole body to duplicate it".into();
        }
        if let Err(reason) = self.doc.check_duplicate_copies(&roots) { return reason; }
        let copies = self.doc.duplicate(&roots);
        if copies.is_empty() { return "There are not enough item ids to duplicate this selection".into(); }
        self.added.extend_from_slice(&copies);
        self.select_result(copies);
        "Duplicated".into()
    }

    pub(super) fn position_heading(&self, id: ItemId) -> String {
        let Some(item) = self.doc.item(id) else { return "Position (mm)".into() };
        let root = root_of(&self.doc, id).unwrap_or(item);
        let part = root.is_body().then(|| self.doc.part_name(root.id)).flatten();
        if self.inputs().heading_ids().contains(&id) { return format!("{} position (mm)", part.as_deref().unwrap_or(&item.name)); }
        // The tree lists a part's features one level deep: a feature's stock sits beside it,
        // under the part. Name the row an item is shown under, not the feature that wraps it.
        let mut child = id;
        let mut shown_in = self.doc.parent_of(id).and_then(|parent| self.doc.item(parent));
        while let Some(parent) = shown_in.filter(|p| p.id != root.id) {
            let stock = self.doc.inputs_of(parent.id).first().is_some_and(|s| s.id == child && s.is_body());
            if !stock { break; }
            child = parent.id;
            shown_in = self.doc.parent_of(child).and_then(|up| self.doc.item(up)).or(Some(root));
        }
        // Where every frame between the item and its part is the part's own, the numbers are
        // in the part and the label names it, for a sketch, a plane or a tool as for a
        // feature (N-088, F14 of the fifth by-hand session).
        let in_part = self.doc.shares_part_position_frame(id, root.id);
        match shown_in {
            Some(parent) if parent.id != root.id && !in_part => format!("{} position in {} ({}, mm)",item.name,parent.name,part.as_deref().unwrap_or(&root.name)),
            Some(_) if in_part => format!("{} position in {} (mm)", item.name, part.as_deref().unwrap_or(&root.name)),
            Some(parent) => format!("{} position in {} (mm)", item.name, part.as_deref().unwrap_or(&parent.name)),
            None => format!("{} position (mm)", part.as_deref().unwrap_or(&item.name)),
        }
    }

    pub(super) fn size_heading(&self, item: &Item) -> String {
        let heading = match &item.kind {
            Kind::Sketch(_) if item.plane_link.is_some() => item.plane_link.and_then(|link| self.doc.item(link.plane))
                .map_or_else(|| "Sketch on a plane".into(), |plane| format!("Sketch on {}", plane.name)),
            Kind::Sketch(s) if s.attachment.is_some() => {
                let Some(face) = item.pick_names.first().and_then(Option::as_ref) else { return "Sketch on a face".into() };
                let plane = self.sketch_frames.get(&item.id).map_or(s.plane, |frame| frame.plane);
                let local = solid_engine::plane_axes(plane).2;
                let normal = self.sketch_matrix(item.id).map(|[x,y,z,_]| x*local[0] + y*local[1] + z*local[2]);
                format!("Sketch on {}", self.doc.pick_description_on_face(face, normal))
            }
            Kind::Sketch(s) if s.fixed_face.is_some() => {
                let pose = self.doc.world_matrix(item.id);
                let normal = solid_engine::placed_plane_axes(pose, s.plane).2;
                let offset = (0..3).map(|i| pose[i][3] * normal[i]).sum::<f64>().abs();
                let axis = (0..3).max_by(|&a, &b| normal[a].abs().total_cmp(&normal[b].abs())).unwrap();
                let base = ["Right", "Top", "Front"][axis];
                let digits = |v: f64| (v * 1000.).round() / 1000.;
                if normal[axis].abs() > 1. - 1e-12 {
                    format!("Parallel to {base}, {} mm from it; fixed, does not follow the part", digits(offset))
                } else {
                    let angle = normal[axis].abs().acos().to_degrees();
                    format!("{}° to {base}, {} mm from the origin; fixed, does not follow the part", digits(angle), digits(offset))
                }
            }
            Kind::Sketch(s) => match s.plane {
                solid_engine::Plane::Xy => "Front (XY)",
                solid_engine::Plane::Xz => "Top (XZ)",
                solid_engine::Plane::Yz => "Right (YZ)",
            }
            .into(),
            Kind::Sweep { .. } | Kind::Loft { .. } => super::sections::description(&self.doc, &item.kind),
            Kind::Revolve { .. } => "Revolve (degrees)".into(),
            Kind::Extrude { .. } => "Depth (mm), Draft (degrees)".into(),
            Kind::Hole { spec, diameter, .. } => {
                let size = if *spec == Default::default() { "Size (mm)".into() } else { spec.description(*diameter) };
                if let Some(positions) = self.doc.hole_positions_text(item.id) {
                    return format!("{size} · {positions}");
                }
                let mode = if self.doc.cylinder_hole(item.id).is_some() { "On cylindrical face" }
                    else if self.doc.hole_edge_distances(item.id).is_some() { "From two edges" }
                    else if item.pick_names.first().and_then(Option::as_ref).is_some_and(|n|n.is_centred()) { "Centred on face" }
                    else { "X and Y" };
                format!("{size} · {mode}")
            }
            Kind::Imported(body) => format!("Imported STEP solid ({} faces)",body.face_count()),
            Kind::Shape(_) | Kind::Fillet { .. } | Kind::Chamfer { .. }
            | Kind::Shell { .. } => "Size (mm)".into(),
            Kind::Pattern { pattern: solid_model::PatternKind::Linear { .. } | solid_model::PatternKind::LinearEdge { .. } | solid_model::PatternKind::LinearCylinder { .. } | solid_model::PatternKind::LinearGrid { .. }, .. } => "Linear Pattern".into(),
            Kind::Pattern { pattern: solid_model::PatternKind::Circular { .. } | solid_model::PatternKind::CircularPick { .. }, .. } => "Circular Pattern".into(),
            Kind::Mirror { .. } => "Mirror".into(),
            Kind::Plane(_) => "Reference plane".into(),
            Kind::Rib { .. } => "Rib (mm)".into(),
            Kind::Combine { mode, inputs, .. } => format!("{mode:?} of {} bodies", inputs.len()),
        };
        crate::fields::qualified(heading, crate::fields::construction(&item.kind))
    }

    pub(super) fn measure_readout(&self, item: &Item) -> MeasureReadout {
        use MeasureState::*;
        if self.rolled_rows().contains(&item.id) { return MeasureReadout::with_state(RolledBack); }
        let inner = self.doc.parent_of(item.id).is_some() && self.repair_input() != Some(item.id);
        let builds = if inner { &self.nested_builds } else { &self.root_builds };
        let retrying = builds.retrying.contains(&item.id) || self.feature_building(item);
        if let Some(error) = self.failure_text(item.id).filter(|_| !retrying && !self.history.has_body(item.id)) {
            return MeasureReadout::with_state(Failed(error));
        }
        if item.reference_plane().is_some() {
            return MeasureReadout {
                numbers: self.plane_frame(item.id).is_none().then(|| "Finding plane".into()),
                state: Ready,
            };
        }
        if self.bodies.get(&item.id).is_some_and(|body| !body.current) {
            return MeasureReadout::with_state(if retrying { Rechecking } else { Updating });
        }
        if let Kind::Sketch(s) = &item.kind {
            // Only the sketch's own projection settles its area. Until then even
            // this revision's editor fill may use the file or a previous solve.
            if !s.part_curves.is_empty() && self.nested_builds.pending.contains(&item.id) {
                return MeasureReadout::with_state(Updating);
            }
            let revision = self.doc.revision();
            if let Some((_, _, text)) = self.sketch_readout.borrow().as_ref()
                .filter(|(rev, id, _)| *rev == revision && *id == item.id) {
                return MeasureReadout { numbers: Some(text.clone()), state: Ready };
            }
            let profile = self.display_profile(item.id).unwrap();
            #[cfg(test)]
            SKETCH_AREA_BUILDS.with(|n| n.set(n.get() + 1));
            let mesh = solid_engine::sketch_mesh(&profile, s.plane);
            let text = sketch_area_note(&profile, mesh.ok().map(|m| m.area));
            self.sketch_readout.replace(Some((revision, item.id, text.clone())));
            return MeasureReadout { numbers: Some(text), state: Ready };
        }
        let (measures, builds) = if inner {
            (self.nested_measures.get(&item.id).cloned(), &self.nested_builds)
        } else {
            (self.bodies.get(&item.id).map(|b| BodyMeasures::from_mesh(&b.mesh, self.doc.sketch_miss(item.id))), &self.root_builds)
        };
        let Some(m) = measures else {
            return MeasureReadout::with_state(if retrying { Rechecking } else { Building });
        };
        // The body shown is the one measured: a primitive built from triangles (SOLID_ENGINE=mesh)
        // says "about" like any other, and its mass, area and centre agree with it (review I, 6).
        let line = m.size_and_volume();
        let state = if retrying { Rechecking }
            else if builds.pending.contains(&item.id) { Checking }
            else { m.reason.map_or(Ready, About) };
        MeasureReadout { numbers: Some(line), state }
    }

    #[cfg(test)]
    pub(super) fn measure(&self, item: &Item) -> String {
        let readout = self.measure_readout(item);
        let status = readout.state_text();
        match (readout.numbers.as_deref(), &readout.state) {
            (None, _) => status.into_owned(),
            (Some(line), MeasureState::Ready) => line.into(),
            (Some(line), MeasureState::About(_)) => format!("{line} ({status})"),
            (Some(line), _) => format!("{line} {status}"),
        }
    }

    pub(super) fn record_failure(&mut self, id: ItemId, error: BuildError) -> Option<String> {
        if self.failures.get(&id) == Some(&error) { return None; }
        self.failures.insert(id, error);
        let item = self.doc.item(id)?;
        let note = self.failure_note(id)?;
        if let FailureNote::Reported(error) = note {
            if error.hole_failure.as_ref().is_some_and(|r| r.0.owner == id) {
                return self.failure_text(id);
            }
            if !error.names_feature(&item.name) {
                return Some(self.failure_with_repair(id, &format!("{} could not be built: {error}", item.name)));
            }
        }
        // A row that waits for a failure is its part's to count (`part_key`, refreshflake2 S2:
        // here it was said with the summary of whichever part's history came last).
        Some(self.failure_with_repair(id, &note.into_error().message))
    }

    // This mesh is for display only. The root keeps its failure and cannot be measured or exported.
    pub(super) fn accept_failed_preview(&mut self, root: ItemId, mesh: Arc<Mesh>) {
        if self.failures.contains_key(&root) {
            if self.bodies.get(&root).is_some_and(|b| Arc::ptr_eq(&b.mesh, &mesh)) { return; }
            self.bodies.insert(root, BuiltBody {
                current: false, view: Arc::new(view_mesh(&mesh)), mesh,
            });
        }
    }

    pub(super) fn accept_body(
        &mut self,
        id: ItemId,
        result: Result<Arc<Mesh>, solid_engine::BuildError>,
    ) -> Option<String> {
        let result = match result {
            Err(error) => match self.history.row(id).and_then(|row| row.mesh.clone()) {
                // A request for the repair input may already be in flight when the enclosing
                // history recovers. Publish its evaluated stock even if that raw request fails.
                Some(mesh) => Ok(mesh),
                None => Err(error),
            },
            ok => ok,
        };
        match result {
            Ok(mesh) => {
                self.record_body_status(id);
                if let Some(old) = self.bodies.get_mut(&id).filter(|body| Arc::ptr_eq(&body.mesh, &mesh)) {
                    old.current = true;
                } else {
                    let rebound = self.bodies.get(&id).map(|old| {
                        let picks = self.body_picks(id);
                        super::parts::ReboundPicks::new(picks, &old.mesh, &mesh)
                    });
                    let view = Arc::new(view_mesh(&mesh));
                    let measure = self.bodies.get(&id).and_then(|old| {
                        let item = self.doc.item(id)?;
                        let matrix = self.scene_matrix(item);
                        Some(super::measurement::ReboundMeasure::new(self.measurement.anchors(id), &old.mesh, &mesh, &view, &matrix))
                    });
                    return self.install_body(id, mesh, view, rebound, measure);
                }
                None
            }
            Err(error) => {
                if self.doc.item(id).is_some_and(|i| retains_last_body(&self.doc, i)) {
                    if let Some(body) = self.bodies.get_mut(&id) {
                        body.current = false;
                    }
                } else {
                    self.bodies.remove(&id);
                }
                self.update_body_picks(id, None);
                let failure = self.record_failure(id, error);
                match (failure, self.clear_body_measurement(id)) {
                    (Some(a), Some(b)) => Some(format!("{a}. {b}")),
                    (a, b) => a.or(b),
                }
            }
        }
    }

    pub(super) fn next_job(&mut self) -> Option<Job> {
        let mut roots = if self.rollback.is_some() { self.displayed_items() } else { self.doc.roots() };
        roots.sort_by_key(|item| !item.visible);
        for id in self.repair_inputs().into_iter().rev() {
            if let Some(item) = self.doc.item(id).filter(|i| self.rollback.is_none() && self.doc.parent_of(i.id).is_some()) { roots.insert(0,item); }
        }
        let bodies =
            roots.into_iter().filter(|item| item.is_body()).map(|item| (item.id, self.doc.tagged_solid_of(item.id)
                .unwrap_or_else(|| Solid::Invalid(format!("{} has no solid", item.name))))).collect();
        let rolled_stock = self.rollback_body();
        let mut invalidated = Vec::new();
        let job = self.root_builds.prepare(bodies, |id| {
            if let Some(history) = self.history.parts.remove(&id) {
                // The one record of what the current build fails (delete4, ruling 3): a row this
                // history held is failed as long as a history still current fails it, the part's
                // own when this one was a repair input's. The tree's mark reads it.
                for &id in history.rows.keys() {
                    match self.history.row(id).and_then(|r| r.failure.clone()) {
                        Some(reason) => { self.failures.insert(id, reason); }
                        None => { self.failures.remove(&id); }
                    }
                }
                // A just-validated wrapper may have used this recovered body. Its full history
                // must establish its own omissions before its geometry can be exported.
                if let Some(new_root) = root_of(&self.doc, id).filter(|r| r.id != id) {
                    if let Some(built) = self.bodies.get_mut(&new_root.id) { built.current = false; }
                }
            }
            let keep_preview = (self.doc.parent_of(id).is_none() || rolled_stock == Some(id))
                && self.doc.item(id).is_some_and(|i| i.shape().is_some() || retains_last_body(&self.doc, i));
            if keep_preview {
                if let Some(body) = self.bodies.get_mut(&id) {
                    body.current = false;
                }
            } else {
                self.bodies.remove(&id);
                invalidated.push(id);
            }
            // Removing a repair input from the scene does not invalidate its evaluation in the tree.
            if self.doc.parent_of(id).is_none() { self.failures.remove(&id); }
        });
        for id in invalidated { self.update_body_picks(id, None); }
        let mut job = job?;
        if let Some(id) = self.repair_input().filter(|id| self.history.has_body(*id)) {
            if let Some((_, recipe)) = job.bodies.iter_mut().find(|(item,_)| *item == id) {
                *recipe = self.displayed_solid(id, true)?;
            }
        }
        Some(job)
    }

    // Start recovery only after a failure. Successful roots need no second evaluation.
    pub(super) fn request_failed_previews(&mut self) -> Result<(), String> {
        if self.failures.is_empty() { return Ok(()); }
        let ids: Vec<_> = self.root_builds.submitted.iter().flatten().map(|(id,_)| *id)
            .filter(|id| self.failures.contains_key(id) && !self.history.parts.contains_key(id)
                && !self.root_builds.pending.contains(id)).collect();
        if ids.is_empty() { return Ok(()); }
        let revision = self.root_builds.revision;
        let document = self.doc.revision();
        if self.history.request.as_ref().is_some_and(|(r,d,requested)|
            *r == revision && *d == document && ids.iter().all(|id| requested.contains(id))) { return Ok(()); }
        if self.failed_worker.is_none() || self.failed_worker.as_ref().and_then(solid_engine::Worker::failure).is_some() {
            #[cfg(test)]
            let wake = crate::tests::worker_notice::wake_ui();
            #[cfg(not(test))]
            let wake = super::SignalToUI::set_ui_signal;
            self.failed_worker = Some(solid_engine::Worker::new(
                Box::new(solid_engine::MeshEngine::new()), Box::new(wake),
            ).map_err(|error| format!("The repair preview worker could not start: {error}"))?);
        }
        self.history.request = Some((revision, document, ids.clone()));
        let doc = self.doc.build_snapshot();
        let (send, receive) = std::sync::mpsc::channel();
        self.history.receive = Some(receive);
        #[cfg(all(test, feature = "testtime"))]
        let origin = solid_engine::testtime::document(|| doc.to_json(), self.rollback, "history");
        // The worker's final wake follows the entire batch. A test can take
        // each individual history before that batch completes.
        #[cfg(test)]
        let part_ready = crate::tests::worker_notice::notifier();
        self.failed_worker.as_ref().unwrap().submit_task(move |engine, stop| {
            let mut bodies = Vec::new();
            for id in ids {
                if stop() { break; }
                #[cfg(all(test, feature = "testtime"))]
                let _origin = origin.enter(id);
                if let Some(history) = doc.build_history(id, engine, stop) {
                    if history.rows[&id].mesh.is_none() {
                        if let Some(mesh) = draft_preview(&doc, id, engine, stop) { bodies.push((id, Ok(mesh))); }
                    }
                    let view = history.rows[&id].mesh.as_ref().map(|mesh| Arc::new(view_mesh(mesh)));
                    let _ = send.send(super::history::EvaluatedPart { revision, document, root: id, history, view });
                    #[cfg(test)]
                    part_ready();
                }
            }
            solid_engine::Built { revision, bodies }
        });
        Ok(())
    }

    // The scene worker only builds roots. A separate batch supplies measurements and errors
    // for combinations inside the tree, including when a nested document is first opened.
    pub(super) fn nested_job(&mut self) -> Option<Job> {
        // Materializing a separate Solid for every level of a long history costs
        // quadratic memory. Measure those intermediates when their row is selected.
        let mut deep = std::collections::HashSet::new();
        if self.doc.items().len() > EAGER_DEPTH {
            let mut path = Vec::new();
            let mut pending: Vec<_> = self.doc.roots().into_iter().map(|root| (root, 0)).collect();
            while let Some((item, depth)) = pending.pop() {
                path.truncate(depth);
                if depth >= EAGER_DEPTH { deep.insert(path[depth - EAGER_DEPTH]); }
                path.push(item.id);
                pending.extend(self.doc.inputs_of(item.id).into_iter().map(|input| (input, depth + 1)));
            }
        }
        let hole_sources: std::collections::HashSet<_> = self.doc.items().iter().filter_map(|i| match i.kind {
            Kind::Hole { source, .. } => Some(source), _ => self.repeat_baseline(i),
        }).collect();
        let selected_source = self.selected_nested_source();
        let failed_inputs: std::collections::HashSet<_> = self.failures.keys()
            .flat_map(|id| self.evaluated_inputs(*id)).map(|i| i.id).collect();
        let rolled = self.rolled_rows();
        let omitted = self.history.omitted_items();
        let projected = self.projection_target()
            .filter(|&id| !self.doc.projection_bodies(id, &rolled).is_empty());
        let bodies: Vec<_> = self
            .doc
            .items()
            .iter()
            .filter(|i| !rolled.contains(&i.id) && self.history.row(i.id).is_none())
            .filter(|i| !deep.contains(&i.id) || failed_inputs.contains(&i.id) || self.inputs().rows().contains(&i.id) || selected_source == Some(i.id))
            // Input faces supply Hole coordinates even when the input is a primitive.
            .filter(|i| Some(i.id) == projected || self.doc.sketch_has_support(i.id) || i.reference_plane().is_some() || self.doc.parent_of(i.id).is_some()
                && (i.shape().is_none() || failed_inputs.contains(&i.id) || self.inputs().rows().contains(&i.id) || hole_sources.contains(&i.id) || selected_source == Some(i.id)))
            .filter_map(|item| self.nested_recipe(item, &omitted).map(|recipe| (item.id, recipe)))
            .collect();
        self.prepare_nested(bodies)
    }

    fn selected_nested_source(&self) -> Option<ItemId> {
        match self.inputs().rows() {
            [id] => self.doc.item(*id).and_then(|i| match i.kind {
                Kind::Hole { source, .. } => Some(source), _ => self.repeat_baseline(i),
            }),
            _ => None,
        }
    }

    // An inspected input can need a new measurement even though the document is unchanged.
    // Keep previous work in this revision. A different selection alone does not expire it.
    pub(super) fn selected_nested_job(&mut self) -> Option<Job> {
        let selected_source = self.selected_nested_source();
        let rolled = self.rolled_rows();
        let ids: Vec<_> = self.inputs().rows().iter().copied().chain(selected_source)
            .filter(|id| !self.nested_builds.requested(*id) && !rolled.contains(id) && self.history.row(*id).is_none())
            .filter(|id| self.doc.sketch_has_support(*id) || self.doc.parent_of(*id).is_some()
                && self.doc.item(*id).is_some_and(Item::is_body))
            .collect();
        if ids.is_empty() { return None; }
        let omitted = self.history.omitted_items();
        let mut bodies = self.nested_builds.submitted.clone().unwrap_or_default();
        let mut added = std::collections::HashSet::new();
        for id in ids.into_iter().filter(|id| added.insert(*id)) {
            if let Some(recipe) = self.doc.item(id).and_then(|item| self.nested_recipe(item, &omitted)) {
                bodies.push((id, recipe));
            }
        }
        self.prepare_nested(bodies)
    }

    fn nested_recipe(&self, item: &Item, omitted: &std::collections::HashSet<ItemId>) -> Option<Solid> {
        if self.projection_target() == Some(item.id) {
            let rolled = self.rolled_rows();
            let bodies = self.doc.projection_bodies(item.id, &rolled);
            if !bodies.is_empty() || self.doc.has_projected_part_references(item.id) {
                return self.doc.sketch_projection_query(item.id, &bodies, &rolled, omitted);
            }
        }
        self.doc.nested_body_recipe(item.id, omitted)
    }

    fn prepare_nested(&mut self, bodies: Vec<(ItemId, Solid)>) -> Option<Job> {
        // Editing a sketch invalidates its solution immediately. Its support edges remain
        // pickable between clicks when only this sketch has been edited. This check
        // is independent of history depth, including when the stock has sketches of its own.
        let keep_edges = self.editor.as_ref().and_then(|e| {
            let old = self.nested_builds.submitted.as_ref()?.iter().find(|r| r.0 == e.id)?;
            let new = bodies.iter().find(|r| r.0 == e.id)?;
            match (&old.1, &new.1) {
                (Solid::OnFace(a), Solid::OnFace(b)) if self.doc.only_item_edited_since(e.id, a.source.revision()) && a.same_support_grid(b) => Some(e.id),
                (Solid::OnPlane(a), Solid::OnPlane(b)) if self.doc.only_item_edited_since(e.id, a.revision) && a.same_projection(b) => Some(e.id),
                _ => None,
            }
        });
        // N-323: a sketch that follows the part's edges, asked again for any reason but an edit
        // of itself alone, is unchecked until the answer for this request is taken.
        let asked_again: Vec<ItemId> = bodies.iter()
            .filter(|(id, recipe)| keep_edges != Some(*id)
                && match self.nested_builds.submitted.iter().flatten().find(|old| old.0 == *id) {
                    // `prepare` forgets the final answer of a changed recipe; a recipe asked for
                    // again unchanged after a final answer is not sent (refresh_document).
                    Some(old) => old.1 != *recipe,
                    None => !self.nested_builds.finalized.contains(id),
                })
            .map(|(id, _)| *id)
            .filter(|&id| super::features::sketch(&self.doc, id).is_some_and(|s| !s.part_curves.is_empty()))
            .collect();
        let job = self.nested_builds.prepare(bodies, |id| {
            // Recovery has already published this row, including its measurements or reason.
            if self.history.row(id).is_some() { return; }
            if let Some(s) = self.part_sketches.get_mut(&id).filter(|_| keep_edges != Some(id)) {
                s.edges = Default::default();
                s.fill = Default::default();
            }
            self.nested_measures.remove(&id);
            self.hole_inputs.remove(&id);
            self.failures.remove(&id);
        });
        if job.is_some() {
            self.nested_builds.unchecked.extend(asked_again.into_iter().filter(|id| self.history.row(*id).is_none()));
        }
        job
    }

    // A final nested answer belongs to its submitted recipe. Recovery
    // can change the stock (omissions) without changing document revision.
    // History owns a row it solved itself. A rolled row cannot be submitted.
    pub(super) fn entry_projection_changed(&self, id: ItemId) -> bool {
        if !self.doc.has_projected_part_references(id) || self.history.row(id).is_some()
            || self.rolled_rows().contains(&id) {
            return false;
        }
        // No pick candidates in this query. The model includes all
        // followed owners even when the visible-body list is empty.
        let current = self.doc.sketch_projection_query(id, &[], &self.rolled_rows(), &self.history.omitted_items());
        let submitted = self.nested_builds.submitted.iter().flatten().find(|r| r.0 == id).map(|r| &r.1);
        match (submitted, current.as_ref()) {
            (Some(Solid::OnPlane(old)), Some(Solid::OnPlane(now))) => {
                // A previous request may itself have included extra pick
                // candidates. Compare in owner order, including omissions,
                // source revision and placement, only for the linked edges.
                let Some(links) = &now.references else { return old != now };
                let followed = old.stocks.iter().filter(|s| links.sources.iter().any(|&(_, owner)| owner == s.owner));
                old.frame != now.frame || followed.ne(&now.stocks)
            }
            (old, new) => old != new,
        }
    }

    pub(super) fn plane_projection_requested(&self, id: ItemId) -> bool {
        self.nested_builds.submitted.iter().flatten()
            .any(|(sketch, recipe)| *sketch == id && matches!(recipe, Solid::OnPlane(_)))
    }

    pub(super) fn accept_measure(
        &mut self,
        id: ItemId,
        result: Result<Arc<Mesh>, solid_engine::BuildError>,
    ) -> Option<String> {
        if self.history.row(id).is_some() { return None; }
        match result {
            Ok(mesh) => {
                self.failures.remove(&id);
                self.remember_hole_entries(&mesh);
                if mesh.sketch_frame.is_some() {
                    return self.accept_sketch_projection(id, &mesh);
                }
                self.cache_measure(id, &mesh);
                None
            }
            Err(error) => {
                self.nested_measures.remove(&id);
                self.hole_inputs.remove(&id);
                self.record_failure(id, error)
            }
        }
    }

    pub(super) fn accept_sketch_projection(&mut self, id: ItemId, mesh: &Mesh) -> Option<String> {
        let frame = mesh.sketch_frame?;
        self.sketch_frames.insert(id, frame);
        if mesh.exact {
            let support = self.part_sketches.entry(id).or_default();
            support.edges = mesh.sketch_edges.clone();
            support.fill = mesh.sketch_face_fill.clone();
            if let Some(item) = self.doc.item(id) {
                if let Kind::Sketch(sketch) = &item.kind {
                    if support.remember(
                        sketch,
                        &item.pick_names,
                        mesh.sketch_geometry.as_ref(),
                        mesh.sketch_error.is_some(),
                    ) {
                        self.sketch_readout.replace(None);
                    }
                }
            }
            if let Some(e) = &mesh.sketch_error {
                return self.record_failure(id, e.clone());
            }
        }
        None
    }

    pub(super) fn cache_measure(&mut self, id: ItemId, mesh: &Arc<Mesh>) {
        if (mesh.exact || !self.nested_builds.pending.contains(&id)) &&
            self.doc.parent_of(id).and_then(|p| self.doc.item(p)).is_some_and(|p| matches!(p.kind, Kind::Hole { .. })) {
            let source = self.doc.parent_of(id).and_then(|p| self.bodies.get(&p))
                .filter(|parent| parent.current)
                .map_or_else(|| mesh.clone(), |parent| self.named_hole_input(id, mesh, &parent.mesh));
            self.hole_inputs.insert(id, source);
        }
        self.nested_measures.insert(id, BodyMeasures::from_mesh(mesh, self.doc.sketch_miss(id)));
    }
}

#[derive(Default)]
pub(super) struct BuildList {
    pub(super) retrying: std::collections::HashSet<ItemId>,
    pub(super) finalized: std::collections::HashSet<ItemId>,
    pub(super) pending: std::collections::HashSet<ItemId>,
    pub(super) revision: u64,
    pub(super) submitted: Option<Vec<(ItemId, Solid)>>,
    pub(super) requested: std::collections::HashSet<ItemId>,
    /// N-323: sketches following the part's edges whose answer for the part as it now is has
    /// not been taken (`State::prepare_nested`): set when one is asked again for any change
    /// but an edit of itself alone, cleared by its final answer (a pose or a failure), by a
    /// recovered history, or when a request no longer asks for it.
    pub(super) unchecked: std::collections::HashSet<ItemId>,
}

impl BuildList {
    pub(super) fn clear(&mut self) {
        self.submitted = None;
        self.requested.clear();
        self.retrying.clear();
        self.pending.clear();
        self.finalized.clear();
        self.unchecked.clear();
    }

    pub(super) fn mark_pending(&mut self, job: &Job, refines: bool) {
        self.retrying.clear();
        self.pending.clear();
        if refines { self.pending.extend(job.bodies.iter().map(|(id,_)| *id)); }
        // What this request does not ask for gets no answer: it is not waited for.
        self.unchecked.retain(|id| job.bodies.iter().any(|(asked, _)| asked == id));
    }
    /// Whether a preview of this body may still be taken. Once the engine has answered the
    /// body's present recipe finally (`finalized`, cleared when the recipe changes), no preview
    /// of that recipe is taken: what the window shows at rest is the final answer (N-303). Both
    /// doors by which a display answer becomes a body read it: `take_display_bodies` and
    /// `publish_replacement`.
    pub(super) fn takes_preview(&self, id: ItemId) -> bool {
        !self.finalized.contains(&id)
    }

    pub(super) fn finish(&mut self, id: ItemId) {
        self.retrying.remove(&id);
        self.pending.remove(&id);
        self.unchecked.remove(&id);
        self.finalized.insert(id);
    }

    fn requested(&self, id: ItemId) -> bool { self.requested.contains(&id) }

    fn prepare(&mut self, bodies: Vec<(ItemId, Solid)>, mut invalidate: impl FnMut(ItemId)) -> Option<Job> {
        if self.submitted.as_ref() == Some(&bodies) {
            return None;
        }
        let recipes: std::collections::HashMap<_, _> = bodies.iter().map(|(id, recipe)| (*id, recipe)).collect();
        for old in self.submitted.iter().flatten() {
            if recipes.get(&old.0).is_none_or(|recipe| **recipe != old.1) {
                self.finalized.remove(&old.0);
                invalidate(old.0);
            }
        }
        self.revision += 1;
        self.requested = recipes.into_keys().collect();
        self.submitted = Some(bodies.clone());
        Some(Job {
            revision: self.revision,
            bodies,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::MeshEngine;
    use solid_model::ShapeKind;

    #[test]
    fn selecting_a_partly_cut_hole_row_names_its_omission_once() {
        for (file, copy) in [
            (include_str!("../../docs/notes/2026-12-05/review-r-work/parts/terrace-one-0-Circular-pattern.solid"), "At copy 2, Drill at Point 1"),
            (include_str!("../../docs/notes/2026-12-05/review-r-work/parts/terrace-one-0-Mirror-pattern.solid"), "At the mirrored copy, Drill at Point 1"),
        ] {
            let mut state = State::default();
            state.doc = solid_model::Document::from_json(file).unwrap();
            let root = state.doc.roots().last().unwrap().id;
            let history = state.doc.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
            let answer = &history.rows[&root];
            assert!(answer.failure.is_none());
            state.accept_body(root, Ok(answer.mesh.as_ref().unwrap().clone()));
            state.select_row(Some(root), false, false);
            let words = state.gesture_status();
            assert!(words.starts_with(&format!("Selected Copies. 1 of 2 holes cut. {copy} begins inside")), "{words}");
            assert_eq!(words.matches("begins inside").count(), 1, "{words}");
        }
    }

    #[test]
    fn the_selected_mirror_numbers_every_omitted_drill_in_its_seed_row() {
        let mut state = State::default();
        state.doc = solid_model::Document::from_json(include_str!(
            "../../crates/model/tests/fixtures/by-hand-5/cover-fresh-hole-timeout.solid")).unwrap();
        let root = state.doc.roots().last().unwrap().id;
        let recipe = state.doc.tagged_solid_of(root).unwrap();
        let mesh = MeshEngine::new().build_within(&recipe, crate::worker_failures::GATE_WAIT).unwrap();
        // Each of the four moved drills lies in an opening. The body is Mirror 2 of cover-v1.
        assert!(mesh.exact && (mesh.volume - 50774.977578).abs() < 0.0005);
        state.accept_body(root, Ok(mesh));
        let (caption, words) = state.copies_cut(root).unwrap();
        assert_eq!(caption, "4 of 8 cut");
        // Each drill of the seed row by where it stands in the mirrors under this one (copysay1).
        for drill in ["Hole 1", "Hole 1 in the copy of Mirror 1", "Hole 1 in the copy of Mirror 2", "Hole 1 in the copy of Mirror 1 in the copy of Mirror 2"] {
            let drill = format!("At the mirrored copy, {drill} lands");
            assert_eq!(words.split(". ").filter(|s| s.starts_with(&drill)).count(), 1, "{drill}: {words}");
        }
    }

    #[test]
    fn a_mirror_keeps_its_seed_row_and_its_moved_row_distinct_in_the_status() {
        let mut state = State::default();
        state.doc = solid_model::Document::from_json(include_str!(
            "../../docs/notes/2026-12-04/review-n-work/multi-ui.solid")).unwrap();
        let mirror = state.doc.mirror_with_mode(4, solid_model::Plane3::Yz, 0., true, false).unwrap();
        let recipe = state.doc.tagged_solid_of(mirror).unwrap();
        let result = MeshEngine::new().build_within(&recipe, crate::worker_failures::GATE_WAIT);
        state.accept_measure(mirror, result);
        let (_, words) = state.copies_cut(mirror).unwrap();
        // The bore at sketch point 2 of the pattern's third copy, at the mirror's original and in
        // its copy, by the same words (copysay1).
        for hole in ["Hole 1 at Point 2 in copy 3 of Linear Pattern 1 ", "At the mirrored copy, Hole 1 at Point 2 in copy 3 of Linear Pattern 1 "] {
            assert_eq!(words.split(". ").filter(|s| s.starts_with(hole)).count(), 1, "{hole}: {words}");
        }
    }

    #[test]
    fn n4_inspecting_a_legacy_hole_row_under_a_fillet_reports_its_completed_build() {
        use solid_engine::Engine;
        let mut state = State::default();
        state.doc = solid_model::Document::from_json(include_str!(
            "../../docs/notes/2026-12-04/review-n-work/nested-0-1.solid")).unwrap();
        let mut engine = MeshEngine::new();
        let fillet = state.doc.tagged_solid_of(4).unwrap();
        assert!((engine.build(&fillet).unwrap().volume - 22277.788).abs() < 0.001);
        let job = state.nested_job().unwrap();
        let (_, recipe) = job.bodies.iter().find(|(id, _)| *id == 3).unwrap();
        let mesh = engine.build(recipe).unwrap();
        assert!((mesh.volume - 22303.540).abs() < 0.001);
        state.accept_measure(3, Ok(mesh));
        let (caption, status) = state.copies_cut(3).unwrap();
        assert_eq!(caption, "3 of 4 cut");
        assert!(status.starts_with("3 of 4 holes cut. Copy 4 lands off the part"));
        assert!(state.measure(state.doc.item(3).unwrap()).contains("22303.54"));
        // Review AS, 10: the panel's notice of a single missing copy ends with its stop.
        state.select_row(Some(3), false, false);
        let note = state.selection_panel_note();
        assert!(note.starts_with("3 of 4 holes cut. Copy 4 lands off the part") && note.ends_with("count or plane."), "{note}");
    }

    #[test]
    fn shallow_nested_measures_stay_eager_in_a_large_document() {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        let c = s.doc.add(ShapeKind::Box);
        let inner = s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
        s.doc.combine(CombineMode::Union, &[inner, c]).unwrap();
        for _ in 0..128 { s.doc.add(ShapeKind::Box); }
        assert!(s.nested_job().unwrap().bodies.iter().any(|(id, _)| *id == inner));
    }

    #[test]
    fn measure_reports_updating_while_a_previous_mesh_is_visible() {
        use solid_engine::Engine;
        let mut s = State::default();
        let base = s.doc.add(ShapeKind::Box);
        let root = s.doc.shell(base, 1., None).unwrap();
        let mut engine = MeshEngine::new();
        let job = s.next_job().unwrap();
        s.accept_body(root, engine.build(&job.bodies[0].1));
        let old = s.measure(s.doc.item(root).unwrap());
        s.doc.set_suppressed(root, true);
        let job = s.next_job().unwrap();
        assert_eq!(s.measure(s.doc.item(root).unwrap()), "updating...");
        s.accept_body(root, engine.build(&job.bodies[0].1));
        assert_ne!(s.measure(s.doc.item(root).unwrap()), old);
    }

    #[test]
    fn only_root_solids_are_submitted_and_only_input_placement_rebuilds_them() {
        let mut s = State::default();
        let base = s.doc.add(ShapeKind::Box);
        let tool = s.doc.add(ShapeKind::Cylinder);
        let cut = s.doc.combine(CombineMode::Cut, &[base, tool]).unwrap();
        assert_eq!(s.next_job().unwrap().bodies, [(cut, s.doc.tagged_solid_of(cut).unwrap())]);
        s.doc.set_position(cut, [5.0; 3]);
        assert!(s.next_job().is_none());
        s.doc.set_position(tool, [2.0; 3]);
        assert_eq!(s.next_job().unwrap().bodies, [(cut, s.doc.tagged_solid_of(cut).unwrap())]);
        s.doc.set_visible(cut, false);
        assert!(s.next_job().is_none());
    }

    #[test]
    fn combining_needs_two_roots_and_keeps_the_first_pick_as_base() {
        for mode in [CombineMode::Cut, CombineMode::Union, CombineMode::Intersect] {
            let mut s = State::default();
            let a = s.doc.add(ShapeKind::Cylinder);
            let b = s.doc.add(ShapeKind::Cylinder);
            let plate = s.doc.add(ShapeKind::Box);
            s.set_input_rows(vec![plate]);
            let revision = s.doc.revision();
            let refuse = "Select two or more bodies: the first one selected is the base";
            assert_eq!(s.combine_selected(mode), refuse);
            assert_eq!(s.doc.revision(), revision);
            s.set_input_rows(vec![plate, b, a]);
            let message = s.combine_selected(mode);
            assert_eq!(
                message,
                match mode {
                    CombineMode::Cut => "Cut 1: Box 1 minus 2 bodies",
                    CombineMode::Union => "Union 1 of 3 bodies",
                    CombineMode::Intersect => "Intersect 1 of 3 bodies",
                }
            );
            let root = s.inputs().rows()[0];
            assert_eq!(s.inputs().rows().len(), 1);
            assert_eq!(
                s.doc.inputs_of(root).iter().map(|i| i.id).collect::<Vec<_>>(),
                [plate, b, a]
            );
            s.set_input_rows(vec![b, root, plate]);
            assert_eq!(s.combine_selected(mode), format!("Choose separate bodies to combine. Cylinder 2 is part of {mode:?} 1"));
            assert!(s.doc.undo());
            assert_eq!(s.doc.roots().len(), 3);
        }
    }

    #[test]
    fn nested_rows_follow_their_parent_in_base_first_order_at_each_depth() {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        let c = s.doc.add(ShapeKind::Box);
        let d = s.doc.add(ShapeKind::Box);
        let ab = s.doc.combine(CombineMode::Cut, &[b, a]).unwrap();
        let abc = s.doc.combine(CombineMode::Union, &[ab, c]).unwrap();
        s.set_input_rows(vec![a]);
        let rows = s.tree_rows();
        assert_eq!(
            rows.iter().map(|r| (r.id, r.depth)).collect::<Vec<_>>(),
            [(abc, 0), (b, 1), (ab, 1), (a, 2), (abc, 1), (c, 2), (d, 0), (d, 1)]
        );
        assert!(rows[3].selected);
    }

    #[test]
    fn inputs_mark_their_outermost_visible_root_and_only_selected_roots_get_handles() {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        let c = s.doc.add(ShapeKind::Box);
        let d = s.doc.add(ShapeKind::Box);
        let ab = s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
        let abc = s.doc.combine(CombineMode::Union, &[ab, c]).unwrap();
        s.set_input_rows(vec![b, d, ab]);
        assert_eq!(s.view_selection(), (vec![d], vec![abc]));
        s.doc.set_visible(b, false);
        s.retain_visible_selection();
        assert_eq!(s.inputs().rows(), [b, d, ab]);
        s.set_visible(abc, false);
        assert_eq!(s.inputs().rows(), [d]);
        s.select_all();
        assert_eq!(s.inputs().rows(), [d]);
    }

    #[test]
    fn delete_counts_removed_requests_and_explains_each_refused_input() {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        let c = s.doc.add(ShapeKind::Box);
        let root = s.doc.combine(CombineMode::Cut, &[a, b, c]).unwrap();
        s.set_input_rows(vec![a, b, c]);
        let message = s.delete_selection();
        assert_eq!(s.doc.items().len(), 4);
        // v0.34: Delete names what is built on the inputs and asks once (N-091).
        assert_eq!(message, "Nothing is deleted yet: answer Delete 4 or Cancel above");
        assert_eq!(s.delete_question.as_ref().unwrap().question(),
            "Delete Box 1, Box 2 and Box 3 and what is built on them: Cut 1? That is all of Part 1, as Shift+Delete. Box 1, Box 2 and Box 3 cannot go alone: Cut 1 is built on it");
        assert_eq!(s.inputs().rows(), [a, b, c]);
        s.delete_question = None;
        s.set_input_rows(vec![root, a]);
        assert_eq!(s.confirm_whole_part_deletion(), "Deleted 1 part: Part 1");
        assert!(s.inputs().rows().is_empty());
    }

    #[test]
    fn duplicate_refuses_loose_inputs_and_copies_only_the_selected_roots() {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        let root = s.doc.combine(CombineMode::Cut, &[a, b]).unwrap();
        s.set_input_rows(vec![a]);
        assert_eq!(s.duplicate_selection(), "Select the whole body to duplicate it");
        assert_eq!(s.inputs().rows(), [a]);
        s.pick_input_row(Some(root), true, false);
        assert_eq!(s.duplicate_selection(), "Duplicated");
        assert_eq!(s.inputs().rows().len(), 1);
        assert_eq!(s.doc.inputs_of(s.inputs().rows()[0]).len(), 2);
        assert_eq!(s.added, s.inputs().rows());
    }

    #[test]
    fn a_feature_deep_in_a_part_is_placed_in_its_part_and_a_tool_in_its_cut() {
        let mut s = State::default();
        let plate = s.doc.add(ShapeKind::Box);
        let tool = s.doc.add(ShapeKind::Cylinder);
        let cut = s.doc.combine(CombineMode::Cut, &[plate, tool]).unwrap();
        let round = s.doc.fillet(cut, 1., vec![]).unwrap();
        let hole = s.doc.hole(round, 3., None, solid_engine::FacePick { point: [15., 10., 0.], normal: [0., 1., 0.] }).unwrap();
        // The tree shows Box 1, Cut 1, Fillet 1 and Hole 1 side by side under Part 1.
        assert_eq!(s.position_heading(cut), "Cut 1 position in Part 1 (mm)");
        assert_eq!(s.position_heading(round), "Fillet 1 position in Part 1 (mm)");
        assert_eq!(s.position_heading(plate), "Box 1 position in Part 1 (mm)");
        // The tool is shown under its cut, and its numbers are in the part while the cut has
        // not been moved in it (N-088); once it has, the label names the cut.
        assert_eq!(s.position_heading(tool), "Cylinder 1 position in Part 1 (mm)");
        s.doc.set_position(cut, [5., 0., 0.]);
        assert_eq!(s.position_heading(tool), "Cylinder 1 position in Cut 1 (Part 1, mm)");
        s.doc.set_position(cut, [0.; 3]);
        assert!(s.doc.rename_part(hole, "Plate"));
        assert_eq!(s.position_heading(cut), "Cut 1 position in Plate (mm)");
        assert_eq!(s.position_heading(tool), "Cylinder 1 position in Plate (mm)");
    }

    #[test]
    fn a_sketch_under_a_feature_is_placed_in_its_part_as_a_feature_is() {
        // F14 of the fifth by-hand session: "Sketch 1 position in Revolve 1 (Part 1, mm)".
        use solid_engine::{Outline, Plane};
        let mut s = State::default();
        let profile = s.doc.add_sketch(Plane::Xy);
        s.doc.sketch_add(profile, Outline::Rect { center: [10., 0.], size: [10.; 2] }).unwrap();
        let revolve = s.doc.revolve(profile, 360.).unwrap();
        assert_eq!(s.position_heading(profile), "Sketch 1 position in Part 1 (mm)");
        s.doc.fillet(revolve, 1., vec![]).unwrap();
        assert_eq!(s.position_heading(profile), "Sketch 1 position in Part 1 (mm)");
        assert_eq!(s.position_heading(revolve), "Revolve 1 position in Part 1 (mm)");
        // Moved inside its part, the Revolve's frame is not the part's: the label says so.
        s.doc.set_position(revolve, [0., 3., 0.]);
        assert_eq!(s.position_heading(profile), "Sketch 1 position in Revolve 1 (Part 1, mm)");
    }

    #[test]
    fn an_empty_intersection_loses_its_mesh_and_undo_restores_its_row_and_measure() {
        use solid_engine::Engine;
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        s.doc.set_position(b, [0.0, 10.0, 0.0]);
        let root = s.doc.combine(CombineMode::Intersect, &[a, b]).unwrap();
        let measure = |s: &State| s.measure(s.doc.item(root).unwrap());
        let mut engine = MeshEngine::new();
        let build = |s: &mut State, engine: &mut MeshEngine| {
            let job = s.next_job().unwrap();
            let result = engine.build(&job.bodies[0].1);
            s.accept_body(root, result)
        };
        assert_eq!(measure(&s), "building");
        assert_eq!(s.size_heading(s.doc.item(root).unwrap()), "Intersect of 2 bodies");
        assert_eq!(s.position_heading(root), "Part 1 position (mm)");
        assert_eq!(s.position_heading(b), "Box 2 position in Part 1 (mm)");
        assert_eq!(build(&mut s, &mut engine), None);
        assert_eq!(measure(&s), "40 x 20 x 30 mm, volume 24000 mm3");
        s.doc.set_position(b, [90.0, 10.0, 0.0]);
        let job = s.next_job().unwrap();
        assert!(!s.bodies.contains_key(&root), "old mesh survived the edit");
        assert_eq!(measure(&s), "building");
        let result = engine.build(&job.bodies[0].1);
        let reason = result.as_ref().unwrap_err().to_string();
        assert_eq!(
            s.accept_body(root, result),
            Some(format!("Intersect 1 could not be built: {reason}"))
        );
        assert!(!s.bodies.contains_key(&root));
        assert_eq!(measure(&s), reason);
        assert_eq!(s.tree_rows().into_iter().find(|r| !r.heading && r.id == root).unwrap().name, "Intersect 1 (failed)");
        assert!(s.doc.undo());
        assert_eq!(build(&mut s, &mut engine), None);
        assert_eq!(s.tree_rows().into_iter().find(|r| !r.heading && r.id == root).unwrap().name, "Intersect 1");
        assert_eq!(measure(&s), "40 x 20 x 30 mm, volume 24000 mm3");
    }

    #[test]
    fn nested_combinations_have_their_own_measure_without_becoming_scene_bodies() {
        use solid_engine::Engine;
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        let c = s.doc.add(ShapeKind::Box);
        let ab = s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
        let root = s.doc.combine(CombineMode::Cut, &[ab, c]).unwrap();
        let job = s.nested_job().unwrap();
        assert_eq!(job.bodies, [(ab, s.doc.solid_of(ab).unwrap())]);
        assert_eq!(s.next_job().unwrap().bodies, [(root, s.doc.tagged_solid_of(root).unwrap())]);
        s.accept_measure(ab, MeshEngine::new().build(&job.bodies[0].1));
        let item = s.doc.item(ab).unwrap();
        assert_eq!(s.measure(item), "100 x 20 x 30 mm, volume 48000 mm3");
        assert_eq!(s.mass_note(item).as_deref(), Some("area 10400 mm2, centre (30, 10, 0)"));
        assert!(!s.bodies.contains_key(&ab));
    }
}

#[cfg(test)]
#[test]
fn a_hidden_root_created_first_is_refined_after_the_visible_root() {
    let mut s = State::default();
    let hidden = s.doc.add(solid_model::ShapeKind::Box);
    let visible = s.doc.add(solid_model::ShapeKind::Cylinder);
    s.doc.set_visible(hidden, false);
    let ids: Vec<_> = s.next_job().unwrap().bodies.into_iter().map(|(id,_)| id).collect();
    assert_eq!(ids,[visible,hidden]);
}

#[cfg(test)]
#[test]
fn refreshing_the_selected_sketch_reuses_its_area_until_the_document_changes() {
    let mut s = State::default();
    let id = s.doc.add_sketch(solid_engine::Plane::Xy);
    let circle = solid_engine::Outline::Circle { center: [0.; 2], radius: 3. };
    s.doc.try_sketch_add(id, circle).unwrap();
    let first = s.measure(s.doc.item(id).unwrap());
    let count = SKETCH_AREA_BUILDS.with(|n| n.get());
    assert_eq!(s.measure(s.doc.item(id).unwrap()), first);
    assert_eq!(SKETCH_AREA_BUILDS.with(|n| n.get()), count);
    assert!(s.doc.undo());
    assert_ne!(s.measure(s.doc.item(id).unwrap()), first);
}

#[cfg(test)]
#[test]
fn a_refused_delete_names_the_consumer_and_an_available_way_out() {
    use solid_engine::{Outline, Plane};
    let mut s = State::default();
    let sketch = s.doc.add_sketch(Plane::Xy);
    s.doc.sketch_add(sketch, Outline::Rect { center: [0.; 2], size: [20.; 2] }).unwrap();
    s.doc.extrude(sketch, 10.).unwrap();
    let stock = s.doc.add(solid_model::ShapeKind::Box);
    s.doc.fillet(stock, 1., vec![]).unwrap();
    // v0.34: what was a refusal is a question that names what is built on it (N-091).
    for (item, expected) in [
        (sketch, "Delete Sketch 1 and what is built on it: Extrude 1? That is all of Part 1, as Shift+Delete. Sketch 1 cannot go alone: Extrude 1 is built on it"),
        (stock, "Delete Box 1 and what is built on it: Fillet 1? That is all of Part 2, as Shift+Delete. Box 1 cannot go alone: Fillet 1 is built on it"),
    ] {
        s.set_input_rows(vec![item]);
        let before = s.doc.revision();
        assert!(s.delete_selection().starts_with("Nothing is deleted yet"));
        assert_eq!(s.delete_question.take().unwrap().question(), expected);
        assert_eq!(s.doc.revision(), before);
        assert_eq!(s.inputs().rows(), [item]);
    }
}

#[cfg(test)]
#[test]
fn every_refusal_of_delete_and_remove_feature_says_first_what_was_not_done() {
    // Finding N11 of the fifth by-hand session, and its neighbours: a Revolve under a Fillet,
    // a plane a sketch is on, a Hole's sketch, and Remove Feature on what is not a finish.
    use solid_engine::{Outline, Plane};
    use solid_model::{PlaneSupport, ReferencePlane};
    let mut s = State::default();
    let profile = s.doc.add_sketch(Plane::Xy);
    s.doc.sketch_add(profile, Outline::Rect { center: [10., 0.], size: [10.; 2] }).unwrap();
    let revolve = s.doc.revolve(profile, 360.).unwrap();
    let fillet = s.doc.fillet(revolve, 1., vec![]).unwrap();
    let plane = s.doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset: 20. }, vec![]).unwrap();
    let on_plane = s.doc.add_sketch_on_plane(plane).unwrap();
    for (item, expected) in [
        (revolve, "Delete Revolve 1 and what is built on it: Fillet 1? Sketch 1 goes with them. That is all of Part 1, as Shift+Delete. Revolve 1 cannot go alone: Fillet 1 is built on it"),
        (plane, "Delete Plane 1 and what is built on it: Sketch 2? Plane 1 cannot go alone: Sketch 2 refers to it"),
    ] {
        s.set_input_rows(vec![item]);
        let before = s.doc.revision();
        assert!(s.delete_selection().starts_with("Nothing is deleted yet"));
        assert_eq!(s.delete_question.take().unwrap().question(), expected);
        assert_eq!(s.doc.revision(), before, "nothing was deleted");
    }
    s.set_input_rows(vec![revolve]);
    assert_eq!(s.remove_feature(), "Revolve 1 was not removed: it is not a finishing feature. Select a finishing feature on it");
    // What the refusal says to do works: Delete Fillet 1, and then Revolve 1 goes.
    s.set_input_rows(vec![fillet]);
    assert!(!s.delete_selection().contains("not deleted"));
    s.set_input_rows(vec![on_plane]);
    assert!(!s.delete_selection().contains("not deleted"));
    s.set_input_rows(vec![plane]);
    assert!(!s.delete_selection().contains("not deleted"));
}

#[cfg(test)]
#[test]
fn deleting_the_brackets_last_finish_keeps_its_stock_and_undo_restores_the_selection() {
    let mut s = State::default();
    s.doc = Document::from_json(include_str!("../../samples/bracket.solid")).unwrap();
    let root = s.doc.roots()[0].id;
    let base = s.doc.inputs_of(root)[0].id;
    s.set_input_rows(vec![root]);
    s.doc.remember_selection(&s.inputs().rows().to_vec());
    let original = s.doc.items().to_vec();
    let message = s.delete_selection();
    assert!(s.doc.item(base).is_some(), "Delete discarded the whole bracket");
    // The receipt says what went, not the row it stood on (delete4, ruling 4).
    assert!(message.starts_with("Removed Chamfer 1") && !message.contains("Fillet 1"), "{message}");
    assert!(s.inputs().rows().is_empty());
    s.doc.remember_selection(&s.inputs().rows().to_vec());
    assert!(s.doc.undo());
    assert_eq!(s.doc.items(), original);
    assert_eq!(s.doc.history_selection(), [root]);
}

#[cfg(test)]
#[test]
fn deleting_combinations_keeps_placed_inputs_and_a_mixed_refusal_is_atomic() {
    use solid_model::ShapeKind;
    for mode in [CombineMode::Intersect, CombineMode::Union, CombineMode::Cut] {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        let c = s.doc.combine(mode, &[a, b]).unwrap();
        let outer = s.doc.fillet(c, 1., vec![]).unwrap();
        s.doc.set_position(c, [3., 0., 0.]);
        s.doc.set_position(outer, [9., 0., 0.]);
        let other = s.doc.add(ShapeKind::Sphere);
        s.set_input_rows(vec![other, a]);
        let before = s.doc.items().to_vec();
        // v0.34: the first feature under the Fillet takes the part with it, so Delete asks first.
        assert!(s.delete_selection().starts_with("Nothing is deleted yet"));
        assert!(s.delete_question.take().unwrap().question().contains("and Box 1 and what is built on them: "));
        assert_eq!(s.doc.items(), before);
        let x = s.doc.item(b).unwrap().position[0];
        s.set_input_rows(vec![c, other]);
        s.delete_selection();
        if mode != CombineMode::Intersect {
            let plan = s.delete_question.take().unwrap();
            s.delete_planned(&plan);
        }
        assert_eq!(s.doc.parent_of(a), Some(outer));
        assert_eq!(s.doc.item(a).unwrap().position[0], 3.);
        if mode == CombineMode::Intersect {
            assert_eq!(s.doc.item(b).unwrap().position[0], x+12.);
            assert_eq!(s.doc.parent_of(b), None);
        } else { assert!(s.doc.item(b).is_none()); }
        assert!(s.doc.item(other).is_none());
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
        s.set_input_rows(vec![a,b]);
        assert_eq!(s.confirm_whole_part_deletion(), "Deleted 1 part: Part 1");
        assert_eq!(s.doc.items().len(), 1);
    }
}

#[cfg(test)]
#[test]
fn combination_feedback_follows_the_built_result_after_a_tool_moves() {
    use crate::*;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let a = app.s.doc.add(ShapeKind::Box);
    let b = app.s.doc.add(ShapeKind::Box);
    app.s.doc.set_position(a,[0.;3]);
    app.s.doc.set_position(b,[60.,0.,0.]);
    let combination = app.s.doc.combine(CombineMode::Union, &[a,b]).unwrap();
    app.s.set_input_rows(vec![combination]);
    app.s.worker = Some(display_worker());
    // The Union's notice says something did nothing or is apart, so it is health (N-165): the
    // status says it after every edit while it stands, at 65 as at 60, and on the selection.
    for (x, notice) in [(60., "The bodies do not touch"), (65., "The bodies do not touch"), (0., "The tool adds no material"), (20., "")] {
        app.s.doc.set_position(b,[x,0.,0.]);
        app.status(&mut cx,"Changed position");
        app.document_changed(&mut cx);
        let end = std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
        loop {
            app.take_built(&mut cx);
            let panel = app.ui.label(&cx,ids!(selection_note)).text();
            let said = if notice.is_empty() { String::new() } else { format!("{notice}.") };
            if panel == said && app.s.bodies.get(&combination).is_some_and(|b| b.current && b.mesh.exact) { break; }
            assert!(std::time::Instant::now()<end,"at {x} expected {notice}, got {panel}");
            std::thread::yield_now();
        }
        if !notice.is_empty() {
            assert_eq!(app.ui.label(&cx,ids!(status)).text().matches(notice).count(), 1, "at {x}");
            app.pick(&mut cx,Some(combination),false);
            assert_eq!(app.ui.label(&cx,ids!(status)).text().matches(notice).count(), 1, "selecting the Union says its notice once");
        }
    }
}

#[cfg(test)]
#[test]
fn delete_protects_the_seed_and_splices_a_nested_row_then_releases_the_whole_body_mirror() {
    use solid_model::{Axis, PatternKind, ShapeKind};
    let mut s=State::default();
    let b=s.doc.add(ShapeKind::Box);
    let h=s.doc.hole(b,3.,None,solid_engine::FacePick {point:[0.,10.,0.],normal:[0.,1.,0.]}).unwrap();
    let row=s.doc.pattern(h,PatternKind::Linear {axis:Axis::X,spacing:6.,count:3}).unwrap();
    let mirror=s.doc.mirror_with_mode(row,solid_engine::Plane3::Yz,0.,true,true).unwrap();
    s.set_input_rows(vec![h]);
    let rev=s.doc.revision();
    // v0.34: the repeat goes with its seed, after the question (N-091).
    assert!(s.delete_selection().starts_with("Nothing is deleted yet"));
    assert_eq!(s.delete_question.take().unwrap().question(),"Delete Hole 1 and what is built on it: Linear Pattern 1? Hole 1 cannot go alone: Linear Pattern 1 repeats it");
    assert_eq!(s.doc.revision(),rev);
    s.set_input_rows(vec![row]);
    // Delete's hint is a value beside the receipt (status1), said while nothing follows it.
    s.delete_selection();
    assert!(s.receipt_holds.get().hint);
    assert_eq!(s.doc.inputs_of(mirror)[0].id,h);
    s.set_input_rows(vec![mirror]);
    let msg=s.delete_selection();
    assert!(msg.contains("Removed Mirror 1"));
    assert!(!msg.contains("Shift+Delete"));
    assert_eq!((s.doc.roots()[0].id, s.delete_selection()), (h, "Select something to delete".into()));
    s.select_row(Some(h), false, false);
    s.delete_selection();
    assert_eq!(s.doc.roots()[0].id,b);
}

#[cfg(test)]
#[test]
fn whole_part_history_from_a_nested_row_gives_the_root_and_count_in_both_directions() {
    let mut s = State::default();
    let base = s.doc.add(solid_model::ShapeKind::Box);
    let fillet = s.doc.fillet(base, 1., vec![]).unwrap();
    let hole = s.doc.hole(fillet, 3., None, solid_engine::FacePick {
        point: [0.,10.,0.], normal: [0.,1.,0.] }).unwrap();
    s.doc.rename(hole, "Housing");
    s.set_input_rows(vec![fillet]);
    s.doc.remember_selection(&s.inputs().rows().to_vec());
    assert_eq!(s.confirm_whole_part_deletion(), "Deleted 1 part: Part 1");
    s.doc.remember_selection(&s.inputs().rows().to_vec());
    let what = Some("deletion of Part 1 (3 items)");
    assert_eq!(s.doc.undo_description().as_deref(), what);
    s.doc.undo();
    assert_eq!(s.doc.history_selection(), [fillet]);
    assert_eq!(s.doc.redo_description().as_deref(), what);
}

#[cfg(test)]
#[test]
fn the_settled_history_reports_the_missing_hole_and_each_later_features_own_result() {
    use crate::*;
    let (mut cx,mut app) = crate::tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let hole = app.s.doc.hole(stock, 3., None, solid_engine::FacePick {
        point: [50.,10.,0.], normal: [0.,1.,0.] }).unwrap();
    let fillet = app.s.doc.fillet(hole, 1., vec![]).unwrap();
    let chamfer = app.s.doc.chamfer(fillet, 1., vec![]).unwrap();
    app.s.worker = Some(display_worker());
    app.document_changed(&mut cx);
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while !app.s.history.parts.contains_key(&chamfer) {
        app.take_built(&mut cx);
        assert!(std::time::Instant::now() < end, "{:?}", app.s.failures);
        std::thread::yield_now();
    }
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Hole 1 and Chamfer 1 failed. Showing Fillet 1");
    assert!(app.s.failure_text(chamfer).unwrap().contains("no sharp edges"));
    assert!(app.s.history.has_body(chamfer));
    assert!(app.s.failure_text(fillet).is_none());
    app.pick(&mut cx, Some(hole), false);
    let detail = app.s.failure_text(hole).unwrap();
    assert!(detail.contains("axis no longer meets"), "{detail}");
}

#[cfg(test)]
#[test]
fn the_waiting_count_matches_tree_rows_and_excludes_failures_in_untouched_parts() {
    let mut s = State::default();
    let stock = s.doc.add(solid_model::ShapeKind::Box);
    let hole = s.doc.hole(stock, 3., None, solid_engine::FacePick {
        point: [0.,10.,0.], normal: [0.,1.,0.] }).unwrap();
    let shell = s.doc.shell(hole, 1., None).unwrap();
    let fillet = s.doc.fillet(shell, 1., vec![]).unwrap();
    let other = s.doc.add(solid_model::ShapeKind::Box);
    for id in [hole,shell,fillet,other] { s.failures.insert(id, BuildError::new("Missing face")); }
    s.doc.set_suppressed(shell, true);
    // The health, from the tree's marks: each part once, the count the tree's (status1).
    let health = |s: &State| s.health(&s.marked_rows(), Default::default());
    assert_eq!(health(&s), ["Hole 1 failed. Missing face. 1 feature waits for it", "Box 2 failed. Missing face"]);

    // A nested feature can report a failure before the root's first result.
    s.doc.set_suppressed(shell, false);
    s.failures.remove(&fillet);
    s.root_builds.pending.insert(fillet);
    assert_eq!(health(&s), ["Hole 1 failed. Missing face. The features after it are being checked", "Box 2 failed. Missing face"]);
}

#[cfg(test)]
#[test]
#[ignore = "controller timing on a release build"]
fn time_row_selection_and_one_box_edit() {
    use std::time::Instant;
    for n in [1000, 2000, 4000] {
        let rows = (1..=n).map(|id| format!(
            r#"{{"id":{id},"name":"Box {id}","shape":{{"type":"box","width":1,"height":1,"depth":1}},"position":[0,0,0],"rotation":[0,0,0],"color":[0,0,0],"visible":true}}"#
        )).collect::<Vec<_>>().join(",");
        let data = format!(r#"{{"format":"solid-document","version":10,"units":"mm","items":[{rows}]}}"#);
        let (mut cx, mut app) = super::tests::widget_tree_without_a_window();
        app.s.doc = Document::from_json(&data).unwrap();
        app.s.set_input_rows(vec![1]);
        app.document_changed(&mut cx);
        let mut samples = Vec::new();
        for i in 0..21 {
            let start = Instant::now();
            app.pick_row(&mut cx, if i % 2 == 0 { n } else { 1 }, false, false);
            samples.push(start.elapsed());
        }
        samples.sort_unstable();
        println!("{n} boxes, select median {:?}", samples[10]);
        if n == 4000 {
            let mut samples = Vec::new();
            for i in 0..21 {
                let start = Instant::now();
                app.s.doc.set_shape(n, solid_model::Shape::Box { width: 2. + (i % 2) as f64, height: 1., depth: 1. });
                app.document_changed(&mut cx);
                samples.push(start.elapsed());
            }
            samples.sort_unstable();
            println!("{n} boxes, one width edit median {:?}", samples[10]);
        }
    }
}

#[cfg(test)]
#[test]
fn inspecting_nested_rows_adds_missing_measurements_without_replanning_the_displayed_parts() {
    let (mut cx, mut app) = super::tests::widget_tree_without_a_window();
    let a = app.s.doc.add(solid_model::ShapeKind::Box);
    let b = app.s.doc.add(solid_model::ShapeKind::Box);
    let union = app.s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
    let other = app.s.doc.add(solid_model::ShapeKind::Box);
    app.document_changed(&mut cx);
    let root_revision = app.s.root_builds.revision;
    assert!(!app.s.nested_builds.requested(a));

    app.pick_row(&mut cx, a, false, false);
    assert!(app.s.nested_builds.requested(a));
    let nested_revision = app.s.nested_builds.revision;
    for id in [other, union, a] {
        app.pick_row(&mut cx, id, false, false);
        assert_eq!(app.s.root_builds.revision, root_revision);
        assert_eq!(app.s.nested_builds.revision, nested_revision);
    }

    app.s.doc.set_shape(a, solid_model::Shape::Box { width: 50., height: 20., depth: 30. });
    app.document_changed(&mut cx);
    assert!(app.s.root_builds.revision > root_revision);
    assert!(app.s.nested_builds.revision > nested_revision);
}

#[cfg(test)]
#[test]
fn an_ordinary_diagnostic_is_not_read_as_a_feature_name() {
    let mut s = State::default();
    let a = s.doc.add(solid_model::ShapeKind::Box);
    let b = s.doc.add(solid_model::ShapeKind::Box);
    let root = s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
    let name = s.doc.item(a).unwrap().name.clone();
    let message = format!("{name}: is part of an unstructured diagnosis");
    s.accept_measure(a, Err(BuildError::new(message.clone())));
    s.accept_body(root, Err(BuildError::new("The union failed.")));
    assert!(s.failure_text(root).unwrap().ends_with(&message));
}

#[cfg(test)]
#[test]
fn the_status_never_says_failed_while_the_rows_are_being_checked() {
    use crate::*;
    let (mut cx,mut app) = crate::tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let hole = app.s.doc.hole(stock, 3., None, solid_engine::FacePick {
        point: [50.,10.,0.], normal: [0.,1.,0.] }).unwrap();
    let fillet = app.s.doc.fillet(hole, 1., vec![]).unwrap();
    let chamfer = app.s.doc.chamfer(fillet, 1., vec![]).unwrap();
    app.s.worker = Some(display_worker());
    app.document_changed(&mut cx);
    // Every status and tree seen until the part's history has answered and nothing is checked.
    let settle = |app: &mut App, cx: &mut Cx, root: ItemId| {
        let mut seen: Vec<(String, Vec<String>)> = Vec::new();
        let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        loop {
            app.take_built(cx);
            let rows: Vec<_> = app.s.tree_rows().into_iter().map(|r| r.name).collect();
            let status = app.ui.label(cx, ids!(status)).text();
            if seen.last().is_none_or(|(s, r)| *s != status || *r != rows) { seen.push((status, rows.clone())); }
            if app.s.history.parts.contains_key(&root) && !rows.iter().any(|r| r.ends_with("(checking)")) { break; }
            assert!(std::time::Instant::now() < end, "{seen:?}");
            std::thread::yield_now();
        }
        for (status, rows) in &seen {
            for row in rows.iter().filter_map(|r| r.strip_suffix(" (checking)")) {
                assert!(!status.contains(&format!("{row} failed")) && !status.contains(&format!("{row} and")),
                    "{row} is being checked: {status} ({seen:?})");
            }
            if rows.iter().any(|r| r.ends_with("(checking)")) {
                assert!(!status.contains("other feature") && !status.contains("wait"), "{status} ({seen:?})");
            }
        }
        seen.last().unwrap().0.clone()
    };
    assert_eq!(settle(&mut app, &mut cx, chamfer), "Hole 1 and Chamfer 1 failed. Showing Fillet 1");
    app.command(&mut cx, Command::Undo);
    let undone = settle(&mut app, &mut cx, fillet);
    assert!(undone.ends_with("Hole 1 failed and is left out. Every other feature of Part 1 is built"), "{undone}");
    // The designer's case: Redo of the failed feature.
    app.command(&mut cx, Command::Redo);
    let redone = settle(&mut app, &mut cx, chamfer);
    assert!(redone.ends_with("Hole 1 and Chamfer 1 failed. Showing Fillet 1"), "{redone}");
}

pub(crate) mod tree;
