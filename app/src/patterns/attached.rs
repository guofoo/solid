//! The Extrude row and the face it generated address the owning stock operation.
use super::*;
use crate::PickedPart;

impl State {
    /// The row a pattern or mirror repeats. A row inside a part comes with the part itself
    /// when a reference (a direction edge, an axis, a flat face) was picked on it.
    pub(super) fn repeat_selection(&self) -> Option<ItemId> {
        match self.inputs().rows() {
            [row] => Some(*row),
            [a, b] => [(*a, *b), (*b, *a)].into_iter()
                .find_map(|(row, shown)| (self.inner_row_of(row, shown) && self.repeats_where_it_stands(row)).then_some(row)),
            _ => None,
        }
    }

    /// Why a row picked with a reference on its part cannot be repeated, in words about the row.
    pub(super) fn repeat_refusal(&self, tool: PatternTool) -> Option<String> {
        let [a, b] = self.inputs().rows()[..] else { return None };
        let row = [(a, b), (b, a)].into_iter().find(|&(row, shown)| self.inner_row_of(row, shown))?.0;
        let name = &self.doc.item(row)?.name;
        Some(if self.rollback.is_some() && self.doc.repeats_in_place(row) {
            format!("{name} can be repeated where it stands only with every feature shown. Roll forward, then press {} again", tool.label())
        } else {
            format!("{name} cannot be repeated where it stands in its part. {} repeats a Hole, an Extrude Cut or Rib from a sketch on the part, or a whole part: select one of those", tool.label())
        })
    }

    /// `row` is a feature inside the part `shown`, and a reference was picked on that part.
    fn inner_row_of(&self, row: ItemId, shown: ItemId) -> bool {
        row != shown
            && super::super::combine::root_of(&self.doc, row).is_some_and(|root| root.id == shown)
            && self.inputs().parts().iter().any(|p| p.body == shown)
    }

    fn repeats_where_it_stands(&self, row: ItemId) -> bool {
        self.doc.sketch_feature_result(row).is_some() || self.rollback.is_none() && self.doc.repeats_in_place(row)
    }

    pub(super) fn attached_repeat_seed(
        &self,
        row: ItemId,
    ) -> Result<(ItemId, Option<PickedPart>), String> {
        let mesh = self.bodies.get(&row).filter(|b| b.current).map(|b| b.mesh.as_ref());
        let hits = self.inputs().parts().iter().filter(|hit| hit.body == row).map(|hit| hit.mesh_hit());
        let (seed, hit) = self.doc.attached_repeat_seed_from_picks(row, mesh, hits)?;
        Ok((seed, hit.map(|hit| PickedPart::from_mesh_hit(row, hit))))
    }

    pub(super) fn can_repeat(&self, body: ItemId) -> bool {
        self.command_body(body) || (self.rollback.is_none() && self.doc.repeats_in_place(body))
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
