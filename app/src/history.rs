//! Transient results of evaluating the displayed history. Neither edits nor saves use this cache.
use super::{ItemId, State};
use solid_model::{HistoryBuild, HistoryRow};
use std::collections::HashMap;
use std::sync::{mpsc::Receiver, Arc};

pub(super) const ROLLED_MEASURE: &str = "Rolled back. Roll Forward to measure this feature";

pub(super) struct EvaluatedPart {
    pub revision: u64,
    pub document: u64,
    pub root: ItemId,
    pub history: HistoryBuild,
    pub view: Option<Arc<solid_viewport::MeshData>>,
}

#[derive(Default)]
pub(super) struct History {
    pub(super) request: Option<(u64, u64, Vec<ItemId>)>,
    pub(super) parts: HashMap<ItemId, HistoryBuild>,
    pub(super) receive: Option<Receiver<EvaluatedPart>>,
    /// Tests only: the document's revision each part's history was installed at (status1, to
    /// put the health of every part out).
    #[cfg(test)]
    pub(super) installed_at: HashMap<ItemId, u64>,
}

impl History {
    pub(super) fn row(&self, id: ItemId) -> Option<&HistoryRow> {
        self.parts.values().find_map(|part| part.rows.get(&id))
    }

    pub(super) fn omitted_items(&self) -> std::collections::HashSet<ItemId> {
        self.parts.values().flat_map(|part| part.omitted.iter().copied()).collect()
    }

    pub(super) fn is_omitted(&self, id: ItemId) -> bool {
        self.parts.values().any(|part| part.omitted.contains(&id))
    }

    pub(super) fn part_containing(&self, id: ItemId) -> Option<&HistoryBuild> {
        self.parts.values().find(|part| part.rows.contains_key(&id))
    }

    pub(super) fn has_body(&self, id: ItemId) -> bool {
        self.row(id).is_some_and(|row| row.mesh.is_some())
    }
}

impl State {
    pub(super) fn record_body_status(&mut self, id: ItemId) {
        // An omitted feature has a valid stock mesh and retains its own diagnostic.
        if let Some(reason) = self.history.row(id).and_then(|r| r.failure.as_ref()) {
            self.failures.insert(id, reason.clone());
        } else {
            self.failures.remove(&id);
        }
    }

    pub(super) fn install_history(&mut self, answer: EvaluatedPart) {
        let EvaluatedPart {
            root,
            history,
            view,
            ..
        } = answer;
        if let Some(mesh) = &history.rows[&root].mesh {
            let Some(view) = view else { return };
            self.install_body(root, mesh.clone(), view, None, None);
        }
        for (&id, support) in &history.sketch_supports {
            self.accept_sketch_projection(id, support);
            // The recovered support is of this revision of the document (N-323).
            self.nested_builds.unchecked.remove(&id);
        }
        for (&id, row) in &history.rows {
            // A raw nested request may still be in flight. The recovered result is final for this row.
            if self.nested_builds.pending.contains(&id) {
                self.nested_builds.finish(id);
            }
            self.nested_builds.unchecked.remove(&id);
            if let Some(mesh) = &row.mesh {
                if id != root {
                    self.cache_measure(id, mesh);
                }
            } else {
                self.nested_measures.remove(&id);
                self.hole_inputs.remove(&id);
            }
            if let Some(reason) = &row.failure {
                self.failures.insert(id, reason.clone());
            } else {
                self.failures.remove(&id);
            }
        }
        // The part's history is final for every row in it: a row it built has no failure, even
        // where a raw request for it failed earlier (v0.34.1: a sketch on a failed finish's face
        // stands on the body the finish passes on, and does not wait).
        let mut tree = vec![root];
        while let Some(id) = tree.pop() {
            if !history.rows.get(&id).is_some_and(|r| r.failure.is_some()) { self.failures.remove(&id); }
            tree.extend(self.doc.inputs_of(id).into_iter().map(|i| i.id));
        }
        if history.rows[&root].mesh.is_none()
            && !self.doc.item(root).is_some_and(|i| super::combine::has_open_profile(&self.doc, i))
            && !self.doc.item(root).is_some_and(
                |i| matches!(i.kind, solid_model::Kind::Extrude { draft, .. } if draft != 0.),
            )
        {
            self.bodies.remove(&root);
        }
        // What the status says of the part is made from the tree's marks at every take
        // (`State::health`, decision N-137), not from this answer.
        if self.doc.item(root).is_none() { return; }
        #[cfg(test)]
        self.history.installed_at.insert(super::combine::root_of(&self.doc, root).map_or(root, |r| r.id), self.doc.revision());
        self.history.parts.insert(root, history);
    }

