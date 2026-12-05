//! A command's ordered operands live for the duration of its visit.
use crate::*;
pub(crate) use crate::selection::Visit;

impl State {
    pub(crate) fn begin_visit(&mut self, repair: bool) -> &mut Visit {
        if self.visit.is_none() {
            self.visit = Some(Visit::new(self.inputs().clone(), repair));
        }
        let visit = self.visit.as_mut().unwrap();
        visit.repair |= repair;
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
        self.feature_pick.is_some() || self.plane_waiting() || self.mirror_waiting() || self.revolve_waiting()
            || self.edge_edit.is_some() || self.repairing() && self.sketch_pick_target.is_some()
            || self.edge_hole.is_some() || self.end_face_target().is_some()
    }

    /// Commit an accepted feature. A repeating tool (Hole) keeps its own operands.
    pub(crate) fn select_finished_feature(&mut self, id: ItemId) {
        self.select_result(vec![id]);
        if !self.waiting_for_picks() { self.visit = None; }
    }

    pub(crate) fn repairing(&self) -> bool { self.visit.as_ref().is_some_and(|v| v.repair) }

    pub(crate) fn end_face_target(&self) -> Option<ItemId> {
        self.visit.as_ref()?.end_face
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
        if self.s.feature_pick.is_some() || self.s.visit.is_none() { return false; }
        let message = if let Some(ask) = self.s.revolve_ask.as_ref() {
            if ask.feature == Feature::RevolveCut { "Revolve Cut cancelled" } else { "Revolve cancelled" }
        } else if self.s.end_face_target().is_some() { "Up to Face cancelled" }
        else if self.s.mirror_waiting() { "Mirror cancelled" }
        else if self.s.sketch_pick_target.is_some() { "Reference pick cancelled" }
        else { return false };
        self.dismiss_tree_menu(cx, event);
        self.end_visit(cx);
        self.status(cx, message);
        true
    }

    pub(crate) fn end_visit(&mut self, cx: &mut Cx) -> bool {
        let Some(repair) = self.s.visit.as_ref().map(|visit| visit.repair) else { return false };
        self.s.feature_pick = None;
        self.cancel_plane_pick(cx);
        self.cancel_mirror_pick(cx);
        self.s.revolve_ask = None;
        self.s.edge_hole = None;
        self.edge_reply = None;
        if let Some(kept) = self.s.end_edge_edit() { self.status(cx, &kept); }
        if repair {
            self.s.sketch_pick_target = None;
            self.s.repair_view = None;
        }
        self.s.visit = None;
        if self.s.pending_feature_name().is_none() { self.s.pick_intent += 1; }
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
        self.s.select_result(Vec::new());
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
            Command::Pick(Some(_), _) | Command::PickHeading(..) => tool.is_some(),
            Command::Part(None, _) | Command::Pick(None, _) => false,
            Command::Part(Some(_), _) => visit.end_face.is_some() || tool.is_some() || self.s.edge_edit.is_some() || visit.repair,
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
