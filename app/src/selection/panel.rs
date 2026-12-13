use super::*;

impl App {
    pub(crate) fn refresh_rebound_selection(&mut self, cx: &mut Cx) {
        self.ui.object_list(cx, ids!(object_list)).set_rows(cx, self.s.tree_rows());
        if self.s.properties_row().map(|r| r.0) != self.s.props_item { self.refresh_selection_panels(cx); }
    }

    pub(crate) fn refresh_pick_labels(&self, cx: &mut Cx) {
        let s = &self.s;
        let note = s.selection_panel_note();
        self.ui.label(cx, ids!(selection_note)).set_text(cx, &note);
        self.ui.view(cx, ids!(note_row)).set_visible(cx, !note.is_empty() || !s.inputs().subpart_owners().is_empty());
        self.ui.label(cx, ids!(hint)).set_text(
            cx,
            s.picked_hint().filter(|_| s.part_picking()).as_deref().unwrap_or("Drag: orbit   Shift-drag or right button: pan   Wheel: zoom   mm"),
        );
    }
}

impl State {
    /// The line under the selection in the panel.
    pub(crate) fn selection_panel_note(&self) -> String {
        let s = self;
        let rows = s.tree_selection();
        let single = s.properties_row().map(|row| row.0);
        // The part's own panel (its heading) does not speak for one row: a repeat's "12 of 12
        // holes cut" under the part's name, on a part with 14 holes, was one row's count
        // (smalls1 item 5). The rows keep their counts; the part says none of holes.
        let part_panel = s.properties_row().is_some_and(|(id, heading)| heading
            && !s.doc.item(id).is_some_and(|item| matches!(item.kind, solid_model::Kind::Combine { .. })));
        let note = if single.is_some_and(|id| s.rolled_rows().contains(&id)) {
            history::ROLLED_MEASURE.to_owned()
        } else if let Some(name) = s.pending_feature_name() {
            format!("Building {name}")
        } else if let Some(note) = s.picked_note() {
            note
        } else if s.visit.is_some() && !s.inputs().rows().is_empty() {
            s.picked_status()
        } else if let Some(id) = single.filter(|_| !part_panel) {
            // The panel's sentences end with their stops, a notice's last as well (review AS,
            // 10: "...check the pattern's spacing, count or plane" ended with none). The bar's
            // status keeps its own form, with no stop at its end.
            s.combination_notice(id).map(|notice| match notice.ends_with(['.', '?', '!']) {
                true => notice,
                false => format!("{notice}."),
            }).unwrap_or_default()
        } else if part_panel {
            String::new()
        } else if rows.is_empty() {
            "Nothing selected. Add a shape from the toolbar, or click one to select it.".into()
        } else {
            s.selection_status()
        };
        s.operand_panel_note(&note)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::MeshEngine;

    /// smalls1 item 5: the part's own panel never says one row's count of holes as the part's
    /// ("12 of 12 holes cut", the last pattern's, on a part with 14 holes); the row keeps it.
    #[test]
    fn the_parts_panel_never_says_one_rows_count_of_holes() {
        for file in [
            include_str!("../../../docs/notes/2026-12-05/review-r-work/parts/terrace-one-0-Circular-pattern.solid"),
            include_str!("../../../docs/notes/2026-12-05/review-r-work/parts/terrace-one-0-Mirror-pattern.solid"),
        ] {
            let mut state = State::default();
            state.doc = solid_model::Document::from_json(file).unwrap();
            let root = state.doc.roots().last().unwrap().id;
            let history = state.doc.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
            state.accept_body(root, Ok(history.rows[&root].mesh.as_ref().unwrap().clone()));
            state.select_row(Some(root), false, false);
            assert_eq!(state.properties_row(), Some((root, false)));
            assert!(state.selection_panel_note().starts_with("1 of 2 holes cut"), "{}", state.selection_panel_note());
            state.select_row(Some(root), false, true);
            assert_eq!(state.properties_row(), Some((root, true)));
            assert_eq!(state.selection_panel_note(), "");
        }
    }
}
