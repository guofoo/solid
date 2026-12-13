use super::*;
use std::collections::HashSet;

/// At allocates a vertex; Existing shares a point in this sketch by identity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SketchPoint {
    At(P2),
    Existing(PointId),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LooseCurve {
    Line { a: SketchPoint, b: SketchPoint },
    Circle { center: SketchPoint, radius: f64 },
    Arc { center: SketchPoint, start: SketchPoint, end: SketchPoint, clockwise: bool },
}

/// Zero-based segment indices in drawing order, including an implicit closing line.
/// Corner i starts segment i. A loose line/arc has corners 0 and 1 (start and end).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawRelation {
    Fix(usize),
    Horizontal(usize),
    Vertical(usize),
    Tangent(usize, usize),
    /// An arc drawn tangent to its predecessor, at their shared corner. Unlike a
    /// suggested Tangent this is part of the gesture and must survive inference.
    TangentArc(usize),
    Coincident(usize, PointId),
    Origin(usize),
    PointOn(usize, CurveId),
    /// On the sketch's own Horizontal or Vertical axis, made for the relation if need be.
    OnAxis(usize, SketchDatum),
    /// Reuse this existing point as an outline corner, by identity.
    Shared(usize, PointId),
    Length(usize, f64),
    Diameter(usize, f64),
    /// Counterclockwise from the sketch's positive horizontal axis, in degrees.
    Heading(usize, f64),
    /// The interior angle between two consecutive straight segments.
    CornerAngle(usize, usize),
}

impl DrawRelation {
    pub fn is_dimension(self) -> bool {
        matches!(self, Self::Length(..) | Self::Diameter(..) | Self::Heading(..) | Self::CornerAngle(..))
    }
    /// A point placed on a curve or a sketch axis, tied to it (N-093).
    pub fn is_on_curve(self) -> bool {
        matches!(self, Self::PointOn(..) | Self::OnAxis(..))
    }
}

