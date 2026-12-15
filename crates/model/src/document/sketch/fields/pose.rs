//! Branches of a relation that an edit must not choose for a follower.
use super::*;
mod held;
use solid_engine::RoundDistanceFrom;

fn delta(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn norm(v: P2) -> f64 {
    v[0].hypot(v[1])
}

#[derive(Clone, Copy)]
pub(in crate::document::sketch) enum Typed {
    Outline(OutlineId),
    Point(PointId),
    Driver(ConstraintId),
}

struct Pose<'a> {
    sketch: &'a Sketch,
    points: BTreeMap<PointId, P2>,
    curves: BTreeMap<CurveId, Curve>,
}

impl<'a> Pose<'a> {
    fn new(sketch: &'a Sketch) -> Self {
        Self {
            sketch,
            points: sketch.points.iter().copied().collect(),
            curves: sketch.curves.iter().copied().collect(),
        }
    }
    fn line(&self, id: CurveId) -> (P2, P2) {
        let (a, b) = self.curves[&id].ends().expect("line ends");
        (self.points[&a], self.points[&b])
    }
    fn direction(&self, id: CurveId) -> P2 {
        let (a, b) = self.line(id);
        delta(b, a)
    }
    fn side(&self, p: PointId, id: CurveId) -> f64 {
        let (a, b) = self.line(id);
        cross(delta(b, a), delta(self.points[&p], a))
    }
    fn radius(&self, id: CurveId) -> f64 {
        match self.curves[&id] {
            Curve::Circle { radius, .. } => radius,
            Curve::Arc { center, start, .. } => norm(delta(self.points[&start], self.points[&center])),
            Curve::Line { .. } => unreachable!(),
        }
    }

    /// None denotes a connected set of choices, with no side to remember.
    /// Internal round contact also distinguishes which round contains the other.
    fn branch(&self, c: Constraint) -> Option<i8> {
        use Constraint::*;
        let sign = |v: f64| {
            if v > 0. {
                1
            } else if v < 0. {
                -1
            } else {
                0
            }
        };
        Some(match c {
            Fix(_) | Coincident(..) | PointOn(..) | ArcContact(..) | HorizontalPoints(..) | VerticalPoints(..)
            | Equal(..) | Length(..) | Distance(..) | Radius(..) | Diameter(..) | Midpoint(..) | Symmetric(..)
            | TranslationX(..) | TranslationY(..) | OffsetRadius(..) => return None,
            Horizontal(l) => sign(self.direction(l)[0]),
            Vertical(l) => sign(self.direction(l)[1]),
            Parallel(a, b) => sign(dot(self.direction(a), self.direction(b))),
            Perpendicular(a, b) => sign(cross(self.direction(a), self.direction(b))),
            FilletCorner(p, l, q) => {
                let (a, b) = self.curves[&l].ends()?;
                let other = if a == q { b } else { a };
                sign(dot(delta(self.points[&p], self.points[&q]), delta(self.points[&other], self.points[&q])))
            }
            DistanceToLine(p, l, v) | DiameterToLine(p, l, v) => {
                if v == 0. {
                    return None;
                }
                sign(self.side(p, l))
            }
            DistanceToRound(spec, _) => match spec.from {
                RoundDistanceFrom::Point(_) => return None,
                RoundDistanceFrom::Line(l) => sign(self.side(self.curves[&spec.rim].center()?, l)),
            },
            Angle(a, b, v) => {
                if v == 0. || v == 180. {
                    return None;
                }
                let g = self.sketch.geometry();
                if let Some([[p, q], [r, s]]) = g.arc_angle_rays(a, b) {
                    sign(cross(delta(q, p), delta(s, r)))
                } else {
                    // Only a shared corner measures an unsigned interior angle.
                    g.corner_angle_offset(a, b)?;
                    sign(cross(self.direction(a), self.direction(b)))
                }
            }
            Tangent(a, b) | TangentAt(a, b, _) => match (self.curves[&a].center(), self.curves[&b].center()) {
                (Some(p), None) => sign(self.side(p, b)),
                (None, Some(p)) => sign(self.side(p, a)),
                (Some(p), Some(q)) => {
                    let d = norm(delta(self.points[&p], self.points[&q]));
                    let (r, s) = (self.radius(a), self.radius(b));
                    if d > r.max(s) {
                        2
                    } else {
                        sign(r - s)
                    }
                }
                (None, None) => return None,
            },
        })
    }
}

