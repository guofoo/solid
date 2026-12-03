//! The two stored coordinates of a Hole on a cylinder and its named support.
use super::*;
use solid_engine::{CylinderHoleGuide, CylinderHolePick, CylinderLocation, Mesh, PickName};

impl Document {
    pub fn cylinder_hole(&self, id: ItemId) -> Option<CylinderLocation> {
        match self.item(id)?.kind {
            Kind::Hole { radial, .. } => radial,
            _ => None,
        }
    }

    pub fn hole_on_cylinder(
        &mut self,
        source: ItemId,
        pick: CylinderHolePick,
        diameter: f64,
    ) -> Option<ItemId> {
        if !pick.location.is_valid() {
            return None;
        }
        self.begin_group();
        let id = self.modify(
            source,
            "Hole",
            Kind::Hole {
                source,
                spec: Default::default(),
                diameter,
                depth: None,
                at: super::UNUSED_ENTRY,
                sketch: None,
                reversed: false,
                to_next: false,
                side: Default::default(),
                radial: Some(pick.location.rounded()),
            },
        );
        if let Some(id) = id {
            self.set_pick_names(id, vec![Some(pick.face)]);
        }
        self.end_group();
        id
    }

    pub fn set_cylinder_hole(&mut self, id: ItemId, location: CylinderLocation) -> bool {
        location.is_valid()
            && self
                .cylinder_hole(id)
                .is_some_and(|old| old != location.rounded())
            && self.change(id, |item| {
                if let Kind::Hole { radial, .. } = &mut item.kind {
                    *radial = Some(location.rounded());
                }
            })
    }

    pub fn replace_cylinder_hole(&mut self, id: ItemId, pick: CylinderHolePick) -> bool {
        if !pick.location.is_valid() || self.cylinder_hole(id).is_none() {
            return false;
        }
        self.change(id, |item| {
            item.pick_names = vec![Some(pick.face)];
            item.suppressed = false;
            if let Kind::Hole { radial, .. } = &mut item.kind {
                *radial = Some(pick.location.rounded());
            }
        })
    }

    pub fn cylinder_hole_guide(&self, id: ItemId, mesh: &Mesh) -> Option<CylinderHoleGuide> {
        mesh.cylinder_hole_guide(self.cylinder_hole_name(id)?, self.cylinder_hole(id)?)
    }

    pub fn cylinder_hole_name(&self, id: ItemId) -> Option<&PickName> {
        self.item(id)?.pick_names.first()?.as_ref()
    }

    pub fn use_other_cylinder_end(&mut self, id: ItemId, guide: &CylinderHoleGuide) -> bool {
        let Some(_) = self.cylinder_hole(id) else {
            return false;
        };
        let mut location = guide.measured;
        location.from_end = (guide.span - location.from_end).max(0.);
        location.upper = !location.upper;
        self.set_cylinder_hole(id, location)
    }
}
