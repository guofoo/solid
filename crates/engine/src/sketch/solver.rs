//! Adapter for Makepad's solver. Platform indices never leave this module.
mod accuracy;
mod cartesian;
mod round_sizes;
mod comparison;
mod offset;
mod arc_contact;
mod settle;
use super::angle::{directed, wrapped};
use super::{ConstraintId, Curve, CurveId, PointId, SketchGeometry, P2};
use makepad_csg_cad::constrain as cad;
use crate::solver_work::Counted;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Constraint {
    /// Holds the point at the supplied geometry's position.
    Fix(PointId),
    Coincident(PointId, PointId),
    /// Point on an extended line or on a circle.
    PointOn(PointId, CurveId),
    /// The original corner, its trimmed line, and the contact that replaced that endpoint.
    FilletCorner(PointId, CurveId, PointId),
    Horizontal(CurveId),
    Vertical(CurveId),
    HorizontalPoints(PointId, PointId),
    VerticalPoints(PointId, PointId),
    Parallel(CurveId, CurveId),
    Perpendicular(CurveId, CurveId),
    /// A line and a round, or two rounds. Shared line/arc ends specify the contact point.
    Tangent(CurveId, CurveId),
    /// Tangent where both curves pass through the point (written by Trim at a touch, from
    /// file version 45). Solved as the line square to the radius there, or the two centres
    /// in line with the point; the point lies on each curve by an end or by its own Point on.
    TangentAt(CurveId, CurveId, PointId),
    Equal(CurveId, CurveId),
    Length(CurveId, f64),
    Distance(PointId, PointId, f64),
    DistanceToLine(PointId, CurveId, f64),
    DistanceToRound(crate::RoundDistance, f64),
    /// A turned profile's diameter, twice the perpendicular distance to its axis.
    DiameterToLine(PointId, CurveId, f64),
    Radius(CurveId, f64),
    /// Interior angle at a shared vertex, otherwise directed CCW, in degrees.
    Angle(CurveId, CurveId, f64),
    Diameter(CurveId, f64),
    Midpoint(PointId, CurveId),
    Symmetric(PointId, PointId, CurveId),
    TranslationX(PointId, PointId, f64),
    TranslationY(PointId, PointId, f64),
    OffsetRadius(CurveId, CurveId, f64),
    ArcContact(PointId, CurveId),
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
    /// Round curves whose radius can move, in input curve order.
    pub free_radii: Vec<CurveId>,
    /// Relations already implied by earlier constraints.
    pub redundant: Vec<ConstraintId>,
    /// How the numbers were made one and solved on to the floor (N-119), for a pose that is
    /// stored (opening; an edit's pose is settled where it is taken, [`SketchGeometry::settle_to_store`]).
    /// None for a solve that stores nothing: an inspection, a drag's tick, a trial.
    pub settled: Option<SettleOutcome>,
    /// The pose given met the sketch's tolerance as it stood: the adapter took no step (the
    /// settling may still have moved a number by less than the tolerance).
    pub kept: bool,
}
pub use settle::SettleOutcome;

