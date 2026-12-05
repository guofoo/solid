use super::*;

impl Selection {
    fn words(&self, doc: &Document, prefix: &str) -> String {
        let rows = match self.tree_rows(doc) {
            Ok(rows) => rows,
            Err(reason) => {
                let what = self.picks.last().and_then(|hit| self.surfaces.get(&(hit.body, hit.part)))
                    .map(|surface| surface.words.as_str()).unwrap_or("the displayed body");
                return format!("{prefix} {what}. {reason}");
            }
        };
        let title = |&(id, heading): &(ItemId, bool)| if heading { doc.part_name(id) } else { doc.item(id).map(|i| i.name.clone()) };
        match rows.as_slice() {
            [] => "Nothing selected".into(),
            [row] => {
                let name = title(row).unwrap_or_default();
                if let Some(hit) = self.picks.last() {
                    if let Some(surface) = self.surfaces.get(&(hit.body, hit.part)) {
                        return format!("{prefix} {}", surface.label(row.0, &name, hit.part));
                    }
                }
                format!("{prefix} {name}")
            }
            _ => format!("{prefix} {} objects: {}", rows.len(), rows.iter().filter_map(title).collect::<Vec<_>>().join(", ")),
        }
    }
}

impl State {
    pub(crate) fn selection_status(&self) -> String { self.chosen.words(&self.doc, "Selected") }

    pub(crate) fn operand_count(&self, count: &str) -> String {
        format!("{}: {count}", if self.visit.is_some() { "Picked" } else { "Selected" })
    }

    pub(crate) fn picked_status(&self) -> String {
        let Some(visit) = &self.visit else { return self.selection_status() };
        let value = &visit.operands;
        if let Some(Operand::Part(body, part)) = value.order.last() {
            if let Some(surface) = value.surfaces.get(&(*body, *part)) { return format!("Picked: {}", surface.words); }
        }
        if value.order.len() > 1 { self.operand_count(&format!("{} objects", value.order.len())) } else { value.words(&self.doc, "Picked:") }
    }
}
