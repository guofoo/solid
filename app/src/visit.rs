//! A tool's visit: from the press of a command that opens a tool to its end by any exit.
//!
//! What the person selected (in the tree or the view with no tool open, or what a finished
//! command made) is what Delete and "select first, then press the command" read. While a tool
//! is open, its picks go into the same selection and pick list, so that they are lit and the
//! build reads them: the two are still one set. A visit therefore records the selection as it
//! was when the tool opened, and the one function that ends a visit, `end_visit`, puts it back,
//! plus the rows the visit made. Nothing else leaves a tool with picks standing.
//!
//! A question on the way (Plane's second face, Mirror's plane, Revolve's axis, a build on the
//! worker) is part of the visit. The exits: finished, Cancel, Escape, another command (Delete,
//! Undo and Redo among them), a row or a heading pressed in the tree that the tool does not
//! take as a pick (`belongs_to_visit`), a refusal in the window or from the worker, the document
//! replaced. Another command ends the visit before it runs (`command`); every other exit ends a
//! tool's own state, and `settle_visit`, run after every event and command, ends the visit when
//! no state of it is left.

use crate::*;

/// The selection and picks as they were, to put back.
pub(crate) struct PickState {
    /// The document the record was taken in: in any other, it restores nothing.
    document: u64,
    selection: Vec<ItemId>,
    picks: Vec<PickedPart>,
    part_owners: std::collections::HashSet<ItemId>,
    headings: std::collections::HashSet<ItemId>,
}

pub(crate) struct Visit {
    /// What was selected and picked when the tool opened.
    before: PickState,
    /// The first id a row made in this visit can have: ids are never reused.
    first_made: ItemId,
    /// The visit is Use Pick's or Replace Reference's wait for the face of a repair.
    repair: bool,
    /// The feature command that opened the tool: pressed again while its build is on the
    /// worker, it says so, and the visit goes on.
    pub(crate) tool: Option<crate::commands::picking::FeaturePicker>,
}

impl State {
    /// What is selected and picked, to put back when a tool refuses a pick or a visit ends.
    pub(crate) fn pick_state(&self) -> PickState {
        PickState { document: self.doc.identity(), selection: self.selection.clone(), picks: self.picks.clone(),
            part_owners: self.part_owners.clone(), headings: self.headings.clone() }
    }

    /// Puts back what was selected, without what has gone from the document meanwhile.
    /// A record taken in another document puts back nothing: its ids name that document's rows
    /// (review K, finding K1).
    pub(crate) fn restore_pick_state(&mut self, before: PickState) {
        let PickState { document, mut selection, mut picks, mut part_owners, mut headings } = before;
        if document != self.doc.identity() {
            (selection, picks, part_owners, headings) = Default::default();
        }
        selection.retain(|&id| self.doc.item(id).is_some());
        picks.retain(|pick| self.doc.item(pick.body).is_some());
        part_owners.retain(|&id| self.doc.item(id).is_some());
        headings.retain(|&id| self.doc.item(id).is_some());
        (self.selection, self.picks, self.part_owners, self.headings) = (selection, picks, part_owners, headings);
    }

    /// The selected rows a visit that began at `first_made` made: a row made after the tool
    /// opened, never one that was there before, whatever its kind.
    pub(crate) fn made_since(&self, first_made: ItemId) -> Vec<ItemId> {
        self.selection.iter().copied().filter(|&id| id >= first_made && self.doc.item(id).is_some()).collect()
    }
}

impl App {
    /// A tool opens: record what was selected. A visit already open goes on (a tool that hands
    /// over to its own question).
    pub(crate) fn begin_visit(&mut self, repair: bool) {
        if let Some(visit) = &mut self.s.visit {
            visit.repair |= repair;
            return;
        }
        self.s.visit = Some(Visit { before: self.s.pick_state(), first_made: self.s.doc.next_item_id(), repair, tool: None });
    }

    /// Whether any state of the open visit is left: a tool waiting for picks, a question it
    /// asks, a build it started.
    fn visit_live(&self) -> bool {
        let Some(visit) = &self.s.visit else { return false };
        self.s.feature_pick.is_some() || self.s.plane_waiting() || self.pending_plane.is_some()
            || self.s.mirror_waiting() || self.s.revolve_waiting() || self.s.pending_feature_name().is_some()
            || self.s.edge_edit.is_some() || visit.repair && self.s.sketch_pick_target.is_some()
            || self.pending_face_sketch.is_some()
    }

