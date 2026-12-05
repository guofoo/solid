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
    Waiting { item: &'a str, input: &'a str, error: &'a BuildError },
    Reported(&'a BuildError),
}

impl FailureNote<'_> {
    fn into_error(self) -> BuildError {
        match self {
            Self::CheckingHistory => BuildError::new("Checking feature history"),
            Self::CheckingInput(item) => BuildError::new(format!("Checking the input to {item}")),
            Self::Waiting { item, input, error } => BuildError::waiting_for(item, input, Some(error)),
            Self::Reported(error) => error.clone(),
        }
    }
}

impl State {
    /// Preserve pick order: the document uses the first selected root as the base.
    pub(super) fn view_selection(&self) -> (Vec<ItemId>, Vec<ItemId>) {
        let mut selected = Vec::new();
        let mut marked = Vec::new();
        for &id in &self.selection {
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
        for &id in &self.selection {
            if Some(id) == rolled_stock && self.selection.first() == Some(&id) { continue; }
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
        self.selection = vec![id];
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
        self.notices(id, true)
    }

    /// What the status says of a combination after it is built or selected: only what the
    /// build found (a cut that removes nothing, bodies that do not touch, a copy that misses).
    /// A density is a lasting property of the part and stays in the panel (README tour, 2026-12-03).
    pub(super) fn change_notice(&self, id: ItemId) -> Option<String> {
        self.notices(id, false)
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
        // waited for, not the sketch's or the plane's own (review I, finding 7).
        for support in self.doc.support_ids(id).into_iter().filter_map(|s| self.doc.item(s)) {
            if !inputs.iter().any(|i| i.id == support.id) { inputs.push(support); }
        }
        if self.doc.item(id).is_some_and(|i| i.suppressed) { inputs.truncate(1); }
        inputs
    }

    pub(super) fn failed_input(&self, id: ItemId) -> Option<&Item> {
        if let Some(row) = self.history.row(id) { return self.doc.item(row.waiting_for?); }
        if self.failures.is_empty() { return None; }
        let mut input = self.evaluated_inputs(id).into_iter().find(|i| self.failures.contains_key(&i.id))?;
        while let Some(next) = self.evaluated_inputs(input.id).into_iter().find(|i| self.failures.contains_key(&i.id)) {
            input = next;
        }
        Some(input)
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
        let mut next = Some(id);
        while let Some(item) = next {
            if roots.contains(&item) && !self.history.parts.contains_key(&item) { return true; }
            next = self.doc.parent_of(item);
        }
        false
    }

    pub(super) fn failure_text(&self, id: ItemId) -> Option<String> {
        self.build_failure(id).map(|error| error.message)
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
            return Some(FailureNote::Waiting {
                item: &item.name, input: &cause.name, error: &self.failures[&cause.id],
            });
        }
        Some(FailureNote::Reported(own))
    }

    pub(super) fn tree_selection(&self) -> Vec<(ItemId, bool)> {
        // While Delete asks, the tree marks every row that would go.
        if let Some(plan) = &self.delete_question {
            return plan.rows.iter().map(|&id| (id, false)).collect();
        }
        // While a Fillet's edges are changed, its row stays the one marked.
        if let Some(edit) = &self.edge_edit { return vec![(edit.id, false)]; }
        self.lit_by(&self.selection, &self.picks, &self.headings)
    }

    /// The rows the tree lights for a selection: a picked face or edge lights the feature that
    /// made it, and its body's row is not lit for it.
    pub(crate) fn lit_by(&self, selection: &[ItemId], picks: &[crate::PickedPart], headings: &std::collections::HashSet<ItemId>) -> Vec<(ItemId, bool)> {
        let mut rows: Vec<_> = selection.iter().filter(|id| !picks.iter().any(|p| p.body == **id))
            .map(|id| (*id, headings.contains(id))).collect();
        for pick in picks {
            let owner = self.picked_delete_row(pick);
            let row = match owner.and_then(|id| self.doc.item(id)) {
                Some(item) if !matches!(item.kind, Kind::Imported(_)) => (item.id, false),
                _ => {
                    let Some(root) = root_of(&self.doc, pick.body) else { continue };
                    (root.id, true)
                }
            };
            if !rows.contains(&row) { rows.push(row); }
        }
        rows
    }

    pub(super) fn tree_rows(&self) -> Vec<ObjectRow> {
        let rolled = self.rolled_rows();
        let mut rows = Vec::with_capacity(self.doc.items().len());
        let mut parts = self.doc.part_headings().iter();
        let selected: std::collections::HashSet<_> = self.tree_selection().into_iter().collect();
        // Expand the stock first at the same depth. Sketches and tools follow their owner.
        for root in self.doc.roots() {
            let (root,depth) = if root.is_body() {
                let (id,name) = parts.next().expect("one heading per body");
                let root = self.doc.item(*id).unwrap();
                rows.push(ObjectRow {
                    id: root.id, name: name.clone(), depth: 0, heading: true, bar: false,
                    build_note: None,
                    color: root.color, visible: root.visible, visibility_box: true, rolled_back: false,
                    selected: selected.contains(&(root.id, true)),
                });
                (root,1)
            } else { (root,0) };
            let mut pending = vec![(root, depth, false)];
            while let Some((item, depth, emit)) = pending.pop() {
                if !emit {
                    let mut inputs = self.doc.inputs_of(item.id).into_iter().peekable();
                    let stock = inputs.next_if(|i| i.is_body());
                    pending.extend(inputs.rev().map(|i| (i, depth + 1, false)));
                    pending.push((item, depth, true));
                    if let Some(stock) = stock { pending.push((stock, depth, false)); }
                    continue;
                }
                // An imported stock has a STEP product name but no feature history of its own.
                if depth == 1 && matches!(item.kind, Kind::Imported(_)) { continue; }
                rows.push(ObjectRow {
                    id: item.id,
                    heading: false,
                    bar: self.rollback == Some(item.id),
                    rolled_back: rolled.contains(&item.id),
                    build_note: (!rolled.contains(&item.id) && self.feature_building(item))
                        .then_some(EXACT_BUILDING)
.or_else(|| self.doc.revolve_notices().iter()
                            .find(|&&(id, _)| id == item.id && !rolled.contains(&id)).map(|&(_, note)| note)),
                    name: (if rolled.contains(&item.id) { format!("{} (rolled back)", item.name) }
                    else if item.suppressed {
                        format!("{} (suppressed)", item.name)
                    } else if self.failures.contains_key(&item.id) {
                        if let Some(cause) = self.waits_for(item) { format!("{} (waiting for {})", item.name, cause.name) }
                        else if self.checking_input_history(item.id) || self.input_being_built(item.id) { format!("{} (checking)",item.name) }
                        // A feature that waits for a failed input is checked while the round runs.
                        else if self.failed_input(item.id).is_some() { format!("{} (checking)",item.name) }
                        else if let Some(why) = self.failures[&item.id].given_up() { format!("{} (failed: {why})", item.name) }
                        else { format!("{} (failed)", item.name) }
                    } else if let Some(why) = self.exact_given_up(item.id) {
                        format!("{} (not exact: {why})", item.name)
                    } else if let Kind::Hole { spec, diameter, .. } = item.kind {
                        let cut = self.copies_cut(item.id).map(|(cut, _)| cut);
                        match (spec == Default::default(), cut) {
                            (true, None) => item.name.clone(),
                            (true, Some(cut)) => format!("{} ({cut})", item.name),
                            (false, None) => format!("{} ({})", item.name, spec.description(diameter)),
                            (false, Some(cut)) => format!("{} ({}, {cut})", item.name, spec.description(diameter)),
                        }
                    } else if let Some((cut, _)) = self.copies_cut(item.id) {
                        format!("{} ({cut})", item.name)
                    } else {
                        item.name.clone()
                    }) + if item.is_fixed_face_sketch() { " (fixed)" } else { "" },
                    depth,
                    color: item.color,
                    visible: item.visible,
                    visibility_box: depth == 0 && (item.is_body() || item.reference_plane().is_some()),
                    selected: selected.contains(&(item.id, false)),
                });
            }
        }
        rows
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

    /// How many rows of the tree read "(waiting for X)" with X one of `causes`, in every
    /// part, now: the number the status gives.
    pub(super) fn waiting_count(&self, causes: &[ItemId]) -> usize {
        let rolled = self.rolled_rows();
        self.doc.items().iter()
            .filter(|i| !rolled.contains(&i.id) && self.tree_shows(i))
            .filter(|i| self.waits_for(i).is_some_and(|cause| causes.contains(&cause.id)))
            .count()
    }

    /// An item the tree lists as a row of its own (an imported stock's row is its heading).
    fn tree_shows(&self, item: &Item) -> bool {
        !(matches!(item.kind, Kind::Imported(_)) && self.doc.parent_of(item.id).is_some_and(|p| self.doc.item(p).is_some_and(Item::is_body)))
    }

    fn feature_building(&self, item: &Item) -> bool {
        item.is_body() && !item.suppressed && item.shape().is_none()
            && !matches!(item.kind, Kind::Imported(_))
            && self.root_builds.pending.contains(&item.id)
    }

    /// Why the exact build of this row's body was given up for time, if it was (N-088).
    pub(super) fn exact_given_up(&self, id: ItemId) -> Option<&'static str> {
        self.bodies.get(&id).filter(|b| b.current).and_then(|b| b.mesh.exact_given_up())
            .or_else(|| self.failures.get(&id).and_then(solid_engine::BuildError::given_up))
    }

    pub(super) fn panel_rebuild_target(&self) -> Option<ItemId> {
        let id = self.props_item?;
        self.exact_given_up(id)?;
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
        let name = self.doc.part_name(root).unwrap_or_else(|| self.doc.item(root).unwrap().name.clone());
        format!("Rebuilding {name}")
    }

    pub(super) fn delete_selection(&mut self) -> String {
        if !self.selection.is_empty() && self.selection.iter().all(|id|self.headings.contains(id)) { return self.delete_whole_parts(); }
        if self.selection.is_empty() {
            return "Select something to delete".into();
        }
        let targets = match self.delete_targets() { Ok(ids) => ids, Err(reason) => return reason.into() };
        // What is built on the rows is named first, and goes only on yes (N-091).
        match self.doc.delete_plan(&targets, &self.headings) {
            Err(reason) => return reason,
            Ok(plan) if plan.asks() => {
                let answer = format!("Nothing is deleted yet: answer {} or Cancel above", plan.confirm_label());
                self.delete_question = Some(plan);
                return answer;
            }
            Ok(_) => {}
        }
        match self.doc.delete_unasked(&targets,&self.headings) {
            Err(reason) => reason,
            Ok((selection, mut message, feature)) => {
                self.selection = selection;
                self.picks.clear();
                self.part_owners.clear();
                self.unmapped_view_rows.clear();
                if feature && !self.delete_hint_shown {
                    self.delete_hint_shown = true;
                    message.push_str(". Shift+Delete removes the whole part");
                }
                message
            }
        }
    }

    /// Yes to Delete's question: every row it named goes, in one step; nothing else does.
    pub(super) fn delete_planned(&mut self, plan: &solid_model::DeletePlan) -> String {
        match self.doc.delete_planned(plan) {
            Err(reason) => reason,
            Ok((selection, message)) => {
                self.selection = selection;
                self.picks.clear();
                self.part_owners.clear();
                self.unmapped_view_rows.clear();
                if self.rollback.is_some_and(|id| self.doc.item(id).is_none()) { self.rollback = None; }
                message
            }
        }
    }

    /// "Delete Cut 1 only": the selected rows as before v0.34, when the plan is still current;
    /// what was built on them stays and shows as failed with its reason.
    pub(super) fn delete_alone(&mut self, plan: &solid_model::DeletePlan) -> String {
        if plan.alone_label().is_none() || plan.revision() != self.doc.revision() {
            return "The document changed while Delete asked. Nothing was deleted; press Delete again".into();
        }
        match self.doc.delete_rows(&plan.selected, &self.headings) {
            Err(reason) => reason,
            Ok((selection, message, _)) => {
                self.selection = selection;
                self.picks.clear();
                self.part_owners.clear();
                self.unmapped_view_rows.clear();
                message
            }
        }
    }

    pub(super) fn delete_whole_parts(&mut self) -> String {
        if self.selection.is_empty() { return "Select something to delete".into(); }
        let roots: Vec<_> = self.selection.iter().filter_map(|&id| root_of(&self.doc, id).map(|r| r.id)).collect();
        let parts = self.doc.remove_parts(&roots);
        let labels = parts.join(", ");
        let count = parts.len();
        self.selection.clear();
        format!("Deleted {count} part{}: {labels}", if count == 1 { "" } else { "s" })
    }

    pub(super) fn duplicate_selection(&mut self) -> String {
        if self.selection.is_empty() {
            return "Select something to duplicate".into();
        }
        let (roots, _) = self.view_selection();
        if roots.is_empty() {
            return "Select the whole body to duplicate it".into();
        }
        if let Err(reason) = self.doc.check_duplicate_copies(&roots) { return reason; }
        let copies = self.doc.duplicate(&roots);
        if copies.is_empty() { return "There are not enough item ids to duplicate this selection".into(); }
        self.selection = copies;
        self.added.extend_from_slice(&self.selection);
        "Duplicated".into()
    }

    pub(super) fn position_heading(&self, id: ItemId) -> String {
        let Some(item) = self.doc.item(id) else { return "Position (mm)".into() };
        let root = root_of(&self.doc, id).unwrap_or(item);
        let part = root.is_body().then(|| self.doc.part_name(root.id)).flatten();
        if self.headings.contains(&id) { return format!("{} position (mm)", part.as_deref().unwrap_or(&item.name)); }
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
        match &item.kind {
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
        }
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

    /// A worker may deliver a parent and its broken input in different frames.
    /// Count the current failed rows of the affected parts after accepting the batch.
    pub(super) fn build_failure_status(&self, updates: Vec<(ItemId, String)>) -> Option<String> {
        // While drawing, the edited part's tree rows still show their failures. Keep the
        // sketch command's receipt visible when a worker reports the resulting open profile.
        let editing = self.editor.as_ref().and_then(|e| root_of(&self.doc, e.id)).map(|i| i.id);
        let updates: Vec<_> = updates.into_iter().filter(|(id, _)| self.failures.contains_key(id)
            && !self.checking_input_history(*id) && !self.input_being_built(*id) && !editing.is_some_and(|root| root_of(&self.doc, *id).is_some_and(|i| i.id == root))).collect();
        if updates.is_empty() { return None; }
        if self.failures.len() == 1 { return updates.into_iter().next().map(|(_, message)| message); }
        let roots: std::collections::HashSet<_> = updates.iter()
            .filter_map(|(id, _)| root_of(&self.doc, *id).map(|i| i.id)).collect();
        let mut causes = Vec::new();
        let mut cause_ids = Vec::new();
        let mut after = 0;
        for item in self.doc.items() {
            if item.suppressed || !self.failures.contains_key(&item.id) || self.checking_input_history(item.id)
                || self.input_being_built(item.id)
                || !root_of(&self.doc, item.id).is_some_and(|root| roots.contains(&root.id)) { continue; }
            if self.failed_input(item.id).is_none() { causes.push(&item.name); cause_ids.push(item.id); }
            else { after += 1; }
        }
        // The number said is the tree's own count, in every part (review I3, finding 11).
        let waiting = self.waiting_count(&cause_ids);
        if causes.len() + after < 2 {
            return updates.into_iter().next().map(|(_, message)| message);
        }
        let first = causes.first()?;
        // The part's history is still to build what follows the first failure: until it has
        // answered, only that failure is known, and the rest is being checked (N-090).
        if roots.iter().any(|root| self.part_round_running(*root)) {
            return Some(format!("{first} failed. The features after it are being checked"));
        }
        let mut message = format!("{first} failed");
        if causes.len() > 1 {
            let others = causes.len() - 1;
            let noun = if others == 1 { "feature" } else { "features" };
            message.push_str(&format!(". {others} other {noun} failed"));
        }
        if waiting > 0 {
            let verb = if waiting == 1 { "feature waits" } else { "features wait" };
            let object = if causes.len() == 1 { "it" } else { "failed inputs" };
            message.push_str(&format!(". {waiting} {verb} for {object}"));
        }
        Some(message)
    }

    pub(super) fn record_failure(&mut self, id: ItemId, error: BuildError) -> Option<String> {
        if self.failures.get(&id) == Some(&error) { return None; }
        self.failures.insert(id, error);
        let item = self.doc.item(id)?;
        let note = self.failure_note(id)?;
        if let FailureNote::Reported(error) = note {
            if !error.names_feature(&item.name) {
                return Some(format!("{} could not be built: {error}", item.name));
            }
        }
        // A row that waits for a failure the status has already counted is counted again,
        // not named on its own (review I3, finding 11).
        let waiting = matches!(note, FailureNote::Waiting { .. });
        let message = note.into_error().message;
        if waiting && self.wait_summary.is_some() {
            if let Some(summary) = self.wait_summary_now() { return Some(summary); }
        }
        Some(message)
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
                        let picks = self.picks.iter().copied().filter(|p| p.body == id).collect();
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
                self.picks.retain(|p| p.body != id);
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
        let mut job = self.root_builds.prepare(bodies, |id| {
            if let Some(history) = self.history.parts.remove(&id) {
                for id in history.rows.keys() { self.failures.remove(id); }
                // A just-validated wrapper may have used this recovered body. Its full history
                // must establish its own omissions before its geometry can be exported.
                if let Some(new_root) = root_of(&self.doc, id).filter(|r| r.id != id) {
                    if let Some(built) = self.bodies.get_mut(&new_root.id) { built.current = false; }
                }
            }
            self.picks.retain(|p| p.body != id);
            let keep_preview = (self.doc.parent_of(id).is_none() || rolled_stock == Some(id))
                && self.doc.item(id).is_some_and(|i| i.shape().is_some() || retains_last_body(&self.doc, i));
            if keep_preview {
                if let Some(body) = self.bodies.get_mut(&id) {
                    body.current = false;
                }
            } else {
                self.bodies.remove(&id);
            }
            // Removing a repair input from the scene does not invalidate its evaluation in the tree.
            if self.doc.parent_of(id).is_none() { self.failures.remove(&id); }
        })?;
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
            self.failed_worker = Some(solid_engine::Worker::new(
                Box::new(solid_engine::MeshEngine::new()), Box::new(super::SignalToUI::set_ui_signal),
            ).map_err(|error| format!("The repair preview worker could not start: {error}"))?);
        }
        self.history.request = Some((revision, document, ids.clone()));
        let doc = self.doc.build_snapshot();
        let (send, receive) = std::sync::mpsc::channel();
        self.history.receive = Some(receive);
        self.failed_worker.as_ref().unwrap().submit_task(move |engine, stop| {
            let mut bodies = Vec::new();
            for id in ids {
                if stop() { break; }
                if let Some(history) = doc.build_history(id, engine, stop) {
                    if history.rows[&id].mesh.is_none() {
                        if let Some(mesh) = draft_preview(&doc, id, engine, stop) { bodies.push((id, Ok(mesh))); }
                    }
                    let view = history.rows[&id].mesh.as_ref().map(|mesh| Arc::new(view_mesh(mesh)));
                    let _ = send.send(super::history::EvaluatedPart { revision, document, root: id, history, view });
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
        let projected = self.editor.as_ref().map(|e| e.id)
            .filter(|&id| !self.doc.projection_bodies(id, &rolled).is_empty());
        let bodies: Vec<_> = self
            .doc
            .items()
            .iter()
            .filter(|i| !rolled.contains(&i.id) && self.history.row(i.id).is_none())
            .filter(|i| !deep.contains(&i.id) || failed_inputs.contains(&i.id) || self.selection.contains(&i.id) || selected_source == Some(i.id))
            // Input faces supply Hole coordinates even when the input is a primitive.
            .filter(|i| Some(i.id) == projected || self.doc.sketch_has_support(i.id) || i.reference_plane().is_some() || self.doc.parent_of(i.id).is_some()
                && (i.shape().is_none() || failed_inputs.contains(&i.id) || self.selection.contains(&i.id) || hole_sources.contains(&i.id) || selected_source == Some(i.id)))
            .filter_map(|item| self.nested_recipe(item, &omitted).map(|recipe| (item.id, recipe)))
            .collect();
        self.prepare_nested(bodies)
    }

    fn selected_nested_source(&self) -> Option<ItemId> {
        match self.selection.as_slice() {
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
        let ids: Vec<_> = self.selection.iter().copied().chain(selected_source)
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
        if self.editor.as_ref().is_some_and(|e| e.id == item.id) {
            let rolled = self.rolled_rows();
            let bodies = self.doc.projection_bodies(item.id, &rolled);
            if !bodies.is_empty() || self.doc.has_projected_part_references(item.id) {
                return self.doc.sketch_projection_query(item.id, &bodies, &rolled, omitted);
            }
        }
        // Centre can attach a persistent face name even to a point-only Hole from an older file.
        let need_names = self.doc.parent_of(item.id).and_then(|id| self.doc.item(id))
            .is_some_and(|parent| matches!(parent.kind, Kind::Hole { .. }));
        if item.reference_plane().is_some() || self.doc.sketch_has_support(item.id) {
            self.doc.drawing_plane_in_history(item.id, omitted)
        } else if need_names {
            self.doc.tagged_solid_of(item.id)
        } else {
            self.doc.solid_of(item.id)
        }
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
        self.nested_builds.prepare(bodies, |id| {
            // Recovery has already published this row, including its measurements or reason.
            if self.history.row(id).is_some() { return; }
            if let Some(s) = self.part_sketches.get_mut(&id).filter(|_| keep_edges != Some(id)) {
                s.edges = Default::default();
                s.fill = Default::default();
            }
            self.nested_measures.remove(&id);
            self.hole_inputs.remove(&id);
            self.failures.remove(&id);
        })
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
}

impl BuildList {
    pub(super) fn clear(&mut self) {
        self.submitted = None;
        self.requested.clear();
        self.retrying.clear();
        self.pending.clear();
        self.finalized.clear();
    }

    pub(super) fn mark_pending(&mut self, job: &Job, refines: bool) {
        self.retrying.clear();
        self.pending.clear();
        if refines { self.pending.extend(job.bodies.iter().map(|(id,_)| *id)); }
    }
    pub(super) fn finish(&mut self, id: ItemId) {
        self.retrying.remove(&id);
        self.pending.remove(&id);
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
            s.selection = vec![plate];
            let revision = s.doc.revision();
            let refuse = "Select two or more bodies: the first one selected is the base";
            assert_eq!(s.combine_selected(mode), refuse);
            assert_eq!(s.doc.revision(), revision);
            s.selection = vec![plate, b, a];
            let message = s.combine_selected(mode);
            assert_eq!(
                message,
                match mode {
                    CombineMode::Cut => "Cut 1: Box 1 minus 2 bodies",
                    CombineMode::Union => "Union 1 of 3 bodies",
                    CombineMode::Intersect => "Intersect 1 of 3 bodies",
                }
            );
            let root = s.selection[0];
            assert_eq!(s.selection.len(), 1);
            assert_eq!(
                s.doc.inputs_of(root).iter().map(|i| i.id).collect::<Vec<_>>(),
                [plate, b, a]
            );
            s.selection = vec![b, root, plate];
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
        s.selection = vec![a];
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
        s.selection = vec![b, d, ab];
        assert_eq!(s.view_selection(), (vec![d], vec![abc]));
        s.doc.set_visible(b, false);
        s.retain_visible_selection();
        assert_eq!(s.selection, [b, d, ab]);
        s.set_visible(abc, false);
        assert_eq!(s.selection, [d]);
        s.select_all();
        assert_eq!(s.selection, [d]);
    }

    #[test]
    fn delete_counts_removed_requests_and_explains_each_refused_input() {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        let c = s.doc.add(ShapeKind::Box);
        let root = s.doc.combine(CombineMode::Cut, &[a, b, c]).unwrap();
        s.selection = vec![a, b, c];
        let message = s.delete_selection();
        assert_eq!(s.doc.items().len(), 4);
        // v0.34: Delete names what is built on the inputs and asks once (N-091).
        assert_eq!(message, "Nothing is deleted yet: answer Delete 4 or Cancel above");
        assert_eq!(s.delete_question.as_ref().unwrap().question(),
            "Delete Box 1, Box 2 and Box 3 and what is built on them: Cut 1? That is all of Part 1, as Shift+Delete");
        assert_eq!(s.selection, [a, b, c]);
        s.delete_question = None;
        s.selection = vec![root, a];
        assert_eq!(s.delete_whole_parts(), "Deleted 1 part: Part 1");
        assert!(s.selection.is_empty());
    }

    #[test]
    fn duplicate_refuses_loose_inputs_and_copies_only_the_selected_roots() {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        let root = s.doc.combine(CombineMode::Cut, &[a, b]).unwrap();
        s.selection = vec![a];
        assert_eq!(s.duplicate_selection(), "Select the whole body to duplicate it");
        assert_eq!(s.selection, [a]);
        s.selection.push(root);
        assert_eq!(s.duplicate_selection(), "Duplicated");
        assert_eq!(s.selection.len(), 1);
        assert_eq!(s.doc.inputs_of(s.selection[0]).len(), 2);
        assert_eq!(s.added, s.selection);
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
        (sketch, "Delete Sketch 1 and what is built on it: Extrude 1? That is all of Part 1, as Shift+Delete"),
        (stock, "Delete Box 1 and what is built on it: Fillet 1? That is all of Part 2, as Shift+Delete"),
    ] {
        s.selection = vec![item];
        let before = s.doc.revision();
        assert!(s.delete_selection().starts_with("Nothing is deleted yet"));
        assert_eq!(s.delete_question.take().unwrap().question(), expected);
        assert_eq!(s.doc.revision(), before);
        assert_eq!(s.selection, [item]);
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
        (revolve, "Delete Revolve 1 and what is built on it: Fillet 1? Sketch 1 goes with them. That is all of Part 1, as Shift+Delete"),
        (plane, "Delete Plane 1 and what is built on it: Sketch 2?"),
    ] {
        s.selection = vec![item];
        let before = s.doc.revision();
        assert!(s.delete_selection().starts_with("Nothing is deleted yet"));
        assert_eq!(s.delete_question.take().unwrap().question(), expected);
        assert_eq!(s.doc.revision(), before, "nothing was deleted");
    }
    s.selection = vec![revolve];
    assert_eq!(s.remove_feature(), "Revolve 1 was not removed: it is not a finishing feature. Select a finishing feature on it");
    // What the refusal says to do works: Delete Fillet 1, and then Revolve 1 goes.
    s.selection = vec![fillet];
    assert!(!s.delete_selection().contains("not deleted"));
    s.selection = vec![on_plane];
    assert!(!s.delete_selection().contains("not deleted"));
    s.selection = vec![plane];
    assert!(!s.delete_selection().contains("not deleted"));
}

#[cfg(test)]
#[test]
fn deleting_the_brackets_last_finish_keeps_its_stock_and_undo_restores_the_selection() {
    let mut s = State::default();
    s.doc = Document::from_json(include_str!("../../samples/bracket.solid")).unwrap();
    let root = s.doc.roots()[0].id;
    let base = s.doc.inputs_of(root)[0].id;
    s.selection = vec![root];
    s.doc.remember_selection(&s.selection);
    let original = s.doc.items().to_vec();
    let message = s.delete_selection();
    assert!(s.doc.item(base).is_some(), "Delete discarded the whole bracket");
    assert!(message.contains("Removed Chamfer 1. Fillet 1 is the part's last feature now"));
    assert_eq!(s.selection, [base]);
    s.doc.remember_selection(&s.selection);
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
        s.selection = vec![other, a];
        let before = s.doc.items().to_vec();
        // v0.34: the first feature under the Fillet takes the part with it, so Delete asks first.
        assert!(s.delete_selection().starts_with("Nothing is deleted yet"));
        assert!(s.delete_question.take().unwrap().question().contains("and Box 1 and what is built on them: "));
        assert_eq!(s.doc.items(), before);
        let x = s.doc.item(b).unwrap().position[0];
        s.selection = vec![c, other];
        s.delete_selection();
        assert_eq!(s.doc.parent_of(a), Some(outer));
        assert_eq!(s.doc.item(a).unwrap().position[0], 3.);
        if mode == CombineMode::Intersect {
            assert_eq!(s.doc.item(b).unwrap().position[0], x+12.);
            assert_eq!(s.doc.parent_of(b), None);
        } else { assert!(s.doc.item(b).is_none()); }
        assert!(s.doc.item(other).is_none());
        assert!(s.doc.undo());
        assert_eq!(s.doc.items(), before);
        s.selection = vec![a,b];
        assert_eq!(s.delete_whole_parts(), "Deleted 1 part: Part 1");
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
    app.s.selection = vec![combination];
    app.s.worker = Some(display_worker());
    for (x, notice) in [(60., "The bodies do not touch"), (65., "The bodies do not touch"), (0., "The tool adds no material"), (20., "")] {
        app.s.doc.set_position(b,[x,0.,0.]);
        app.status(&mut cx,"Changed position");
        app.document_changed(&mut cx);
        let end = std::time::Instant::now()+crate::worker_failures::GATE_WAIT;
        loop {
            app.take_built(&mut cx);
            let panel = app.ui.label(&cx,ids!(selection_note)).text();
            if panel == notice && app.s.bodies.get(&combination).is_some_and(|b| b.current && b.mesh.exact) { break; }
            assert!(std::time::Instant::now()<end,"at {x} expected {notice}, got {panel}");
            std::thread::yield_now();
        }
        if !notice.is_empty() {
            assert!(app.ui.label(&cx,ids!(status)).text().contains(notice));
            app.pick(&mut cx,Some(combination),false);
            assert!(app.ui.label(&cx,ids!(status)).text().contains(notice),"selecting the Union lost its notice");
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
    s.selection=vec![h];
    let rev=s.doc.revision();
    // v0.34: the repeat goes with its seed, after the question (N-091).
    assert!(s.delete_selection().starts_with("Nothing is deleted yet"));
    assert_eq!(s.delete_question.take().unwrap().question(),"Delete Hole 1 and what is built on it: Linear Pattern 1?");
    assert_eq!(s.doc.revision(),rev);
    s.selection=vec![row];
    assert!(s.delete_selection().contains("Shift+Delete"));
    assert_eq!(s.doc.inputs_of(mirror)[0].id,h);
    s.selection=vec![mirror];
    let msg=s.delete_selection();
    assert!(msg.contains("Removed Mirror 1"));
    assert!(!msg.contains("Shift+Delete"));
    assert_eq!(s.doc.roots()[0].id,h);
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
    s.selection = vec![fillet];
    s.doc.remember_selection(&s.selection);
    assert_eq!(s.delete_whole_parts(), "Deleted 1 part: Part 1");
    s.doc.remember_selection(&s.selection);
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
    let summary = |s: &State, ids: &[ItemId]| s.build_failure_status(ids.iter().map(|&id| (id,"Missing face".into())).collect()).unwrap();
    assert_eq!(summary(&s, &[fillet]), "Hole 1 failed. 1 feature waits for it");
    assert_eq!(summary(&s, &[other,fillet]), "Hole 1 failed. 1 other feature failed. 1 feature waits for failed inputs");
    assert_eq!(summary(&s, &[other]), "Missing face");

    // A nested feature can report a failure before the root's first result.
    s.doc.set_suppressed(shell, false);
    s.failures.remove(&fillet);
    s.root_builds.pending.insert(fillet);
    assert_eq!(summary(&s, &[shell]), "Hole 1 failed. The features after it are being checked");
    assert_eq!(summary(&s, &[other]), "Missing face");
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
        app.s.selection = vec![1];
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
