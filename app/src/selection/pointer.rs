use super::*;

impl App {
    /// A click in the 3D view on a body (`id`) or on empty space, by the tool or the question it
    /// meets. `part_follows`: the same click hit a face or an edge too, which comes next as a
    /// part pick. One function, so that a test clicks the view by the window's own route.
    pub(crate) fn view_pick(&mut self, cx: &mut Cx, id: Option<ItemId>, additive: bool, part_follows: bool) {
        if self.s.circular_waiting() {
            if !part_follows { self.status(cx, &self.s.circular_prompt().unwrap()); }
            return;
        }
        if id.is_none() && !part_follows && self.s.visit.is_some() && !self.s.picking_sketch_support() { self.end_visit(cx); }
        if self.s.edge_hole.is_some() { return; }
        if self.s.section_face_pending() {
            if id.is_some_and(|id| self.s.doc.item(id).is_some_and(|i| i.reference_plane().is_some())) {
                self.choose_section_reference(cx, id.unwrap());
            } else if !part_follows {
                self.choose_section_face(cx, None);
            }
            return;
        }
        if self.s.plane_waiting() {
            if !part_follows { self.status(cx, planes::CHOOSE_PLANE); }
            return;
        }
        if self.s.mirror_waiting() {
            if !id.is_some_and(|id| self.mirror_reference(cx, id)) && !part_follows {
                self.mirror_pick_prompt(cx);
            }
            return;
        }
        // A part hit follows the legacy body hit from the same click, even on a silhouette.
        if self.s.measuring() || part_follows { return; }
        if id.is_none() && self.s.part_picking() {
            self.command(cx, Command::Part(None, additive));
            return;
        }
        if self.command(cx, Command::Pick(id, additive)) && self.s.part_picking() {
            if let Some(row) = id.filter(|id| self.s.inputs().rows().contains(id)) {
                if let Some(visit) = &mut self.s.visit { visit.operands.unmapped.insert(row); } else { self.s.chosen.unmapped.insert(row); }
                self.status(cx, &self.s.picked_status());
                self.refresh_selection_panels(cx);
            }
        }
    }
}