    /// The row whose body a part's history shows: the last row of the part that built. A row
    /// that failed, waits or is suppressed passes on the body of its first input, so the walk
    /// goes down that chain from the root until a row built; rows rolled back are not in the
    /// history. None when no row of the chain built.
    pub(super) fn shown_row<'a>(doc: &'a solid_model::Document, root: ItemId, history: &HistoryBuild) -> Option<&'a solid_model::Item> {
        let mut at = doc.item(root)?;
        while at.suppressed || history.omitted.contains(&at.id) || history.rows.get(&at.id).is_some_and(|row| row.failure.is_some()) {
            at = doc.inputs_of(at.id).into_iter().next().filter(|input| input.is_body())?;
        }
        Some(at)
    }

    /// Whether an installed history is the final word on this row: the row is one of its rows,
    /// or it stands below the history's root. A raw nested answer for such a row, taken after
    /// the history, neither fails it nor says anything (refreshflake: in one order of answers a
    /// sketch the history built was said to fail).
    pub(super) fn history_covers(&self, id: ItemId) -> bool {
        self.history.parts.iter().any(|(&root, part)| part.rows.contains_key(&id) || part.sketch_supports.contains_key(&id) || {
            let mut tree = vec![root];
            let mut seen = std::collections::HashSet::new();
            let mut found = false;
            while let Some(next) = tree.pop() {
                if next == id { found = true; break; }
                if seen.insert(next) { tree.extend(self.doc.inputs_of(next).into_iter().map(|i| i.id)); }
            }
            found
        })
    }

}

impl State {

    pub(super) fn displayed_solid(&self, id: ItemId, tagged: bool) -> Option<solid_engine::Solid> {
        if let Some(part) = self.history.part_containing(id)
        {
            return self.doc.history_recipe(id, tagged, &part.omitted);
        }
        if tagged {
            self.doc.tagged_solid_of(id)
        } else {
            self.doc.solid_of(id)
        }
    }
}

impl State {
    pub(super) fn rolled_rows(&self) -> std::collections::HashSet<ItemId> {
        self.rollback.map(|id| self.doc.rolled_back_rows(id)).unwrap_or_default()
    }

    pub(super) fn rollback_body(&self) -> Option<ItemId> {
        self.doc
            .inputs_of(self.rollback?)
            .first()
            .filter(|i| i.is_body())
            .map(|i| i.id)
    }

    pub(super) fn roll_back(&mut self) -> String {
        let [anchor] = self.inputs().rows()[..] else {
            return "Select one feature in the tree to roll back".into();
        };
        let body = match self.doc.history_input(anchor) {
            Ok(id) => id,
            Err(reason) => return reason,
        };
        self.rollback = Some(anchor);
        self.rollback_sketches.clear();
        self.select_result(vec![body]);
        self.change_history_view();
        self.rollback_notice().unwrap()
    }

    pub(super) fn roll_forward(&mut self) -> String {
        if let Some(anchor) = self.rollback.take() {
            if let Some(root) = super::combine::root_of(&self.doc, anchor) {
                self.select_result(vec![root.id]);
            }
        }
        self.rollback_sketches.clear();
        self.change_history_view();
        "Rolled forward to the whole part".into()
    }

    fn change_history_view(&mut self) {
        self.pick_intent += 1;
        self.clear_measurement();
        self.repair_view = None;
    }

    pub(super) fn rollback_notice(&self) -> Option<String> {
        Some(format!(
            "Rolled back to before {}. Roll Forward shows the whole part",
            self.doc.item(self.rollback?)?.name
        ))
    }

    pub(super) fn check_rollback_selection(&mut self) {
        let Some(anchor) = self.rollback else { return };
        let part = super::combine::root_of(&self.doc, anchor)
            .filter(|i| i.visible)
            .map(|i| i.id);
        let stock = self.rollback_body();
        let adding_tools = stock.is_some_and(|id| self.inputs().rows().first() == Some(&id));
        if part.is_none()
            || stock.is_none()
            || self.inputs().rows().iter().any(|&id| {
                !(adding_tools && self.doc.parent_of(id).is_none() && self.doc.item(id).is_some_and(|i| i.is_body()))
                    && !self.rollback_sketches.contains(&id) && !self.doc.item(id).is_some_and(|i| i.reference_plane().is_some())
                    && super::combine::root_of(&self.doc, id).map(|i| i.id) != part
            })
        {
            self.rollback = None;
            self.rollback_sketches.clear();
            self.repair_view = None;
        }
    }

    pub(super) fn command_body(&self, id: ItemId) -> bool {
        match self.rollback_body() {
            Some(body) => body == id,
            None => self.doc.parent_of(id).is_none(),
        }
    }

    pub(super) fn check_insertion(&self, id: ItemId) -> Result<(), String> {
        if !self.command_body(id) {
            return Err("Select the body shown in the view".into());
        }
        if let Some(reason) = self.doc.seed_insertion_refusal(id) { return Err(reason); }
        self.doc.check_feature_inputs(&[id])
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod failed_marks;
#[cfg(test)]
mod lost_picks_tests;
