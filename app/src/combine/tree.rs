use super::*;
use std::collections::HashSet;

impl State {
    pub(crate) fn tree_rows(&self) -> Vec<ObjectRow> {
        let rolled = self.rolled_rows();
        let mut rows = Vec::with_capacity(self.doc.items().len());
        let mut parts = self.doc.part_headings().iter();
        let selected: HashSet<_> = self.tree_selection().into_iter().collect();
        let picked: HashSet<_> = self.tool_rows().into_iter().collect();
        // Expand the stock first at the same depth. Sketches and tools follow their owner.
        for root in self.doc.roots() {
            let (root,depth) = if root.is_body() {
                let (id,name) = parts.next().expect("one heading per body");
                let root = self.doc.item(*id).unwrap();
                rows.push(ObjectRow {
                    id: root.id, name: name.clone(), depth: 0, heading: true, bar: false,
                    build_note: None,
                    color: root.color, visible: root.visible, visibility_box: true, rolled_back: false,
                    selected: selected.contains(&(root.id, true)), picked: picked.contains(&(root.id, true)),
                });
                (root,1)
            } else { (root,0) };
            let mut pending = vec![(root, depth, false)];
            while let Some((item, depth, emit)) = pending.pop() {
                if !emit {
                    let mut inputs = self.doc.inputs_of(item.id).into_iter().peekable();
                    let stock = inputs.next_if(|i| i.is_body());
                    pending.extend(inputs.rev().map(|i| (i, depth + 1, false)));
                    pending.push((item, depth, true));
                    if let Some(stock) = stock { pending.push((stock, depth, false)); }
                    continue;
                }
                // An imported stock has a STEP product name but no feature history of its own.
                if depth == 1 && matches!(item.kind, Kind::Imported(_)) { continue; }
                rows.push(ObjectRow {
                    id: item.id,
                    heading: false,
                    bar: self.rollback == Some(item.id),
                    rolled_back: rolled.contains(&item.id),
                    build_note: (!rolled.contains(&item.id) && self.feature_building(item))
                        .then_some(EXACT_BUILDING)
                        .or_else(|| self.doc.revolve_notices().iter()
                            .find(|&&(id, _)| id == item.id && !rolled.contains(&id)).map(|&(_, note)| note)),
                    name: (if rolled.contains(&item.id) { format!("{} (rolled back)", item.name) }
                    else if item.suppressed {
                        format!("{} (suppressed)", item.name)
                    } else if self.failures.contains_key(&item.id) {
                        if let Some(cause) = self.waits_for(item) { format!("{} (waiting for {})", item.name, cause.name) }
                        else if self.checking_input_history(item.id) || self.input_being_built(item.id) { format!("{} (checking)",item.name) }
                        // A feature that waits for a failed input is checked while the round runs.
                        else if self.failed_input(item.id).is_some() { format!("{} (checking)",item.name) }
                        else if let Some(why) = self.failures[&item.id].given_up() { format!("{} (failed: {why})", item.name) }
                        else if let Some((cut, _)) = self.copies_cut(item.id) { format!("{} (failed, {cut})", item.name) }
                        else { format!("{} (failed)", item.name) }
                    } else if let Some(why) = self.exact_given_up(item.id) {
                        format!("{} (not exact: {why})", item.name)
                    } else if let Kind::Hole { spec, diameter, .. } = item.kind {
                        let cut = self.copies_cut(item.id).map(|(cut, _)| cut);
                        match (spec == Default::default(), cut) {
                            (true, None) => item.name.clone(),
                            (true, Some(cut)) => format!("{} ({cut})", item.name),
                            (false, None) => format!("{} ({})", item.name, spec.description(diameter)),
                            (false, Some(cut)) => format!("{} ({}, {cut})", item.name, spec.description(diameter)),
                        }
                    } else if let Some((cut, _)) = self.copies_cut(item.id) {
                        format!("{} ({cut})", item.name)
                    } else {
                        item.name.clone()
                    }) + if item.is_fixed_face_sketch() { " (fixed)" } else { "" },
                    depth,
                    color: item.color,
                    visible: item.visible,
                    visibility_box: depth == 0 && (item.is_body() || item.reference_plane().is_some()),
                    selected: selected.contains(&(item.id, false)), picked: picked.contains(&(item.id, false)),
                });
            }
        }
        rows
    }
}