impl Sketch {
    pub(super) fn point(&self, id: PointId) -> Result<P2, String> {
        self.points.iter().find(|(k, _)| *k == id).map(|(_, p)| *p).ok_or_else(|| format!("Missing point {id}."))
    }
    pub(super) fn add_constraint(&mut self, c: Constraint, ids: &mut SketchIds) -> Result<ConstraintId, String> {
        let id = take_id(&mut ids[2])?;
        self.constraints.push((id, c));
        Ok(id)
    }
    pub(super) fn add_curve(&mut self, c: Curve, ids: &mut SketchIds) -> Result<CurveId, String> {
        let id = take_id(&mut ids[1])?;
        self.curves.push((id, c));
        Ok(id)
    }
    pub(super) fn draw_relations(
        &mut self,
        edges: &[CurveId],
        corners: &[PointId],
        relations: &[DrawRelation],
        first_new_point: u64,
        ids: &mut SketchIds,
    ) -> Result<(), String> {
        let edge = |i: usize| edges.get(i).copied().ok_or_else(|| format!("No new segment at index {i}."));
        let mut driving = Vec::new();
        // The relations a tool infers by itself, in the order they are kept: a point tied to
        // the curve it was placed on first, then a direction or a tangency; a point tied to a
        // sketch axis last (where a direction already holds it, as on a line drawn from the
        // origin along an axis, the tie adds nothing and is not made).
        let mut inferred: Vec<(u8, ConstraintId)> = Vec::new();
        let mut axis_ties = Vec::new();
        for &rel in relations.iter().filter(|r| !r.is_dimension()).chain(relations.iter().filter(|r| r.is_dimension())) {
            let c = match rel {
                DrawRelation::Shared(i, point) => {
                    if u64::from(point) >= first_new_point || corners.get(i) != Some(&point) || self.is_datum_point(point) {
                        return Err("Shared needs an existing outline corner or loose endpoint.".into());
                    }
                    continue;
                }
                DrawRelation::Fix(i) => {
                    let &p = corners.get(i).ok_or_else(|| format!("No new corner at index {i}."))?;
                    if self.constraints.iter().any(|(_, c)| *c == Constraint::Fix(p)) { continue; }
                    Constraint::Fix(p)
                }
                DrawRelation::PointOn(i, curve) => {
                    let &p = corners.get(i).ok_or_else(|| format!("No new corner at index {i}."))?;
                    if self.curve(curve).is_none() { return Err("The referenced curve is missing.".into()); }
                    if self.on_curve_already(p, curve) { continue; }
                    Constraint::PointOn(p,curve)
                }
                DrawRelation::OnAxis(i, datum) => {
                    let &p = corners.get(i).ok_or_else(|| format!("No new corner at index {i}."))?;
                    if datum == SketchDatum::Origin { return Err("The origin is a point, not an axis.".into()); }
                    axis_ties.push((p, datum));
                    continue;
                }
                DrawRelation::Origin(i) => {
                    let &point = corners.get(i).ok_or_else(|| format!("No new corner at index {i}."))?;
                    let origin = self.ensure_datum(SketchDatum::Origin, ids)?;
                    if point == origin || self.constraints.iter().any(|(_, c)| {
                        *c == Constraint::Coincident(point, origin) || *c == Constraint::Coincident(origin, point)
                    }) { continue; }
                    Constraint::Coincident(point, origin)
                }
                DrawRelation::Length(i, length) => Constraint::Length(edge(i)?, length),
                DrawRelation::Diameter(i, diameter) => Constraint::Diameter(edge(i)?, diameter),
                DrawRelation::Heading(i, angle) => {
                    let line = edge(i)?;
                    let axis = self.ensure_datum(SketchDatum::HorizontalAxis, ids)?;
                    Constraint::Angle(axis, line, angle)
                }
                DrawRelation::CornerAngle(i, j) => {
                    let (a, b) = (edge(i)?, edge(j)?);
                    let angle = self.geometry().line_angle(a, b).map_err(|e| e.message)?;
                    let angle = (angle / solid_engine::SMALLEST_ANGLE).round() * solid_engine::SMALLEST_ANGLE;
                    Constraint::Angle(a, b, angle)
                }
                DrawRelation::Horizontal(i) => Constraint::Horizontal(edge(i)?),
                DrawRelation::Vertical(i) => Constraint::Vertical(edge(i)?),
                DrawRelation::TangentArc(j) => {
                    let a = edge(j.checked_sub(1).ok_or("A tangent arc needs a preceding side.")?)?;
                    let b = edge(j)?;
                    let &joint = corners.get(j).ok_or("Missing arc joint.")?;
                    if !matches!(self.curve(b), Some(Curve::Arc { start, .. }) if start == joint)
                        || !self.curve(a).and_then(|c| c.ends()).is_some_and(|(_, end)| end == joint)
                    {
                        return Err("A tangent arc must start at the end of the preceding side.".into());
                    }
                    // Two circles tangent by their centre distance have a singular
                    // equation at a shared end. Constrain the two radii there instead.
                    if matches!(self.curve(a), Some(Curve::Arc { .. })) {
                        Constraint::TangentAt(a, b, joint)
                    } else {
                        Constraint::Tangent(a, b)
                    }
                }
                DrawRelation::Tangent(i, j) => {
                    let (a, b) = (edge(i)?, edge(j)?);
                    if i == j || (i.abs_diff(j) != 1 && i.abs_diff(j) != edges.len() - 1) {
                        return Err("Tangency needs two neighbouring outline segments.".into());
                    }
                    Constraint::Tangent(a, b)
                }
                DrawRelation::Coincident(i, existing) => {
                    if u64::from(existing) >= first_new_point {
                        return Err(format!("Missing existing point {existing}."));
                    }
                    self.point(existing)?;
                    let &p = corners.get(i).ok_or_else(|| format!("No new corner at index {i}."))?;
                    if p == existing {
                        continue;
                    }
                    Constraint::Coincident(p, existing)
                }
            };
            let id = self.add_constraint(c, ids)?;
            if rel.is_dimension() {
                driving.push(id);
            } else if matches!(rel, DrawRelation::Horizontal(_) | DrawRelation::Vertical(_) | DrawRelation::Tangent(..)) {
                inferred.push((1, id));
            } else if matches!(rel, DrawRelation::PointOn(..)) {
                inferred.push((0, id));
            }
        }
        if inferred.iter().any(|(rank, _)| *rank == 0) {
            self.leave_out_what_adds_nothing(inferred)?;
        }
        for (p, datum) in axis_ties {
            self.tie_to_axis(p, datum, ids)?;
        }
        if let Some(&first) = driving.first() {
            let mut trial = self.geometry();
            self.hold_part(&mut trial);
            let implied = trial.redundant_new_dimensions(first);
            self.constraints.retain(|(id, _)| !implied.contains(id) || !driving.contains(id));
        }
        Ok(())
    }
}

