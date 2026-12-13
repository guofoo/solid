//! A command's ordered operands live for the duration of its visit.
use crate::*;
mod notice;
pub(crate) use crate::selection::Visit;

impl State {
    pub(crate) fn begin_visit(&mut self, repair: bool) -> &mut Visit {
        if self.visit.is_none() {
            self.visit = Some(Visit::new(self.inputs().clone(), repair));
        }
        let visit = self.visit.as_mut().unwrap();
        if repair { visit.mark_repair(); }
        visit
    }

    pub(crate) fn visit_for_row(&mut self, row: ItemId, repair: bool) -> &mut Visit {
        let visit = self.begin_visit(repair);
        visit.start_on_row(row);
        visit
    }

    pub(crate) fn visit_for_properties(&mut self, repair: bool) -> Option<&mut Visit> {
        let (row, false) = self.properties_row()? else { return None };
        Some(self.visit_for_row(row, repair))
    }

    fn waiting_for_picks(&self) -> bool {
        self.feature_pick.is_some() || self.plane_waiting() || self.pattern_waiting() || self.revolve_waiting()
            || self.edge_edit.is_some() || self.repairing() && self.sketch_pick_target.is_some()
            || self.edge_hole.is_some() || self.end_face_target().is_some()
    }

    /// Commit an accepted feature. A repeating tool (Hole) keeps its own operands. The row
    /// made is the command's own: its receipt says that row's full count (N-165, 4).
    pub(crate) fn select_finished_feature(&mut self, id: ItemId) {
        self.own_receipt(id);
        self.select_result(vec![id]);
        if !self.waiting_for_picks() { self.visit = None; }
    }

    /// The receipt being made is `id`'s own command's (N-165, 4).
    pub(crate) fn own_receipt(&self, id: ItemId) {
        self.receipt_holds.set(crate::health::Holds { own: Some(id), ..self.receipt_holds.get() });
    }

    pub(crate) fn repairing(&self) -> bool { self.visit.as_ref().is_some_and(|v| v.repairing()) }

    pub(crate) fn end_face_target(&self) -> Option<ItemId> {
        self.visit.as_ref()?.end_face()
    }
}

impl App {
    pub(crate) fn begin_visit(&mut self, repair: bool) { self.s.begin_visit(repair); }

    /// Whether any state of the open visit is left: a tool waiting for picks, a question it
    /// asks, a build it started.
    fn visit_live(&self) -> bool {
        self.s.waiting_for_picks() || self.pending_plane.is_some() || self.pending_face_sketch.is_some()
            || self.s.pending_feature_name().is_some()
    }

    pub(crate) fn cancel_question(&mut self, cx: &mut Cx, event: &Event) -> bool {
        if self.s.feature_pick.is_some() || !(self.s.revolve_waiting() || self.s.end_face_target().is_some()
            || self.s.pattern_waiting() || self.s.sketch_pick_target.is_some()) { return false; }
        self.dismiss_tree_menu(cx, event);
        self.end_visit(cx)
    }

    pub(crate) fn complete_visit(&mut self, cx: &mut Cx) {
        let repair = self.s.repairing();
        self.s.feature_pick = None;
        self.cancel_plane_pick(cx);
        self.cancel_pattern_pick(cx);
        self.s.revolve_ask = None;
        self.s.edge_hole = None;
        self.edge_reply = None;
        self.s.end_edge_edit();
        if repair {
            self.s.sketch_pick_target = None;
            self.s.repair_view = None;
        }
        self.s.visit = None;
        if self.s.pending_feature_name().is_none() { self.s.pick_intent += 1; }
        self.refresh_scene_selection(cx);
        self.document_changed(cx);
    }

    /// The one way the window's document is swapped for another (New, Open, Open Anyway, a
    /// recent file, recovery, Import as a new document): the open visit ends without putting
    /// anything back, and everything that names rows of the old document by id goes with it.
    pub(crate) fn replace_document(&mut self, cx: &mut Cx, doc: Document) {
        self.end_visit(cx);
        // Another document's idle repeats are not this one's (seed1, N-242).
        self.s.idle_seen = None;
        self.s.feature_pick = None;
        self.cancel_plane_pick(cx);
        self.cancel_pattern_pick(cx);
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
        self.s.select_result(Vec::new());
        self.s.pick_intent += 1;
        self.s.doc = doc;
    }

    /// After every event and command: a visit none of whose state is left has ended.
    pub(crate) fn settle_visit(&mut self, cx: &mut Cx) {
        if self.s.visit.is_some() && !self.visit_live() { self.complete_visit(cx); }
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
            // A plane starts the sketch, a body is refused, an unrelated row ends the tool.
            Command::Pick(Some(id), _) if self.s.picking_sketch_support() =>
                self.s.doc.item(id).is_some_and(|row| row.is_body() || row.reference_plane().is_some()),
            Command::Part(None, _) if self.s.picking_sketch_support() => true,
            Command::Pick(Some(_), _) | Command::PickHeading(..) => tool.is_some(),
            Command::Part(None, _) | Command::Pick(None, _) => false,
            Command::Part(Some(_), _) => visit.end_face().is_some() || tool.is_some() || self.s.edge_edit.is_some() || visit.repairing(),
            Command::EditEdges | Command::FinishEdges | Command::CancelEdges | Command::TakeAwayLostEdge => self.s.edge_edit.is_some(),
            Command::UsePick => visit.repairing(),
            Command::Plane => self.s.plane_waiting() || tool.is_none() && self.s.feature_pick.is_none() && self.pending_plane.is_some(),
            other => {
                let pressed = crate::commands::picking::FeaturePicker::from_command(other);
                pressed.is_some() && (pressed == tool || pressed == visit.tool())
            }
        }
    }
}

#[cfg(test)]
mod tests;
