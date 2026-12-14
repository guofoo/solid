//! Face-relative dimensions are derived from the connected input face, before drilling.
use super::*;
use solid_viewport::math::M34;

pub(crate) struct HoleFace(pub(crate) solid_engine::HolePlacement);

#[cfg(test)]
thread_local! { pub(super) static FACE_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

impl HoleFace {
    pub(crate) fn from_input(mesh: &Arc<Mesh>, m: M34, at: FacePick, name: Option<&solid_engine::PickName>) -> Option<Self> {
        #[cfg(test)]
        FACE_BUILDS.with(|n| n.set(n.get() + 1));
        solid_engine::HolePlacement::new(mesh,m,at,name).map(Self)
    }

    pub(crate) fn coordinates(&self, at: FacePick) -> P2 {
        self.0.coordinates(at)
    }

    pub(crate) fn place(&self, doc: &mut Document, id: ItemId, edit: Option<(usize, &str)>) -> String {
        let Some(solid_model::Kind::Hole { at, .. }) = doc.item(id).map(|i| &i.kind) else {
            return "Select a hole".into();
        };
        let Some((axis,text)) = edit else {
            let (pick,name) = match self.0.centred() { Ok(p) => p, Err(e) => return e.message };
            doc.begin_group();
            doc.set_hole_pick(id,pick);
            doc.set_pick_names(id,vec![Some(name)]);
            doc.end_group();
            return "Hole centred on its face".into();
        };
        let (offset,message) = {
            let text = text.trim();
            let value = match read_value(text, Quantity::Length) {
                Ok(value) => value,
                Err(error) => return error.message(text),
            };
            let mut offset = self.coordinates(*at);
            offset[axis] = value;
            (offset, format!("{} {} mm", ["X", "Y"][axis], crate::fields::field_number(value)))
        };
        self.commit_offset(doc, id, offset, message).unwrap_or_else(|reason| reason)
    }

    pub(crate) fn commit_offset(&self, doc: &mut Document, id: ItemId, offset: P2, message: String) -> Result<String,String> {
        let (pick,name) = match self.0.at_offset(offset) {
            Ok(placement) => placement,
            Err(error) => return Err(error.message),
        };
        doc.begin_group();
        doc.set_hole_pick(id, pick);
        doc.set_pick_names(id,vec![name]);
        doc.end_group();
        Ok(message)
    }
}

impl State {
    pub(crate) fn remember_hole_entries(&mut self, mesh: &Mesh) {
        for (id, stored, placed) in mesh.resolved_hole_entries() {
            if matches!(self.doc.item(id).map(|item| &item.kind), Some(solid_model::Kind::Hole { at, .. }) if *at == stored) {
                self.hole_entries.insert(id, (stored, placed));
            }
        }
    }

    pub(crate) fn last_hole_entry(&self, id: ItemId, stored: FacePick) -> FacePick {
        self.hole_entries.get(&id).filter(|(at, _)| *at == stored).map_or(stored, |(_, placed)| *placed)
    }

    /// An ordinary anchor can still move with its owner. When two edges drive the
    /// centre, its most recent built entry supersedes the anchor from the original edit.
    pub(crate) fn hole_repair_place(&self, id: ItemId, stored: FacePick) -> (FacePick, Option<solid_engine::PickName>) {
        let owner = self.doc.item(id).filter(|_| self.doc.hole_edge_distances(id).is_none())
            .and_then(|item| item.pick_names.first()).cloned().flatten();
        (self.last_hole_entry(id, stored), owner)
    }

    // Older measurement jobs can return an exact body without provenance. The Hole
    // command already verified this same input; a changed recipe cannot reuse it.
    pub(crate) fn named_hole_input(&self, source: ItemId, mesh: &Arc<Mesh>, hole: &Mesh) -> Arc<Mesh> {
        if mesh.needs_named_topology_for(source) {
            if let Some(input) = hole.captured_hole_input(|| self.doc.tagged_solid_of(source)) {
                return input.clone();
            }
        }
        mesh.clone()
    }

    #[cfg(test)]
    pub(crate) fn hole_face(&self, id: ItemId) -> Option<HoleFace> {
        let solid_model::Kind::Hole { at, source, .. } = self.doc.item(id)?.kind else { return None };
        let item = self.doc.item(source)?;
        HoleFace::from_input(self.hole_inputs.get(&source)?, placement_matrix(item.position, item.rotation), at, self.doc.item(id)?.pick_names.first().and_then(Option::as_ref))
    }
}
