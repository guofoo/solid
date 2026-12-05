use super::*;

impl App {
    pub(crate) fn refresh_rebound_selection(&mut self, cx: &mut Cx) {
        self.ui.object_list(cx, ids!(object_list)).set_rows(cx, self.s.tree_rows());
        if self.s.properties_row().map(|r| r.0) != self.s.props_item { self.refresh_selection_panels(cx); }
    }

    pub(crate) fn refresh_pick_labels(&self, cx: &mut Cx) {
        let s = &self.s;
        let rows = s.tree_selection();
        let single = s.properties_row().map(|row| row.0);
        let note = if single.is_some_and(|id| s.rolled_rows().contains(&id)) {
            history::ROLLED_MEASURE.to_owned()
        } else if let Some(name) = s.pending_feature_name() {
            format!("Building {name}")
        } else if let Some(note) = s.picked_note() {
            note
        } else if s.visit.is_some() && !s.inputs().rows().is_empty() {
            s.picked_status()
        } else if let Some(id) = single {
            s.combination_notice(id).unwrap_or_default()
        } else if rows.is_empty() {
            "Nothing selected. Add a shape from the toolbar, or click one to select it.".into()
        } else {
            s.selection_status()
        };
        let note = s.operand_panel_note(&note);
        self.ui.label(cx, ids!(selection_note)).set_text(cx, &note);
        self.ui.view(cx, ids!(note_row)).set_visible(cx, !note.is_empty() || !s.inputs().subpart_owners().is_empty());
        self.ui.label(cx, ids!(hint)).set_text(
            cx,
            s.picked_hint().filter(|_| s.part_picking()).as_deref().unwrap_or("Drag: orbit   Shift-drag or right button: pan   Wheel: zoom   mm"),
        );
    }
}
