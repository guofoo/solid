use super::{PartLine, ProjectedCurve, ProjectedEdge};
use crate::{BuildError, Constraint, Curve, CurveId, PickName, Profile, SketchGeometry, P2};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceSketch {
    pub geometry: SketchGeometry,
    pub origin: Option<u32>,
    pub curves: Vec<(CurveId, Option<u32>, PickName)>,
    pub sources: Vec<(CurveId, u64)>,
    pub outlines: Vec<Vec<CurveId>>,
    pub dimensions: Vec<(u32, String)>,
    pub axis: Option<CurveId>,
    pub path: Option<Vec<(CurveId, bool)>>,
}

impl Constraint {
    /// The points and curves this relation reads.
    pub fn operands(self) -> (Vec<u32>, Vec<CurveId>) {
        use Constraint::*;
        match self {
            Fix(p) => (vec![p], vec![]),
            Coincident(a, b) | Distance(a, b, _) | TranslationX(a, b, _) | TranslationY(a, b, _)
            | HorizontalPoints(a, b) | VerticalPoints(a, b) => (vec![a, b], vec![]),
            PointOn(p, c) | DistanceToLine(p, c, _) | DiameterToLine(p, c, _) | Midpoint(p, c) | ArcContact(p, c) => (vec![p], vec![c]),
            DistanceToRound(spec, _) => match spec.from {
                crate::RoundDistanceFrom::Point(p) => (vec![p], vec![spec.rim]),
                crate::RoundDistanceFrom::Line(line) => (vec![], vec![line, spec.rim]),
            },
            FilletCorner(p, c, q) => (vec![p, q], vec![c]),
            Symmetric(p, q, c) => (vec![p, q], vec![c]),
            TangentAt(a, b, p) => (vec![p], vec![a, b]),
            Horizontal(c) | Vertical(c) | Length(c, _) | Radius(c, _) | Diameter(c, _) => (vec![], vec![c]),
            Parallel(a, b) | Perpendicular(a, b) | Tangent(a, b) | Equal(a, b) | Angle(a, b, _)
            | OffsetRadius(a, b, _) => (vec![], vec![a, b]),
        }
    }
    /// The number a dimension holds. Relations without a number return None.
    pub fn dimension_value(self) -> Option<f64> {
        use Constraint::*;
        match self {
            Length(_, v) | Radius(_, v) | Diameter(_, v) | Angle(_, _, v) | Distance(_, _, v)
            | DistanceToLine(_, _, v) | DiameterToLine(_, _, v) | DistanceToRound(_, v) => Some(v),
            _ => None,
        }
    }
}

/// True when every point and curve the relation reads belongs to the part (N-075):
/// the part already fixes them, so the relation constrains nothing.
fn reads_only_part(g: &SketchGeometry, curves: &[CurveId], origin: Option<u32>, c: Constraint) -> bool {
    let (points, lines) = c.operands();
    let part_point = |p| g.curves.iter().any(|&(id, curve)| curves.contains(&id)
        && (curve.center() == Some(p) || curve.ends().is_some_and(|(a, b)| a == p || b == p)));
    (!lines.is_empty() || points.iter().copied().any(part_point))
        && lines.iter().all(|l| curves.contains(l))
        && points.into_iter().all(|p| Some(p) == origin || part_point(p))
}

