//! Adapter for Makepad's solver. Platform indices never leave this module.
use super::{ConstraintId, Curve, CurveId, PointId, SketchGeometry, P2};
use makepad_csg_cad::constrain as cad;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Constraint {
    /// Holds the point at the supplied geometry's position.
    Fix(PointId),
    Coincident(PointId, PointId),
    /// Point on an extended line or on a circle.
    PointOn(PointId, CurveId),
    Horizontal(CurveId),
    Vertical(CurveId),
    Parallel(CurveId, CurveId),
    Perpendicular(CurveId, CurveId),
    /// A line and a round, or two rounds. Shared line/arc ends specify the contact point.
    Tangent(CurveId, CurveId),
    Equal(CurveId, CurveId),
    Length(CurveId, f64),
    Distance(PointId, PointId, f64),
    DistanceToLine(PointId, CurveId, f64),
    Radius(CurveId, f64),
    /// Counter-clockwise angle from the first directed line to the second, in degrees.
    Angle(CurveId, CurveId, f64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchState {
    Under,
    Full,
    /// Display state for a refused candidate. solve_sketch returns SolveError for that case.
    Conflict,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Solved {
    pub points: Vec<(PointId, P2)>,
    /// Circles and arcs, in input curve order.
    pub radii: Vec<(CurveId, f64)>,
    pub state: SketchState,
    pub freedom: usize,
    /// In input order. At least one coordinate can move.
    pub free_points: Vec<PointId>,
    /// Relations already implied by earlier constraints.
    pub redundant: Vec<ConstraintId>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SolveError {
    pub message: String,
    /// User constraint ids with unsatisfied rows, or the id of an invalid constraint.
    pub failing: Vec<ConstraintId>,
}
impl From<String> for SolveError {
    fn from(message: String) -> Self {
        Self { message, failing: vec![] }
    }
}
impl std::fmt::Display for SolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for SolveError {}

#[derive(Clone, Copy)]
enum Handle {
    Line(cad::LineId),
    Round(cad::CircleId, Option<(cad::PointId, cad::PointId)>),
}

#[derive(Default)]
struct Adapter {
    system: cad::System,
    points: HashMap<PointId, cad::PointId>,
    curves: HashMap<CurveId, Handle>,
}
impl Adapter {
    fn point(&self, id: PointId) -> Result<cad::PointId, String> {
        self.points.get(&id).copied().ok_or_else(|| format!("Missing point {id}."))
    }
    fn curve(&self, id: CurveId) -> Result<Handle, String> {
        self.curves.get(&id).copied().ok_or_else(|| format!("Missing curve {id}."))
    }
    fn line(&self, id: CurveId) -> Result<cad::LineId, String> {
        match self.curve(id)? {
            Handle::Line(l) => Ok(l),
            _ => Err(format!("Curve {id} must be a line.")),
        }
    }
    fn round(&self, id: CurveId) -> Result<cad::CircleId, String> {
        match self.curve(id)? {
            Handle::Round(r, _) => Ok(r),
            _ => Err(format!("Curve {id} must be round (circle or arc).")),
        }
    }
    fn add_curve(&mut self, id: CurveId, curve: Curve) -> Result<(), String> {
        check_endpoints(id, curve, |id| {
            let at = self.system.at(self.point(id)?);
            Ok((at, at))
        })?;
        let handle = match curve {
            Curve::Line { a, b } => {
                let (a, b) = (self.point(a)?, self.point(b)?);
                Handle::Line(self.system.line(a, b))
            }
            Curve::Circle { center, radius } => {
                positive(radius, "Radius")?;
                if !(2. * radius).is_finite() {
                    return Err("The circle diameter is too large to measure.".into());
                }
                let p = self.point(center)?;
                Handle::Round(self.system.circle(p, radius), None)
            }
            Curve::Arc { center, start, end, .. } => {
                let (c, a, b) = (self.point(center)?, self.point(start)?, self.point(end)?);
                let arc = self.system.arc(c, a, b);
                Handle::Round(self.system.arcs[arc.0].circle, Some((a, b)))
            }
        };
        if self.curves.insert(id, handle).is_some() {
            return Err(format!("Duplicate curve {id}."));
        }
        Ok(())
    }
    fn constraint(&self, c: Constraint) -> Result<cad::Constraint, String> {
        use cad::Constraint as K;
        use Constraint::*;
        Ok(match c {
            Fix(p) => {
                let p = self.point(p)?;
                K::Fix(p, self.system.at(p))
            }
            Coincident(a, b) => K::Coincident(self.point(a)?, self.point(b)?),
            PointOn(p, c) => match self.curve(c)? {
                Handle::Line(l) => K::PointOnLine(self.point(p)?, l),
                Handle::Round(r, None) => K::PointOnCircle(self.point(p)?, r),
                Handle::Round(_, Some(_)) => return Err("Point on needs a line or circle.".into()),
            },
            Horizontal(l) => K::Horizontal(self.line(l)?),
            Vertical(l) => K::Vertical(self.line(l)?),
            Parallel(a, b) => K::Parallel(self.line(a)?, self.line(b)?),
            Perpendicular(a, b) => K::Perpendicular(self.line(a)?, self.line(b)?),
            Tangent(a, b) => match (self.curve(a)?, self.curve(b)?) {
                (Handle::Round(a, _), Handle::Round(b, _)) => K::TangentCircles(a, b),
                (Handle::Round(r, ends), Handle::Line(l)) | (Handle::Line(l), Handle::Round(r, ends)) => {
                    let line = self.system.lines[l.0];
                    let joint = ends.and_then(|(a, b)| [a, b].into_iter().find(|p| *p == line.a || *p == line.b));
                    match joint {
                        Some(p) => K::TangentAt(l, r, p),
                        None => K::Tangent(l, r),
                    }
                }
                _ => return Err("Tangency needs at least one round curve (circle or arc).".into()),
            },
            Equal(a, b) => match (self.curve(a)?, self.curve(b)?) {
                (Handle::Line(a), Handle::Line(b)) => K::EqualLength(a, b),
                (Handle::Round(a, _), Handle::Round(b, _)) => K::EqualRadius(a, b),
                _ => return Err("Equal needs the same kind of measurement: two lengths or two radii.".into()),
            },
            Length(l, v) => K::Length(self.line(l)?, positive(v, "Length")?),
            Distance(a, b, 0.) => K::Coincident(self.point(a)?, self.point(b)?),
            Distance(a, b, v) => K::Distance(self.point(a)?, self.point(b)?, distance(v)?),
            DistanceToLine(p, l, v) => K::PointLineDistance(self.point(p)?, self.line(l)?, distance(v)?),
            Radius(c, v) => K::Radius(self.round(c)?, positive(v, "Radius")?),
            Angle(a, b, v) => {
                if !v.is_finite() {
                    return Err("Angle must be finite.".into());
                }
                K::Angle(self.line(a)?, self.line(b)?, v.to_radians())
            }
        })
    }
}

// A drag or dimension can collapse a previously valid curve. Apply the same
// endpoint rule to the candidate and the pose that would be saved.
fn check_endpoints(
    id: CurveId,
    curve: Curve,
    point: impl Fn(PointId) -> Result<(P2, P2), String>,
) -> Result<(), String> {
    // When a solve collapses two ends, independent floating-point updates can leave a
    // last-bit gap. Scale the roundoff allowance by the motion, so a tiny existing edge
    // keeps its identity when it has not moved.
    let same = |(a0, a): (P2, P2), (b0, b): (P2, P2)| {
        let distance = |p: P2, q: P2| (p[0] - q[0]).hypot(p[1] - q[1]);
        distance(a, b) <= 8. * f64::EPSILON * distance(a0, a).max(distance(b0, b))
    };
    match curve {
        Curve::Line { a, b } if same(point(a)?, point(b)?) => Err(format!("Line {id} needs two different endpoints.")),
        Curve::Arc { center, start, end, .. } => {
            let (c, a, b) = (point(center)?, point(start)?, point(end)?);
            if same(c, a) || same(c, b) || same(a, b) {
                Err(format!("Arc {id} needs distinct centre and endpoints."))
            } else {
                Ok(())
            }
        }
        _ => Ok(()),
    }
}

fn positive(v: f64, label: &str) -> Result<f64, String> {
    if v.is_finite() && v > 0. {
        Ok(v)
    } else {
        Err(format!("{label} must be finite and positive."))
    }
}
fn distance(v: f64) -> Result<f64, String> {
    if v.is_finite() && v >= 0. {
        Ok(v)
    } else {
        Err("Distance must be finite and cannot be negative.".into())
    }
}

/// Solve a fresh system from the supplied positions. Linear units are mm; directed angles are degrees.
pub fn solve_sketch(sketch: &SketchGeometry, drag: Option<(PointId, P2)>) -> Result<Solved, SolveError> {
    solve(sketch, drag, true)
}

impl SketchGeometry {
    /// Commit a solved pose atomically. Skip the extra diagnostic solves used to identify
    /// fully redundant two-coordinate relations in a sketch-state report.
    pub fn solve_in_place(&mut self, drag: Option<(PointId, P2)>) -> Result<(), SolveError> {
        let solved = solve(self, drag, false)?;
        self.apply_solution(&solved);
        Ok(())
    }
}

fn solve(
    sketch: &SketchGeometry,
    drag: Option<(PointId, P2)>,
    diagnose_redundancy: bool,
) -> Result<Solved, SolveError> {
    let (mut adapter, implicit) = build_system(sketch)?;
    let drag = drag
        .map(|(id, to)| {
            if !to.into_iter().all(f64::is_finite) {
                return Err("Drag target must be finite.".to_owned());
            }
            Ok((adapter.point(id)?, to))
        })
        .transpose()?;
    let options = cad::Options::default();
    let mut report = adapter.system.solve(&options);
    if report.converged {
        if let Some((p, to)) = drag.filter(|(p, _)| !adapter.system.point_determined(&report, *p)) {
            let mut session = adapter.system.start_drag(p, &options);
            let moved = session.to(&mut adapter.system, to);
            report = session.report(&adapter.system);
            if moved.converged && moved.outcome == cad::DragOutcome::NotReached {
                return Err("The drag could not reach a constrained position.".to_owned().into());
            }
        }
    }
    let user_ids = |indices: &[usize]| {
        indices.iter().filter_map(|i| i.checked_sub(implicit).map(|i| sketch.constraints[i].0)).collect()
    };
    if !report.converged {
        let failing: Vec<_> = user_ids(&report.failing);
        let message = if failing.is_empty() {
            "The sketch could not satisfy the arc geometry.".into()
        } else {
            format!("The sketch could not satisfy constraints {failing:?}.")
        };
        return Err(SolveError { message, failing });
    }
    if !report.residual.is_finite() || !adapter.system.x.iter().all(|v| v.is_finite()) {
        return Err("The solve produced invalid coordinates.".to_owned().into());
    }
    let redundant = if diagnose_redundancy {
        redundant_ids(&adapter.system, &report, sketch, implicit, &options)
    } else {
        Vec::new()
    };
    let fixed: HashSet<_> = sketch
        .constraints
        .iter()
        .filter_map(|(_, c)| match c {
            Constraint::Fix(p) => Some(*p),
            _ => None,
        })
        .collect();
    let mut points = Vec::new();
    let mut free_points = Vec::new();
    for &(id, seed) in &sketch.points {
        let p = adapter.points[&id];
        // Keep the anchor exactly, so roundoff cannot accumulate over subsequent edits.
        points.push((id, if fixed.contains(&id) { seed } else { adapter.system.at(p) }));
        if !adapter.system.point_determined(&report, p) {
            free_points.push(id);
        }
    }
    let mut radii = Vec::new();
    for &(id, curve) in &sketch.curves {
        check_endpoints(id, curve, |p| {
            let i = adapter.points[&p].0;
            Ok((sketch.points[i].1, points[i].1))
        })?;
        if let Handle::Round(r, _) = adapter.curves[&id] {
            let radius = match curve {
                Curve::Arc { center, start, .. } => {
                    // The document reconstructs this radius from its two stored points.
                    let c = points[adapter.points[&center].0].1;
                    let p = points[adapter.points[&start].0].1;
                    (p[0] - c[0]).hypot(p[1] - c[1])
                }
                _ => adapter.system.radius(r),
            };
            radii.push((id, positive(radius, "Solved radius")?));
        }
    }
    Ok(Solved {
        points,
        radii,
        free_points,
        freedom: report.dof,
        redundant,
        state: if report.dof == 0 { SketchState::Full } else { SketchState::Under },
    })
}

fn redundant_ids(
    system: &cad::System,
    report: &cad::Report,
    sketch: &SketchGeometry,
    implicit: usize,
    options: &cad::Options,
) -> Vec<ConstraintId> {
    // Fix and coincidence each have two scalar rows. The platform flags the whole
    // relation if either row is redundant. Only list it when both are implied.
    let mut redundant = Vec::new();
    for &index in &report.redundant {
        let Some(user_index) = index.checked_sub(implicit) else { continue };
        if matches!(system.constraints[index], cad::Constraint::Fix(..) | cad::Constraint::Coincident(..)) {
            let mut prefix = system.clone();
            prefix.constraints.truncate(index + 1);
            let with = prefix.solve(options).dof;
            prefix.constraints.pop();
            if prefix.solve(options).dof != with {
                continue;
            }
        }
        redundant.push(sketch.constraints[user_index].0);
    }
    redundant
}

fn build_system(sketch: &SketchGeometry) -> Result<(Adapter, usize), SolveError> {
    let mut adapter = Adapter::default();
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for &(id, p) in &sketch.points {
        if !p.into_iter().all(f64::is_finite) {
            return Err(format!("Point {id} must have finite coordinates.").into());
        }
        for axis in 0..2 {
            min[axis] = min[axis].min(p[axis]);
            max[axis] = max[axis].max(p[axis]);
        }
        if adapter.points.insert(id, adapter.system.point(p)).is_some() {
            return Err(format!("Duplicate point {id}.").into());
        }
    }
    // The platform uses squared distances. An infinite scale can make even an
    // infinite residual pass its relative tolerance check.
    if !sketch.points.is_empty() && !((max[0] - min[0]).powi(2) + (max[1] - min[1]).powi(2)).is_finite() {
        return Err("The sketch is too large to measure its point distances.".to_owned().into());
    }
    for &(id, curve) in &sketch.curves {
        adapter.add_curve(id, curve).map_err(|e| format!("Curve {id}: {e}"))?;
    }
    // Each arc contributes two intrinsic endpoint-on-circle rows before the user's constraints.
    let implicit = adapter.system.constraints.len();
    let mut ids = HashSet::new();
    for &(id, c) in &sketch.constraints {
        if !ids.insert(id) {
            return Err(format!("Duplicate constraint {id}.").into());
        }
        let relation = adapter.constraint(c).map_err(|message| SolveError { message, failing: vec![id] })?;
        adapter.system.constrain(relation);
    }
    Ok((adapter, implicit))
}
