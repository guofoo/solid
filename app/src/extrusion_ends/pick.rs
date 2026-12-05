use super::*;

impl State {
    pub(crate) fn extrusion_end_face(&self, id: ItemId) -> Option<PickName> {
        self.doc.extrusion_settings(id)?;
        let [hit] = self.inputs().parts() else { return None };
        let body = self.bodies.get(&hit.body).filter(|body| body.current)?;
        body.mesh.named_flat_end_face(hit.mesh_hit().part)
    }
}

impl App {
    pub(crate) fn start_end_pick(&mut self, cx: &mut Cx, key: LiveId, owner: ItemId, shown: &str, exit: &FieldExit) -> bool {
        let text = match exit {
            FieldExit::Return(text) => text,
            FieldExit::Blur(text) if text != shown => text,
            _ => return false,
        };
        if text.trim().eq_ignore_ascii_case("Up to Face") && self.s.doc.extrusion_settings(owner).is_some() {
            self.end_panel_input(cx, key, exit);
            self.end_visit(cx);
            self.s.visit_for_row(owner, false).pick_end_face(owner);
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            self.document_changed(cx);
            self.field_answer(cx, "Click the flat face to extrude up to");
            return true;
        }
        false
    }

    pub(crate) fn pick_extrusion_end(&mut self, cx: &mut Cx, hit: PickedPart) {
        let Some(id) = self.s.end_face_target() else { return };
        self.s.set_tool_parts(Vec::new());
        let picked = self.s.take_tool_part(Some(hit), false);
        let face = (self.s.inputs().parts() == [hit]).then(|| self.s.extrusion_end_face(id)).flatten();
        let message = edit_end(&mut self.s.doc, id, "Up to Face", face);
        self.complete_visit(cx);
        self.status(cx, &format!("{picked}. {message}"));
    }
}
