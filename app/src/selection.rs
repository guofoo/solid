//! The window's selection and the operands a command reads.
use crate::*;
use std::collections::HashSet;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Selection {
    selection: Vec<ItemId>,
    picks: Vec<PickedPart>,
    headings: HashSet<ItemId>,
    part_owners: HashSet<ItemId>,
}

pub(crate) enum DeleteTargets {
    Parts(Vec<ItemId>),
    Rows(Vec<ItemId>, HashSet<ItemId>),
}

impl Selection {
    pub(crate) fn pick_row(&mut self, id: Option<ItemId>, additive: bool, heading: bool) {
        let same_row = id.is_some_and(|id| self.headings.contains(&id) == heading);
        if !additive {
            self.headings.clear();
            self.part_owners.clear();
        } else if let Some(id) = id {
            self.part_owners.remove(&id);
        }
        let selection = &mut self.selection;
        match (id, additive) {
            (Some(id), true) => {
                if let Some(at) = selection.iter().position(|s| *s == id) {
                    if same_row { selection.remove(at); }
                } else {
                    selection.push(id);
                }
            }
            // A plain click means this object as a whole: picked faces and edges go, also on it.
            (Some(id), false) => {
                *selection = vec![id];
                self.picks.clear();
            }
            (None, true) => {}
            (None, false) => selection.clear(),
        }
        if let Some(id) = id {
            if heading && selection.contains(&id) { self.headings.insert(id); } else { self.headings.remove(&id); }
        }
    }

    pub(crate) fn rows(&self) -> &[ItemId] { &self.selection }
    pub(crate) fn parts(&self) -> &[PickedPart] { &self.picks }
    pub(crate) fn heading_ids(&self) -> &HashSet<ItemId> { &self.headings }
    pub(crate) fn subpart_owners(&self) -> &HashSet<ItemId> { &self.part_owners }

    pub(crate) fn rows_mut(&mut self) -> &mut Vec<ItemId> { &mut self.selection }
    pub(crate) fn parts_mut(&mut self) -> &mut Vec<PickedPart> { &mut self.picks }
    pub(crate) fn heading_ids_mut(&mut self) -> &mut HashSet<ItemId> { &mut self.headings }
    pub(crate) fn subpart_owners_mut(&mut self) -> &mut HashSet<ItemId> { &mut self.part_owners }
}

#[derive(Clone, Default)]
pub(crate) struct PickState {
    document: u64,
    pub(crate) value: Selection,
}

impl PickState {
    pub(crate) fn with_rows(doc: &Document, rows: Vec<ItemId>) -> Self {
        Self { document: doc.identity(), value: Selection { selection: rows, ..Default::default() } }
    }

    pub(crate) fn belongs_to(&self, doc: &Document) -> bool { self.document == doc.identity() }
}

impl State {
    pub(crate) fn inputs(&self) -> &Selection { &self.chosen }
    pub(crate) fn set_input_rows(&mut self, rows: Vec<ItemId>) { self.inputs_mut().selection = rows; }
    pub(crate) fn set_input_parts(&mut self, parts: Vec<PickedPart>) { self.inputs_mut().picks = parts; }
    pub(crate) fn inputs_mut(&mut self) -> &mut Selection { &mut self.chosen }

    pub(crate) fn remember_selection(&mut self) { self.doc.remember_rows(&self.chosen.selection, &self.chosen.headings); }

    pub(crate) fn properties_row(&self) -> Option<ItemId> {
        let shown = match self.inputs().rows() { [id] => Some(*id), _ => None };
        // A row the open tool holds as its pick is not shown as selected (review M, V2).
        let held = self.held_rows();
        // Nor is a body row standing only for a face the tool holds (Plane's face).
        let lit = self.tree_selection();
        let shown = shown.filter(|id| !held.iter().any(|row| row.0 == *id) && (held.is_empty() || lit.iter().any(|row| row.0 == *id)));
        shown.filter(|id| self.pending_feature_name().is_none() && !self.feature_form_open() && !self.rolled_rows().contains(id))
    }

    pub(super) fn tree_selection(&self) -> Vec<(ItemId, bool)> {
        // While Delete asks, the tree marks every row that would go.
        if let Some(plan) = &self.delete_question {
            return plan.rows.iter().map(|&id| (id, false)).collect();
        }
        // While a Fillet's edges are changed, its row stays the one marked.
        if let Some(edit) = &self.edge_edit { return vec![(edit.id, false)]; }
        self.lit_by(self.inputs())
    }

