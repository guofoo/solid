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
}

impl History {
    pub(super) fn row(&self, id: ItemId) -> Option<&HistoryRow> {
        self.parts.values().find_map(|part| part.rows.get(&id))
    }

    pub(super) fn omitted_items(&self) -> std::collections::HashSet<ItemId> {
        self.parts.values().flat_map(|part| part.omitted.iter().copied()).collect()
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

    pub(super) fn install_history(&mut self, answer: EvaluatedPart) -> Option<String> {
        let EvaluatedPart {
            root,
            history,
            view,
            ..
        } = answer;
        if let Some(mesh) = &history.rows[&root].mesh {
            self.install_body(root, mesh.clone(), view?, None, None);
        }
        for (&id, support) in &history.sketch_supports {
            self.accept_sketch_projection(id, support);
        }
        for (&id, row) in &history.rows {
            // A raw nested request may still be in flight. The recovered result is final for this row.
            if self.nested_builds.pending.contains(&id) {
                self.nested_builds.finish(id);
            }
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
        let failed_items: Vec<_> = history.failed_items(&self.doc).collect();
        let part = self.doc.item(root)?;
        // A body built as a part of its own, for a part whose own root is not built in this
        // round (rolled back, its stock is the body shown), speaks for the part: nothing else
        // will (refreshflake: a Chamfer above the bar that failed was named only when the nested
        // worker's answer happened to come before this history).
        let part_root = super::combine::root_of(&self.doc, root).map(|r| r.id).filter(|&r| r != root);
        let speaks_for_part = part_root.is_some_and(|r| !self.root_builds.submitted.iter().flatten().any(|(id, _)| *id == r));
        let failed = match failed_items.as_slice() {
            [] => String::new(),
            [one] if matches!(one.kind, solid_model::Kind::Hole { .. })
                && history.rows[&one.id].failure.as_ref().is_some_and(solid_engine::BuildError::is_missing_pick) =>
                format!("{} lost its face and failed", one.name),
            [one] => format!("{} failed", one.name),
            [one, two] => format!("{} and {} failed", one.name, two.name),
            [one, rest @ ..] => format!("{} and {} other features failed", one.name, rest.len()),
        };
        let top = &history.rows[&root];
        let causes: Vec<ItemId> = failed_items.iter().map(|i| i.id).collect();
        let waits = top.mesh.is_none() && !failed.is_empty();
        let summary = if failed.is_empty() || waits {
            None
        } else if let Some(reason) = top.reason() {
            let detail = top.failure.as_ref().and_then(|error| error.hole_failure.as_ref())
                .filter(|r| r.0.owner == root).and_then(|_| self.copies_cut(root));
            let reason = detail.as_ref().map_or(reason, |(_, words)| words.as_str());
            let stock = self.doc.inputs_of(root)[0];
            if failed_items.len() > 1 {
                Some(format!("{failed}. Showing {}", stock.name))
            } else {
                Some(format!(
                    "{failed}. {}. Showing {}",
                    reason.trim_end_matches('.'),
                    stock.name
                ))
            }
        } else {
            // Say what was left out and what was built (N-090): the part's own heading,
            // since the last row's name reads as one feature.
            let heading = match self.rollback.and_then(|anchor| self.doc.item(anchor)).filter(|_| part_root.is_some()) {
                Some(anchor) => format!("before {}", anchor.name),
                None => format!("of {}", self.doc.part_name(root).unwrap_or_else(|| part.name.clone())),
            };
            Some(format!(
                "{failed} and {} left out. Every other feature {heading} is built",
                if failed_items.len() == 1 { "is" } else { "are" }
            ))
        };
        self.history.parts.insert(root, history);
        // A row's input built as a part of its own, to show it or to repair the row, says nothing:
        // its failures are the part's, already said, and the selected row says why it failed
        // (delete4, ruling 3: selecting Hole 1 said why Rib 1 failed). When the part's own root
        // is not in this round, this history is the one to say it (above).
        if part_root.is_some() && !speaks_for_part { return None; }
        if waits {
            // The count is the tree's, in every part, now (review I3, finding 11); a later
            // answer that changes it changes the status too (`wait_summary_now`).
            self.wait_summary = Some(WaitSummary { failed, causes, shown: String::new() });
            return self.wait_summary_now();
        }
        summary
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

    /// The status of a part that did not build: what failed, and how many rows of the tree
    /// wait for it at this moment. `None` when no row waits.
    pub(super) fn wait_summary_now(&mut self) -> Option<String> {
        let summary = self.wait_summary.as_ref()?;
        let text = match self.waiting_count(&summary.causes) {
            0 => return None,
            1 => format!("{}. 1 feature waits for it", summary.failed),
            n => format!("{}. {n} features wait for it", summary.failed),
        };
        self.wait_summary.as_mut().unwrap().shown = text.clone();
        Some(text)
    }
}

impl State {
    /// A part that did not build is summed up once in a batch of answers, with the tree's count
    /// after the whole batch (refreshflake: when its history came before a nested answer that
    /// adds a waiting row, the status said "Extrude 1 failed. 11 features wait for it. Extrude 1
    /// failed. 12 features wait for it").
    pub(super) fn one_wait_summary(&mut self, failures: &mut Vec<String>) {
        let Some(summary) = self.wait_summary.as_ref() else { return };
        let prefix = format!("{}. ", summary.failed);
        let is_summary = |f: &String| f.starts_with(&prefix) && (f.ends_with(" features wait for it") || f.ends_with(" feature waits for it"));
        let Some(first) = failures.iter().position(is_summary) else { return };
        let Some(now) = self.wait_summary_now() else { return };
        failures[first] = now;
        let mut index = 0;
        failures.retain(|f| { index += 1; index - 1 == first || !is_summary(f) });
    }
}

/// What the status last said of a part that did not build, to say it again with the tree's
/// count when another answer changes that count.
pub(crate) struct WaitSummary {
    failed: String,
    causes: Vec<ItemId>,
    pub(crate) shown: String,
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