#[derive(Clone, Debug, PartialEq)]
pub struct SolveError {
    pub message: String,
    /// The round curve whose solved radius would collapse.
    pub collapsed_curve: Option<CurveId>,
    /// User constraint ids with unsatisfied rows, or the id of an invalid constraint.
    pub failing: Vec<ConstraintId>,
}
impl From<String> for SolveError {
    fn from(message: String) -> Self {
        Self { message, failing: vec![], collapsed_curve: None }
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

#[derive(Clone, Copy, Default)]
struct Holds<'a> {
    points: &'a [PointId],
    sizes: &'a [CurveId],
    fillet: Option<CurveId>,
    refine_fixed: bool,
}

#[derive(Default)]
struct Adapter {
    system: cad::System,
    points: HashMap<PointId, cad::PointId>,
    curves: HashMap<CurveId, Handle>,
    offset_rims: HashMap<CurveId, cad::PointId>,
    overall_lines: HashMap<CurveId, cad::LineId>,
}

/// Which relation of the sketch each row of the system comes from. The rows before
/// `implicit` are the curves' own (an arc's ends on its circle); after them each relation
/// gives one row or more, in the sketch's order (a Tangent at a point gives up to three).
#[derive(Clone, Default)]
struct Rows {
    implicit: usize,
    /// For each row from `implicit` on, the index of its relation in the sketch.
    owner: Vec<usize>,
}
impl Rows {
    /// The index in the sketch of the relation that gave this row; None for a curve's own row
    /// or for a row added after the system was built (a temporary hold).
    fn user(&self, row: usize) -> Option<usize> {
        row.checked_sub(self.implicit).and_then(|i| self.owner.get(i).copied())
    }
    /// The rows a relation gave, in order.
    fn of(&self, user: usize) -> impl Iterator<Item = usize> + '_ {
        let implicit = self.implicit;
        self.owner.iter().enumerate().filter(move |(_, &o)| o == user).map(move |(i, _)| implicit + i)
    }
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
                let circle = self.system.arcs[arc.0].circle;
                let (center, start) = (self.system.at(c), self.system.at(a));
                // Use the radius reconstructed from the persisted endpoints.
                self.system.x[self.system.circles[circle.0].r] =
                    (start[0] - center[0]).hypot(start[1] - center[1]);
                Handle::Round(circle, Some((a, b)))
            }
        };
        if self.curves.insert(id, handle).is_some() {
            return Err(format!("Duplicate curve {id}."));
        }
        Ok(())
    }
    fn verify_pose(&self, sketch: &SketchGeometry, rows: &Rows) -> Result<(), SolveError> {
        self.check_arc_contacts(sketch)?;
        self.check_offsets(&sketch.constraints)?;
        accuracy::verify(&self.system, &sketch.constraints, |row| rows.user(row))
    }

    fn solve_pose(
        &mut self, holds: Holds<'_>, options: &cad::Options, fast: bool,
    ) -> Result<cad::Report, SolveError> {
        if let Some(Handle::Round(r, None)) = holds.fillet.filter(|_| fast).and_then(|id| self.curves.get(&id)) {
            if holds.sizes.is_empty() {
                if let Some(report) = round_sizes::try_size(&mut self.system, *r, options) { return Ok(report); }
            }
        }
        if holds.points.is_empty() && holds.sizes.is_empty() && holds.fillet.is_none() {
            if fast {
                if let Some(report) = cartesian::solve(&mut self.system, options) { return Ok(report); }
            }
            return Ok(self.system.counted(options));
        }
        // Relations added at their measured value and freshly constructed fillets usually
        // already fit. Report that pose directly, without factoring a matrix of extra fixes.
        let anchors = holds.points.iter().map(|&id| self.point(id)).collect::<Result<Vec<_>, _>>()?;
        if fast && !anchors.is_empty() && cartesian::impossible_hold(&self.system, &anchors) {
            return Err("The edit requires other points to move.".to_owned().into());
        }
        let sized = holds.sizes.iter().map(|&id| self.curve(id)).collect::<Result<Vec<_>, _>>()?;
        let inspect = cad::Options { max_iterations: 0, ..*options };
        let initial = self.system.counted(&inspect);
        if initial.converged {
            return Ok(initial);
        }

        let mut trial = self.system.clone();
        for &p in &anchors {
            trial.constrain(cad::Constraint::Fix(p, self.system.at(p)));
        }
        for &curve in &sized {
            let size = match curve {
                Handle::Line(l) => {
                    let line = self.system.lines[l.0];
                    let (a, b) = (self.system.at(line.a), self.system.at(line.b));
                    cad::Constraint::Length(l, (b[0] - a[0]).hypot(b[1] - a[1]))
                }
                Handle::Round(r, _) => cad::Constraint::Radius(r, self.system.radius(r)),
            };
            trial.constrain(size);
        }
        let arc = holds.fillet.and_then(|id| self.curves.get(&id));
        let slid = match arc {
            Some(Handle::Round(r, Some(_))) => slide_tangent_contacts(&mut trial, *r, options)?,
            _ => false,
        };
        if !slid && !trial.counted(options).converged {
            return Err("The edit requires other points to move.".to_owned().into());
        }
        // A circle stores its radius directly. Restore it exactly, like a held point,
        // before checking the pose against the permanent constraints alone.
        let restore = |trial: &mut cad::System, seed: &cad::System| {
            for &p in &anchors {
                let x = trial.points[p.0];
                trial.x[x..x + 2].copy_from_slice(&seed.at(p));
            }
            for &curve in &sized {
                if let Handle::Round(r, None) = curve {
                    trial.x[trial.circles[r.0].r] = seed.radius(r);
                }
            }
        };
        restore(&mut trial, &self.system);
        self.system.x.clone_from(&trial.x);
        let report = self.system.counted(&inspect);
        // A fully fixed sketch has no placement preference to recover. Keep
        // its existing solve order, except on a tolerance retry.
        if report.converged || slid || (initial.dof == 0 && !holds.refine_fixed) {
            return Ok(report);
        }
        // The temporary Fix rows converge to tolerance, not bitwise equality.
        // Restoring their exact coordinates can put another row just outside
        // the residual threshold. Polish with those same Fix rows still present.
        if !trial.counted(&polish_options(options)).converged {
            return Ok(report);
        }
        restore(&mut trial, &self.system);
        self.system.x = trial.x;
        Ok(self.system.counted(&inspect))
    }

    /// The rows of one relation. Every relation gives its one row, but a Tangent at a point
    /// says three things and gives each: the curves have one direction at the point, and the
    /// point is on each curve. A point-on row is left out only where the same equation is
    /// already in the system: the point is that curve's own end (a line's end lies on it, an
    /// arc's end is on its circle by the arc's own row), or another relation of the sketch
    /// gives exactly that point on exactly that curve (a Point on, a contact, a fillet corner,
    /// or an earlier Tangent at the same point on the same curve). That test is by ids only:
    /// where it is unsure the row is given, and the solver says what is redundant.
    fn relation_rows(&mut self, index: usize, c: Constraint, sketch: &SketchGeometry, legacy_angles: bool) -> Result<Vec<cad::Constraint>, String> {
        let first = self.constraint(c, sketch, legacy_angles)?;
        let Constraint::TangentAt(a, b, p) = c else { return Ok(vec![first]) };
        let mut rows = vec![first];
        let curves = if a == b { vec![a] } else { vec![a, b] };
        for k in curves {
            if self.point_on_given(index, p, k, sketch) { continue; }
            rows.push(self.point_on(p, k)?);
        }
        Ok(rows)
    }

    /// The equation "point `p` on curve `k`": on a line extended, or on a round's circle.
    fn point_on(&self, p: PointId, k: CurveId) -> Result<cad::Constraint, String> {
        Ok(match self.curve(k)? {
            Handle::Line(l) => cad::Constraint::PointOnLine(self.point(p)?, l),
            Handle::Round(r, _) => cad::Constraint::PointOnCircle(self.point(p)?, r),
        })
    }

    /// Whether the system already has the equation "point `p` on curve `k`" from something
    /// other than the Tangent at a point at `index`, by identity of ids.
    fn point_on_given(&self, index: usize, p: PointId, k: CurveId, sketch: &SketchGeometry) -> bool {
        let own_end = sketch.curves.iter().any(|&(id, curve)| id == k && curve.ends().is_some_and(|(s, e)| s == p || e == p));
        own_end || sketch.constraints.iter().enumerate().any(|(i, &(_, r))| {
            use Constraint::*;
            match r {
                PointOn(q, on) | ArcContact(q, on) => q == p && on == k,
                FilletCorner(q, on, _) => q == p && on == k,
                TangentAt(x, y, q) => i < index && q == p && (x == k || y == k),
                Fix(_) | Coincident(..) | Horizontal(_) | Vertical(_) | HorizontalPoints(..) | VerticalPoints(..)
                | Parallel(..) | Perpendicular(..) | Tangent(..) | Equal(..) | Length(..) | Distance(..)
                | DistanceToLine(..) | DistanceToRound(..) | DiameterToLine(..) | Radius(..) | Angle(..)
                | Diameter(..) | Midpoint(..) | Symmetric(..) | TranslationX(..) | TranslationY(..)
                | OffsetRadius(..) => false,
            }
        })
    }

    fn constraint(&mut self, c: Constraint, sketch: &SketchGeometry, legacy_angles: bool) -> Result<cad::Constraint, String> {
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
                // On an arc: on its circle, as a point on a line is on the line extended (N-095).
                Handle::Round(r, _) => K::PointOnCircle(self.point(p)?, r),
            },
            ArcContact(p,c) => {
                let Handle::Round(r,Some(_))=self.curve(c)? else {return Err("Trim contact needs an arc.".into())};
                K::PointOnCircle(self.point(p)?,r)
            }
            FilletCorner(p, c, _) => K::PointOnLine(self.point(p)?, self.line(c)?),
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
            TangentAt(a, b, p) => {
                let at = self.point(p)?;
                match (self.curve(a)?, self.curve(b)?) {
                    (Handle::Round(r, _), Handle::Line(l)) | (Handle::Line(l), Handle::Round(r, _)) => K::TangentAt(l, r, at),
                    (Handle::Round(r, _), Handle::Round(s, _)) => {
                        // The second centre on the line from the first centre through the point:
                        // a cross product over the first radius, which a round never makes zero.
                        let (c, d) = (self.system.circles[r.0].center, self.system.circles[s.0].center);
                        let radius = self.system.line(c, at);
                        K::PointOnLine(d, radius)
                    }
                    _ => return Err("Tangency needs at least one round curve (circle or arc).".into()),
                }
            }
            Equal(a, b) => match (self.curve(a)?, self.curve(b)?) {
                (Handle::Line(l), Handle::Line(m)) => K::EqualLength(*self.overall_lines.get(&a).unwrap_or(&l), *self.overall_lines.get(&b).unwrap_or(&m)),
                (Handle::Round(a, _), Handle::Round(b, _)) => K::EqualRadius(a, b),
                _ => return Err("Equal needs the same kind of measurement: two lengths or two radii.".into()),
            },
            Length(l, v) => K::Length(self.overall_lines.get(&l).copied().unwrap_or(self.line(l)?), positive(v, "Length")?),
            Distance(a, b, 0.) => K::Coincident(self.point(a)?, self.point(b)?),
            Distance(a, b, v) => K::Distance(self.point(a)?, self.point(b)?, distance(v)?),
            DistanceToLine(p, l, v) => K::PointLineDistance(self.point(p)?, self.line(l)?, distance(v)?),
            DistanceToRound(spec, value) => {
                let round = self.round(spec.rim)?;
                let centre = self.system.circles[round.0].center;
                let target = spec.centre_gap(self.system.radius(round), value)?;
                match spec.from {
                    crate::RoundDistanceFrom::Point(p) if target == 0. => K::Coincident(self.point(p)?, centre),
                    crate::RoundDistanceFrom::Point(p) => K::Distance(self.point(p)?, centre, target),
                    crate::RoundDistanceFrom::Line(line) => K::PointLineDistance(centre, self.line(line)?, target),
                }
            }
            DiameterToLine(p, l, v) => K::PointLineDistance(self.point(p)?, self.line(l)?, distance(v * 0.5)?),
            HorizontalPoints(a, b) => K::DistanceY(self.point(a)?, self.point(b)?, 0.),
            VerticalPoints(a, b) => K::DistanceX(self.point(a)?, self.point(b)?, 0.),
            Midpoint(p, l) => K::Midpoint(self.point(p)?, self.line(l)?),
            Symmetric(p, q, l) => K::Symmetric(self.point(p)?, self.point(q)?, self.line(l)?),
            TranslationX(a,b,v) | TranslationY(a,b,v) => {
                if !v.is_finite() { return Err("Pattern displacement must be finite.".into()); }
                let (a,b) = (self.point(a)?,self.point(b)?);
                if matches!(c, TranslationX(..)) { K::DistanceX(a,b,v) } else { K::DistanceY(a,b,v) }
            }
            OffsetRadius(a,b,d) => self.offset_relation(a,b,d)?,
            Diameter(id, v) => K::Radius(self.round(id)?, positive(v * 0.5, "Diameter")?),
            Radius(c, v) => K::Radius(self.round(c)?, positive(v, "Radius")?),
            Angle(a, b, v) => {
                if !v.is_finite() {
                    return Err("Angle must be finite.".into());
                }
                if let Some(corner) = sketch.arc_line_corner(a, b).filter(|_| !legacy_angles) {
                    if !(0. ..=180.).contains(&v) {
                        return Err("An angle at an arc corner must be between 0 and 180 degrees.".into());
                    }
                    let [u, w] = sketch.arc_angle_rays(a, b).unwrap()
                        .map(|[p, q]| [q[0] - p[0], q[1] - p[1]]);
                    let radial = self.system.line(self.point(corner.center)?, self.point(corner.joint)?);
                    let line_turn = if corner.reverse_line { 180. } else { 0. };
                    let target = v.copysign(directed(u, w)) + corner.turn - line_turn;
                    return Ok(K::Angle(radial, self.line(b)?, wrapped(target).to_radians()));
                }
                let (l, m) = (self.line(a)?, self.line(b)?);
                let (line, other) = (self.system.lines[l.0], self.system.lines[m.0]);
                let corner = sketch.corner_angle_offset(a, b).filter(|_| !legacy_angles);
                let target = if let Some(offset) = corner {
                    if !(0. ..=180.).contains(&v) {
                        return Err("A corner angle must be between 0 and 180 degrees.".into());
                    }
                    let vector = |line: cad::Line| {
                        let (p, q) = (self.system.at(line.a), self.system.at(line.b));
                        [q[0] - p[0], q[1] - p[1]]
                    };
                    let outgoing = wrapped(directed(vector(line), vector(other)) + offset);
                    v.copysign(outgoing) - offset
                } else {
                    v
                };
                K::Angle(l, m, wrapped(target).to_radians())
            }
        })
    }
}