    /// The rows the tree lights for a selection: a picked face or edge lights the feature that
    /// made it, and its body's row is not lit for it.
    pub(crate) fn lit_by(&self, value: &Selection) -> Vec<(ItemId, bool)> {
        let mut rows: Vec<_> = value.selection.iter().filter(|id| !value.picks.iter().any(|p| p.body == **id))
            .map(|id| (*id, value.headings.contains(id))).collect();
        for pick in &value.picks {
            let owner = self.picked_delete_row(pick);
            let row = match owner.and_then(|id| self.doc.item(id)) {
                Some(item) if !matches!(item.kind, solid_model::Kind::Imported(_)) => (item.id, false),
                _ => {
                    let Some(root) = combine::root_of(&self.doc, pick.body) else { continue };
                    (root.id, true)
                }
            };
            if !rows.contains(&row) { rows.push(row); }
        }
        rows
    }

    /// What the window saw of the selection; the document says which rows Delete acts on (N-097).
    pub(super) fn delete_targets(&self, whole: bool) -> Result<DeleteTargets, &'static str> {
        let value = self.inputs();
        if value.selection.is_empty() { return Err("Select something to delete"); }
        if whole || value.selection.iter().all(|id| value.headings.contains(id)) {
            return Ok(DeleteTargets::Parts(value.selection.iter()
                .filter_map(|&id| combine::root_of(&self.doc, id).map(|root| root.id)).collect()));
        }
        let rows = self.delete_targets_of(value.rows(), value.parts(), &value.part_owners, self.repair_view)?;
        Ok(DeleteTargets::Rows(rows, value.headings.clone()))
    }

    /// Delete's rows for a selection, as `delete_targets` reads the one standing.
    pub(crate) fn delete_targets_of(&self, selection: &[ItemId], picks: &[PickedPart],
        part_owners: &std::collections::HashSet<ItemId>, repair_view: Option<ItemId>) -> Result<Vec<ItemId>, &'static str> {
        let choices: Vec<_> = selection.iter().map(|&row| {
            let body = if repair_view == Some(row) { self.repair_input().unwrap_or(row) } else { row };
            solid_model::DeleteChoice {
                row,
                part_in_view: part_owners.contains(&row),
                unmapped: self.unmapped_view_rows.contains(&row),
                picked: picks.iter().filter(|hit| hit.body == body).map(|hit| self.picked_delete_row(hit)).collect(),
            }
        }).collect();
        self.doc.delete_rows_of(&choices)
    }

    /// Status for a row gesture or the subpart addressed by a view gesture.
    pub(crate) fn selection_words(&self, part: Option<&PickedPart>) -> Result<String, &'static str> {
        if let Some(hit) = part {
            let mut words = format!("Selected {}", self.part_words(hit)?);
            // A face pick describes that face. Show a row-wide warning for omitted
            // drills, while the complete count belongs to selection of the row.
            let complete = self.bodies.get(&hit.body).is_some_and(|body| body.current &&
                body.mesh.hole_counts.iter().any(|c| c.owner == hit.body && c.cut == c.of));
            if let Some(note) = self.failure_text(hit.body).or_else(|| (!complete).then(|| self.change_notice(hit.body)).flatten()) {
                words.push_str(". ");
                words.push_str(&note);
            }
            return Ok(words);
        }
        Ok(match self.inputs().rows() {
            [] => "Nothing selected".into(),
            [id] => {
                if self.inputs().headings.contains(id) {
                    if let Some(name)=self.doc.part_name(*id) { return Ok(format!("Selected {name}")); }
                }
                if let Some(reason) = self.failure_text(*id) { return Ok(reason); }
                let name = &self.doc.item(*id).unwrap().name;
                self.change_notice(*id).map_or_else(|| format!("Selected {name}"), |note| format!("Selected {name}. {note}"))
            }
            ids => format!("Selected {} objects", ids.len()),
        })
    }

    pub(crate) fn selection_status(&self) -> String {
        self.selection_words(None).unwrap_or_else(str::to_owned)
    }

    pub(crate) fn picked_status(&self) -> String {
        self.selection_words(self.inputs().parts().last()).unwrap_or_else(str::to_owned)
    }

    pub(crate) fn retain_visible_selection(&mut self) {
        self.lit_feature=self.lit_feature.filter(|id| self.chosen.selection==[*id]);
        self.chosen.selection
            .retain(|id| combine::root_of(&self.doc, *id).is_some_and(|root| root.visible || !root.is_body()));
        self.chosen.headings.retain(|id| self.chosen.selection.contains(id) && self.doc.parent_of(*id).is_none());
        self.chosen.part_owners.retain(|id| self.chosen.selection.contains(id));
        self.unmapped_view_rows.retain(|id| self.chosen.selection.contains(id));
        self.check_rollback_selection();
        if self.edge_edit.as_ref().is_some_and(|e| self.chosen.selection != [e.id] || self.doc.item(e.id).is_none()) { self.end_edge_edit(); }
        if self.edge_hole.as_ref().is_some_and(|p|self.chosen.selection!=[p.id]||p.revision!=self.doc.revision()||self.tool!=Tool::Select){self.edge_hole=None;}
        self.repair_view = self.selected_repair();
        let input = self.repair_input();
        let sketch_pick = self.sketch_pick_target.is_some_and(|id| self.chosen.selection == [id]);
        self.chosen.picks.retain(|p| sketch_pick || input == Some(p.body) || self.chosen.selection.contains(&p.body) && self.doc.parent_of(p.body).is_none());
    }
}