impl Sketch {
    fn typed_members(&self, typed: Typed) -> (BTreeSet<PointId>, BTreeSet<CurveId>) {
        let (ps, cs) = match typed {
            Typed::Point(p) => (vec![p], vec![]),
            Typed::Outline(id) => {
                (vec![], self.outlines.iter().find(|r| r.0 == id).map(|r| r.1.clone()).unwrap_or_default())
            }
            Typed::Driver(id) => {
                self.constraints.iter().find(|r| r.0 == id).map(|r| r.1.operands()).unwrap_or_default()
            }
        };
        let mut points: BTreeSet<_> = ps.into_iter().collect();
        for &l in &cs {
            if let Some(curve) = self.curve(l) {
                points.extend(loops::curve_points(curve));
            }
        }
        (points, cs.into_iter().collect())
    }

    // Offset writes a Parallel followed by the distance of the new
    // line's start to the old line. A measured gap between parallel
    // lines instead writes Distance first. There is no separate recipe.
    fn straight_offsets(&self) -> impl Iterator<Item = (ConstraintId, CurveId, CurveId)> + '_ {
        self.constraints.windows(2).filter_map(|pair| {
            let [(_, Constraint::Parallel(source, copy)), (id, Constraint::DistanceToLine(p, line, _))] = *pair else {
                return None;
            };
            (source == line && self.curve(copy)?.ends()?.0 == p).then_some((id, source, copy))
        })
    }

    pub(super) fn touches_offset(&self, typed: Typed) -> bool {
        let (points, curves) = self.typed_members(typed);
        self.straight_offsets().any(|(_, a, b)| {
            [a, b].into_iter().any(|l| {
                curves.contains(&l)
                    || self.curve(l).is_some_and(|c| loops::curve_points(c).any(|p| points.contains(&p)))
            })
        })
    }

    pub(in crate::document::sketch) fn check_followers(&self, next: &Sketch, typed: Typed) -> Result<(), String> {
        let (points, curves) = self.typed_members(typed);
        let old = Pose::new(self);
        let new = Pose::new(next);
        let moved = |p: &PointId| !points.contains(p) && old.points.get(p) != new.points.get(p);

        let kept: BTreeMap<_, _> = next.constraints.iter().copied().collect();
        for &(key, c) in &self.constraints {
            if kept.get(&key) != Some(&c) {
                continue;
            }
            let Some(before) = old.branch(c) else { continue };
            if new.branch(c) == Some(before) {
                continue;
            }
            let (ps, cs) = c.operands();
            let follower = ps.iter().any(moved)
                || cs.iter().any(|id| {
                    let curve = old.curves[id];
                    loops::curve_points(curve).any(|p| moved(&p))
                        || (!curves.contains(id) && new.curves.get(id) != Some(&curve))
                });
            // At twice the gap the solver can leave a free partner at
            // exactly its old coordinates, on the wrong side. Check that
            // case too. A fixed reference is never a follower.
            let offset = self.straight_offsets().any(|(id, a, b)| {
                id == key
                    && [a, b].into_iter().any(|l| {
                        !curves.contains(&l)
                            && loops::curve_points(old.curves[&l]).any(|p| {
                                !points.contains(&p)
                                    && !self.is_part_point(p)
                                    && !self.constraints.iter().any(|r| r.1 == Constraint::Fix(p))
                            })
                    })
            });
            if follower || offset {
                let name = self.constraint_name(key).unwrap_or_else(|| "A sketch relation".into());
                return Err(format!("{name} would change sides."));
            }
        }
        Ok(())
    }
}