// Without horizontal/vertical relations a side can pivot around its held far end.
// Keep the contact on the original supporting line when the rest of the sketch permits it.
fn slide_tangent_contacts(trial: &mut cad::System, arc: cad::CircleId, options: &cad::Options) -> Result<bool, SolveError> {
    let mut linked = vec![arc];
    let mut index = 0;
    while index < linked.len() {
        let current = linked[index];
        for &c in &trial.constraints {
            if let cad::Constraint::EqualRadius(a, b) = c {
                let next = if current == a { b } else if current == b { a } else { continue };
                if !linked.contains(&next) { linked.push(next); }
            }
        }
        index += 1;
    }
    let contacts: Vec<_> = trial.constraints.iter().filter_map(|&c| match c {
        cad::Constraint::TangentAt(l, r, p) if linked.contains(&r) => {
            let line = trial.lines[l.0];
            Some((if line.a == p { line.b } else { line.a }, p))
        }
        _ => None,
    }).collect();
    if contacts.is_empty() {
        return Ok(false);
    }
    let mut guided = trial.clone();
    for &(far, p) in &contacts {
        let at = trial.at(p);
        let reference = guided.point(at);
        guided.constrain(cad::Constraint::Fix(reference, at));
        let guide_start = if linked.len() > 1 {
            // Both contacts on a side may move. Keep its original infinite line.
            let old = trial.at(far);
            let anchor = guided.point(old);
            guided.constrain(cad::Constraint::Fix(anchor, old));
            anchor
        } else { far };
        let guide = guided.line(guide_start, reference);
        guided.constrain(cad::Constraint::PointOnLine(p, guide));
    }
    if !guided.counted(options).converged {
        if linked.len() > 1 {
            return Err("The shared radius does not fit the adjoining lines.".to_owned().into());
        }
        return Ok(false);
    }
    for (far, p) in contacts {
        // TangentAt also holds on the infinite extension past the other end of a side.
        let f = trial.at(far);
        let before = trial.at(p);
        let after = guided.at(p);
        let other = guided.at(far);
        if (before[0] - f[0]) * (after[0] - other[0]) + (before[1] - f[1]) * (after[1] - other[1]) <= 0. {
            return Err("The fillet outgrew its adjoining line.".to_owned().into());
        }
    }
    let count = trial.x.len();
    trial.x.copy_from_slice(&guided.x[..count]);
    Ok(true)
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
    for &(_, p) in &sketch.points {
        super::check_coordinate(p)?;
    }
    sketch.inspect(drag)
}

impl SketchGeometry {
    /// The endpoint of a straight segment parallel to a proposed dimension axis.
    pub fn axis_dimension_endpoint(&self, curve: CurveId, axis: [P2; 2]) -> Option<PointId> {
        let Curve::Line { a, b } = self.curves.iter().find(|r| r.0 == curve)?.1 else { return None };
        let at = |p| self.points.iter().find(|r| r.0 == p).map(|r| r.1);
        let (p, q) = (at(a)?, at(b)?);
        let line = crate::part_reference::PartLine::through(axis[0], axis[1])?;
        let span = (p[0] - q[0]).hypot(p[1] - q[1]);
        ((line.distance(p) - line.distance(q)).abs() <= span * 1e-8).then_some(a)
    }

    /// The measured radius, and whether a label lies across the axis from its source.
    pub fn axis_dimension_measure(&self, point: PointId, axis: [P2; 2], label: P2) -> Option<(f64, bool)> {
        let at = self.points.iter().find(|r| r.0 == point)?.1;
        let line = crate::part_reference::PartLine::through(axis[0], axis[1])?;
        let distance = line.distance(at);
        Some((distance.abs(), distance * line.distance(label) < 0.))
    }

    /// Whether an optional parallel relation would add a hold to a measured gap.
    pub fn needs_parallel(&self, a: CurveId, b: CurveId) -> Result<bool, SolveError> {
        let (mut adapter, _) = build_system(self, false)?;
        let options = cad::Options { max_iterations: 0, ..accuracy::options(&adapter.system) };
        let before = adapter.system.counted(&options).dof;
        let row = adapter.constraint(Constraint::Parallel(a, b), self, false)?;
        adapter.system.constrain(row);
        Ok(adapter.system.counted(&options).dof < before)
    }

    /// The first straight outline edge on an axis that can still leave it.
    pub fn untied_axis_edge(
        &self, outline: impl Iterator<Item = CurveId>, axis: [P2; 2], axis_id: Option<CurveId>,
    ) -> Result<Option<CurveId>, SolveError> {
        let line = crate::part_reference::PartLine::through(axis[0], axis[1])
            .ok_or_else(|| SolveError::from("The revolve axis needs two different points.".to_owned()))?;
        let candidates: Vec<_> = outline.filter_map(|id| {
            let Curve::Line { a, b } = self.curves.iter().find(|r| r.0 == id)?.1 else { return None };
            [a, b].into_iter().all(|p| self.points.iter().find(|r| r.0 == p)
                .is_some_and(|r| line.distance(r.1).abs() <= crate::SMALLEST_LENGTH))
                .then_some((id, a, b))
        }).collect();
        if candidates.is_empty() { return Ok(None); }
        let (mut adapter, _) = build_system(self, false)?;
        let axis = match axis_id {
            Some(id) => adapter.line(id)?,
            None => {
                let [a, b] = axis.map(|at| {
                    let p = adapter.system.point(at);
                    adapter.system.constrain(cad::Constraint::Fix(p, at));
                    p
                });
                adapter.system.line(a, b)
            }
        };
        let options = cad::Options { max_iterations: 0, ..accuracy::options(&adapter.system) };
        let before = adapter.system.counted(&options).dof;
        let rows = adapter.system.constraints.len();
        for (id, a, b) in candidates {
            for end in [a, b] {
                let end = adapter.point(end)?;
                adapter.system.constrain(cad::Constraint::PointOnLine(end, axis));
            }
            if adapter.system.counted(&options).dof < before { return Ok(Some(id)); }
            adapter.system.constraints.truncate(rows);
        }
        Ok(None)
    }