impl State {
    /// What is selected and picked, to put back when a tool refuses a pick or a visit ends.
    pub(crate) fn pick_state(&self) -> PickState {
        PickState { document: self.doc.identity(), value: self.inputs().clone() }
    }

    /// Puts back what was selected, without what has gone from the document meanwhile.
    /// A record taken in another document puts back nothing: its ids name that document's rows
    /// (review K, finding K1).
    pub(crate) fn restore_pick_state(&mut self, before: PickState) {
        let mut value = before.value;
        if before.document != self.doc.identity() { value = Selection::default(); }
        value.selection.retain(|&id| self.doc.item(id).is_some());
        value.picks.retain(|p| self.doc.item(p.body).is_some());
        value.part_owners.retain(|&id| self.doc.item(id).is_some());
        value.headings.retain(|&id| self.doc.item(id).is_some());
        *self.inputs_mut() = value;
    }

    pub(super) fn delete_selection(&mut self) -> String {
        self.delete_selected(false)
    }

    pub(super) fn delete_whole_parts(&mut self) -> String {
        self.delete_selected(true)
    }

    fn delete_selected(&mut self, whole: bool) -> String {
        let (targets, headings) = match self.delete_targets(whole) {
            Err(reason) => return reason.into(),
            Ok(DeleteTargets::Rows(rows, headings)) => (rows, headings),
            Ok(DeleteTargets::Parts(roots)) => {
                let parts = self.doc.remove_parts(&roots);
                self.inputs_mut().rows_mut().clear();
                let count = parts.len();
                return format!("Deleted {count} part{}: {}", if count == 1 { "" } else { "s" }, parts.join(", "));
            }
        };
        // What is built on the rows is named first, and goes only on yes (N-091).
        match self.doc.delete_plan(&targets, &headings) {
            Err(reason) => return reason,
            Ok(plan) if plan.asks() => {
                let answer = format!("Nothing is deleted yet: answer {} or Cancel above", plan.confirm_label());
                self.delete_question = Some(plan);
                return answer;
            }
            Ok(_) => {}
        }
        match self.doc.delete_unasked(&targets, &headings) {
            Err(reason) => reason,
            Ok((selection, mut message, feature)) => {
                self.set_input_rows(selection);
                self.inputs_mut().parts_mut().clear();
                self.inputs_mut().subpart_owners_mut().clear();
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
                self.set_input_rows(selection);
                self.inputs_mut().parts_mut().clear();
                self.inputs_mut().subpart_owners_mut().clear();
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
        match self.doc.delete_rows(&plan.selected, &self.chosen.headings) {
            Err(reason) => reason,
            Ok((selection, message, _)) => {
                self.set_input_rows(selection);
                self.inputs_mut().parts_mut().clear();
                self.inputs_mut().subpart_owners_mut().clear();
                self.unmapped_view_rows.clear();
                message
            }
        }
    }
}
