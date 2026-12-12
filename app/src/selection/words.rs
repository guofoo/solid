use super::*;

impl Selection {
    fn words(&self, doc: &Document, prefix: &str) -> String {
        let rows = match self.tree_rows(doc) {
            Ok(rows) => rows,
            // A pick is named as a row of the tree would name it, or by its part while the face's
            // maker is not known yet; "could not be identified" is never said of a pick that a tool
            // then uses (smalls1 item 3b: "Picked: the displayed body. The feature could not be
            // identified" after a click on the top of Box 1 with Hole open). A plain selection
            // keeps the reason: Delete cannot take what it cannot identify.
            Err(reason) => {
                let hit = self.picks.last();
                let named = hit.and_then(|hit| self.surfaces.get(&(hit.body, hit.part))).map(|s| s.words.clone())
                    .or_else(|| hit.and_then(|hit| {
                        let what = match hit.part { solid_viewport::Part::Face(_) => "a face", solid_viewport::Part::Edge(_) => "an edge" };
                        let part = doc.part_name(hit.body).or_else(|| doc.item(hit.body).map(|i| i.name.clone()))?;
                        Some(format!("{what} of {part}"))
                    }));
                // A tool's pick that it has taken and no longer holds (a Hole drilled at the
                // click) is named by nothing: the line says nothing rather than "could not be
                // identified".
                if prefix == "Picked:" { return named.map(|what| format!("{prefix} {what}")).unwrap_or_default(); }
                let what = named.unwrap_or_else(|| "the displayed body".into());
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

#[cfg(test)]
mod tests {
    use super::*;

    /// smalls1 item 3b: a pick a tool takes is named by its part ("Picked: a face of Box 1")
    /// while the face's maker is not known yet, never "could not be identified"; a plain
    /// selection keeps its reason (Delete cannot take what it cannot identify).
    #[test]
    fn a_pick_whose_maker_is_not_known_is_named_by_its_part() {
        let mut doc = Document::new();
        let body = doc.add(solid_model::ShapeKind::Box);
        let hole = doc.hole(body, 5., None, solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
        for (part, what) in [(Part::Face(3), "a face"), (Part::Edge(2), "an edge")] {
            let value = Selection {
                selection: vec![hole],
                order: vec![Operand::Part(hole, part)],
                picks: vec![crate::parts::PickedPart { body: hole, part, point: [0., 10., 0.], normal: [0., 1., 0.] }],
                ..Selection::default()
            };
            let part_name = doc.part_name(hole).unwrap();
            assert_eq!(value.words(&doc, "Picked:"), format!("Picked: {what} of {part_name}"));
            assert_eq!(value.words(&doc, "Selected"), format!("Selected {what} of {part_name}. {UNRESOLVED}"));
        }
        // The designer's case: Hole pressed, a click on the top of Box 1, Hole 2 drilled there.
        // The tool holds the new row and no pick: its line says nothing.
        let mut value = Selection { selection: vec![hole], ..Selection::default() };
        value.part_owners.insert(hole);
        assert_eq!(value.words(&doc, "Picked:"), "");
        assert_eq!(value.words(&doc, "Selected"), format!("Selected the displayed body. {UNRESOLVED}"));
    }
}