/// The same relation with the value the part gives it now. None keeps the stored row.
fn measured(g: &SketchGeometry, c: Constraint) -> Option<Constraint> {
    let point = |id| g.points.iter().find(|r| r.0 == id).map(|r| r.1);
    let curve = |id| g.curves.iter().find(|r| r.0 == id).map(|r| r.1);
    let distance = |a, b| {
        let (a, b): (P2, P2) = (point(a)?, point(b)?);
        Some((a[0] - b[0]).hypot(a[1] - b[1]))
    };
    use Constraint::*;
    Some(match c {
        Length(id, _) => match curve(id)? { Curve::Line { a, b } => Length(id, distance(a, b)?), _ => return None },
        Radius(id, _) => match curve(id)? {
            Curve::Arc { center, start, .. } => Radius(id, distance(center, start)?),
            Curve::Circle { radius, .. } => Radius(id, radius),
            _ => return None,
        },
        Diameter(id, _) => match curve(id)? { Curve::Circle { radius, .. } => Diameter(id, 2. * radius), _ => return None },
        Distance(a, b, _) => Distance(a, b, distance(a, b)?),
        DistanceToRound(spec, _) => g.dimension_to_round(spec.from, spec.rim, spec.measure)?,
        DistanceToLine(p, l, _) | DiameterToLine(p, l, _) => {
            let Curve::Line { a, b } = curve(l)? else { return None };
            let value = PartLine::through(point(a)?, point(b)?)?.distance(point(p)?).abs();
            if matches!(c, DiameterToLine(..)) { DiameterToLine(p, l, 2. * value) } else { DistanceToLine(p, l, value) }
        }
        Angle(a, b, _) => Angle(a, b, g.line_angle(a, b).ok()?),
        _ => return None,
    })
}

/// The point halfway along an arc from `start` to `end` about `center`.
fn arc_middle(center: P2, start: P2, end: P2, clockwise: bool) -> P2 {
    let angle = |p: P2| (p[1] - center[1]).atan2(p[0] - center[0]);
    let mut sweep = angle(end) - angle(start);
    if clockwise { if sweep > 0. { sweep -= std::f64::consts::TAU } } else if sweep < 0. { sweep += std::f64::consts::TAU }
    let r = (start[0] - center[0]).hypot(start[1] - center[1]);
    let m = angle(start) + sweep / 2.;
    [center[0] + r * m.cos(), center[1] + r * m.sin()]
}

/// The middle of a curve as the sketch stores it: a line's midpoint, the point halfway along
/// an arc, a circle's centre.
fn middle_of(g: &SketchGeometry, curve: CurveId) -> Option<P2> {
    let point = |id| g.points.iter().find(|r| r.0 == id).map(|r| r.1);
    Some(match g.curves.iter().find(|r| r.0 == curve)?.1 {
        Curve::Line { a, b } => { let (a, b) = (point(a)?, point(b)?); [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.] }
        Curve::Arc { center, start, end, clockwise } => arc_middle(point(center)?, point(start)?, point(end)?, clockwise),
        Curve::Circle { center, .. } => point(center)?,
    })
}

/// The same middle of a projected part edge.
fn middle_of_projection(c: ProjectedCurve) -> P2 {
    match c {
        ProjectedCurve::Line { a, b } => [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.],
        ProjectedCurve::Arc { center, start, end, clockwise } => arc_middle(center, start, end, clockwise),
        ProjectedCurve::Circle { center, .. } => center,
    }
}

pub struct HeldExternal {
    driving_rows: usize,
    measures: Vec<(usize, (u32, Constraint))>,
}
impl HeldExternal {
    pub fn restore(self, g: &mut SketchGeometry) {
        g.constraints.truncate(self.driving_rows);
        for (i, row) in self.measures {
            g.constraints.insert(i, row);
        }
    }
}

/// Temporary solver rows. Their IDs never appear among the document's relations.
pub fn hold_external(g: &mut SketchGeometry, curves: &[CurveId]) -> HeldExternal {
    hold_external_with_origin(g, curves, None)
}

