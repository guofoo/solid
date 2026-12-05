use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Operand { Row(ItemId), Part(ItemId, Part) }

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Surface {
    pub(super) row: Option<ItemId>,
    pub(super) maker: Option<ItemId>,
    pub(super) words: String,
}

impl Surface {
    pub(super) fn label(&self, row: ItemId, name: &str, part: Part) -> String {
        // The row is already resolved by the document. Keep the familiar surface wording
        // when it names that row. A Boolean tool or an old name gets the current row first.
        let names_row = self.words.match_indices(name).any(|(at, _)| {
            self.words[at + name.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric())
                && self.words[..at].chars().next_back().is_none_or(|c| !c.is_alphanumeric())
        });
        if names_row && self.maker.is_none_or(|id| id == row) { return self.words.clone(); }
        let kind = match part { Part::Face(_) => "face", Part::Edge(_) => "edge" };
        format!("the {kind} of {name} ({})", self.words)
    }
}

impl Selection {
    /// Typed views keep the order of their own kind. This sequence also retains the order
    /// across kinds, including when a row and a later edge belong to the same body.
    pub(super) fn sync_order(&mut self) {
        let rows = self.selection.iter().filter(|id| !self.part_owners.contains(id)).copied().map(Operand::Row);
        let hits = self.picks.iter().map(|p| Operand::Part(p.body, p.part));
        let operands = rows.chain(hits);
        let mut present: HashSet<_> = operands.clone().collect();
        self.order.retain(|o| present.remove(o));
        self.order.extend(operands.filter(|o| present.remove(o)));
    }

    pub(super) fn rebind_order(&mut self, body: ItemId, rebound: &parts::ReboundPicks) {
        self.order.retain_mut(|operand| {
            let Operand::Part(id, part) = operand else { return true };
            if *id != body { return true; }
            let next = rebound.before.iter().position(|hit| hit.body == body && hit.part == *part).and_then(|i| rebound.after[i]);
            if let Some(hit) = next { *part = hit.part; true } else { false }
        });
    }
}
