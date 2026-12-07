//! Stable, plane-local geometry. Loops list curves in their stored direction.
use super::solver::{Constraint, Solved};
use super::{tolerance, Arc, Outline, Segment, P2};
use crate::BuildError;
use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;

pub type PointId = u32;
pub type CurveId = u32;
pub type ConstraintId = u32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    Line {
        a: PointId,
        b: PointId,
    },
    Circle {
        center: PointId,
        radius: f64,
    },
    /// Travels from start to end about the centre, counter-clockwise unless clockwise is set.
    Arc {
        center: PointId,
        start: PointId,
        end: PointId,
        clockwise: bool,
    },
}

impl Curve {
    pub fn ends(self) -> Option<(PointId, PointId)> {
        match self {
            Self::Line { a, b } => Some((a, b)),
            Self::Arc { start, end, .. } => Some((start, end)),
            Self::Circle { .. } => None,
        }
    }
    pub fn center(self) -> Option<PointId> {
        match self {
            Self::Circle { center, .. } | Self::Arc { center, .. } => Some(center),
            Self::Line { .. } => None,
        }
    }
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct SketchGeometry {
    /// The sketch's origin, when it has one: of the fixed points the relations tie into one place,
    /// its numbers are the ones that place takes (N-119).
    pub origin: Option<PointId>,
    pub points: Vec<(PointId, P2)>,
    pub curves: Vec<(CurveId, Curve)>,
    pub constraints: Vec<(ConstraintId, Constraint)>,
}

/// Recover the centre and clockwise flag of a through-point arc.
pub fn arc_center(start: P2, through: P2, end: P2) -> Result<(P2, bool), BuildError> {
    let arc = Arc::through(start, through, end)
        .ok_or_else(|| BuildError::new("Three points in a straight line cannot form an arc."))?;
    Ok((arc.center, arc.sweep < 0.))
}

impl SketchGeometry {
    /// Endpoints used for a side length, including the original sharp corners of a fillet.
    pub fn dimension_ends(&self, line: CurveId) -> Option<[PointId; 2]> {
        let Curve::Line { a, b } = self.curve(line).ok()? else { return None };
        let mut ends = [a, b];
        for &(_, c) in &self.constraints {
            if let Constraint::FilletCorner(corner, side, contact) = c {
                if side == line { ends[usize::from(contact == b)] = corner; }
            }
        }
        Some(ends)
    }

    /// Apply a solve of this same geometry for preview or commit.
    pub fn apply_solution(&mut self, solved: &Solved) {
        let positions: HashMap<_, _> = solved.points.iter().copied().collect();
        for (id, point) in &mut self.points {
            if let Some(position) = positions.get(id) {
                *point = *position;
            }
        }
        let radii: HashMap<_, _> = solved.radii.iter().copied().collect();
        for (id, curve) in &mut self.curves {
            if let Curve::Circle { radius, .. } = curve {
                if let Some(value) = radii.get(id) {
                    *radius = *value;
                }
            }
        }
    }
    pub(crate) fn point(&self, id: PointId) -> Result<P2, BuildError> {
        self.points
            .iter()
            .find(|(k, _)| *k == id)
            .map(|(_, p)| *p)
            .ok_or_else(|| BuildError::new(format!("Missing point {id}.")))
    }
    pub(crate) fn curve(&self, id: CurveId) -> Result<Curve, BuildError> {
        self.curves
            .iter()
            .find(|(k, _)| *k == id)
            .map(|(_, c)| *c)
            .ok_or_else(|| BuildError::new(format!("Missing curve {id}.")))
    }
    fn arc(&self, center: PointId, start: PointId, end: PointId, clockwise: bool) -> Result<Arc, BuildError> {
        let center = self.point(center)?;
        let a = self.point(start)?;
        let b = self.point(end)?;
        let radius = (a[0] - center[0]).hypot(a[1] - center[1]);
        let start = (a[1] - center[1]).atan2(a[0] - center[0]);
        let end = (b[1] - center[1]).atan2(b[0] - center[0]);
        let sign = if clockwise { -1. } else { 1. };
        let sweep = sign * ((end - start) * sign).rem_euclid(TAU);
        Ok(Arc { endpoints: [a, b], center, radius, start, sweep })
    }