impl Sketch {
    /// A new point already on this curve by identity: an end of a line or an arc, or its centre.
    fn on_curve_already(&self, p: PointId, curve: CurveId) -> bool {
        self.curve(curve).is_some_and(|c| c.ends().is_some_and(|(a, b)| a == p || b == p))
            || self.constraints.iter().any(|(_, c)| *c == Constraint::PointOn(p, curve))
    }

    /// Tie a new point to a sketch axis where that adds something (N-093). Tried on a copy
    /// first, so an axis made only for a tie that adds nothing takes no ids and no name.
    fn tie_to_axis(&mut self, p: PointId, datum: SketchDatum, ids: &mut SketchIds) -> Result<(), String> {
        let mut trial = self.clone();
        let mut trial_ids = *ids;
        let axis = trial.ensure_datum(datum, &mut trial_ids)?;
        if trial.on_curve_already(p, axis) { return Ok(()); }
        let id = trial.add_constraint(Constraint::PointOn(p, axis), &mut trial_ids)?;
        let mut g = trial.geometry();
        trial.hold_part(&mut g);
        match g.check_added_constraints(&[id]) {
            Ok(()) => {
                *self = trial;
                *ids = trial_ids;
                Ok(())
            }
            // "Adds nothing" and "could not be made" are two answers (N-095).
            Err(e) if adds_nothing(&e) => Ok(()),
            Err(e) => Err(e.message),
        }
    }

    /// Leave out an inferred relation that the sketch already holds (N-093): a point tied to a
    /// curve is kept before a direction it makes redundant. A tie to a sketch axis is decided
    /// after both, by `tie_to_axis`. Each is checked at the pose as
    /// drawn, against everything else but the inferred relations not yet kept.
    fn leave_out_what_adds_nothing(&mut self, mut inferred: Vec<(u8, ConstraintId)>) -> Result<(), String> {
        inferred.sort_by_key(|(rank, _)| *rank);
        let mut undecided: HashSet<ConstraintId> = inferred.iter().map(|(_, id)| *id).collect();
        let mut dropped = HashSet::new();
        for &(_, id) in &inferred {
            undecided.remove(&id);
            let mut trial = self.geometry();
            trial.constraints.retain(|(k, _)| !undecided.contains(k) && !dropped.contains(k));
            self.hold_part(&mut trial);
            match trial.check_added_constraints(&[id]) {
                Ok(()) => {}
                Err(e) if adds_nothing(&e) => { dropped.insert(id); }
                // A relation the tool promised and could not make is said, never dropped in silence.
                Err(e) => return Err(e.message),
            }
        }
        self.constraints.retain(|(id, _)| !dropped.contains(id));
        Ok(())
    }
}

/// The solver's answer that a relation is already held, as against one it cannot make.
fn adds_nothing(e: &solid_engine::SolveError) -> bool {
    e.message.contains("redundant")
}

