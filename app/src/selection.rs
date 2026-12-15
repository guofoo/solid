//! The window's selection and the operands a command reads.
use crate::*;
use solid_viewport::Part;
use std::collections::HashSet;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Selection {
    selection: Vec<ItemId>,
    order: Vec<Operand>,
    picks: Vec<PickedPart>,
    headings: HashSet<ItemId>,
    part_owners: HashSet<ItemId>,
    unmapped: HashSet<ItemId>,
    // Resolved against the displayed mesh at the gesture or its rebind, before any
    // command can replace that mesh. Queries about selection need only the document.
    surfaces: std::collections::HashMap<(ItemId, Part), Surface>,
}

#[derive(Clone)]
pub(crate) struct Visit {
    operands: Selection,
    end_face: Option<ItemId>,
    repair: bool,
    tool: Option<crate::commands::picking::FeaturePicker>,
}

const UNRESOLVED: &str = "The feature could not be identified";

impl Selection {
    fn tree_rows(&self, doc: &Document) -> Result<Vec<(ItemId,bool)>, &'static str> {
        if self.selection.iter().any(|id| (self.unmapped.contains(id) || self.part_owners.contains(id))
            && !self.picks.iter().any(|p| p.body == *id) && !doc.plain_delete_body(*id)) {
            return Err(UNRESOLVED);
        }
        let mut rows = Vec::new();
        for &operand in &self.order {
            let row = match operand {
                Operand::Row(id) => (id, self.headings.contains(&id)),
                Operand::Part(body, part) => {
                    let id = self.surfaces.get(&(body, part)).and_then(|s| s.row)
                        .or_else(|| doc.plain_delete_body(body).then_some(body)).ok_or(UNRESOLVED)?;
                    let item = doc.item(id).ok_or(UNRESOLVED)?;
                    if matches!(item.kind, solid_model::Kind::Imported(_)) {
                        (combine::root_of(doc, id).ok_or(UNRESOLVED)?.id, true)
                    } else { (id, false) }
                }
            };
            if doc.item(row.0).is_some() && !rows.contains(&row) { rows.push(row); }
        }
        Ok(rows)
    }

    pub(crate) fn pick_row(&mut self, id: Option<ItemId>, additive: bool, heading: bool) {
        if !additive {
            *self = Self::default();
        }
        if let Some(id) = id {
            self.unmapped.remove(&id);
            let implicit = self.part_owners.remove(&id);
            let same_row = self.headings.contains(&id) == heading;
            if let Some(at) = self.selection.iter().position(|&row| row == id) {
                if additive && same_row && !implicit {
                    self.headings.remove(&id);
                    if self.picks.iter().any(|hit| hit.body == id) { self.part_owners.insert(id); }
                    else { self.selection.remove(at); }
                    self.sync_order();
                    return;
                }
            } else { self.selection.push(id); }
            if heading { self.headings.insert(id); } else { self.headings.remove(&id); }
        } else if additive {
            self.picks.clear();
        }
        self.sync_order();
    }

    pub(crate) fn rows(&self) -> &[ItemId] { &self.selection }
    pub(crate) fn parts(&self) -> &[PickedPart] { &self.picks }
    /// The part picked last: the last to arrive, by the order the selection keeps, not the
    /// last of `parts()`, which a set of edges being changed holds in the set's own order
    /// (N-263: after a piece was put back, the hint gave the length of another edge).
    pub(crate) fn last_part(&self) -> Option<&PickedPart> {
        self.order.iter().rev().find_map(|o| match *o {
            Operand::Part(body, part) => self.picks.iter().find(|p| p.body == body && p.part == part),
            Operand::Row(_) => None,
        })
    }
    pub(crate) fn heading_ids(&self) -> &HashSet<ItemId> { &self.headings }
    pub(crate) fn subpart_owners(&self) -> &HashSet<ItemId> { &self.part_owners }
}

/// A pick's row can be followed by a tool prompt. Only the notice
/// may be omitted, never the directions for making the next pick.
#[derive(Clone, Debug)]
pub(crate) struct PickedRow {
    pub(crate) piece: crate::health::RowPiece,
    pub(crate) prompt: Option<&'static str>,
}

impl State {
    pub(crate) fn remember_selection(&mut self) {
        if self.chosen.picks.is_empty() && self.chosen.unmapped.is_empty() && self.chosen.part_owners.is_empty() {
            self.doc.remember_rows(&self.chosen.selection, &self.chosen.headings);
        } else {
            let rows = self.tree_selection();
            let ids = rows.iter().map(|r| r.0).collect::<Vec<_>>();
            let headings = rows.iter().filter_map(|&(id, heading)| heading.then_some(id)).collect();
            self.doc.remember_rows(&ids, &headings);
        }
    }