pub fn hold_external_with_origin(g: &mut SketchGeometry, curves: &[CurveId], origin: Option<u32>) -> HeldExternal {
    let mut held = HeldExternal { driving_rows: g.constraints.len(), measures: Vec::new() };
    if curves.is_empty() {
        return held;
    }
    // A relation among part geometry alone is a reference: it is left out of the
    // solve and comes back afterwards, a dimension with the size the part gives it.
    for (i, &(id, c)) in g.constraints.iter().enumerate() {
        if reads_only_part(g, curves, origin, c) {
            held.measures.push((i, (id, measured(g, c).unwrap_or(c))));
        }
    }
    for &(i, _) in held.measures.iter().rev() { g.constraints.remove(i); }
    held.driving_rows = g.constraints.len();
    let mut used: HashSet<_> = g.constraints.iter().map(|r| r.0).collect();
    let mut next = u32::MAX;
    let mut locks = Vec::new();
    for &(id, curve) in &g.curves {
        if !curves.contains(&id) {
            continue;
        }
        if let Some((a, b)) = curve.ends() {
            locks.extend([a, b].map(Constraint::Fix));
        }
        if let Some(c) = curve.center() {
            locks.push(Constraint::Fix(c));
        }
        if let Curve::Circle { radius, .. } = curve {
            locks.push(Constraint::Radius(id, radius));
        }
    }
    for lock in locks {
        if g.constraints.iter().any(|(_, c)| *c == lock) {
            continue;
        }
        while used.contains(&next) {
            next -= 1;
        }
        used.insert(next);
        g.constraints.push((next, lock));
    }
    held
}

impl ReferenceSketch {
    pub fn evaluate(&self, edges: &[ProjectedEdge]) -> Result<SketchGeometry, BuildError> {
        self.solve(edges, None)
    }

    /// A person can repair several missing references one at a time. Other missing
    /// curves stay held in their last pose until the next explicit repair.
    pub fn evaluate_repick(
        &self,
        edges: &[ProjectedEdge],
        curve: CurveId,
    ) -> Result<SketchGeometry, BuildError> {
        self.solve(edges, Some(curve))
    }