    /// Ends the open visit by whatever exit: every tool state it had goes, and the selection is
    /// what the visit made, or else what was selected before it. True when there was a visit.
    pub(crate) fn end_visit(&mut self, cx: &mut Cx) -> bool {
        let Some(visit) = self.s.visit.take() else { return false };
        self.s.feature_pick = None;
        self.cancel_plane_pick(cx);
        self.cancel_mirror_pick(cx);
        self.s.revolve_ask = None;
        if let Some(kept) = self.s.end_edge_edit() { self.status(cx, &kept); }
        if visit.repair {
            self.s.sketch_pick_target = None;
            self.s.repair_view = None;
        }
        let made = self.s.made_since(visit.first_made);
        if made.is_empty() {
            self.s.restore_pick_state(visit.before);
        } else {
            self.s.selection = made;
            self.s.picks.clear();
            self.s.part_owners.clear();
            self.s.headings.clear();
        }
        if self.s.pending_feature_name().is_some() {
            // The feature the visit asked for is on the worker: it is still made, and selected
            // when it comes, as a finished command's result is.
            self.s.rebase_pending_pattern();
            self.s.rebase_pending_sections();
            let selection = self.s.selection.clone();
            if let Some(pending) = &mut self.s.pending_extrusion { pending.selection = selection; }
        } else {
            self.s.pick_intent += 1;
        }
        self.refresh_scene_selection(cx);
        self.document_changed(cx);
        true
    }

    /// The one way the window's document is swapped for another (New, Open, Open Anyway, a
    /// recent file, recovery, Import as a new document): the open visit ends without putting
    /// anything back, and everything that names rows of the old document by id goes with it.
    pub(crate) fn replace_document(&mut self, cx: &mut Cx, doc: Document) {
        self.s.visit = None;
        self.s.feature_pick = None;
        self.cancel_plane_pick(cx);
        self.cancel_mirror_pick(cx);
        self.cancel_delete_question(cx);
        self.s.end_edge_edit();
        self.s.revolve_ask = None;
        self.s.revolve_chosen = None;
        self.s.pending_revolve = None;
        self.s.pending_modifier = None;
        self.s.pending_pattern = None;
        self.s.pending_sections = None;
        self.s.pending_extrusion = None;
        self.pending_plane = None;
        self.pending_face_sketch = None;
        self.s.sketch_pick_target = None;
        self.s.repair_view = None;
        self.s.hole_draft = None;
        self.s.edge_hole = None;
        self.s.lit_feature = None;
        self.s.props_item = None;
        self.s.editor = None;
        self.s.selection.clear();
        self.s.picks.clear();
        self.s.part_owners.clear();
        self.s.headings.clear();
        self.s.pick_intent += 1;
        self.s.doc = doc;
    }

    /// After every event and command: a visit none of whose state is left has ended.
    pub(crate) fn settle_visit(&mut self, cx: &mut Cx) {
        if self.s.visit.is_some() && !self.visit_live() { self.end_visit(cx); }
    }

    /// Whether `command` belongs to the open visit (a pick for it, a way of looking, the tool's
    /// own commands) rather than ending it.
    pub(crate) fn belongs_to_visit(&self, command: Command) -> bool {
        let Some(visit) = &self.s.visit else { return true };
        let tool = self.s.feature_pick.map(|pick| pick.tool);
        match command {
            Command::Fit | Command::View(_) | Command::Display(_) | Command::Perspective | Command::Section => true,
            // What the person selects while a tool is open is what is selected (review M,
            // finding M1). A feature tool takes a row, a heading or a click in the view as its
            // pick (or refuses it in words, and the selection stays). Edges and a repair's wait
            // take only a click in the view: a row or a heading pressed ends their visit before
            // the press runs, so the row pressed is the selection afterwards, not the one from
            // before the tool.
            Command::Pick(..) | Command::PickHeading(..) => tool.is_some(),
            Command::Part(..) => tool.is_some() || self.s.edge_edit.is_some() || visit.repair,
            Command::EditEdges | Command::FinishEdges | Command::CancelEdges | Command::TakeAwayLostEdge => self.s.edge_edit.is_some(),
            Command::UsePick => visit.repair,
            Command::Plane => self.s.plane_waiting() || tool.is_none() && self.s.feature_pick.is_none() && self.pending_plane.is_some(),
            other => {
                let pressed = crate::commands::picking::FeaturePicker::from_command(other);
                pressed.is_some() && (pressed == tool || pressed == visit.tool)
            }
        }
    }
}

#[cfg(test)]
mod tests;