impl Document {
    /// Add a closed tool outline and its inferred relations in one transaction.
    pub fn sketch_add_with(
        &mut self,
        sketch: ItemId,
        outline: Outline,
        relations: &[DrawRelation],
    ) -> Result<OutlineId, String> {
        outline.check_input_coordinates(None)?;
        let id = self.new_outline(sketch, |s, id, ids| s.append_outline(id, &outline, relations, ids, false))?;
        if matches!(outline, Outline::Circle { .. }) { self.name_last_edit("Circle"); }
        Ok(id)
    }
    pub fn sketch_add_curve(&mut self, sketch: ItemId, curve: LooseCurve) -> Result<CurveId, String> {
        self.sketch_add_curve_with(sketch, curve, &[])
    }
    /// Add construction geometry with any inferred relations in the same solve and undo step.
    pub fn sketch_add_curve_with(
        &mut self,
        sketch: ItemId,
        curve: LooseCurve,
        relations: &[DrawRelation],
    ) -> Result<CurveId, String> {
        self.edit_sketch(sketch, Some(SketchEdit::NewGeometry), |s, ids| {
            let first = ids[0];
            let mut point = |p| match p {
                SketchPoint::Existing(id) if s.is_datum_point(id) =>
                    Err("Sketch datums cannot be curve endpoints.".into()),
                SketchPoint::At(pos) => {
                    solid_engine::check_coordinate(pos)?;
                    s.add_point(pos, ids)
                }
                SketchPoint::Existing(id) if u64::from(id) < first => s.point(id).map(|_| id),
                SketchPoint::Existing(id) => Err(format!("Missing existing point {id}.")),
            };
            let c = match curve {
                LooseCurve::Line { a, b } => Curve::Line { a: point(a)?, b: point(b)? },
                LooseCurve::Circle { center, radius } => Curve::Circle { center: point(center)?, radius },
                LooseCurve::Arc { center, start, end, clockwise } => {
                    Curve::Arc { center: point(center)?, start: point(start)?, end: point(end)?, clockwise }
                }
            };
            let id = s.add_curve(c, ids)?;
            s.construction.insert(id);
            let corners = match c.ends() {
                Some((a, b)) => vec![a, b],
                None => vec![c.center().unwrap()],
            };
            s.draw_relations(&[id], &corners, relations, first, ids)?;
            Ok(id)
        })
        .map(|(id, _)| id)
    }
    /// Remove a loose curve, its orphaned points and the relations that reference them.
    pub fn sketch_remove_curve(&mut self, sketch: ItemId, curve: CurveId) -> Result<(), String> {
        self.sketch_remove_entities(sketch, &[], &[curve], &[])
    }

    /// Remove the whole selection on one candidate, including checks by dependent features.
    pub fn sketch_remove_entities(&mut self, sketch: ItemId, outlines: &[OutlineId],
        curves: &[CurveId], labels: &[ConstraintId]) -> Result<(), String> {
        if let Some(item) = self.parent_of(sketch).and_then(|id| self.item(id)) {
            if matches!(item.kind, Kind::Revolve { axis: Some(id), .. } if curves.contains(&id)) {
                return Err(format!(
                    "This line is used as the axis of {}. Choose another axis before removing it.",
                    item.name
                ));
            }
        }
        self.edit_sketch(sketch, None, |s, _| {
            for &curve in curves {
                if s.datum_axis(curve).is_some() { return Err("Sketch axes cannot be removed.".into()); }
                if s.curve(curve).is_none() { return Err(format!("Missing curve {curve}.")); }
            }
            for &id in labels {
                let index = s.constraints.iter().position(|(key, _)| *key == id).ok_or("Missing constraint.")?;
                if s.datum_fix(s.constraints[index].1) { return Err("Sketch datums are fixed.".into()); }
                s.constraints.remove(index);
            }
            for &outline in outlines { s.remove_outline(outline)?; }
            s.remove_curves(&curves.iter().copied().collect::<HashSet<_>>());
            Ok(())
        })
        .map(|_| ())
    }
    /// Width is the full diameter. The loop order is line, cap at b, line, cap at a.
    pub fn sketch_slot(&mut self, sketch: ItemId, a: P2, b: P2, width: f64) -> Result<OutlineId, String> {
        self.sketch_slot_with(sketch, a, b, width, true, &[])
    }

    /// Add a slot and its drawing relations in one solve. Segment indices follow the loop.
    /// Coincident indices 0 and 1 refer to the clicked centres at a and b.
    /// The tangent joins and parallel sides of a kept slot keep its cap radii equal.
    pub fn sketch_slot_with(&mut self, sketch: ItemId, a: P2, b: P2, width: f64, keep_shape: bool, relations: &[DrawRelation]) -> Result<OutlineId, String> {
        solid_engine::check_coordinate(a)?;
        solid_engine::check_coordinate(b)?;
        self.new_outline(sketch, |s, id, ids| s.append_slot(id, a, b, width, keep_shape, relations, ids))
    }
}