impl Sketch {
    // Predict a nearby solution on the original branch. This is only a
    // starting point. The real edit is always solved at the full request.
    fn predict(
        &self,
        prior: &Sketch,
        typed: Typed,
        edit: &SketchEdit<'_>,
        first: SketchIds,
        scale: f64,
    ) -> Option<Self> {
        if self.outlines != prior.outlines
            || self.points.len() != prior.points.len()
            || self.curves.len() != prior.curves.len()
        {
            return None;
        }
        let mut sample = self.clone();
        let mut small = edit.clone();
        let blend = |a: f64, b: f64| a + (b - a) / scale;
        for ((id, at), (old_id, old)) in sample.points.iter_mut().zip(&prior.points) {
            if id != old_id {
                return None;
            }
            *at = [blend(old[0], at[0]), blend(old[1], at[1])];
        }
        for ((_, curve), (_, old)) in sample.curves.iter_mut().zip(&prior.curves) {
            if let (Curve::Circle { radius: r, .. }, Curve::Circle { radius: s, .. }) = (curve, old) {
                *r = blend(*s, *r);
            }
        }
        match &mut small {
            SketchEdit::Drag(p, target) => {
                let at = prior.point(*p).ok()?;
                *target = [blend(at[0], target[0]), blend(at[1], target[1])];
            }
            SketchEdit::Dimension(id) => {
                let old = prior.constraints.iter().find(|r| r.0 == *id)?.1.dimension_value()?;
                let (_, c) = sample.constraints.iter_mut().find(|r| r.0 == *id)?;
                use Constraint::*;
                match c {
                    Length(_, v)
                    | Distance(_, _, v)
                    | DistanceToLine(_, _, v)
                    | DiameterToLine(_, _, v)
                    | DistanceToRound(_, v)
                    | Radius(_, v)
                    | Diameter(_, v)
                    | Angle(_, _, v) => *v = blend(old, *v),
                    _ => return None,
                }
            }
            _ => (),
        }
        sample.solve(Some(small), first).ok()?;
        prior.check_followers(&sample, typed).ok()?;
        let (typed_points, typed_curves) = prior.typed_members(typed);
        let mut seed = self.clone();
        for (((id, at), (_, p)), (_, q)) in seed.points.iter_mut().zip(&prior.points).zip(&sample.points) {
            if p == q
                || typed_points.contains(id)
                || prior.is_part_point(*id)
                || prior.constraints.iter().any(|r| r.1 == Constraint::Fix(*id))
            {
                continue;
            }
            *at = [p[0] + (q[0] - p[0]) * scale, p[1] + (q[1] - p[1]) * scale];
            solid_engine::check_coordinate(*at).ok()?;
        }
        for (((id, c), (_, old)), (_, solved)) in seed.curves.iter_mut().zip(&prior.curves).zip(&sample.curves) {
            if typed_curves.contains(id) || prior.is_part_curve(*id) {
                continue;
            }
            if let (Curve::Circle { radius: r, .. }, Curve::Circle { radius: p, .. }, Curve::Circle { radius: q, .. }) =
                (c, old, solved)
            {
                *r = p + (q - p) * scale;
                if *r <= 0. || !r.is_finite() {
                    return None;
                }
            }
        }
        Some(seed)
    }

    pub(in crate::document::sketch) fn solve_field(
        &mut self,
        prior: &Sketch,
        typed: Typed,
        edit: Option<SketchEdit<'_>>,
        first: SketchIds,
    ) -> Result<(Profile, Vec<PointId>), String> {
        let Some(edit) = edit else { return self.solve(None, first) };
        let mut trial = self.clone();
        let result = trial.solve(Some(edit.clone()), first);
        let error = match result {
            Ok(answer) => match prior.check_followers(&trial, typed) {
                Ok(()) => {
                    *self = trial;
                    return Ok(answer);
                }
                Err(e) => e,
            },
            Err(e) if prior.touches_offset(typed) => e,
            Err(e) => return Err(e),
        };
        // Retrying never creates an intermediate undo step or settles the
        // sample. A smaller fraction covers large moves across a narrow gap.
        // When the whole loop travels many times the offset, make the
        // last sample smaller than the gap even on a very long move.
        let travel = self.points.iter().zip(&prior.points).map(|(a, b)| norm(delta(a.1, b.1))).fold(0., f64::max);
        let fine = prior
            .constraints
            .iter()
            .filter_map(|&(_, c)| match c {
                Constraint::DistanceToLine(_, _, gap) if gap > 0. => Some(4. * travel / gap),
                _ => None,
            })
            .fold(4096., f64::max);
        for scale in [16., 256., fine] {
            let Some(mut candidate) = self.predict(prior, typed, &edit, first, scale) else { continue };
            if let Ok(answer) = candidate.solve(Some(edit.clone()), first) {
                if prior.check_followers(&candidate, typed).is_ok() {
                    *self = candidate;
                    return Ok(answer);
                }
            }
        }
        if prior.touches_offset(typed) {
            Err(format!("Could not keep the Offset on its original side. {error}"))
        } else {
            Err(error)
        }
    }
}