    /// The directed start and segment for a line or arc. Reverse traversal keeps the same
    /// arc through-point, so a chain can use loose curves drawn in either direction.
    pub fn path_segment(&self, id: CurveId, forward: bool) -> Result<(P2, Segment), BuildError> {
        let curve = self.curve(id)?;
        let (a, b) = curve.ends().ok_or_else(|| BuildError::new("A path segment must be a line or arc."))?;
        let (from, to) = if forward { (a,b) } else { (b,a) };
        let to = self.point(to)?;
        let segment = if let Curve::Arc { center, start, end, clockwise } = curve {
            let arc = self.arc(center, start, end, clockwise)?;
            Segment::Arc { through: arc.at(arc.start + arc.sweep / 2.), to }
        } else { Segment::Line { to } };
        Ok((self.point(from)?, segment))
    }

    /// Convert an explicitly ordered loop to an extrudable outline. Shared point ids close joints.
    pub fn outline(&self, ids: &[CurveId]) -> Result<Outline, BuildError> {
        let (&first, _) = ids.split_first().ok_or_else(|| BuildError::new("An outline has no curves."))?;
        if let Curve::Circle { center, radius } = self.curve(first)? {
            if ids.len() != 1 {
                return Err(BuildError::new("A circle must be the only curve in its loop."));
            }
            return Ok(Outline::Circle { center: self.point(center)?, radius });
        }
        let start = self.curve(first)?.ends().unwrap().0;
        let mut next = start;
        let mut seen = HashSet::new();
        let mut segments = Vec::new();
        for &id in ids {
            let curve = self.curve(id)?;
            let (a, b) = curve.ends().ok_or_else(|| BuildError::new("A circle must be the only curve in its loop."))?;
            if a != next || !seen.insert(id) {
                return Err(BuildError::new(format!("Curve {id} is out of order or repeated in the loop.")));
            }
            segments.push(self.path_segment(id, true)?.1);
            next = b;
        }
        if next != start {
            return Err(BuildError::new("The loop is not closed."));
        }
        // Outline::Path closes the last straight edge implicitly.
        if matches!(segments.last(), Some(Segment::Line { .. })) {
            segments.pop();
        }
        Ok(Outline::Path { start: self.point(start)?, segments })
    }

    /// Plane-local segments for drawing or picking an individual curve, including loose geometry.
    pub fn curve_segments(&self, id: CurveId) -> Result<Vec<[P2; 2]>, BuildError> {
        let (arc, first, last) = match self.curve(id)? {
            Curve::Line { a, b } => return Ok(vec![[self.point(a)?, self.point(b)?]]),
            Curve::Circle { center, radius } => {
                let arc = Arc::circle(self.point(center)?, radius);
                let first = arc.at(0.);
                (arc, first, first)
            }
            Curve::Arc { center, start, end, clockwise } => {
                (self.arc(center, start, end, clockwise)?, self.point(start)?, self.point(end)?)
            }
        };
        let steps = tolerance().segments(arc.radius, arc.sweep);
        let mut from = first;
        let mut lines = Vec::with_capacity(steps);
        for step in 1..steps {
            let to = arc.at(arc.start + arc.sweep * step as f64 / steps as f64);
            lines.push([from, to]);
            from = to;
        }
        lines.push([from, last]);
        Ok(lines)
    }
}

impl super::Profile {
    /// Test committed outline boundaries without tessellating or building a body.
    pub fn check_buildable_outlines(&self) -> Result<(), BuildError> {
        if self.outlines.is_empty() {
            return Err(BuildError::new("The sketch has no closed outline."));
        }
        for outline in &self.outlines {
            if outline.retraces(&|| false)? {
                return Err(BuildError::new("Two sides of the outline overlap."));
            }
        }
        if crate::exact::enabled() && self.edge_hole().is_some() { return Ok(()); }
        self.check_outline_overlap(&|| false)
    }
}
