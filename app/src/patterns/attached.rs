//! The Extrude row and the face it generated address the owning stock operation.
use super::*;
use crate::PickedPart;

impl State {
    pub(super) fn repeat_selection(&self) -> Option<ItemId> {
        match self.selection.as_slice() {
            [row] => Some(*row),
            [a, b] => [(*a, *b), (*b, *a)].into_iter().find_map(|(row, shown)| {
                (self.doc.attached_extrusion_result(row).is_some()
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
        if let Some(owner) = self.doc.attached_extrusion_result(row) {
            return Ok((owner, None));
        }
        let faces = self
            .picks
            .iter()
            .copied()
            .filter_map(|pick| match pick.part {
                Part::Face(index) if pick.body == row => Some((pick, index as usize)),
                _ => None,
            });
        if faces.clone().next().is_none() {
            return Ok((row, None));
        }
        let Some(mesh) = self.bodies.get(&row).filter(|b| b.current && b.mesh.exact) else {
            let mut inputs = vec![row];
            while let Some(id) = inputs.pop() {
                if self.doc.is_attached_repeat(id) {
                    return Err("Wait for exact faces, or select the feature’s row".into());
                }
                inputs.extend(self.doc.inputs_of(id).into_iter().map(|item| item.id));
            }
            return Ok((row, None));
        };
        // The first generated face identifies the feature and leaves subsequent picks as references.
        Ok(faces
            .filter_map(|(pick, index)| {
                let owner = mesh.mesh.face_owner(index)?;
                Some((self.doc.attached_extrusion_result(owner)?, Some(pick)))
            })
            .next()
            .unwrap_or((row, None)))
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
