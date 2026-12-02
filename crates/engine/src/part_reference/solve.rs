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
}

/// Temporary solver rows. Their IDs never appear among the document's relations.
pub fn hold_external(g: &mut SketchGeometry, curves: &[CurveId]) {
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
}

impl ReferenceSketch {
    pub fn evaluate(&self, edges: &[ProjectedEdge]) -> Result<SketchGeometry, BuildError> {
        let mut g = self.geometry.clone();
        let mut pinned: HashMap<u32, P2> = HashMap::new();
        for (curve, first, name) in &self.curves {
            let mut candidates = edges.iter().filter(|e| e.name.faces == name.faces);
            let mut literal = candidates.clone().filter(|e| name.ends == e.name.ends);
            let edge = match (literal.next(), literal.next()) {
                (Some(e), None) => Some(e),
                (None, None) if name.ends.is_empty() => {
                    match (candidates.next(), candidates.next()) {
                        (Some(e), None) => Some(e),
                        _ => None,
                    }
                }
                _ => None,
            }
            .ok_or_else(|| {
                BuildError::new(format!(
                    "{} is gone or has split. Pick its replacement or release the reference.",
                    name.description
                ))
            })?;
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
            let reversed = model.ends().is_some_and(|e| Some(e.0) != *first);
            let oriented = match edge.curve {
                Some(ProjectedCurve::Line { a, b }) if reversed => {
                    Some(ProjectedCurve::Line { a: b, b: a })
                }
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
                (
                    Curve::Circle { center, .. },
                    Some(ProjectedCurve::Circle { center: p, radius }),
                ) => {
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
        for (p, at) in &mut g.points {
            if pinned.contains_key(p) || g.constraints.iter().any(|r| r.1 == Constraint::Fix(*p)) {
                continue;
            }
            let mut lines = drivers.iter().filter(|r| r.0 == *p).map(|r| r.2);
            if let Some(a) = lines.next() {
                *at = lines.find_map(|b| a.meet(b)).unwrap_or_else(|| a.foot(*at));
            }
        }
        hold_external(&mut g, &self.curves.iter().map(|r| r.0).collect::<Vec<_>>());
        let solved = g.inspect(None).map_err(|err| {
            let names = self
                .dimensions
                .iter()
                .filter(|(id, _)| err.failing.contains(id))
                .map(|r| r.1.as_str())
                .collect::<Vec<_>>();
            let names = if names.is_empty() {
                self.dimensions.iter().map(|r| r.1.as_str()).collect()
            } else {
                names
            };
            if names.is_empty() {
                BuildError::new(format!(
                    "The sketch cannot follow its part references. {}",
                    err.message
                ))
            } else {
                BuildError::new(format!(
                    "The part references conflict with {}.",
                    names.join(", ")
                ))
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
                let label = self
                    .dimensions
                    .iter()
                    .find(|r| r.0 == id)
                    .map_or("the distance", |r| r.1.as_str());
                return Err(BuildError::new(format!(
                    "The part references conflict with {label}."
                )));
            }
        }
        g.constraints.truncate(self.geometry.constraints.len());
        Ok(g)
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