    fn solve(
        &self,
        edges: &[ProjectedEdge],
        replacing: Option<CurveId>,
    ) -> Result<SketchGeometry, BuildError> {
        let mut g = self.geometry.clone();
        let (pinned, projections) = self.project_sources(&mut g, edges, replacing)?;
        let part: Vec<_> = self.curves.iter().map(|r| r.0).collect();
        // The sketch solver's distances are unsigned. Preserve the authored side even
        // when a resized edge sweeps past the old centre. Fixed points keep their seed.
        let find = |geom: &SketchGeometry, id| geom.points.iter().find(|r| r.0 == id).map(|r| r.1);
        let mut drivers = Vec::new();
        for &(id, c) in &self.geometry.constraints {
            if let Constraint::DistanceToLine(p, l, length) = c {
                if !part.contains(&l) || reads_only_part(&self.geometry, &part, self.origin, c) {
                    continue;
                }
                let line = |geom: &SketchGeometry| {
                    let (a, b) = geom.curves.iter().find(|r| r.0 == l)?.1.ends()?;
                    PartLine::through(find(geom, a)?, find(geom, b)?)
                };
                if let (Some(old), Some(new), Some(at)) =
                    (line(&self.geometry), line(&g), find(&self.geometry, p))
                {
                    let distance = length.copysign(old.distance(at));
                    drivers.push((p, id, new.offset(distance)));
                }
            }
        }
        let on_edges: Vec<_> = g
            .constraints
            .iter()
            .filter(|&&(_, relation)| !reads_only_part(&self.geometry, &part, self.origin, relation))
            .filter_map(|&(_, relation)| match relation {
                Constraint::PointOn(point, curve) | Constraint::ArcContact(point, curve) => {
                    projections.get(&curve).map(|&(shape, name)| (point, shape, name))
                }
                _ => None,
            })
            .collect();
        let is_held = |p| pinned.contains_key(&p) || g.constraints.iter().any(|r| r.1 == Constraint::Fix(p));
        let mut targets = HashMap::new();
        for &(_, relation) in &g.constraints {
            if let Constraint::Coincident(a, b) = relation {
                if let Some(&at) = pinned.get(&a).filter(|_| !is_held(b)) {
                    targets.insert(b, at);
                } else if let Some(&at) = pinned.get(&b).filter(|_| !is_held(a)) {
                    targets.insert(a, at);
                }
            }
        }
        for &(p, shape, _) in &on_edges {
            if pinned.contains_key(&p) || g.constraints.iter().any(|r| r.1 == Constraint::Fix(p)) {
                continue;
            }
            if let Some(at) = find(&g, p) {
                targets.entry(p).or_insert_with(|| shape.nearest(at));
            }
        }
        for &(point, id, line) in &drivers {
            if (pinned.contains_key(&point) || g.constraints.iter().any(|r| r.1 == Constraint::Fix(point)))
                && find(&g, point).is_some_and(|p| line.distance(p).abs() > 1e-5)
            {
                return Err(self.distance_conflict(id));
            }
        }
        for (p, at) in &g.points {
            if pinned.contains_key(p) || g.constraints.iter().any(|r| r.1 == Constraint::Fix(*p)) {
                continue;
            }
            let mut lines = drivers.iter().filter(|r| r.0 == *p).map(|r| r.2);
            if let Some(a) = lines.next() {
                targets.insert(*p, lines.find_map(|b| a.meet(b)).unwrap_or_else(|| a.foot(*at)));
            }
        }
        for &(_, relation) in &g.constraints {
            let Constraint::DistanceToRound(spec, value) = relation else { continue };
            if let Some(seeds) = spec.from_seeds(&self.geometry, &g, value) {
                for (point, to) in seeds {
                    if !is_held(point) {
                        targets.entry(point).or_insert(to);
                    }
                }
            }
        }
        // Keep the stored pose when a rebuild lands within the sketch's
        // tolerance. A seed translation is useful only for a changed hold.
        targets.retain(|&point, to| find(&g, point).is_some_and(|at| {
            (at[0] - to[0]).hypot(at[1] - to[1]) > crate::SMALLEST_LENGTH
        }));
        super::seed::carry_profiles(&mut g, &targets, &pinned);
        let held = hold_external_with_origin(&mut g, &part, self.origin);
        let solved = g.inspect(None).map_err(|err| {
            let names = self
                .dimensions
                .iter()
                .filter(|(id, _)| err.failing.contains(id))
                .map(|r| r.1.as_str())
                .collect::<Vec<_>>();
            if !names.is_empty() {
                return BuildError::new(format!("The part references conflict with {}.", names.join(", ")));
            }
            // An implicit arc or a tangent can be the unsatisfied row. Identify a
            // dimension whose release restores a solution before attributing the fault.
            for (id, name) in &self.dimensions {
                let Some(i) = g.constraints.iter().position(|r| r.0==*id) else { continue };
                let mut trial = g.clone();
                trial.constraints.remove(i);
                if trial.inspect(None).is_ok() { return BuildError::new(format!("The part references conflict with {name}.")); }
            }
            let active: Vec<_> = self.dimensions.iter().filter(|(id,_)| g.constraints.iter().any(|r|r.0==*id))
                .map(|r|r.1.as_str()).collect();
            if active.is_empty() {
                BuildError::new("The sketch relations cannot follow the changed part edges.")
            } else {
                BuildError::new(format!("The sketch cannot follow the changed part edges while holding {}.", active.join(", ")))
            }
        })?;
        g.apply_solution(&solved);
        for (id, p) in &g.points {
            if pinned
                .get(id)
                .is_some_and(|q| (p[0] - q[0]).hypot(p[1] - q[1]) > 1e-6)
            {
                return Err(BuildError::new(
                    "The sketch solver could not hold its part reference.",
                ));
            }
        }
        for (p, id, line) in drivers {
            if find(&g, p).is_none_or(|xy| line.distance(xy).abs() > 1e-5) {
                return Err(self.distance_conflict(id));
            }
        }
        for (p, shape, edge) in on_edges {
            if find(&g, p).is_none_or(|xy| {
                let q = shape.nearest(xy);
                (xy[0] - q[0]).hypot(xy[1] - q[1]) > 1e-5
            }) {
                return Err(BuildError::new(format!(
                    "Point {p} cannot stay on {edge} within its ends."
                )));
            }
        }
        held.restore(&mut g);
        Ok(g)
    }
    /// A part edge by the one rule (N-135, `edge_match`): among several pieces between the
    /// same two faces, the nearest is the one whose middle is closest to the middle of the
    /// curve as this sketch last held it (stored, so two builds of one document agree).
    fn find_edge<'e>(&self, edges: &'e [ProjectedEdge], source: Option<u64>, curve: CurveId, name: &PickName,
        others: &[&PickName]) -> Result<(&'e ProjectedEdge, bool), String> {
        use crate::edge_match::{find, Context, EdgeMatch};
        let pool = || edges.iter().enumerate().filter(|(_, e)| e.source == source).map(|(i, e)| (i, &e.name));
        let Some((_, probe)) = edges.iter().enumerate().find(|(_, e)| e.source == source) else {
            return Err("is gone".into());
        };
        let same = |a: &[crate::SurfaceName], b: &[crate::SurfaceName]| probe.same_faces(a, b);
        let held = middle_of(&self.geometry, curve);
        let near = |i: usize| -> Option<f64> {
            let (p, q) = (held?, middle_of_projection(edges[i].curve?));
            Some((p[0] - q[0]).hypot(p[1] - q[1]))
        };
        let makers = probe.makers.as_deref();
        let others: Vec<&PickName> = others.iter().copied().filter(|o| *o != name).collect();
        let at_end = |i: usize, f: &crate::SurfaceName| edges[i].corner_faces.iter().flatten()
            .any(|g| probe.same_faces(std::slice::from_ref(g), std::slice::from_ref(f)));
        let whole = |i: usize| edges[i].whole;
        match find(pool(), name, &Context { same: &same, makers, at_end: &at_end, others: &others, near: Some(&near), whole: &whole }) {
            EdgeMatch::Found(i) => Ok((&edges[i], false)),
            EdgeMatch::Gone => Err("is gone".into()),
            EdgeMatch::Split => Err("has split".into()),
            EdgeMatch::Changed => Err("has changed its ends".into()),
        }
    }
    fn project_sources<'a>(
        &'a self,
        g: &mut SketchGeometry,
        edges: &[ProjectedEdge],
        replacing: Option<CurveId>,
    ) -> Result<(HashMap<u32, P2>, HashMap<CurveId, (ProjectedCurve, &'a str)>), BuildError> {
        let mut pinned: HashMap<u32, P2> = HashMap::new();
        let mut projections = HashMap::new();
        let others: Vec<&PickName> = self.curves.iter().map(|r| &r.2).collect();
        for (curve, first, name) in &self.curves {
            let source = self.sources.iter().find(|r| r.0 == *curve).map(|r| r.1);
            let found = if name.corner_first().is_some() || name.faces.len() != 2 {
                // A corner (or a face seen edge-on) is read by its own stored ends.
                let mut matches = edges.iter().filter(|e| e.source == source)
                    .filter_map(|e| Some((e, e.orientation_for(name)?)));
                match (matches.next(), matches.next()) {
                    (Some(edge), None) => Ok(edge),
                    (first, _) => Err(if first.is_some() { "has split" } else { "is gone" }.to_owned()),
                }
            } else {
                self.find_edge(edges, source, *curve, name, &others)
            };
            let (edge, changed_direction) = match found {
                Ok(edge) => edge,
                _ if replacing.is_some_and(|current| current != *curve) => continue,
                Err(why) => {
                    // The repair is the model's to name, by where the sketch is (delete4).
                    return Err(BuildError::lost_curve(format!("{} {why}.", name.description)));
                }
            };
            if let Some(shape) = edge.curve {
                projections.insert(*curve, (shape, name.description.as_str()));
            }
            let (_, model) = g
                .curves
                .iter_mut()
                .find(|(id, _)| id == curve)
                .ok_or_else(|| BuildError::new("The referenced sketch curve is missing."))?;
            let mut pin = |id, p: P2| {
                if let Some(old) = pinned.insert(id, p) {
                    if (old[0] - p[0]).hypot(old[1] - p[1]) > 1e-7 {
                        return Err(BuildError::new(
                            "The referenced edges no longer share this corner.",
                        ));
                    }
                }
                Ok(())
            };
            let reversed = changed_direction ^ model.ends().is_some_and(|e| Some(e.0) != *first);
            let oriented = match edge.curve {
                Some(ProjectedCurve::Line { a, b }) if reversed => Some(ProjectedCurve::Line { a: b, b: a }),
                Some(ProjectedCurve::Arc {
                    center,
                    start,
                    end,
                    clockwise,
                }) if reversed => Some(ProjectedCurve::Arc {
                    center,
                    start: end,
                    end: start,
                    clockwise: !clockwise,
                }),
                other => other,
            };
            match (*model, oriented) {
                (Curve::Line { a, b }, Some(ProjectedCurve::Line { a: p, b: q })) => {
                    pin(a, p)?;
                    pin(b, q)?;
                }
                (Curve::Circle { center, radius: stored }, Some(ProjectedCurve::Circle { center: p, radius })) => {
                    pin(center, p)?;
                    if replacing == Some(*curve) || (radius - stored).abs() > crate::SMALLEST_LENGTH {
                        *model = Curve::Circle { center, radius };
                    }
                }
                (
                    Curve::Arc {
                        center, start, end, ..
                    },
                    Some(ProjectedCurve::Arc {
                        center: p,
                        start: a,
                        end: b,
                        clockwise,
                    }),
                ) => {
                    pin(center, p)?;
                    pin(start, a)?;
                    pin(end, b)?;
                    *model = Curve::Arc {
                        center,
                        start,
                        end,
                        clockwise,
                    };
                }
                // N-142: the rim the arc was on became whole. The arc keeps its extent on it: its
                // centre is the rim's, and each end keeps the angle the sketch last held it at
                // about the arc's own centre, put onto the rim. Read from the stored sketch, so
                // every build of one document puts them in the same place.
                (Curve::Arc { center, start, end, .. }, Some(ProjectedCurve::Circle { center: p, radius })) if edge.whole => {
                    let held = |id: u32| g.points.iter().find(|r| r.0 == id).map(|r| r.1)
                        .ok_or_else(|| BuildError::new("The referenced sketch point is missing."));
                    let c = held(center)?;
                    pin(center, p)?;
                    for id in [start, end] {
                        let q = held(id)?;
                        let (dx, dy) = (q[0] - c[0], q[1] - c[1]);
                        let l = dx.hypot(dy);
                        if l <= crate::SMALLEST_LENGTH {
                            return Err(BuildError::new(format!("{} has no place for its arc's ends.", name.description)));
                        }
                        pin(id, [p[0] + dx / l * radius, p[1] + dy / l * radius])?;
                    }
                }
                _ => {
                    return Err(BuildError::new(format!(
                        "{} no longer projects to the same kind of sketch curve.",
                        name.description
                    )))
                }
            }
        }
        for (id, p) in &mut g.points {
            if let Some(q) = pinned.get(id) {
                if replacing.is_some() || (p[0] - q[0]).hypot(p[1] - q[1]) > crate::SMALLEST_LENGTH {
                    *p = *q;
                }
            }
        }
        Ok((pinned, projections))
    }

    fn distance_conflict(&self, id: u32) -> BuildError {
        let label = self
            .dimensions
            .iter()
            .find(|r| r.0 == id)
            .map_or("the distance", |r| r.1.as_str());
        BuildError::new(format!("The part references conflict with {label}."))
    }

    pub(crate) fn path_segments(&self, g: &SketchGeometry) -> Result<Vec<(P2, crate::Segment)>, BuildError> {
        let curves = self
            .path
            .as_ref()
            .ok_or_else(|| BuildError::new("The sweep needs a single connected path."))?;
        curves
            .iter()
            .map(|&(id, forward)| g.path_segment(id, forward))
            .collect()
    }

    pub fn profile(&self, g: &SketchGeometry) -> Result<Profile, BuildError> {
        let outlines = self
            .outlines
            .iter()
            .map(|ids| g.outline(ids))
            .collect::<Result<Vec<_>, _>>()?;
        for o in &outlines {
            o.validate()?
        }
        Ok(Profile { outlines })
    }
}