    /// Inspect committed geometry, including coordinates stored by older versions.
    /// The largest distance (mm) by which the pose as it stands, read or solved, misses its
    /// dimensions and relations (N-088): within 0.000001 mm for a pose that was accepted. Reads
    /// the pose; nothing is solved. Infinite for a sketch that cannot be set up.
    pub fn miss(&self) -> f64 {
        build_system(self, false).map_or(f64::INFINITY, |(adapter, _)| accuracy::miss(&adapter.system))
    }

    pub fn inspect(&self, drag: Option<(PointId, P2)>) -> Result<Solved, SolveError> {
        solve(self, drag, Purpose::Inspect, Holds::default())
    }

    /// The same drag as inspect, returning positions in input order
    /// without the extra solves to diagnose redundant relations.
    pub fn probe_points(&self, drag: (PointId, P2)) -> Result<Vec<(PointId, P2)>, SolveError> {
        solve(self, Some(drag), Purpose::Probe, Holds::default()).map(|s| s.points)
    }

    /// Preview a drag with exact anchors. Its freedom describes the underlying sketch.
    pub fn inspect_drag_holding(&self, drag: (PointId, P2), points: &[PointId]) -> Result<Solved, SolveError> {
        solve(self, Some(drag), Purpose::Inspect, Holds { points, ..Holds::default() })
    }

    /// Commit a solved pose atomically. Skip the extra diagnostic solves used to identify
    /// fully redundant two-coordinate relations in a sketch-state report.
    pub fn solve_in_place(&mut self, drag: Option<(PointId, P2)>) -> Result<(), SolveError> {
        self.solve_edit(drag, u64::MAX)
    }

    /// Keep a valid stored pose. Repair out-of-tolerance geometry from its stored seed.
    pub fn solve_stored(&mut self) -> Result<(), SolveError> {
        self.solve_stored_repairing().map(|_| ())
    }

    /// [`Self::solve_stored`], saying whether the stored pose needed repair (it missed the
    /// sketch's tolerance) rather than only settling (N-119).
    pub fn solve_stored_repairing(&mut self) -> Result<bool, SolveError> {
        let solved = settled(self, false, &[], solve(self, None, Purpose::ReadStored, Holds::default())?);
        self.apply_solution(&solved);
        Ok(!solved.kept)
    }

    /// Settle the pose as it stands, to be stored (N-119): once, where an edit is taken (a size
    /// typed, a relation, a Trim, a drag's end), never for a pose that is shown and thrown away
    /// (G1). `still`: the points the taken solve held (an edit's anchors, a dragged point).
    pub fn settle_to_store(&mut self, still: &[PointId]) -> SettleOutcome {
        let points = self.points.clone();
        let radii: Vec<(CurveId, f64)> = self.curves.iter().filter_map(|&(id, c)| match c {
            Curve::Circle { radius, .. } => Some((id, radius)),
            Curve::Arc { center, start, .. } => {
                let (c, s) = (self.point(center).ok()?, self.point(start).ok()?);
                Some((id, (s[0] - c[0]).hypot(s[1] - c[1])))
            }
            _ => None,
        }).collect();
        let (points, radii, outcome) = settle_stages(self, false, still, &points, &radii);
        let solved: HashMap<_, _> = points.into_iter().collect();
        for (id, p) in &mut self.points { if let Some(&q) = solved.get(id) { *p = q; } }
        for (id, c) in &mut self.curves {
            if let (Curve::Circle { radius, .. }, Some(&(_, r))) = (c, radii.iter().find(|r| r.0 == *id)) { *radius = r; }
        }
        outcome
    }

    /// Solve a candidate edit, refusing newly inserted driving dimensions that add no information.
    /// Pass the constraint high-water mark from before staging the edit.
    pub fn solve_edit(&mut self, drag: Option<(PointId, P2)>, first_new: u64) -> Result<(), SolveError> {
        self.finish_edit(drag, first_new, Holds::default())
    }

    /// Tools that draw geometry may omit already implied candidate dimensions.
    /// Contradictions still go through the ordinary edit validation.
    pub fn redundant_new_dimensions(&self, first: ConstraintId) -> Vec<ConstraintId> {
        solve(self, None, Purpose::Edit(u64::from(first)), Holds::default())
            .map_or_else(|_| Vec::new(), |solved| solved.redundant)
    }

    /// Check an explicit edit at its solved pose. The base includes every
    /// existing constraint and temporary support hold, regardless of row order.
    pub fn check_added_constraints(&self, added: &[ConstraintId]) -> Result<(), SolveError> {
        let (mut adapter, rows) = build_system(self, false)?;
        let options = cad::Options { max_iterations: 0, ..accuracy::options(&adapter.system) };
        // Each proposed relation with all its rows (a Tangent at a point has up to three).
        let mut proposed: Vec<(usize, Constraint, Vec<cad::Constraint>)> = Vec::with_capacity(added.len());
        let mut index = 0_usize;
        adapter.system.constraints.retain(|&row| {
            let current = index;
            index += 1;
            if let Some(i) = rows.user(current) {
                let (id, constraint) = self.constraints[i];
                if added.contains(&id) {
                    match proposed.last_mut() {
                        Some((j, _, group)) if *j == i => group.push(row),
                        _ => proposed.push((i, constraint, vec![row])),
                    }
                    return false;
                }
            }
            true
        });
        if proposed.is_empty() {
            return Ok(());
        }
        let mut prior = adapter.system.counted(&options);
        for (_, constraint, group) in proposed {
            let duplicate = group.iter().all(|row| adapter.system.constraints.contains(row));
            let dimension = constraint.dimension_value().is_some();
            let implied_at_extremum = dimension && circle_extrema_imply(&adapter.system, &prior, group[0], &options);
            for row in group { adapter.system.constrain(row); }
            let with = adapter.system.counted(&options);
            if duplicate || with.dof >= prior.dof || implied_at_extremum {
                return Err(SolveError {
                    message: if dimension {
                        "The driving dimension is redundant."
                    } else {
                        "The relation is redundant. The sketch already holds it."
                    }.into(),
                    collapsed_curve: None,
                    failing: vec![],
                });
            }
            prior = with;
        }
        Ok(())
    }

    /// Try one candidate with the listed points held at their input positions. The caller
    /// can retry the original geometry if this pose or its resulting profile is unusable.
    /// For a radius edit, tangent contacts preferentially slide along their original lines.
    pub fn solve_edit_holding(
        &mut self, first_new: u64, held: &[PointId], radius: Option<CurveId>,
    ) -> Result<(), SolveError> {
        self.finish_edit(None, first_new, Holds { points: held, fillet: radius, ..Holds::default() })
    }

    /// Recover a feasible dimension when clamping the fixed datums in the
    /// ordinary solution put a measurement outside the document tolerance.
    pub fn solve_typed_dimension(&mut self, first: u64, fillet: Option<CurveId>) -> Result<(), SolveError> {
        let holds = Holds { fillet, ..Holds::default() };
        match self.finish_edit(None, first, holds) {
            Err(e) if e.message == accuracy::EXCEEDS_TOLERANCE =>
                self.finish_edit(None, first, Holds { refine_fixed: true, ..holds }),
            result => result,
        }
    }

    /// Try a relation with point positions and curve sizes held for this solve only.
    pub fn solve_relation_holding(
        &mut self, first_new: u64, points: &[PointId], sizes: &[CurveId],
    ) -> Result<(), SolveError> {
        self.finish_edit(None, first_new, Holds { points, sizes, ..Holds::default() })
    }

