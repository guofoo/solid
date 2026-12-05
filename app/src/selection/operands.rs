use super::*;

impl Visit {
    pub(crate) fn tool(&self) -> Option<crate::commands::picking::FeaturePicker> { self.tool }
    pub(crate) fn set_tool(&mut self, tool: crate::commands::picking::FeaturePicker) { self.tool = Some(tool); }
    pub(crate) fn repairing(&self) -> bool { self.repair }
    pub(crate) fn mark_repair(&mut self) { self.repair = true; }
    pub(crate) fn end_face(&self) -> Option<ItemId> { self.end_face }
    pub(crate) fn pick_end_face(&mut self, row: ItemId) { self.end_face = Some(row); }

    pub(crate) fn new(operands: Selection, repair: bool) -> Self { Self { operands, end_face: None, repair, tool: None } }

    pub(crate) fn start_on_row(&mut self, row: ItemId) {
        self.operands = Default::default();
        self.operands.pick_row(Some(row), false, false);
    }

    pub(crate) fn refuse(&mut self, previous: Selection) { self.operands = previous; }
}

impl State {
    pub(crate) fn inputs(&self) -> &Selection {
        self.visit.as_ref().map_or(&self.chosen, |visit| &visit.operands)
    }

    #[cfg(test)]
    pub(crate) fn selected_value(&self) -> Selection { self.chosen.clone() }

    pub(crate) fn select_result(&mut self, rows: Vec<ItemId>) {
        self.chosen = Selection { selection: rows, ..Default::default() };
        self.chosen.sync_order();
    }

    pub(crate) fn take_tool_row(&mut self, id: Option<ItemId>, additive: bool, heading: bool) {
        if let Some(visit) = &mut self.visit { visit.operands.pick_row(id, additive, heading); }
    }

    pub(crate) fn select_row(&mut self, id: Option<ItemId>, additive: bool, heading: bool) {
        self.chosen.pick_row(id, additive, heading);
    }

    pub(crate) fn set_tool_rows(&mut self, rows: Vec<ItemId>) {
        if let Some(visit) = &mut self.visit {
            if visit.operands.rows() != rows { self.pick_intent += 1; }
            visit.operands.selection = rows;
            visit.operands.sync_order();
        }
    }

    pub(crate) fn set_tool_parts(&mut self, parts: Vec<PickedPart>) {
        if let Some(visit) = &mut self.visit {
            visit.operands.picks = parts;
            visit.operands.sync_order();
        }
    }

    pub(crate) fn select_all(&mut self) {
        self.lit_feature = None;
        self.pick_intent += 1;
        let chosen = &mut self.chosen;
        chosen.selection = self.doc.roots().into_iter().filter(|i| i.visible || !i.is_body()).map(|i| i.id).collect();
        chosen.headings.clear();
        chosen.part_owners.clear();
        chosen.unmapped.clear();
        chosen.sync_order();
    }

    pub(crate) fn clear_selection_topology(&mut self) { self.chosen.clear_topology(); }

    pub(crate) fn clear_tool_topology(&mut self) {
        if let Some(visit) = &mut self.visit { visit.operands.clear_topology(); }
    }

    pub(crate) fn set_edge_operands(&mut self, owner: ItemId, hits: Vec<PickedPart>) {
        if let Some(visit) = &mut self.visit {
            visit.operands.picks = hits;
            visit.operands.part_owners.insert(owner);
            visit.operands.sync_order();
        }
    }
}

impl Selection {
    fn clear_topology(&mut self) {
        self.picks.clear();
        self.part_owners.clear();
        self.unmapped.clear();
        self.surfaces.clear();
        self.sync_order();
    }
}

#[cfg(test)]
impl State {
    pub(crate) fn set_input_rows(&mut self, rows: Vec<ItemId>) {
        if self.visit.is_some() { self.set_tool_rows(rows); } else {
            if self.chosen.rows() != rows { self.pick_intent += 1; }
            self.chosen.selection = rows;
            self.chosen.sync_order();
        }
    }

    pub(crate) fn set_input_parts(&mut self, parts: Vec<PickedPart>) {
        if self.visit.is_some() { self.set_tool_parts(parts); } else {
            self.chosen.picks = parts;
            self.chosen.sync_order();
        }
    }

    pub(crate) fn pick_input_row(&mut self, id: Option<ItemId>, additive: bool, heading: bool) {
        if self.visit.is_some() { self.take_tool_row(id, additive, heading); } else { self.select_row(id, additive, heading); }
    }

    pub(crate) fn pick_part(&mut self, hit: Option<PickedPart>, additive: bool) -> String {
        if self.visit.is_some() { self.take_tool_part(hit, additive) } else { self.select_part(hit, additive) }
    }
}
