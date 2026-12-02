//! A Rib owns its stock and one open sketch. The worker resolves the sketch's support.
use super::*;
use solid_engine::{Segment, SweepPath};

impl Document {
    pub(super) fn rib_path(&self, sketch: ItemId) -> Result<SweepPath, String> {
        let item = self.item(sketch).ok_or("Choose a sketch for the Rib line.")?;
        let sk = item.sketch().ok_or("Choose a sketch for the Rib line.")?;
        if !sk.outlines.is_empty() {
            return Err("Rib needs one open line or one connected chain of lines.".into());
        }
        let path = sk.rib_lines(solid_engine::SketchFrame {
            plane: sk.plane,
            position: item.position,
            rotation: item.rotation,
        })?;
        if path.closed || !path.segments.iter().all(|s| matches!(s, Segment::Line { .. })) {
            return Err("Rib needs one open line or one connected chain of straight lines.".into());
        }
        Ok(path)
    }

    pub(super) fn rib_inputs(
        &self,
        source: ItemId,
        sketch: ItemId,
        thickness: f64,
    ) -> Result<(&Item, SweepPath), String> {
        self.check_feature_inputs(&[source, sketch])?;
        let stock = self
            .item(source)
            .filter(|i| i.is_body())
            .ok_or("Choose the body for the Rib.")?;
        if self.parent_of(source).is_some() || self.parent_of(sketch).is_some() {
            return Err("Choose a root body and an unused line sketch for the Rib.".into());
        }
        if !thickness.is_finite() || thickness <= 0. {
            return Err("Rib thickness must be positive.".into());
        }
        let path = self.rib_path(sketch)?;
        Ok((stock, path))
    }

    pub fn rib_candidate(
        &self,
        source: ItemId,
        sketch: ItemId,
        thickness: f64,
        flipped: bool,
    ) -> Result<Solid, String> {
        let (stock, path) = self.rib_inputs(source, sketch, thickness)?;
        let solid = stock.place(
            self.tagged_solid_of(source)
                .ok_or("The Rib stock cannot be built.")?,
        );
        Ok(self.section_candidate(
            &[sketch],
            Solid::Rib {
                solid: Box::new(solid),
                path: Box::new(path),
                thickness,
                flipped,
                include_stock: true,
            },
        ))
    }

    pub fn set_rib(&mut self, id: ItemId, thickness: f64, flipped: bool) -> bool {
        if !thickness.is_finite() || thickness <= 0. {
            return false;
        }
        self.change(id, |i| {
            if let Kind::Rib {
                thickness: t,
                flipped: f,
                ..
            } = &mut i.kind
            {
                (*t, *f) = (thickness, flipped);
            }
        })
    }
}