    fn finish_edit(
        &mut self, drag: Option<(PointId, P2)>, first_new: u64, holds: Holds<'_>,
    ) -> Result<(), SolveError> {
        for (index, _) in self.constraints.iter().enumerate().filter(|(_, (id, _))| u64::from(*id) >= first_new) {
            if let Some(driver) = self.equal_radius_driver(index) {
                let size = if matches!(self.constraints[index].1, Constraint::Diameter(..)) { "diameter" } else { "radius" };
                return Err(SolveError { collapsed_curve: None, failing: vec![driver],
                    message: format!("The {size} dimension is redundant. Equal already ties it to a driving radius.") });
            }
        }
        let solved = solve(self, drag, Purpose::Edit(first_new), holds)?;
        if !solved.redundant.is_empty() {
            return Err(SolveError {
                collapsed_curve: None,
                message: "The driving dimension is redundant.".into(),
                failing: self.repeated_by(drag, first_new, &solved.redundant),
            });
        }
        self.apply_solution(&solved);
        Ok(())
    }

    fn equal_radius_driver(&self, index: usize) -> Option<ConstraintId> {
        let (Constraint::Radius(seed, _) | Constraint::Diameter(seed, _)) = self.constraints[index].1 else { return None };
        let prior = &self.constraints[..index];
        if !prior.iter().any(|(_, c)| matches!(c, Constraint::Radius(id, _) | Constraint::Diameter(id, _) if *id != seed)) { return None; }
        let mut group = HashSet::from([seed]);
        loop {
            let count = group.len();
            for &(_, c) in &self.constraints {
                if let Constraint::Equal(a, b) = c {
                    if group.contains(&a) || group.contains(&b) { group.extend([a, b]); }
                }
            }
            if group.len() == count { break; }
        }
        prior.iter().find_map(|&(id, c)| match c {
            Constraint::Radius(curve, _) | Constraint::Diameter(curve, _) if curve != seed && group.contains(&curve) => Some(id),
            _ => None,
        })
    }

    /// The earlier constraints that make the new `redundant` ones add nothing: without any one
    /// of them, a new dimension would count. Driving dimensions are named when any are among
    /// them, relations only otherwise. One solve per earlier constraint, so a large sketch
    /// names none.
    fn repeated_by(&self, drag: Option<(PointId, P2)>, first_new: u64, redundant: &[ConstraintId]) -> Vec<ConstraintId> {
        const MOST: usize = 64;
        let earlier: Vec<_> = (0..self.constraints.len()).filter(|&i| u64::from(self.constraints[i].0) < first_new).collect();
        if earlier.len() > MOST {
            return vec![];
        }
        let mut found = Vec::new();
        for i in earlier {
            let mut without = self.clone();
            let (id, c) = without.constraints.remove(i);
            if let Ok(s) = solve(&without, drag, Purpose::ExplainRepeat(first_new), Holds::default()) {
                if !redundant.iter().all(|r| s.redundant.contains(r)) {
                    found.push((id, c));
                }
            }
        }
        let dimension = |c: &Constraint| c.dimension_value().is_some();
        let dimensions: Vec<_> = found.iter().filter(|(_, c)| dimension(c)).map(|(id, _)| *id).collect();
        if dimensions.is_empty() {
            found.into_iter().map(|(id, _)| id).collect()
        } else {
            dimensions
        }
    }
    /// Read a pre-v8 sketch with its original directed angle targets, then express
    /// shared corners as interior angles. Inconsistent seeds are repaired on the old branch.
    /// Says, as [`Self::solve_stored_repairing`] does, whether the stored pose needed repair.
    pub fn solve_legacy_angles(&mut self) -> Result<bool, SolveError> {
        let solved = settled(self, true, &[], solve(self, None, Purpose::ReadDirectedAngles, Holds::default())?);
        let repaired = !solved.kept;
        self.apply_solution(&solved);
        let offsets: HashMap<_, _> = self.constraints.iter().filter_map(|&(id, c)| match c {
            Constraint::Angle(a, b, _) => Some((id, self.corner_angle_offset(a, b)?)),
            _ => None,
        }).collect();
        for (id, c) in &mut self.constraints {
            if let Constraint::Angle(_, _, value) = c {
                if let Some(offset) = offsets.get(id) {
                    *value = wrapped(wrapped(*value) + offset).abs();
                }
            }
        }
        Ok(repaired)
    }
}

// At a round's exact extremum the circle row has no derivative along the
// tangent. If the normal coordinates and radius are fixed, the tangent
// coordinate still equals the centre's. Use this fact to check a driver's
// value without turning the inferred equality into an authored relation.
fn circle_extrema_imply(system: &cad::System, report: &cad::Report, row: cad::Constraint, options: &cad::Options) -> bool {
    let mut equalities = Vec::new();
    for &constraint in &system.constraints {
        let cad::Constraint::PointOnCircle(point, round) = constraint else { continue };
        let circle = system.circles[round.0];
        if !report.determined[circle.r] { continue; }
        let radius = system.radius(round);
        let p = system.at(point);
        let c = system.at(circle.center);
        for normal in 0..2 {
            let tangent = 1 - normal;
            if report.determined[system.points[point.0] + normal]
                && report.determined[system.points[circle.center.0] + normal]
                && ((p[normal] - c[normal]).abs() - radius).abs() <= 8. * f64::EPSILON * radius
                && (p[tangent] - c[tangent]).abs() <= 8. * f64::EPSILON * radius
            {
                equalities.push(if normal == 0 {
                    cad::Constraint::DistanceY(point, circle.center, 0.)
                } else {
                    cad::Constraint::DistanceX(point, circle.center, 0.)
                });
            }
        }
    }
    if equalities.is_empty() { return false; }
    let mut augmented = system.clone();
    augmented.constraints.extend(equalities);
    let before = augmented.counted(options).dof;
    augmented.constrain(row);
    augmented.counted(options).dof == before
}

#[derive(Clone, Copy)]
enum Purpose {
    Probe,
    Inspect,
    Edit(u64),
    ExplainRepeat(u64),
    ReadStored,
    ReadDirectedAngles,
}

fn solve(
    sketch: &SketchGeometry, drag: Option<(PointId, P2)>, purpose: Purpose, holds: Holds<'_>,
) -> Result<Solved, SolveError> {
    #[cfg(feature = "testtime")]
    let _phase = crate::testtime::span(crate::testtime::Phase::Solve);
    let _timer = crate::sketch_trace::span(if matches!(purpose, Purpose::Inspect) { "inspect" } else { "solve" });
    let result = solve_using(sketch, drag, purpose, holds, !crate::sketch_trace::reference());
    if comparison::enabled() {
        comparison::compare(&result, &solve_using(sketch, drag, purpose, holds, false));
    }
    result
}