    pub(crate) fn select_history_rows(&mut self) {
        self.chosen = Selection {
            selection: self.doc.history_selection().to_vec(), headings: self.doc.history_headings().clone(), ..Default::default()
        };
        self.chosen.sync_order();
        self.pick_intent += 1;
    }

    pub(crate) fn properties_row(&self) -> Option<(ItemId, bool)> {
        match self.tree_selection().as_slice() { [row] => Some(*row), _ => None }
    }

    pub(crate) fn tree_selection(&self) -> Vec<(ItemId, bool)> {
        self.chosen.tree_rows(&self.doc).unwrap_or_default()
    }

    pub(crate) fn tool_rows(&self) -> Vec<(ItemId, bool)> {
        let Some(visit) = &self.visit else { return Vec::new() };
        let value = &visit.operands;
        let mut rows = Vec::new();
        for operand in &value.order {
            let row = match *operand {
                Operand::Row(id) => Some((id, value.headings.contains(&id))),
                Operand::Part(body, part) => value.surfaces.get(&(body, part)).and_then(|s| s.row).or_else(|| {
                    let hit = value.picks.iter().find(|p| (p.body, p.part) == (body, part))?;
                    self.picked_delete_row(hit)
                }).map(|id| (id, false)),
            };
            if let Some(row) = row.filter(|r| !rows.contains(r)) { rows.push(row); }
        }
        rows
    }

    pub(crate) fn delete_targets(&self, whole: bool) -> Result<solid_model::DeletePlan, String> {
        let rows = self.chosen.tree_rows(&self.doc).map_err(|reason| format!("{reason}; select the feature in the tree to delete it"))?;
        if rows.is_empty() { return Err("Select something to delete".into()); }
        let headings = rows.iter().filter_map(|&(id, heading)| heading.then_some(id)).collect();
        let mut seen = HashSet::new();
        let ids = rows.into_iter().map(|(id, _)| id).filter(|id| seen.insert(*id)).collect::<Vec<_>>();
        self.doc.plan_deletion_measured(&ids, &headings, whole, &self.measured_ends())
    }

    /// What the current build says each Hole on a round face is measured from (delete4, ruling
    /// 1): read on the Hole's input where it was built, else on its part as drawn. A Hole whose
    /// part has not been built exactly yet is left out, and Delete takes it as measured from an
    /// end any row under it may make.
    pub(crate) fn measured_ends(&self) -> solid_model::MeasuredEnds {
        let mut ends = solid_model::MeasuredEnds::new();
        for item in self.doc.items() {
            if self.doc.cylinder_hole(item.id).is_none() { continue; }
            let Some(source) = self.doc.inputs_of(item.id).first().map(|i| i.id) else { continue };
            let root = crate::combine::root_of(&self.doc, item.id).map(|r| r.id);
            let meshes = [
                self.hole_inputs.get(&source).cloned(),
                self.history.row(source).and_then(|r| r.mesh.clone()),
                root.and_then(|r| self.bodies.get(&r)).filter(|b| b.current).map(|b| b.mesh.clone()),
            ];
            if let Some(rows) = meshes.iter().flatten().find_map(|mesh| self.doc.measured_end_rows(item.id, mesh)) {
                ends.insert(item.id, rows);
            }
        }
        ends
    }

    /// A selection's words with the selected row's own notice or failure after them; the row's
    /// words are kept apart ([`State::split_row`]) so that the bar can leave them out as a row's
    /// piece (N-283, ruling 3: folded into the receipt, the fit had nothing to leave out).
    fn with_row(&self, id: ItemId, words: String, note: String) -> String {
        let said = format!("{words}. {note}");
        *self.receipt_row.borrow_mut() = Some(PickedRow { piece: crate::health::RowPiece::one(id, note), prompt: None });
        said
    }

    /// A receipt made of a selection's words and its row's words ([`State::with_row`]), split
    /// again: the receipt, and the row's piece. Any other text is a receipt alone. What
    /// `with_row` kept is taken, so it splits one receipt only.
    pub(crate) fn split_row(&self, text: &str) -> (String, Option<PickedRow>) {
        if let Some(row) = self.receipt_row.borrow_mut().take() {
            let suffix = crate::refresh::join_status(&[row.piece.words.as_str(), row.prompt.unwrap_or_default()]);
            if let Some(receipt) = text.strip_suffix(&suffix).and_then(|t| t.strip_suffix(". ")).filter(|t| !t.is_empty()) {
                return (receipt.to_owned(), Some(row));
            }
        }
        (text.to_owned(), None)
    }

