//! Interpret display topology in the document's history.
use super::*;
use solid_engine::{Mesh, MeshHit, MeshPart, PartDetails};

pub struct PickedSurface<'a> {
    pub details: PartDetails<'a>,
    pub origin: String,
    doc: &'a Document,
    body: ItemId,
    mesh: &'a Mesh,
    hit: MeshHit,
}

impl PickedSurface<'_> {
    pub fn cylinder_hole(&self) -> Result<Option<solid_engine::CylinderHolePick>, solid_engine::BuildError> {
        self.mesh.cylinder_hole_pick(self.hit)
    }

    pub fn delete_row(&self, current: bool) -> Option<ItemId> {
        self.doc.surface_delete_row(self.body, self.mesh, self.hit, current)
    }
}

impl Document {
    pub fn picked_surface<'a>(&'a self, item: &Item, mesh: &'a Mesh, hit: MeshHit)
        -> Result<PickedSurface<'a>, &'static str>
    {
        let details = mesh.picked_part(hit)?;
        let origin = self.surface_origin(item, &details);
        Ok(PickedSurface { details, origin, doc: self, body: item.id, mesh, hit })
    }

    /// A generated face can select its attached feature and leave subsequent picks as references.
    pub fn attached_repeat_seed_from_picks(
        &self,
        row: ItemId,
        mesh: Option<&Mesh>,
        hits: impl IntoIterator<Item = MeshHit>,
    ) -> Result<(ItemId, Option<MeshHit>), &'static str> {
        if let Some(owner) = self.attached_extrusion_result(row) { return Ok((owner, None)); }
        let mut faces = hits.into_iter().filter_map(|hit| match hit.part {
            MeshPart::Face(face) => Some((hit, face)),
            MeshPart::Edge(_) => None,
        }).peekable();
        if faces.peek().is_none() { return Ok((row, None)); }
        let Some(mesh) = mesh.filter(|mesh| mesh.exact) else {
            let mut inputs = vec![row];
            while let Some(id) = inputs.pop() {
                if self.is_attached_repeat(id) { return Err("Wait for exact faces, or select the feature’s row"); }
                inputs.extend(self.inputs_of(id).into_iter().map(|item| item.id));
            }
            return Ok((row, None));
        };
        Ok(faces.find_map(|(hit, face)| {
            let maker = mesh.face_owner(face as usize)?;
            Some((self.sketch_feature_result(maker)?, Some(hit)))
        }).unwrap_or((row, None)))
    }

    pub fn feature_faces<'a>(&self, body: ItemId, row: ItemId, mesh: &'a Mesh)
        -> impl Iterator<Item = u32> + 'a
    {
        let owners = self.surface_rows(body);
        mesh.faces_made_by(move |maker| maker == row || owners.get(&maker) == Some(&row))
    }

    // Pick names give the document item that made each incident surface. A
    // Boolean tool contributes its plain surfaces through its owning Boolean row.
    fn surface_rows(&self, body: ItemId) -> HashMap<ItemId,ItemId> {
        let mut owners = HashMap::new();
        let Some(root) = self.item(body) else { return owners };
        let mut pending = vec![(root,None)];
        while let Some((item, tool_owner)) = pending.pop() {
            let operation = item.kind.is_modifier() || matches!(item.kind, Kind::Combine { .. });
            owners.insert(item.id,if operation {item.id} else {tool_owner.unwrap_or(item.id)});
            let boolean = matches!(item.kind, Kind::Combine { .. });
            for (index,child) in self.inputs_of(item.id).into_iter().enumerate() {
                let owner = if boolean && index>0 { Some(item.id) } else { tool_owner };
                pending.push((child,owner));
            }
        }
        owners
    }

    pub fn plain_delete_body(&self, id: ItemId) -> bool {
        self.item(id).is_some_and(|item| self.parent_of(id).is_none()
            && !item.kind.is_modifier() && !matches!(item.kind, Kind::Combine { .. }))
    }

    fn surface_delete_row(&self, body: ItemId, mesh: &Mesh, hit: MeshHit, current: bool) -> Option<ItemId> {
        if self.plain_delete_body(body) { return Some(body); }
        if !current || !mesh.exact { return None; }
        let name = mesh.pick_name(hit)?;
        let rows = self.surface_rows(body);
        let mut owners = name.faces.iter().map(|face| rows.get(&face.item).copied());
        let first = owners.next()??;
        let Some(second) = owners.next() else { return Some(first) };
        let second = second?;
        // A rim between the original plate and a later Hole is made by the
        // Hole. Unrelated incident owners give no single feature to delete.
        for (mut child, candidate) in [(first, second), (second, first)] {
            loop {
                if child == candidate { return Some(candidate); }
                let Some(parent) = self.parent_of(child) else { break };
                child = parent;
            }
        }
        None
    }

    fn surface_origin(&self, item: &Item, details: &PartDetails<'_>) -> String {
        if let Some(origin) = details.origin_words(|id| self.item(id).map(|item| item.name.as_str()), |id| self.item(id).is_some_and(|item| matches!(item.kind, Kind::Mirror { .. }))) {
            return origin;
        }
        // Without lineage a composite's name identifies where the pick is,
        // not which operation created that surface.
        let preposition = if matches!(item.kind, Kind::Shape(_) | Kind::Extrude { .. } | Kind::Revolve { .. }) { "of" } else { "on" };
        format!("{preposition} {}", item.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ShapeKind;

    #[test]
    fn a_hole_in_a_union_tool_is_removable_without_removing_the_boss() {
        let mut doc = Document::default();
        let plate = doc.add(ShapeKind::Box);
        let boss = doc.add(ShapeKind::Cylinder);
        let hole = doc.hole(boss, 2., Some(2.), solid_engine::FacePick {
            point: [0.,10.,0.], normal: [0.,1.,0.] }).unwrap();
        let union = doc.combine(CombineMode::Union, &[plate,hole]).unwrap();
        assert_eq!(doc.surface_rows(union).get(&hole).copied(), Some(hole));
        assert_eq!(doc.surface_rows(union).get(&boss).copied(), Some(union));
        assert_eq!(doc.surface_rows(union).get(&plate).copied(), Some(plate));
    }
}