fn solve_using(
    sketch: &SketchGeometry, drag: Option<(PointId, P2)>, purpose: Purpose, holds: Holds<'_>, fast: bool,
) -> Result<Solved, SolveError> {
    let (mut adapter, rows) = build_system(sketch, matches!(purpose, Purpose::ReadDirectedAngles))?;
    let drag = drag
        .map(|(id, to)| -> Result<_, String> {
            let point = adapter.point(id)?;
            super::check_changed_coordinate(to, Some(adapter.system.at(point)))?;
            Ok((point, to))
        })
        .transpose()?;
    let options = accuracy::options(&adapter.system);
    let inspected = if fast && drag.is_none() && matches!(purpose, Purpose::Inspect) {
        round_sizes::inspect_exact(&adapter.system)
    } else {
        None
    };
    let mut kept = inspected.is_some();
    let mut report = match inspected {
        Some(report) => report,
        // Iteration aims for a tighter residual than the document's absolute
        // tolerances. Rank the accepted seed without taking a step toward it.
        None if drag.is_none()
            && matches!(purpose, Purpose::Inspect | Purpose::ReadStored | Purpose::ReadDirectedAngles)
            && adapter.verify_pose(sketch, &rows).is_ok() =>
        {
            let mut report = adapter.system.counted(&cad::Options { max_iterations: 0, ..options });
            report.converged = true;
            kept = true;
            report
        }
        None => adapter.solve_pose(holds, &options, fast)?,
    };
    if report.converged {
        if let Some((p, to)) = drag.filter(|(p, _)| !adapter.system.point_determined(&report, *p)) {
            let anchor_rows = adapter.system.constraints.len();
            let anchors = holds.points.iter().map(|&id| {
                let point = adapter.point(id)?;
                Ok((point, adapter.system.at(point)))
            }).collect::<Result<Vec<_>, String>>()?;
            for &(point, at) in &anchors { adapter.system.constrain(cad::Constraint::Fix(point, at)); }
            let mut session = adapter.system.start_drag(p, &options);
            let start = adapter.system.at(p);
            let mut moved = session.to(&mut adapter.system, to);
            // A large pointer jump can exceed the drag solver's trust region
            // for a straight-angle linkage. Retry from the press through the
            // midpoint without publishing either intermediate pose.
            if moved.outcome == cad::DragOutcome::NotReached && sketch.constraints.iter().any(|r|
                matches!(r.1, Constraint::Angle(_, _, degrees) if degrees == 0. || degrees == 180.))
            {
                session.cancel(&mut adapter.system);
                session = adapter.system.start_drag(p, &options);
                let midpoint = std::array::from_fn(|k| (start[k] + to[k]) * 0.5);
                moved = session.to(&mut adapter.system, midpoint);
                if moved.converged && moved.outcome != cad::DragOutcome::NotReached {
                    moved = session.to(&mut adapter.system, to);
                }
            }
            // The same at a Tangent at a point of two rounds (review Y, finding 3): the first
            // move of a jump of a few millimetres could stop short, depending on the order of
            // the point's two point-on rows, where the pose exists. Any drag in a sketch that
            // holds such a Tangent, of any point, retries from the press in 2, 4 and then 8 equal
            // steps, publishing no intermediate pose. Where it ends can depend on those steps,
            // not only on the target: every relation holds there (review Y's replay, finding 3).
            if moved.outcome == cad::DragOutcome::NotReached && sketch.constraints.iter().any(|r|
                matches!(r.1, Constraint::TangentAt(a, b, _) if [a, b].iter().all(|&k| sketch.curves.iter().any(|&(id, c)| id == k && !matches!(c, Curve::Line { .. })))))
            {
                for steps in [2u32, 4, 8] {
                    session.cancel(&mut adapter.system);
                    session = adapter.system.start_drag(p, &options);
                    for i in 1..=steps {
                        let f = f64::from(i) / f64::from(steps);
                        moved = session.to(&mut adapter.system, std::array::from_fn(|k| start[k] + (to[k] - start[k]) * f));
                        if !moved.converged || moved.outcome == cad::DragOutcome::NotReached { break; }
                    }
                    if moved.outcome != cad::DragOutcome::NotReached { break; }
                }
            }
            report = session.report(&adapter.system);
            if moved.converged && moved.outcome == cad::DragOutcome::NotReached {
                return Err("The drag could not reach a constrained position.".to_owned().into());
            }
            if !anchors.is_empty() && report.converged {
                adapter.system.constraints.truncate(anchor_rows);
                for (point, at) in anchors {
                    let x = adapter.system.points[point.0];
                    adapter.system.x[x..x + 2].copy_from_slice(&at);
                }
                adapter.verify_pose(sketch, &rows)?;
                report = adapter.system.counted(&cad::Options { max_iterations: 0, ..options });
                report.converged = true;
            }
        }
    }
    let user_ids = |indices: &[usize]| {
        let mut ids: Vec<ConstraintId> = Vec::new();
        for id in indices.iter().filter_map(|&i| rows.user(i).map(|i| sketch.constraints[i].0)) {
            if !ids.contains(&id) { ids.push(id); }
        }
        ids
    };
    if !report.converged {
        let failing: Vec<_> = user_ids(&report.failing);
        let message = if failing.is_empty() {
            "The sketch could not satisfy the arc geometry.".into()
        } else {
            // The caller names the failing constraints; raw ids mean nothing to a user.
            "Refused: the constraints cannot all hold.".into()
        };
        return Err(SolveError { message, failing, collapsed_curve: None });
    }
    if !report.residual.is_finite() || !adapter.system.x.iter().all(|v| v.is_finite()) {
        return Err("The solve produced invalid coordinates.".to_owned().into());
    }
    let fixed: HashSet<_> = sketch
        .constraints
        .iter()
        .filter_map(|(_, c)| match c {
            Constraint::Fix(p) => Some(*p),
            _ => None,
        })
        .collect();
    if holds.refine_fixed {
        let displaced: Vec<_> = sketch.points.iter().filter_map(|&(id, seed)| {
            let p = adapter.points[&id];
            (fixed.contains(&id) && adapter.system.at(p) != seed).then_some((p, seed))
        }).collect();
        if !displaced.is_empty() {
            let pose = adapter.system.x.clone();
            for (p, seed) in displaced {
                let index = adapter.system.points[p.0];
                adapter.system.x[index..index + 2].copy_from_slice(&seed);
            }
            let exceeds_after_restore = adapter.verify_pose(sketch, &rows).is_err();
            let clamped = std::mem::replace(&mut adapter.system.x, pose);
            if exceeds_after_restore && adapter.verify_pose(sketch, &rows).is_ok() {
                // A small tilt of a short fixed datum can magnify roundoff in a
                // remote measurement. Refine from the clamped, nearly solved pose.
                adapter.system.x = clamped;
                report = adapter.solve_pose(holds, &polish_options(&options), fast)?;
                if !report.converged { adapter.verify_pose(sketch, &rows)?; }
            }
        }
    }
    let redundant = redundant_ids(&adapter.system, &report, sketch, &rows, &options, purpose);
    let mut points = Vec::new();
    let mut free_points = Vec::new();
    for &(id, seed) in &sketch.points {
        let p = adapter.points[&id];
        // Keep the anchor exactly, so roundoff cannot accumulate over subsequent edits.
        let at = if fixed.contains(&id) { seed } else { adapter.system.at(p) };
        let index = adapter.system.points[p.0];
        adapter.system.x[index..index + 2].copy_from_slice(&at);
        points.push((id, at));
        if !adapter.system.point_determined(&report, p) {
            free_points.push(id);
        }
    }
    let mut radii = Vec::new();
    let mut free_radii = Vec::new();
    for &(id, curve) in &sketch.curves {
        check_endpoints(id, curve, |p| {
            let i = adapter.points[&p].0;
            Ok((sketch.points[i].1, points[i].1))
        })?;
        if let Handle::Round(r, _) = adapter.curves[&id] {
            if !report.determined[adapter.system.circles[r.0].r] {
                free_radii.push(id);
            }
            let radius = match curve {
                Curve::Arc { center, start, .. } => {
                    // The document reconstructs this radius from its two stored points.
                    let c = points[adapter.points[&center].0].1;
                    let p = points[adapter.points[&start].0].1;
                    (p[0] - c[0]).hypot(p[1] - c[1])
                }
                _ => adapter.system.radius(r),
            };
            adapter.system.x[adapter.system.circles[r.0].r] = radius;
            if radius <= 0. || !radius.is_finite() {
                return Err(SolveError { message: "That would shrink the radius to nothing".into(),
                    failing: vec![], collapsed_curve: Some(id) });
            }
            radii.push((id, radius));
        }
    }
    adapter.verify_pose(sketch, &rows)?;
    Ok(Solved {
        settled: None,
        kept: kept && drag.is_none(),
        points,
        radii,
        free_points,
        free_radii,
        freedom: report.dof,
        redundant,
        state: if report.dof == 0 { SketchState::Full } else { SketchState::Under },
    })
}

