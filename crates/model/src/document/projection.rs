//! References from a sketch with its own plane to one or more parts.
use super::{attachment::{inverse, Sources, IDENTITY}, Document, Item, ItemId, Solid};
use solid_engine::{compose_placements, OnPlane, ProjectionFrame, ProjectionStock, SketchFrame, SketchPlaneUse};
use std::collections::{BTreeSet, HashSet};

impl Document {
    pub fn has_projected_part_references(&self, id: ItemId) -> bool {
        self.item(id).and_then(Item::sketch)
            .is_some_and(|s| s.projected_sources.values().any(Option::is_some))
    }

    /// The stock currently visible below this sketch, including during Roll Back.
    pub fn projection_bodies(&self, sketch: ItemId, rolled: &HashSet<ItemId>) -> Vec<ItemId> {
        let Some(s) = self.item(sketch).and_then(Item::sketch) else { return Vec::new() };
        if s.attachment.is_some() || s.fixed_face.is_some() { return Vec::new(); }
        self.roots().into_iter().filter(|root| root.visible).filter_map(|mut body| {
            while rolled.contains(&body.id) || self.check_reference(sketch, body.id, "").is_err() {
                body = self.item(body.stock_input()?)?;
            }
            body.is_body().then_some(body.id)
        }).collect()
    }

    pub fn sketch_projection_query(
        &self, sketch: ItemId, bodies: &[ItemId], rolled: &HashSet<ItemId>, omitted: &HashSet<ItemId>,
    ) -> Option<Solid> {
        self.on_sketch_projection(sketch, bodies, rolled, SketchPlaneUse::Draw, &mut Sources::with_omissions(omitted))
    }

    /// Walk up from a followed edge's stored author through subsequent features
    /// that take it as their stock, stopping before anything rolled back or
    /// depending on this sketch (Law V (a), N-459).
    pub(super) fn projection_stock(
        &self,
        sketch: ItemId,
        owner: ItemId,
        rolled: &HashSet<ItemId>,
    ) -> Option<&Item> {
        let mut body = self.item(owner).filter(|body| body.is_body() && !rolled.contains(&owner))?;
        // Follow the stock through subsequent operations, up to the feature
        // that uses this sketch. This also detects an edge removed by a later cut.
        while let Some(parent) = self
            .parent_of(body.id)
            .and_then(|id| self.item(id))
            .filter(|parent| {
                parent.stock_input() == Some(body.id)
                    && !rolled.contains(&parent.id)
                    && self.check_reference(sketch, parent.id, "").is_ok()
            })
        {
            body = parent;
        }
        Some(body)
    }

    pub(super) fn on_sketch_projection(
        &self, id: ItemId, bodies: &[ItemId], rolled: &HashSet<ItemId>, usage: SketchPlaneUse, sources: &mut Sources,
    ) -> Option<Solid> {
        let item = self.item(id)?;
        let sketch = item.sketch()?;
        let owner = self.parent_of(id);
        let parent_pose = owner.map(|id| inverse(self.world_pose(id))).unwrap_or(IDENTITY);
        let (frame, local) = match item.plane_link {
            Some(link) => {
                if let Some(frame) = self.base_plane_frame(link.plane) {
                    (ProjectionFrame::Fixed(frame), parent_pose)
                } else {
                    let plane = self.on_reference_plane(link.plane, owner, SketchPlaneUse::Draw, sources)?;
                    let Solid::OnFace(face) = plane else { return Some(plane); };
                    let same_part = self.plane_stock(link.plane).zip(owner).is_some_and(|(a, b)|
                        self.root_and_pose(a).0 == self.root_and_pose(b).0);
                    (ProjectionFrame::Reference(face), if same_part { parent_pose } else { IDENTITY })
                }
            }
            None => (ProjectionFrame::Fixed(SketchFrame {
                plane: sketch.plane, position: item.position, rotation: item.rotation,
            }), parent_pose),
        };

        let authors: BTreeSet<_> = sketch.projected_sources.values().copied().flatten()
            .chain(bodies.iter().copied()).collect();
        let stocks = authors.into_iter().filter_map(|owner| {
            let body = self.projection_stock(id, owner, rolled)?;
            let source = self.attachment_source(body.id, sources)?;
            Some(ProjectionStock {
                owner, source, placement: compose_placements(local, self.world_pose(body.id)),
            })
        }).collect();
        let is_rib = matches!(&usage, SketchPlaneUse::Section { feature, .. } if matches!(feature.as_ref(), Solid::Rib { .. }));
        Some(Solid::OnPlane(Box::new(OnPlane {
            revision: self.revision(),
            frame,
            stocks,
            usage,
            sketch: item.name.clone(),
            id: item.id,
            references: self.part_recipe(item, is_rib),
        })))
    }
}