#[cfg(test)]
mod measurements {
    use super::*;

    #[test]
    fn a_relocated_support_corner_carries_a_nearly_singular_profile_as_one_piece() {
        use Constraint::*;
        let line = |a, b| Curve::Line { a, b };
        let g = SketchGeometry {
            points: vec![(1, [-15., 0.]), (2, [-15., 12.]), (3, [-15., 12.]), (4, [15., 12.]),
                         (5, [15., 32.]), (6, [-15., 32.]), (7, [0., 32.]), (8, [0., 0.])],
            curves: vec![(1, line(1, 2)), (2, line(3, 4)), (3, line(4, 5)), (5, line(6, 3)),
                         (6, Curve::Arc { center: 7, start: 5, end: 6, clockwise: false })],
            constraints: vec![(1, Horizontal(2)), (2, Vertical(3)), (4, Vertical(5)), (5, Coincident(3, 2)),
                              (6, Length(2, 30.)), (7, Length(3, 20.)), (8, Radius(6, 15.)),
                              (9, PointOn(3, 1)), (10, Tangent(6, 5)), (11, Fix(8)), (12, VerticalPoints(7, 8))],
        };
        let name = PickName::new(vec![crate::SurfaceName {
            item: 1, role: "side".into(), curve: None, parents: vec![],
        }], "support".into());
        let recipe = ReferenceSketch { geometry: g.clone(), origin: None, curves: vec![(1, Some(1), name.clone())],
            sources: vec![], outlines: vec![vec![2, 3, 6, 5]], dimensions: vec![], axis: None, path: None };
        let edge = |height| {
            let [a, b] = [[-15., 0.], [-15., height]];
            ProjectedEdge { name: name.clone(), curve: Some(ProjectedCurve::Line { a, b }),
                source: None, seen_edge_on: false, boundary: true, unique: true, depth: [0.; 2], faces: [0; 2],
                corner_faces: Default::default(), trace: std::sync::Arc::new([a, b]), makers: None, whole: false }
        };
        assert_eq!(recipe.evaluate(&[edge(12.)]).unwrap(), g);
        let carried = recipe.evaluate(&[edge(16.)]).unwrap();
        assert_eq!(&carried.points[2..7], &[(3, [-15., 16.]), (4, [15., 16.]), (5, [15., 36.]), (6, [-15., 36.]), (7, [0., 36.])]);
        let area = |pose| crate::sketch_mesh(&recipe.profile(pose).unwrap(), crate::Plane::Xy).unwrap().area;
        assert!((area(&g) - area(&carried)).abs() < 1e-9);
    }

    #[test]
    fn both_sizes_of_a_support_rim_and_the_radius_of_an_arc_are_read_only() {
        let mut g = SketchGeometry {
            points: vec![(1,[0.,0.]), (2,[4.,0.]), (3,[0.,4.])],
            curves: vec![(1,Curve::Circle {center:1,radius:4.}),
                (2,Curve::Arc {center:1,start:2,end:3,clockwise:false})],
            constraints: vec![(1,Constraint::Diameter(1,6.)), (2,Constraint::Radius(1,3.)),
                (3,Constraint::Radius(2,3.))],
        };
        let held = hold_external(&mut g, &[1,2]);
        assert!(g.constraints.iter().all(|(k,_)| *k>3));
        held.restore(&mut g);
        assert_eq!(g.constraints, [(1,Constraint::Diameter(1,8.)),(2,Constraint::Radius(1,4.)),(3,Constraint::Radius(2,4.))]);
    }
}