/// One pose (N-119): what the relations make one is stored as one, solved on to the floor.
/// The floor with the solve's holds kept still (an edit's anchors, a dragged point); then, or
/// where they make it unreachable, the floor without them, which moves nothing by more than
/// the tolerance: an edit settles to a pose that opening it again leaves as it is. (With the
/// holds kept still, a row that reads only held places is not asked to reach the floor; opening
/// asks it. trim2's Arc+Arc cell with a typed diameter moved by 3e-12 when reopened.) Only for a
/// pose that is stored (G1).
fn settle_stages(
    sketch: &SketchGeometry, legacy: bool, still: &[PointId], points: &[(PointId, P2)], radii: &[(CurveId, f64)],
) -> (Vec<(PointId, P2)>, Vec<(CurveId, f64)>, SettleOutcome) {
    let second = |points: &[(PointId, P2)], radii: &[(CurveId, f64)]| {
        crate::solver_work::settle(true);
        settle::settle(sketch, legacy, &[], points, radii)
    };
    crate::solver_work::settle(false);
    match settle::settle(sketch, legacy, still, points, radii) {
        held @ (_, _, SettleOutcome::Floor(_)) if still.is_empty() => held,
        (points, radii, SettleOutcome::Floor(_)) => second(&points, &radii),
        _ if !still.is_empty() => second(points, radii),
        other => other,
    }
}

/// A solve of a pose that opening stores, settled (N-119).
fn settled(sketch: &SketchGeometry, legacy: bool, still: &[PointId], solved: Solved) -> Solved {
    let (points, radii, outcome) = settle_stages(sketch, legacy, still, &solved.points, &solved.radii);
    Solved { points, radii, settled: Some(outcome), ..solved }
}

fn polish_options(options: &cad::Options) -> cad::Options {
    cad::Options { tolerance: options.tolerance * 0.01, ..*options }
}

fn redundant_ids(
    system: &cad::System,
    report: &cad::Report,
    sketch: &SketchGeometry,
    rows: &Rows,
    options: &cad::Options,
    purpose: Purpose,
) -> Vec<ConstraintId> {
    let dimensions_from = match purpose {
        Purpose::Probe => return Vec::new(),
        Purpose::Inspect => None,
        Purpose::Edit(first) | Purpose::ExplainRepeat(first) => Some(first),
        Purpose::ReadStored | Purpose::ReadDirectedAngles => Some(u64::MAX),
    };
    // Fix and coincidence each have two scalar rows. The platform flags the whole
    // relation if either row is redundant. Only list it when both are implied.
    let mut redundant = Vec::new();
    for &index in &report.redundant {
        let Some(user_index) = rows.user(index) else { continue };
        let (id, c) = sketch.constraints[user_index];
        if redundant.contains(&id) { continue; }
        if let Some(first) = dimensions_from {
            if u64::from(id) < first || c.dimension_value().is_none()
            {
                continue;
            }
        }
        // A relation of several rows (a Tangent at a point) is listed, likewise, only when
        // all its rows together add nothing to the rows before its last.
        let own: Vec<usize> = rows.of(user_index).collect();
        if own.len() > 1 || matches!(system.constraints[index], cad::Constraint::Fix(..) | cad::Constraint::Coincident(..) | cad::Constraint::Midpoint(..) | cad::Constraint::Symmetric(..)) {
            let last = *own.last().unwrap_or(&index);
            let mut prefix = system.clone();
            prefix.constraints.truncate(last + 1);
            let with = prefix.counted(options).dof;
            let mut row = 0;
            prefix.constraints.retain(|_| { row += 1; !own.contains(&(row - 1)) });
            if prefix.counted(options).dof != with {
                continue;
            }
        }
        // Rejecting an edit needs proof that it adds nothing. To name an earlier
        // constraint, demand evidence that removing it makes the new row independent:
        // losing our proof of redundancy alone doesn't implicate that constraint.
        if !matches!(purpose, Purpose::ExplainRepeat(_))
            && c.dimension_value().is_some()
            && !dimension_implied(system, index, options) {
            continue;
        }
        redundant.push(sketch.constraints[user_index].0);
    }
    if matches!(purpose, Purpose::Inspect) {
        for (index, &(id, _)) in sketch.constraints.iter().enumerate() {
            if sketch.equal_radius_driver(index).is_some() && !redundant.contains(&id) { redundant.push(id); }
        }
    }
    // Support holds are appended after the new dimension, so a solver can
    // report a hold as redundant instead of the distance it implies.
    for (index, &(id, c)) in sketch.constraints.iter().enumerate() {
        if dimensions_from.is_some_and(|first| u64::from(id) < first)
            || !matches!(c, Constraint::Distance(..) | Constraint::DistanceToLine(..) | Constraint::DiameterToLine(..)) || redundant.contains(&id) {
            continue;
        }
        if rows.of(index).next().is_some_and(|row| locus_defines_distance(system, row)) {
            redundant.push(id);
        }
    }
    redundant
}

fn locus_defines_distance(system: &cad::System, index: usize) -> bool {
    use cad::Constraint::*;
    let prior = &system.constraints[..index];
    match system.constraints[index] {
        Distance(a, b, _) => prior.iter().any(|&c| {
            let PointOnCircle(p, rim) = c else { return false };
            let center = system.circles[rim.0].center;
            ((a == p && b == center) || (b == p && a == center))
                && system.constraints.iter().any(|c| matches!(c, Radius(r, _) if *r == rim))
        }),
        PointLineDistance(p, line, _) => {
            let fixed: HashSet<_> = system.constraints.iter().filter_map(|&c| match c {
                Fix(point, _) => Some(point),
                _ => None,
            }).collect();
            let direction = |line: cad::LineId| {
                let ends = system.lines[line.0];
                if !fixed.contains(&ends.a) || !fixed.contains(&ends.b) { return None; }
                let (a, b) = (system.at(ends.a), system.at(ends.b));
                Some([b[0] - a[0], b[1] - a[1]])
            };
            let Some([x, y]) = direction(line) else { return false };
            prior.iter().any(|&c| match c {
                PointOnLine(q, other) if p == q => direction(other).is_some_and(|[u, v]| x * v == y * u),
                _ => false,
            })
        }
        _ => false,
    }
}