    pub(crate) fn gesture_status(&self) -> String {
        *self.receipt_row.borrow_mut() = None;
        let value = self.inputs();
        let words = self.picked_status();
        let id = value.picks.last().map(|p| p.body).or_else(|| match value.rows() { [id] => Some(*id), _ => None });
        let id = if self.visit.is_none() { self.properties_row().and_then(|(id, heading)| (!heading).then_some(id)) }
            else { id.filter(|id| !value.headings.contains(id)) };
        let Some(id) = id else { return words };
        let surface = match value.order.last() {
            Some(Operand::Part(body, _)) => Some(*body),
            _ => None,
        };
        if let Some(note) = self.failure_text(id) {
            // The receipt says this row's failure itself: the health does not say it again.
            self.receipt_holds.set(crate::health::Holds { failure: Some(id), ..self.receipt_holds.get() });
            if self.visit.is_none() && surface.is_none() && self.doc.is_hole_repeater(id) {
                return note;
            }
            return self.with_row(id, words, note);
        }
        // A face or edge has its own name. Add a Hole row's count to a
        // surface gesture only when the build left a drill out.
        if surface.and_then(|body| self.bodies.get(&body)).is_some_and(|body| body.current &&
            body.mesh.hole_counts.iter().any(|c| c.owner == id && c.cut == c.of)) {
            return words;
        }
        match self.change_notice(id) {
            Some(note) => {
                self.receipt_holds.set(crate::health::Holds { notice: Some(id), ..self.receipt_holds.get() });
                self.with_row(id, words, note)
            }
            None => words,
        }
    }

    pub(crate) fn record_surface(&mut self, hit: PickedPart, words: String) {
        let data = self.surface_binding(&hit, words);
        if let Some(visit) = &mut self.visit { visit.operands.surfaces.insert((hit.body,hit.part), data); }
    }

    fn surface_binding(&self, hit: &PickedPart, words: String) -> Surface {
        let maker = match hit.part { Part::Face(i) => self.bodies.get(&hit.body).and_then(|b| b.mesh.face_owner(i as usize)), _ => None };
        Surface { row: self.picked_delete_row(hit), words, maker }
    }

    pub(crate) fn body_picks(&self, id: ItemId) -> Vec<PickedPart> {
        let mut hits = self.chosen.picks.iter().copied().filter(|p| p.body == id).collect::<Vec<_>>();
        if let Some(visit) = &self.visit {
            for &hit in visit.operands.parts().iter().filter(|p| p.body == id) {
                if !hits.contains(&hit) { hits.push(hit); }
            }
        }
        hits
    }

    pub(crate) fn update_body_picks(&mut self, id: ItemId, rebound: Option<&parts::ReboundPicks>) -> Option<String> {
        let mut lost = false;
        for value in std::iter::once(&mut self.chosen).chain(self.visit.iter_mut().map(|v| &mut v.operands)) {
            value.surfaces.retain(|&(body, _), _| body != id);
            if let Some(rebound) = rebound { lost |= rebound.apply(value, id); }
            else { value.picks.retain(|p| p.body != id); }
            value.sync_order();
        }
        for hit in self.body_picks(id) {
            if let Ok(words) = self.part_words(&hit) {
                let data = self.surface_binding(&hit, words);
                for value in std::iter::once(&mut self.chosen).chain(self.visit.iter_mut().map(|v| &mut v.operands)) {
                    if value.picks.contains(&hit) { value.surfaces.insert((id, hit.part), data.clone()); }
                }
            }
        }
        lost.then(|| "The updated body no longer contains a picked part. Pick it again".into())
    }

    pub(crate) fn retain_visible_selection(&mut self) {
        self.lit_feature=self.lit_feature.filter(|id| self.chosen.selection==[*id]);
        self.chosen.selection
            .retain(|id| combine::root_of(&self.doc, *id).is_some_and(|root| root.visible || !root.is_body()));
        self.chosen.headings.retain(|id| self.chosen.selection.contains(id) && self.doc.parent_of(*id).is_none());
        self.chosen.part_owners.retain(|id| self.chosen.selection.contains(id));
        self.chosen.unmapped.retain(|id| self.chosen.selection.contains(id));
        self.chosen.picks.retain(|p| self.chosen.selection.contains(&p.body));
        self.chosen.sync_order();
        self.check_rollback_selection();
        let shown = self.properties_row();
        if self.edge_edit.as_ref().is_some_and(|e| shown != Some((e.id, false))) { self.end_edge_edit(); }
        if self.edge_hole.as_ref().is_some_and(|p| shown != Some((p.id, false)) || p.revision != self.doc.revision() || self.tool != Tool::Select) {
            self.edge_hole = None;
        }
        self.repair_view = self.selected_repair();
        self.chosen.surfaces.retain(|&(id, part), _| self.chosen.picks.iter().any(|p| (p.body,p.part)==(id,part)));
    }
}

#[path = "selection/words.rs"] mod words;
#[path = "selection/delete.rs"]
mod delete;
#[path = "selection/panel.rs"]
mod panel;
#[path = "selection/pointer.rs"]
mod pointer;
#[path = "selection/topology.rs"]
mod topology;

#[path = "selection/operands.rs"]
mod operands;


#[path = "selection/order.rs"]
mod order;
use order::{Operand, Surface};
