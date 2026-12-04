//! What a Revolve turns about (N-088). A sketch with one centreline turns about it; with
//! none or several, the person says which, as Mirror asks for its plane (N-076). The
//! stored form is unchanged: no axis is the sketch's vertical axis, and a line is a loose
//! line of the sketch, which may be the sketch's own Horizontal axis.
use super::*;

/// The axis a Revolve turns about, as a person names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevolveAxis {
    /// The sketch's vertical axis.
    Vertical,
    /// The sketch's horizontal axis.
    Horizontal,
    /// A straight loose line drawn in the sketch.
    Line(CurveId),
}

impl RevolveAxis {
    pub const VERTICAL: &'static str = "Vertical axis";
    pub const HORIZONTAL: &'static str = "Horizontal axis";
}

impl Sketch {
    /// The loose straight lines a person drew, without the sketch's own two axes and without
    /// a projection of the part's edges or faces: a reference to the part is not a centreline,
    /// is not counted as one and is never taken as an axis without the question (N-093).
    fn centrelines(&self) -> Vec<CurveId> {
        self.curves.iter().filter(|(id, curve)| {
            matches!(curve, Curve::Line { .. }) && self.datum_axis(*id).is_none()
                && !self.is_part_curve(*id)
                && !self.outlines.iter().any(|(_, edges)| edges.contains(id))
        }).map(|(id, _)| *id).collect()
    }

    pub(in crate::document) fn axis_line(&self, axis: RevolveAxis) -> Result<[P2; 2], String> {
        match axis {
            RevolveAxis::Vertical => Ok([[0., 0.], [0., 1.]]),
            RevolveAxis::Horizontal => Ok(SketchDatum::HorizontalAxis.line().unwrap()),
            RevolveAxis::Line(id) => self.axis_points(id),
        }
    }

    pub(in crate::document) fn named_axis(&self, axis: Option<CurveId>) -> RevolveAxis {
        match axis.map(|id| (id, self.datum_axis(id))) {
            None | Some((_, Some(SketchDatum::VerticalAxis))) => RevolveAxis::Vertical,
            Some((_, Some(_))) => RevolveAxis::Horizontal,
            Some((id, None)) => RevolveAxis::Line(id),
        }
    }
}

impl Document {
    pub fn sketch_axis_warning(&self, sketch: ItemId) -> Option<String> {
        let parent = self.item(self.parent_of(sketch)?)?;
        let Kind::Revolve { axis, .. } = parent.kind else { return None };
        let s = self.sketch(sketch)?;
        if s.cached_inspection().flatten().is_some_and(|pose| pose.freedom == 0) { return None; }
        let axis_name = self.revolve_axis_name(sketch, s.named_axis(axis));
        let axis_line = s.axis_line(s.named_axis(axis)).ok()?;
        let mut g = s.geometry();
        s.hold_part(&mut g);
        let edge = g.untied_axis_edge(s.outlines.iter().flat_map(|(_, edges)| edges.iter().copied()), axis_line, axis).ok()??;
        Some(format!("{} lies on the axis {} and is not tied to it", self.sketch_curve_name(sketch, edge)?, axis_name))
    }

    pub(in crate::document) fn revolve_touching(&self, feature: ItemId) -> Option<bool> {
        let feature = self.item(feature).filter(|item| !item.suppressed)?;
        let Kind::Revolve { sketch, axis, .. } = feature.kind else { return None };
        let sketch = self.sketch(sketch)?;
        if !sketch.part_curves.is_empty() { return None; }
        Self::profile_touches_axis(sketch, axis)
    }

    pub(in crate::document) fn profile_touches_axis(s: &Sketch, axis: Option<CurveId>) -> Option<bool> {
        s.profile().touches_revolve_axis(s.plane, s.axis_line(s.named_axis(axis)).ok()?)
    }

    /// Authored centrelines and the axis of an existing Revolve take radial dimensions.
    pub fn is_axis_dimension_guide(&self, sketch: ItemId, axis: RevolveAxis) -> bool {
        let Some(s) = self.sketch(sketch) else { return false };
        if self.parent_of(sketch).and_then(|id| self.revolve_axis(id)) == Some(axis) {
            return true;
        }
        matches!(axis, RevolveAxis::Line(curve) if s.is_construction(curve)
            && !s.guides.contains(&curve) && !s.is_part_curve(curve)
            && matches!(s.curve(curve), Some(Curve::Line { .. })))
    }