// A zero Jacobian row at this pose is only a candidate. Certify invariance
// from the preceding constraints, accepting an edit when the proof is inconclusive.
fn dimension_implied(system: &cad::System, index: usize, options: &cad::Options) -> bool {
    use cad::Constraint::*;
    let target = system.constraints[index];
    let prior = &system.constraints[..index];
    if prior.contains(&target) { return true; }
    let mut prefix = system.clone();
    prefix.constraints.truncate(index);
    let report = prefix.counted(options);
    if report.converged && report.dof == 0 { return true; }

    // Coincidence and horizontal/vertical lines identify individual coordinates.
    // Equal coordinate differences (up to sign in either axis) imply equal lengths
    // everywhere, including opposite sides of a rectangle that is free to move.
    let mut classes: Vec<_> = (0..system.x.len()).collect();
    fn root(classes: &[usize], mut i: usize) -> usize {
        while classes[i] != i { i = classes[i]; }
        i
    }
    let coord = |p: cad::PointId, axis| system.points[p.0] + axis;
    for &c in prior {
        let mut join = |a, b, axis| {
            let a = root(&classes, coord(a, axis));
            let b = root(&classes, coord(b, axis));
            classes[a] = b;
        };
        match c {
            Coincident(a, b) => { join(a, b, 0); join(a, b, 1); }
            DistanceX(a, b, 0.) => join(a, b, 0),
            DistanceY(a, b, 0.) => join(a, b, 1),
            Horizontal(l) | Vertical(l) => {
                let line = system.lines[l.0];
                join(line.a, line.b, usize::from(matches!(c, Horizontal(_))));
            }
            _ => {}
        }
    }
    let key = |p, axis| root(&classes, coord(p, axis));
    let fixed: [HashSet<_>; 2] = std::array::from_fn(|axis| prior.iter().filter_map(|c| match *c {
        Fix(p, _) => Some(key(p, axis)),
        _ => None,
    }).collect());
    let anchored = |p| (0..2).all(|axis| fixed[axis].contains(&key(p, axis)));
    let line_fixed = |l: cad::LineId| { let l = system.lines[l.0]; anchored(l.a) && anchored(l.b) };
    let direction_fixed = |l: cad::LineId| {
        let line = system.lines[l.0];
        line_fixed(l) || (0..2).any(|axis| key(line.a, axis) == key(line.b, axis))
    };
    let ends = |c| match c {
        Length(l, _) => Some((system.lines[l.0].a, system.lines[l.0].b)),
        Distance(a, b, _) | Coincident(a, b) => Some((a, b)),
        _ => None,
    };
    if let Some((a, b)) = ends(target) {
        if anchored(a) && anchored(b) { return true; }
        // Along an aligned line a length fixes the remaining coordinate
        // difference. A chain of these differences also fixes a return side.
        if matches!(target, Length(..) | Distance(..)) {
            let mut spans = classes.clone();
            for (axis, fixed) in fixed.iter().enumerate() {
                if let Some(&anchor) = fixed.iter().next() {
                    for &p in fixed { spans[p] = anchor; }
                }
                for &c in prior {
                    let Length(line, _) = c else { continue };
                    let l = system.lines[line.0];
                    if key(l.a, 1 - axis) == key(l.b, 1 - axis) {
                        let from = root(&spans, coord(l.a, axis));
                        spans[from] = root(&spans, coord(l.b, axis));
                    }
                }
            }
            if (0..2).all(|axis| root(&spans, coord(a, axis)) == root(&spans, coord(b, axis))) {
                return true;
            }
        }
        return prior.iter().filter_map(|&c| ends(c)).any(|(c, d)| (0..2).all(|axis| {
            let (a, b, c, d) = (key(a, axis), key(b, axis), key(c, axis), key(d, axis));
            (a == b && c == d) || (a == c && b == d) || (a == d && b == c)
        }));
    }
    match target {
        Angle(a, b, _) => direction_fixed(a) && direction_fixed(b) || prior.iter().any(|&c| match c {
            Parallel(x, y) | Perpendicular(x, y) | Angle(x, y, _) => (x == a && y == b) || (x == b && y == a),
            _ => false,
        }),
        PointLineDistance(p, l, _) => anchored(p) && line_fixed(l)
            || prior.iter().any(|c| matches!(*c, PointOnLine(q, m) if q == p && l == m)),
        _ => false,
    }
}

fn build_system(sketch: &SketchGeometry, legacy_angles: bool) -> Result<(Adapter, Rows), SolveError> {
    build_merged(sketch, legacy_angles, None)
}

/// The adapter's system. With `merge`, the points and circles that the relations make one are
/// one platform point and one radius unknown (N-119); its rows are the same, one group per
/// relation, so a row still names its relation.
fn build_merged(sketch: &SketchGeometry, legacy_angles: bool, merge: Option<&settle::Merge>) -> Result<(Adapter, Rows), SolveError> {
    let mut adapter = Adapter::default();
    let point_of = |id: PointId| merge.and_then(|m| m.points.get(&id)).copied().filter(|&rep| rep != id);
    for &(id, p) in &sketch.points {
        if !p.iter().all(|v| v.is_finite()) {
            return Err(format!("Point {id} needs finite coordinates.").into());
        }
        if point_of(id).is_some() { continue; }
        if adapter.points.insert(id, adapter.system.point(p)).is_some() {
            return Err(format!("Duplicate point {id}.").into());
        }
    }
    for &(id, _) in &sketch.points {
        if let Some(rep) = point_of(id) {
            let shared = adapter.point(rep)?;
            if adapter.points.insert(id, shared).is_some() {
                return Err(format!("Duplicate point {id}.").into());
            }
        }
    }
    for &(id, curve) in &sketch.curves {
        let shared = merge.and_then(|m| m.radii.get(&id)).copied().filter(|&rep| rep != id)
            .and_then(|rep| adapter.curves.get(&rep).copied());
        match (curve, shared) {
            (Curve::Circle { center, .. }, Some(Handle::Round(rep, None))) => {
                let center = adapter.point(center)?;
                let r = adapter.system.circles[rep.0].r;
                adapter.system.circles.push(cad::Circle { center, r });
                let handle = Handle::Round(cad::CircleId(adapter.system.circles.len() - 1), None);
                if adapter.curves.insert(id, handle).is_some() {
                    return Err(format!("Curve {id}: Duplicate curve {id}.").into());
                }
            }
            _ => adapter.add_curve(id, curve).map_err(|e| format!("Curve {id}: {e}"))?,
        }
    }
    let mut extended = HashMap::new();
    for &(_, relation) in &sketch.constraints {
        if let Constraint::FilletCorner(corner, line, contact) = relation {
            let ends = adapter.system.lines[adapter.line(line)?.0];
            let pair = extended.entry(line).or_insert([ends.a, ends.b]);
            let contact = adapter.point(contact)?;
            let end = if contact == ends.a { 0 } else if contact == ends.b { 1 } else {
                return Err("A fillet contact must be an endpoint of its line.".to_owned().into());
            };
            pair[end] = adapter.point(corner)?;
        }
    }
    for (id, [a, b]) in extended {
        adapter.overall_lines.insert(id, adapter.system.line(a, b));
    }
    for &(_,c) in &sketch.constraints {
        if let Constraint::OffsetRadius(a,b,_) = c { adapter.offset_rim(a)?; adapter.offset_rim(b)?; }
    }
    // All intrinsic rows precede the user constraints, one row group per stable constraint id.
    let mut rows = Rows { implicit: adapter.system.constraints.len(), owner: Vec::new() };
    let mut ids = HashSet::new();
    for (index, &(id, c)) in sketch.constraints.iter().enumerate() {
        if !ids.insert(id) {
            return Err(format!("Duplicate constraint {id}.").into());
        }
        let relation = adapter.relation_rows(index, c, sketch, legacy_angles)
            .map_err(|message| SolveError { message, failing: vec![id], collapsed_curve: None })?;
        for row in relation {
            adapter.system.constrain(row);
            rows.owner.push(index);
        }
    }
    Ok((adapter, rows))
}

#[cfg(test)]
#[test]
fn a_drag_probe_returns_the_inspected_positions_without_diagnosing_redundancy() {
    // Two holds on the same point give the inspector a redundant relation
    // to diagnose. The other end can swing on the 5 mm circle.
    let g = SketchGeometry {
        points: vec![(1, [0., 0.]), (2, [5., 0.])],
        curves: vec![(1, Curve::Line { a: 1, b: 2 })],
        constraints: vec![(1, Constraint::Fix(1)), (2, Constraint::Fix(1)), (3, Constraint::Length(1, 5.))],
        ..Default::default()
    };
    let drag = (2, [3., 4.]);
    crate::solver_work::take();
    let inspected = g.inspect(Some(drag)).unwrap();
    let full = crate::solver_work::take();
    assert!(!inspected.redundant.is_empty());
    let points = g.probe_points(drag).unwrap();
    let probe = crate::solver_work::take();
    assert_eq!(probe.calls, 1);
    assert!(full.calls > probe.calls);
    assert_eq!(points, inspected.points);
    assert_eq!(points[0].1, [0., 0.]);
    assert!((points[1].1[1] - 4.).abs() < crate::SMALLEST_LENGTH);
    assert!(SketchGeometry { points, ..g.clone() }.miss() <= crate::SMALLEST_LENGTH);
    assert_eq!(g.inspect(Some(drag)).unwrap(), inspected);
}
