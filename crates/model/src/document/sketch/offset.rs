//! Offset the supports of a connected chain, then intersect neighbours to form its new corners.
use super::*;
use intersections::{add, cross, delta, dot, norm, Span, EPS};

struct Edge {
    id: CurveId,
    start: PointId,
    end: PointId,
    curve: Curve, // Oriented along the chain.
    offset: Span,
}

impl Document {
    /// Positive distance goes outside a closed loop or left of the directed open chain.
    pub fn sketch_offset(&mut self, sketch: ItemId, curves: &[CurveId], distance: f64) -> Result<Vec<CurveId>, String> {
        if !distance.is_finite() || distance == 0. {
            return Err("Enter a finite, nonzero offset distance.".into());
        }
        let (new, _) = self.edit_sketch(sketch, Some(SketchEdit::NewGeometry), |s, ids| {
            s.offset(curves, distance, ids)
        })?;
        self.name_last_edit("Sketch Offset");
        Ok(new)
    }
}

impl Sketch {
    /// The drawing chain picked by clicking one of its curves in the Offset tool.
    pub fn offset_chain(&self, picked: CurveId) -> Result<Vec<CurveId>, &'static str> {
        if self.is_construction(picked) || self.curve(picked).is_none() {
            return Err("Click a drawing curve to offset its chain.");
        }
        if matches!(self.curve(picked), Some(Curve::Circle { .. })) {
            return Ok(vec![picked]);
        }
        self.chains_where(|id| !self.is_construction(id)).0.into_iter()
            .find(|chain| chain.edges.iter().any(|&(id, _)| id == picked))
            .map(|chain| chain.edges.into_iter().map(|(id, _)| id).collect())
            .ok_or("That chain branches at a shared point. Select the curves to offset, then press Offset.")
    }


    fn offset(&mut self, curves: &[CurveId], distance: f64, ids: &mut SketchIds) -> Result<Vec<CurveId>, String> {
        if curves.is_empty()
            || curves
                .iter()
                .any(|&id| self.is_construction(id) || self.curve(id).is_none())
        {
            return Err("Pick the drawing curves of one chain or outline to offset.".into());
        }
        if let [id] = *curves {
            if let Some(Curve::Circle { center, radius }) = self.curve(id) {
                if radius + distance <= EPS {
                    return Err("The offset would collapse the circle.".into());
                }
                let copy = self.add_curve(
                    Curve::Circle {
                        center,
                        radius: radius + distance,
                    },
                    ids,
                )?;
                self.add_constraint(Constraint::OffsetRadius(id, copy, distance), ids)?;
                return Ok(vec![copy]);
            }
        }
        let selected: BTreeSet<_> = curves.iter().copied().collect();
        let (mut chains, branched) = self.chains_where(|id| selected.contains(&id));
        if branched || chains.len() != 1 || chains[0].edges.len() != selected.len() {
            return Err("Offset needs one connected, unbranched chain or outline.".into());
        }
        let chain = chains.pop().unwrap();
        let mut edges = Vec::new();
        let mut integral = 0.;
        for (id, forward) in chain.edges {
            let curve = match (self.curve(id).unwrap(), forward) {
                (Curve::Line { a, b }, false) => Curve::Line { a: b, b: a },
                (
                    Curve::Arc {
                        center,
                        start,
                        end,
                        clockwise,
                    },
                    false,
                ) => Curve::Arc {
                    center,
                    start: end,
                    end: start,
                    clockwise: !clockwise,
                },
                (c, _) => c,
            };
            let (start, end) = curve.ends().unwrap();
            let span = Span::new(self, curve)?;
            integral += match span {
                Span::Line { a, u } => cross(a, u),
                Span::Round { c, r, sweep, .. } => cross(c, delta(span.at(1.), span.at(0.))) + r * r * sweep,
            };
            edges.push(Edge {
                id,
                start,
                end,
                curve,
                offset: span,
            });
        }
        let left = if chain.closed && integral > 0. {
            -distance
        } else {
            distance
        };
        for edge in &mut edges {
            match &mut edge.offset {
                Span::Line { a, u } => {
                    let n = [-u[1] / norm(*u), u[0] / norm(*u)];
                    *a = add(*a, n, left);
                }
                Span::Round { r, sweep, .. } => {
                    *r -= left * sweep.signum();
                    if *r <= EPS {
                        return Err("The offset would collapse an arc.".into());
                    }
                }
            }
        }
        let n = edges.len();
        let mut vertices = Vec::new();
        for i in 0..n {
            let next = edges[i].offset;
            let at = if i == 0 && !chain.closed {
                next.at(0.)
            } else {
                let prev = edges[(i + n - 1) % n].offset;
                let nominal = next.at(0.);
                if norm(delta(nominal, prev.at(1.))) <= EPS {
                    nominal
                } else {
                    let original = self.point(edges[i].start)?;
                    prev.support_crossings(next)
                        .into_iter()
                        .min_by(|a, b| norm(delta(*a, original)).total_cmp(&norm(delta(*b, original))))
                        .ok_or("The offset curves do not meet at this corner.")?
                }
            };
            solid_engine::check_coordinate(at)?;
            vertices.push(self.add_point(at, ids)?);
        }
        if !chain.closed {
            let at = edges[n - 1].offset.at(1.);
            solid_engine::check_coordinate(at)?;
            vertices.push(self.add_point(at, ids)?);
        }
        let mut copies = Vec::new();
        for (i, e) in edges.iter().enumerate() {
            let a = vertices[i];
            let b = vertices[(i + 1) % vertices.len()];
            let c = match e.curve {
                Curve::Line { .. } => {
                    if dot(
                        delta(self.point(b)?, self.point(a)?),
                        delta(self.point(e.end)?, self.point(e.start)?),
                    ) <= EPS * EPS
                    {
                        return Err("The offset would collapse or reverse a side.".into());
                    }
                    Curve::Line { a, b }
                }
                Curve::Arc { center, clockwise, .. } => Curve::Arc {
                    center,
                    start: a,
                    end: b,
                    clockwise,
                },
                Curve::Circle { .. } => unreachable!(),
            };
            let new = self.add_curve(c, ids)?;
            copies.push(new);
            match e.offset {
                Span::Line { .. } => {
                    self.add_constraint(Constraint::Parallel(e.id, new), ids)?;
                    self.add_constraint(Constraint::DistanceToLine(a, e.id, distance.abs()), ids)?;
                }
                Span::Round { sweep, .. } => {
                    self.add_constraint(Constraint::OffsetRadius(e.id, new, -left * sweep.signum()), ids)?;
                }
            }
        }
        let supports: Vec<_> = copies
            .iter()
            .map(|&id| Span::new(self, self.curve(id).unwrap()))
            .collect::<Result<_, _>>()?;
        for (i, &a) in supports.iter().enumerate() {
            for (j, &b) in supports[..i].iter().enumerate() {
                if i == j + 1 || (chain.closed && j == 0 && i + 1 == n) {
                    continue;
                }
                if a.support_crossings(b)
                    .into_iter()
                    .any(|p| a.contains(p) && b.contains(p))
                    || [a.at(0.), a.at(1.)].into_iter().any(|p| b.contains(p))
                    || [b.at(0.), b.at(1.)].into_iter().any(|p| a.contains(p))
                {
                    return Err("The offset would cross itself. Choose a smaller distance.".into());
                }
            }
        }
        if !chain.closed {
            self.offset_end(&edges[0], edges[0].start, vertices[0], ids)?;
            self.offset_end(&edges[n - 1], edges[n - 1].end, *vertices.last().unwrap(), ids)?;
        }
        // Collinear sides share an arbitrary point along their supports. Keep that join
        // opposite the old vertex, just as at an open end. Carry a tangent join to its copy.
        for i in if chain.closed { 0..n } else { 1..n } {
            let j = (i + n - 1) % n;
            let (a, b) = (&edges[j], &edges[i]);
            let relation = Constraint::Tangent(a.id, b.id);
            if self
                .constraints
                .iter()
                .any(|(_, c)| *c == relation || *c == Constraint::Tangent(b.id, a.id))
            {
                self.add_constraint(Constraint::Tangent(copies[j], copies[i]), ids)?;
            } else if let (Span::Line { u, .. }, Span::Line { u: v, .. }) = (a.offset, b.offset) {
                if cross(u, v).abs() <= 1e-10 * norm(u) * norm(v) {
                    self.offset_end(b, b.start, vertices[i], ids)?;
                }
            }
        }
        Ok(copies)
    }

    fn offset_end(&mut self, e: &Edge, p: PointId, q: PointId, ids: &mut SketchIds) -> Result<(), String> {
        match e.curve {
            Curve::Line { .. } => {
                let cap = self.guide(p, q, ids)?;
                self.add_constraint(Constraint::Perpendicular(e.id, cap), ids)?;
            }
            Curve::Arc { center, .. } => {
                let radius = self.guide(center, p, ids)?;
                self.add_constraint(Constraint::PointOn(q, radius), ids)?;
            }
            Curve::Circle { .. } => unreachable!(),
        }
        Ok(())
    }
}
