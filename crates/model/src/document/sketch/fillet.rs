use super::{
    loops::{curve_points, uses_removed},
    *,
};
use std::collections::HashSet;

impl Document {
    /// Round the directed line-line joint at corner, retaining both line ids and their relations.
    pub fn sketch_fillet(&mut self, sketch: ItemId, corner: PointId, radius: f64) -> Result<CurveId, String> {
        self.edit_sketch(sketch, Some(SketchEdit::NewGeometry), |s, ids| s.fillet(corner, radius, None, ids))
            .map(|(arc, _)| arc)
    }
    pub fn sketch_fillet_corners(&mut self, sketch: ItemId, corners: &[PointId], radius: f64) -> Result<CurveId, String> {
        if let [corner] = corners { return self.sketch_fillet(sketch, *corner, radius); }
        self.edit_sketch(sketch, Some(SketchEdit::NewGeometry), |s, ids| {
            let first_new = ids[2];
            let mut first = None;
            for (i, &corner) in corners.iter().enumerate() {
                let refusal = |reason: String| format!("Corner {} (Point {corner}): {reason}", i + 1);
                let arc = s.fillet(corner, radius, first, ids).map_err(&refusal)?;
                // The trimmed pose must already satisfy the sketch. A free solve could
                // restore a dimensioned side by moving its opposite end.
                let held = s.points.iter().map(|&(p, _)| p).collect::<Vec<_>>();
                s.solve_with(false, |g| g.solve_edit_holding(first_new, &held, None)).map_err(refusal)?;
                first.get_or_insert(arc);
            }
            first.ok_or_else(|| "Pick a corner to round.".to_owned())
        }).map(|(arc, _)| arc)
    }
}

impl Sketch {
    fn fillet(&mut self, corner: PointId, radius: f64, equal_to: Option<CurveId>, ids: &mut SketchIds) -> Result<CurveId, String> {
        if !radius.is_finite() || radius <= 0. {
            return Err("A sketch fillet needs a finite, positive radius.".into());
        }
        let p = self.point(corner)?;
        let mut joint = None;
        for (index, (_, edges)) in self.outlines.iter().enumerate() {
            for (i, &next) in edges.iter().enumerate() {
                if self.curve(next).unwrap().ends().is_some_and(|(a, _)| a == corner) {
                    if joint.is_some() {
                        return Err("The corner is shared by more than one outline joint.".into());
                    }
                    joint = Some((index, i, edges[(i + edges.len() - 1) % edges.len()], next));
                }
            }
        }
        let (index, i, prev, next) = joint.ok_or("Pick a corner where two lines of one outline meet.")?;
        let (Some(Curve::Line { a, .. }), Some(Curve::Line { b, .. })) = (self.curve(prev), self.curve(next)) else {
            return Err("A sketch fillet needs two straight lines at the picked corner.".into());
        };
        if self.curves.iter().any(|(id, c)| *id != prev && *id != next && curve_points(*c).any(|p| p == corner)) {
            return Err("Another curve shares this corner. Rounding it would remove their shared point.".into());
        }
        let removed = HashSet::from([corner]);
        let curves = HashSet::new();
        if let Some(&(id, _)) = self.constraints.iter().find(|(_, c)| uses_removed(*c, &removed, &curves)) {
            // Named as the panel lists it; the candidate sketch is discarded on refusal.
            self.assign_names()?;
            let name = self.constraint_name(id).unwrap_or_else(|| format!("Constraint {id}"));
            return Err(format!("{name} holds the corner. Delete that constraint before rounding the corner."));
        }

        let direction = |q: P2| {
            let (x, y) = (q[0] - p[0], q[1] - p[1]);
            let len = x.hypot(y);
            ([x / len, y / len], len)
        };
        let (u, lu) = direction(self.point(a)?);
        let (v, lv) = direction(self.point(b)?);
        let cross = u[0] * v[1] - u[1] * v[0];
        if cross.abs() <= 1e-12 {
            return Err("Collinear lines cannot form a rounded corner.".into());
        }
        let dot = u[0] * v[0] + u[1] * v[1];
        // r / tan(half the included angle), avoiding cancellation near a straight corner.
        let setback = if dot < 0. { radius * cross.abs() / (1. - dot) } else { radius * (1. + dot) / cross.abs() };
        if setback >= lu || setback >= lv {
            return Err("The fillet radius is too large for the adjoining lines.".into());
        }
        let tangency = |dir: P2| [p[0] + dir[0] * setback, p[1] + dir[1] * setback];
        let t = tangency(u);
        let offset = radius * cross.signum();
        let center = self.add_point([t[0] - u[1] * offset, t[1] + u[0] * offset], ids)?;
        let start = self.add_point(t, ids)?;
        let end = self.add_point(tangency(v), ids)?;
        let arc = self.add_curve(Curve::Arc { center, start, end, clockwise: cross > 0. }, ids)?;
        for (id, line) in &mut self.curves {
            if *id == prev {
                *line = Curve::Line { a, b: start };
            }
            if *id == next {
                *line = Curve::Line { a: end, b };
            }
        }
        // The trimmed lines no longer share a vertex. Keep their driving angle on the
        // same geometric branch under the separate-line (directed) convention.
        for (_, relation) in &mut self.constraints {
            if let Constraint::Angle(a, b, value) = relation {
                let turn = if (*a, *b) == (prev, next) {
                    -cross
                } else if (*a, *b) == (next, prev) {
                    cross
                } else {
                    continue;
                };
                *value = (180. - *value).copysign(turn).rem_euclid(360.);
            }
        }
        self.points.retain(|(id, _)| *id != corner);
        self.outlines[index].1.insert(i, arc);
        self.rectangles.remove(&self.outlines[index].0);
        let size = equal_to.map_or(Constraint::Radius(arc, radius), |first| Constraint::Equal(first, arc));
        for relation in
            [Constraint::Tangent(prev, arc), Constraint::Tangent(arc, next), size]
        {
            self.add_constraint(relation, ids)?;
        }
        Ok(arc)
    }
}
