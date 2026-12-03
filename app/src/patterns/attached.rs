//! The Extrude row and the face it generated address the owning stock operation.
use super::*;
use crate::PickedPart;

impl State {
    pub(super) fn repeat_selection(&self) -> Option<ItemId> {
        match self.selection.as_slice() {
            [row] => Some(*row),
            [a, b] => [(*a, *b), (*b, *a)].into_iter().find_map(|(row, shown)| {
                (self.doc.sketch_feature_result(row).is_some()
                    && super::super::combine::root_of(&self.doc, row)
                        .is_some_and(|root| root.id == shown)
                    && self.picks.iter().any(|p| p.body == shown))
                .then_some(row)
            }),
            _ => None,
        }
    }

    pub(super) fn attached_repeat_seed(
        &self,
        row: ItemId,
    ) -> Result<(ItemId, Option<PickedPart>), String> {
        let mesh = self.bodies.get(&row).filter(|b| b.current).map(|b| b.mesh.as_ref());
        let hits = self.picks.iter().filter(|hit| hit.body == row).map(|hit| hit.mesh_hit());
        let (seed, hit) = self.doc.attached_repeat_seed_from_picks(row, mesh, hits)?;
        Ok((seed, hit.map(|hit| PickedPart::from_mesh_hit(row, hit))))
    }

    pub(super) fn can_repeat(&self, body: ItemId) -> bool {
        self.command_body(body) || (self.rollback.is_none() && self.doc.is_attached_repeat(body))
    }

    pub(super) fn check_repeat_insertion(&self, body: ItemId) -> Result<(), String> {
        if self.command_body(body) {
            return self.check_insertion(body);
        }
        if let Some(reason) = self.doc.seed_insertion_refusal(body) {
            return Err(reason);
        }
        self.doc.check_feature_inputs(&[body])
    }
}
