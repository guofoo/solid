use super::{transform_bounds, Document, Item, ItemId, Kind, Solid};
use solid_engine::{plane_axes, Outline, Plane, Profile};

/// Identifies an outline within its sketch. Address outlines by (ItemId, OutlineId).
pub type OutlineId = u64;

#[derive(Clone, Debug, PartialEq)]
pub struct Sketch {
    pub plane: Plane,
    pub outlines: Vec<(OutlineId, Outline)>,
}

impl Sketch {
    pub(super) fn profile(&self) -> Profile {
        Profile { outlines: self.outlines.iter().map(|(_, o)| o.clone()).collect() }
    }
}

pub(crate) fn valid_height(height: f64) -> bool {
    height.is_finite() && height != 0.
}
pub(crate) fn valid_angle(angle: f64) -> bool {
    angle > 0. && angle <= 360.
}

impl Document {
    /// A new, empty root sketch in the origin-based plane.
    pub fn add_sketch(&mut self, plane: Plane) -> ItemId {
        self.insert_feature("Sketch", Kind::Sketch(Sketch { plane, outlines: Vec::new() }))
    }

    /// Insert and place a sketch in one undo step. Invalid coordinates leave the document alone.
    pub fn add_sketch_placed(&mut self, plane: Plane, position: [f64; 3], rotation: [f64; 3]) -> Option<ItemId> {
        position.iter().chain(&rotation).all(|x| x.is_finite()).then(|| {
            self.insert_feature_placed(
                "Sketch",
                Kind::Sketch(Sketch { plane, outlines: Vec::new() }),
                position,
                rotation,
            )
        })
    }

    fn insert_feature(&mut self, label: &str, kind: Kind) -> ItemId {
        self.insert_feature_placed(label, kind, [0.; 3], [0.; 3])
    }

    fn insert_feature_placed(
        &mut self,
        label: &str,
        kind: Kind,
        position: [f64; 3],
        rotation: [f64; 3],
    ) -> ItemId {
        self.insert(Item {
            id: self.next_id,
            name: format!("{label} {}", self.next_number(label)),
            kind,
            position,
            rotation,
            color: self.next_color(),
            visible: true,
            suppressed: false,
        })
    }

    fn sketch(&self, id: ItemId) -> Option<&Sketch> {
        self.item(id)?.sketch()
    }

    /// The current outlines, in drawing order and in sketch coordinates.
    pub fn profile_of(&self, sketch: ItemId) -> Option<Profile> {
        Some(self.sketch(sketch)?.profile())
    }

    // Refuse an edit that would move a revolved contour across its axis.
    fn accepts_outline(&self, sketch: ItemId, outline: &Outline) -> bool {
        let parent = self.parent_of(sketch).and_then(|id| self.item(id));
        let revolved = parent.is_some_and(|item| matches!(item.kind, Kind::Revolve { .. }));
        outline.validate().is_ok() && (!revolved || outline.bounds()[0][0] >= 0.)
    }

    /// Append one completed outline, returning the id for subsequent edits.
    pub fn sketch_add(&mut self, sketch: ItemId, outline: Outline) -> Option<OutlineId> {
        self.sketch(sketch)?;
        if !self.accepts_outline(sketch, &outline) {
            return None;
        }
        let id = self.next_outline_id;
        self.next_outline_id = id.checked_add(1)?;
        self.change(sketch, |item| {
            if let Kind::Sketch(s) = &mut item.kind {
                s.outlines.push((id, outline));
            }
        });
        Some(id)
    }

    /// Replace an outline in place. Returns true when the document changed.
    pub fn sketch_set(&mut self, sketch: ItemId, id: OutlineId, outline: Outline) -> bool {
        if !self.accepts_outline(sketch, &outline) {
            return false;
        }
        self.change(sketch, |item| {
            if let Kind::Sketch(s) = &mut item.kind {
                if let Some((_, old)) = s.outlines.iter_mut().find(|(key, _)| *key == id) {
                    *old = outline;
                }
            }
        })
    }

    /// Remove one outline, retaining its sketch even when it becomes empty.
    pub fn sketch_remove(&mut self, sketch: ItemId, id: OutlineId) -> bool {
        self.change(sketch, |item| {
            if let Kind::Sketch(s) = &mut item.kind {
                s.outlines.retain(|(key, _)| *key != id);
            }
        })
    }

    fn root_profile(&self, id: ItemId) -> Option<&Sketch> {
        let s = self.sketch(id)?;
        (!s.outlines.is_empty() && self.parent_of(id).is_none()).then_some(s)
    }

    /// Make a one-sided extrusion from a nonempty root sketch.
    pub fn extrude(&mut self, sketch: ItemId, height: f64) -> Option<ItemId> {
        self.root_profile(sketch)?;
        if !valid_height(height) {
            return None;
        }
        Some(self.insert_feature("Extrude", Kind::Extrude { sketch, height, both: false }))
    }

    /// Turn a nonempty root sketch about its v axis.
    pub fn revolve(&mut self, sketch: ItemId, angle: f64) -> Option<ItemId> {
        let s = self.root_profile(sketch)?;
        if !valid_angle(angle) || s.outlines.iter().any(|(_, o)| o.bounds()[0][0] < 0.) {
            return None;
        }
        Some(self.insert_feature("Revolve", Kind::Revolve { sketch, angle }))
    }

    /// Set the total signed height and whether the extrusion straddles the plane.
    pub fn set_extrude(&mut self, id: ItemId, height: f64, both: bool) -> bool {
        valid_height(height)
            && self.change(id, |item| {
                if let Kind::Extrude { height: h, both: b, .. } = &mut item.kind {
                    *h = height;
                    *b = both;
                }
            })
    }

    /// Set the turn in degrees, greater than zero and at most 360.
    pub fn set_revolve(&mut self, id: ItemId, angle: f64) -> bool {
        valid_angle(angle)
            && self.change(id, |item| {
                if let Kind::Revolve { angle: a, .. } = &mut item.kind {
                    *a = angle;
                }
            })
    }

    pub(super) fn sketch_solid(&self, id: ItemId, feature: impl FnOnce(Profile, Plane) -> Solid) -> Option<Solid> {
        let item = self.item(id)?;
        let sketch = item.sketch()?;
        Some(item.place(feature(sketch.profile(), sketch.plane)))
    }

    /// Conservative bounds for adding a primitive, without building a solid on the UI thread.
    /// A partial revolve fits inside the full turn about v.
    pub(super) fn feature_bounds(&self, id: ItemId, extrusion: Option<(f64, bool)>) -> [[f64; 3]; 2] {
        let item = self.item(id).expect("a feature owns its sketch");
        let sketch = item.sketch().expect("a feature input is a sketch");
        let (u, v, n) = plane_axes(sketch.plane);
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for (_, outline) in &sketch.outlines {
            let [[u0, v0], [u1, v1]] = outline.bounds();
            let (us, ns) = match extrusion {
                Some((h, true)) => ([u0, u1], [-h / 2., h / 2.]),
                Some((h, false)) => ([u0, u1], [0., h]),
                None => ([-u1, u1], [-u1, u1]),
            };
            // Each world axis is exactly one signed sketch axis, so opposite corners suffice.
            for (x, y, z) in [(us[0], v0, ns[0]), (us[1], v1, ns[1])] {
                for axis in 0..3 {
                    let p = x * u[axis] + y * v[axis] + z * n[axis];
                    min[axis] = min[axis].min(p);
                    max[axis] = max[axis].max(p);
                }
            }
        }
        if sketch.outlines.is_empty() {
            return [item.position; 2];
        }
        transform_bounds(item, [min, max])
    }
}