    /// The Radius or Diameter setting is offered only for dimensions to these axes.
    pub fn sketch_axis_measure(&self, sketch: ItemId, id: ConstraintId) -> Option<bool> {
        let s = self.sketch(sketch)?;
        let (_, constraint) = *s.constraints.iter().find(|r| r.0 == id)?;
        match constraint {
            Constraint::DiameterToLine(..) => Some(true),
            Constraint::DistanceToLine(_, line, _) if s.datum_axis(line).is_some()
                || self.is_axis_dimension_guide(sketch, s.named_axis(Some(line))) => Some(false),
            _ => None,
        }
    }

    /// The straight lines drawn in a sketch that Revolve can turn about, oldest first.
    pub fn revolve_centrelines(&self, sketch: ItemId) -> Vec<CurveId> {
        self.sketch(sketch).map(Sketch::centrelines).unwrap_or_default()
    }

    /// The axis's two points in the sketch's coordinates, directed.
    pub fn revolve_axis_line(&self, sketch: ItemId, axis: RevolveAxis) -> Result<[P2; 2], String> {
        self.sketch(sketch).ok_or("Select a sketch.")?.axis_line(axis)
    }

    /// Why the sketch's profile cannot turn about this axis, if it cannot.
    pub fn check_revolve_axis(&self, sketch: ItemId, axis: RevolveAxis) -> Result<(), String> {
        let s = self.sketch(sketch).ok_or("Select a sketch.")?;
        let line = s.axis_line(axis)?;
        s.profile().revolve_frame(s.plane, line).map(|_| ()).map_err(|e| e.message)
    }

    /// What a person calls the axis: "Vertical axis", "Horizontal axis" or "Line 5".
    pub fn revolve_axis_name(&self, sketch: ItemId, axis: RevolveAxis) -> String {
        match axis {
            RevolveAxis::Vertical => RevolveAxis::VERTICAL.into(),
            RevolveAxis::Horizontal => RevolveAxis::HORIZONTAL.into(),
            RevolveAxis::Line(id) => self.sketch_curve_name(sketch, id).unwrap_or_else(|| format!("Line {id}")),
        }
    }

    /// The named axis for a stored one of this sketch.
    pub fn revolve_axis_named(&self, sketch: ItemId, axis: Option<CurveId>) -> RevolveAxis {
        self.sketch(sketch).map_or(RevolveAxis::Vertical, |s| s.named_axis(axis))
    }

    /// The axis a Revolve turns about; `None` for anything else.
    pub fn revolve_axis(&self, feature: ItemId) -> Option<RevolveAxis> {
        let Kind::Revolve { sketch, axis, .. } = self.item(feature)?.kind else { return None };
        Some(self.sketch(sketch)?.named_axis(axis))
    }

    /// The stored axis for a named one. The sketch's Horizontal axis is a line of the sketch;
    /// it is added in the same undo step when the sketch has none yet.
    fn stored_axis(&mut self, sketch: ItemId, axis: RevolveAxis) -> Result<Option<CurveId>, String> {
        let s = self.sketch(sketch).ok_or("Select a sketch.")?;
        match axis {
            RevolveAxis::Vertical => Ok(None),
            RevolveAxis::Line(id) => Ok(Some(id)),
            RevolveAxis::Horizontal => match s.datum_ids()[1] {
                Some(id) => Ok(Some(id)),
                None => self.sketch_datum(sketch, SketchDatum::HorizontalAxis).map(Some),
            },
        }
    }

    /// Turn a root sketch about the named axis. One undo step.
    pub fn revolve_on(&mut self, sketch: ItemId, axis: RevolveAxis, angle: f64) -> Result<ItemId, String> {
        // Everything is checked before anything changes, so a refusal leaves the sketch as it was.
        self.check_feature_inputs(&[sketch])?;
        self.root_profile(sketch).ok_or("Revolve needs an unused sketch with a closed outline.")?;
        if !valid_angle(angle) {
            return Err("The revolve angle must be greater than zero and at most 360 degrees.".into());
        }
        self.check_revolve_axis(sketch, axis)?;
        self.begin_group();
        let made = self.stored_axis(sketch, axis).and_then(|stored| self.insert_revolve(sketch, stored, angle));
        self.end_group();
        made
    }

    /// Turn a Revolve about another named axis. One undo step.
    pub fn set_revolve_axis_to(&mut self, feature: ItemId, axis: RevolveAxis) -> Result<(), String> {
        let Some(Kind::Revolve { sketch, .. }) = self.item(feature).map(|i| i.kind.clone()) else {
            return Err("Pick a revolve feature to change its axis.".into());
        };
        if self.revolve_axis(feature) == Some(axis) { return Ok(()); }
        self.check_revolve_axis(sketch, axis)?;
        self.begin_group();
        let changed = self.stored_axis(sketch, axis).and_then(|stored| self.set_revolve_axis(feature, stored));
        self.end_group();
        changed
    }
}
