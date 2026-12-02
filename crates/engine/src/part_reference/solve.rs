use super::{PartLine, ProjectedCurve, ProjectedEdge};
use crate::{BuildError, Constraint, Curve, CurveId, PickName, Profile, SketchGeometry, P2};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceSketch {
    pub geometry: SketchGeometry,
    pub curves: Vec<(CurveId, Option<u32>, PickName)>,
    pub outlines: Vec<Vec<CurveId>>,
    pub dimensions: Vec<(u32, String)>,
    pub axis: Option<CurveId>,
    pub path: Option<Vec<(CurveId, bool)>>,
}

impl Constraint {
    /// A single-curve size is a measurement when the curve belongs to the support.
    pub fn sized_curve(self) -> Option<CurveId> {
        match self {
            Self::Length(id, _) | Self::Radius(id, _) | Self::Diameter(id, _) => Some(id),
            _ => None,
        }
    }
}

fn measured_size(g: &SketchGeometry, c: Constraint) -> Option<Constraint> {
    let id = c.sized_curve()?;
    let curve = g.curves.iter().find(|r| r.0 == id)?.1;
    let distance = |a, b| {
        let point = |id| g.points.iter().find(|r| r.0 == id).map(|r| r.1);
        let (a,b) = (point(a)?,point(b)?);
        Some((a[0]-b[0]).hypot(a[1]-b[1]))
    };
    match (c, curve) {
        (Constraint::Length(..), Curve::Line {a,b}) => Some(Constraint::Length(id, distance(a,b)?)),
        (Constraint::Radius(..), Curve::Arc {center,start,..}) => Some(Constraint::Radius(id, distance(center,start)?)),
        (Constraint::Radius(..), Curve::Circle {radius,..}) => Some(Constraint::Radius(id,radius)),
        (Constraint::Diameter(..), Curve::Circle {radius,..}) => Some(Constraint::Diameter(id,2.*radius)),
        _ => None,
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
    let mut held = HeldExternal { driving_rows: g.constraints.len(), measures: Vec::new() };
    if curves.is_empty() {
        return held;
    }
    for (i, &(id, c)) in g.constraints.iter().enumerate() {
        if c.sized_curve().is_some_and(|k| curves.contains(&k)) {
            if let Some(measured) = measured_size(g,c) {
                held.measures.push((i, (id,measured)));
            }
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
        // The sketch solver's distances are unsigned. Preserve the authored side even
        // when a resized edge sweeps past the old centre. Fixed points keep their seed.
        let find = |geom: &SketchGeometry, id| geom.points.iter().find(|r| r.0 == id).map(|r| r.1);
        let mut drivers = Vec::new();
        for &(id, c) in &self.geometry.constraints {
            if let Constraint::DistanceToLine(p, l, length) = c {
                if !self.curves.iter().any(|r| r.0 == l) {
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
            .filter_map(|&(_, relation)| match relation {
                Constraint::PointOn(point, curve) | Constraint::ArcContact(point, curve) => {
                    projections.get(&curve).map(|&(shape, name)| (point, shape, name))
                }
                _ => None,
            })
            .collect();
        for &(p, shape, _) in &on_edges {
            if pinned.contains_key(&p) || g.constraints.iter().any(|r| r.1 == Constraint::Fix(p)) {
                continue;
            }
            if let Some((_, pos)) = g.points.iter_mut().find(|r| r.0 == p) {
                *pos = shape.nearest(*pos);
            }
        }
        for &(point, id, line) in &drivers {
            if (pinned.contains_key(&point) || g.constraints.iter().any(|r| r.1 == Constraint::Fix(point)))
                && find(&g, point).is_some_and(|p| line.distance(p).abs() > 1e-5)
            {
                return Err(self.distance_conflict(id));
            }
        }
        let mut targets = HashMap::new();
        for (p, at) in &g.points {
            if pinned.contains_key(p) || g.constraints.iter().any(|r| r.1 == Constraint::Fix(*p)) {
                continue;
            }
            let mut lines = drivers.iter().filter(|r| r.0 == *p).map(|r| r.2);
            if let Some(a) = lines.next() {
                targets.insert(*p, lines.find_map(|b| a.meet(b)).unwrap_or_else(|| a.foot(*at)));
            }
        }
        super::seed::carry_profiles(&mut g, &targets, &pinned);
        let held = hold_external(&mut g, &self.curves.iter().map(|r| r.0).collect::<Vec<_>>());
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
    fn project_sources<'a>(
        &'a self,
        g: &mut SketchGeometry,
        edges: &[ProjectedEdge],
        replacing: Option<CurveId>,
    ) -> Result<(HashMap<u32, P2>, HashMap<CurveId, (ProjectedCurve, &'a str)>), BuildError> {
        let mut pinned: HashMap<u32, P2> = HashMap::new();
        let mut projections = HashMap::new();
        for (curve, first, name) in &self.curves {
            let mut matches = edges.iter().filter_map(|e| Some((e, e.orientation_for(name)?)));
            let (edge, changed_direction) = match (matches.next(), matches.next()) {
                (Some(edge), None) => edge,
                _ if replacing.is_some_and(|current| current != *curve) => continue,
                (first, _) => {
                    let why = if first.is_some() { "has split" } else { "is gone" };
                    return Err(BuildError::new(format!(
                        "{} {why}. Edit the sketch to replace or release the reference.",
                        name.description
                    )));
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
                (Curve::Circle { center, .. }, Some(ProjectedCurve::Circle { center: p, radius })) => {
                    pin(center, p)?;
                    *model = Curve::Circle { center, radius };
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
                *p = *q;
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
