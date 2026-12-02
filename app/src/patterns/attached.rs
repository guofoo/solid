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

    pub(super) fn attached_repeat_seed(&self, row: ItemId) -> (ItemId, Option<PickedPart>) {
        if let Some(owner) = self.doc.attached_extrusion_result(row) {
            return (owner, None);
        }
        let Some(mesh) = self.bodies.get(&row).filter(|b| b.current && b.mesh.exact) else {
            return (row, None);
        };
        // A row explicitly names its feature. In the view the first generated face
        // identifies it, leaving subsequent picks available as the repeat reference.
        self.picks
            .iter()
            .find_map(|&pick| {
                let Part::Face(index) = pick.part else {
                    return None;
                };
                if pick.body != row {
                    return None;
                }
                let [face] = mesh.mesh.face_name(index as usize)?.faces.as_slice() else {
                    return None;
                };
                Some((self.doc.attached_extrusion_result(face.item)?, Some(pick)))
            })
            .unwrap_or((row, None))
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
