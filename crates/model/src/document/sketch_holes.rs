//! A Hole at the points of a sketch (N-080). The Hole owns its sketch as its second input,
//! as a Rib does, and stores no coordinates: the worker places a hole at every free-standing
//! point of the sketch where the sketch lies when the part is built.
use super::attachment::{inverse, Sources};
use super::sketch::Sketch;
use super::*;
use solid_engine::{compose_placements, HolePoint, PointId, SketchFrame, SketchHoles, SketchPlaneUse, P2};

impl Document {
    /// The free-standing points of a sketch, which are the positions a Hole takes from it.
    pub fn sketch_hole_points(&self, sketch: ItemId) -> Vec<(PointId, P2)> {
        self.item(sketch).and_then(Item::sketch).map(Sketch::free_points).unwrap_or_default()
    }

    /// What a person calls a free-standing point: the name Edit Sketch gives it ("Selected
    /// Point 4", "Point 4 at (-6, 0)"), by its id, which stays the point's when another is
    /// deleted or added; the one numbering of a sketch's points in the window (N-367).
    pub fn sketch_point_label(&self, sketch: ItemId, point: PointId) -> Option<String> {
        self.sketch_hole_points(sketch).iter().any(|p| p.0 == point).then(|| self.item(sketch)?.sketch().map(|s| s.point_name(point))).flatten()
    }

    /// The sketch a Hole takes its positions from, if it is placed that way.
    pub fn hole_sketch(&self, hole: ItemId) -> Option<ItemId> {
        match self.item(hole)?.kind {
            Kind::Hole { sketch, .. } => sketch,
            _ => None,
        }
    }

    /// The panel's line for a Hole at the points of a sketch: "At the 4 points of Sketch 2".
    pub fn hole_positions_text(&self, hole: ItemId) -> Option<String> {
        let sketch = self.item(self.hole_sketch(hole)?)?;
        Some(match self.sketch_hole_points(sketch.id).len() {
            0 => format!("{} has no points", sketch.name),
            1 => format!("At the point of {}", sketch.name),
            n => format!("At the {n} points of {}", sketch.name),
        })
    }

    /// Whether a Hole at the points of a sketch drills from the other side of the part;
    /// `None` for a Hole on a face, which always drills into its face.
    pub fn hole_reversed(&self, hole: ItemId) -> Option<bool> {
        match self.item(hole)?.kind {
            Kind::Hole { sketch: Some(_), reversed, .. } => Some(reversed),
            _ => None,
        }
    }

    /// Drill a Hole at the points of a sketch from the other side (N-083). One undo step;
    /// false when there is nothing to change.
    pub fn set_hole_reversed(&mut self, hole: ItemId, value: bool) -> bool {
        if self.hole_reversed(hole).is_none_or(|r| r == value) {
            return false;
        }
        self.change(hole, |item| if let Kind::Hole { reversed, .. } = &mut item.kind { *reversed = value; });
        true
    }

    /// Why a Hole cannot take its positions from this sketch, if it cannot.
    pub fn check_hole_sketch(&self, body: ItemId, sketch: ItemId) -> Result<(), String> {
        let item = self.item(sketch).filter(|i| i.sketch().is_some()).ok_or("Select a sketch with points.")?;
        if self.parent_of(sketch).is_some() {
            return Err(format!("{} is already used by a feature.", item.name));
        }
        if !self.item(body).is_some_and(Item::is_body) || (self.insertion_body != Some(body) && self.parent_of(body).is_some()) {
            return Err("Select the part to drill.".into());
        }
        if self.sketch_hole_points(sketch).is_empty() {
            return Err(format!("{} has no points.", item.name));
        }
        if let Some(a) = self.sketch_attachment(sketch) {
            if !self.item(a.target).is_some_and(Item::is_body) {
                return Err(format!("{} has lost its face.", item.name));
            }
        }
        self.check_reference(sketch, body, "The sketch lies on a face of a feature that depends on it.")?;
        self.check_feature_inputs(&[body, sketch])
    }

    /// One Hole at every free-standing point of `sketch`, drilled into `body` square to the
    /// sketch. The sketch goes under the Hole. One undo step.
    pub fn hole_at_sketch_points(&mut self, body: ItemId, sketch: ItemId, spec: crate::HoleSpec,
        diameter: f64, depth: Option<f64>) -> Result<ItemId, String> {
        self.hole_at_sketch_points_from(body, sketch, spec, diameter, depth, None)
    }

    /// As [`Document::hole_at_sketch_points`], drilling from the side of the part the plane
    /// is on (N-088). `known` is the side the plane is on now, if the caller could tell:
    /// true for the side the sketch faces. It is kept for when the part later grows
    /// through the plane.
    pub fn hole_at_sketch_points_from(&mut self, body: ItemId, sketch: ItemId, spec: crate::HoleSpec,
        diameter: f64, depth: Option<f64>, known: Option<bool>) -> Result<ItemId, String> {
        self.check_hole_sketch(body, sketch)?;
        let side = solid_engine::DrillSide::PlaneSide(known);
        let kind = Kind::Hole { source: body, spec, diameter, depth, at: UNUSED_ENTRY, sketch: Some(sketch), reversed: false, to_next: false, side, radial: None };
        if !kind.valid_modifier() || spec.tapped && (spec.size.is_none() || spec.shape != crate::HoleShape::Straight) {
            return Err("The hole's sizes are not valid.".into());
        }
        let world = self.world_pose(sketch);
        self.begin_group();
        let id = self.modify(body, "Hole", kind);
        if let Some(id) = id {
            // The sketch keeps its place in the world; its pose is now read in the Hole's frame.
            let local = compose_placements(inverse(self.world_pose(id)), world);
            let at = self.index.locations[&sketch];
            (self.items[at].position, self.items[at].rotation) = local;
        }
        self.end_group();
        id.ok_or_else(|| "The Hole could not be added.".into())
    }

    /// Give a Hole of one position its positions from a sketch instead: the Hole Wizard's
    /// Positions. Its spec and depth stay. One undo step.
    pub fn hole_to_sketch_points(&mut self, hole: ItemId, sketch: ItemId) -> Result<(), String> {
        let item = self.item(hole).ok_or("Select a Hole.")?;
        let Kind::Hole { source, sketch: None, radial: None, .. } = item.kind else {
            return Err("Select a Hole placed on a face.".into());
        };
        let name = item.name.clone();
        let sketch_name = self.item(sketch).map(|i| i.name.clone()).unwrap_or_default();
        if self.item(sketch).and_then(Item::sketch).is_none() || self.parent_of(sketch).is_some() {
            return Err(format!("{sketch_name} is already used by a feature."));
        }
        if self.sketch_hole_points(sketch).is_empty() {
            return Err(format!("{sketch_name} has no points."));
        }
        self.check_reference(sketch, source, "The sketch lies on a face of a feature that depends on it.")?;
        self.check_reference(sketch, hole, "The sketch lies on a face of this Hole.")?;
        let world = self.world_pose(sketch);
        self.begin_group();
        self.change(hole, |item| {
            if let Kind::Hole { sketch: s, at, side, .. } = &mut item.kind {
                *s = Some(sketch);
                *at = UNUSED_ENTRY;
                *side = solid_engine::DrillSide::PlaneSide(None);
            }
            item.pick_names.clear();
        });
        self.reindex();
        let local = compose_placements(inverse(self.world_pose(hole)), world);
        self.change(sketch, |item| (item.position, item.rotation) = local);
        self.end_group();
        self.name_last_edit(&format!("positions of {name} from {sketch_name}"));
        Ok(())
    }

    pub(super) fn sketch_holes(&self, hole: &Item, sketch: ItemId, stock: Solid, sources: &mut Sources) -> Solid {
        let Kind::Hole { spec, diameter, depth, reversed, side, .. } = hole.kind else { unreachable!("a sketch hole") };
        let Some(item) = self.item(sketch) else {
            return Solid::Invalid(format!("{}: its sketch is gone.", hole.name));
        };
        // Each point by the name Edit Sketch gives it (`sketch_point_label`, N-367).
        let points = item.sketch().map(|s| s.free_points().into_iter()
            .map(|(id, at)| HolePoint { id, label: s.point_name(id), at }).collect()).unwrap_or_default();
        let holes = SketchHoles {
            stock: Box::new(stock), shape: spec.shape, diameter, depth,
            feature: hole.name.clone(), sketch: item.name.clone(), points, frame: None, reversed, side,
        };
        let feature = Solid::SketchHoles(Box::new(holes));
        if let Some(frame) = self.base_plane_sketch_frame(sketch).filter(|_| !self.has_projected_part_references(sketch)) {
            // A plane made from a base plane is read in the world; the stock is in the Hole's frame.
            return frame.in_frame(inverse(self.world_pose(hole.id)))
                .place_feature(SketchPlaneUse::Place(Box::new(feature)))
                .unwrap_or_else(|e| Solid::Invalid(e.message));
        }
        if self.sketch_has_support(sketch) {
            return self.on_sketch_support(sketch, SketchPlaneUse::Place(Box::new(feature)), sources)
                .unwrap_or_else(|| Solid::Invalid(format!("{}: {} has lost its support.", hole.name, item.name)));
        }
        let Solid::SketchHoles(mut holes) = feature else { unreachable!() };
        let s = item.sketch().expect("a sketch");
        holes.frame = Some(SketchFrame { plane: s.plane, position: item.position, rotation: item.rotation });
        Solid::SketchHoles(holes)
    }
}

/// The `at` of a Hole placed by a sketch. It is never read; the file does not store it.
pub(crate) const UNUSED_ENTRY: FacePick = FacePick { point: [0.; 3], normal: [0., 1., 0.] };
