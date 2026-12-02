use super::*;

#[derive(Clone, Copy, Debug)]
pub enum SketchRowDirection {
    X,
    Y,
    Line(CurveId),
}

impl Document {
    pub fn sketch_row(
        &mut self,
        sketch: ItemId,
        curves: &[CurveId],
        count: usize,
        spacing: f64,
        direction: SketchRowDirection,
    ) -> Result<Vec<CurveId>, String> {
        if !spacing.is_finite() || spacing == 0. {
            return Err("Enter a finite, nonzero spacing for the row.".into());
        }
        let unit = match direction {
            SketchRowDirection::X => [1., 0.],
            SketchRowDirection::Y => [0., 1.],
            SketchRowDirection::Line(id) => self.sketch(sketch).ok_or("Select a sketch.")?.line_direction(id)?.1,
        };
        self.sketch_copies(sketch, curves, count, "Sketch Row", false, |s, p, i, ids| {
            let a = s.point(p)?;
            let d = spacing * i as f64;
            let shift = unit.map(|u| u * d);
            let q = s.copy_point([a[0] + shift[0], a[1] + shift[1]], ids)?;
            if let SketchRowDirection::Line(line) = direction {
                let guide = s.guide(p, q, ids)?;
                s.add_constraint(Constraint::Parallel(line, guide), ids)?;
                s.add_constraint(Constraint::Length(guide, d.abs()), ids)?;
            } else {
                s.add_constraint(Constraint::TranslationX(p, q, shift[0]), ids)?;
                s.add_constraint(Constraint::TranslationY(p, q, shift[1]), ids)?;
            }
            Ok(q)
        })
    }

    pub fn sketch_ring(
        &mut self,
        sketch: ItemId,
        curves: &[CurveId],
        count: usize,
        pivot: PointId,
    ) -> Result<Vec<CurveId>, String> {
        let center = self.sketch(sketch).ok_or("Select a sketch.")?.point(pivot)?;
        let mut guide_center = None;
        self.sketch_copies(sketch, curves, count, "Sketch Ring", false, |s, p, i, ids| {
            if p == pivot {
                return Ok(p);
            }
            let a = s.point(p)?;
            let (x, y) = (a[0] - center[0], a[1] - center[1]);
            if x.hypot(y) <= 1e-9 {
                return Err("The ring centre coincides with a different sketch point.".into());
            }
            let angle = std::f64::consts::TAU * i as f64 / count as f64;
            let (sin, cos) = angle.sin_cos();
            let q = s.copy_point([center[0] + cos * x - sin * y, center[1] + sin * x + cos * y], ids)?;
            if i * 2 == count {
                let diameter = s.guide(p, q, ids)?;
                s.add_constraint(Constraint::Midpoint(pivot, diameter), ids)?;
            } else {
                // Datum points belong only to their fixed axes/origin. Give the
                // radial guides one ordinary vertex constrained to the selected datum.
                let pole = if s.is_datum_point(pivot) {
                    if let Some(point) = guide_center { point } else {
                        let point = s.copy_point(center, ids)?;
                        s.add_constraint(Constraint::Coincident(point, pivot), ids)?;
                        guide_center = Some(point);
                        point
                    }
                } else { pivot };
                let base = s.curves.iter().find_map(|&(id, c)| {
                    (s.is_construction(id) && c == (Curve::Line { a: pole, b: p })).then_some(id)
                });
                let base = match base {
                    Some(id) => id,
                    None => s.guide(pole, p, ids)?,
                };
                let ray = s.guide(pole, q, ids)?;
                s.add_constraint(Constraint::Equal(base, ray), ids)?;
                let degrees = angle.to_degrees();
                s.add_constraint(Constraint::Angle(base, ray, degrees.min(360. - degrees)), ids)?;
            }
            Ok(q)
        })
    }
}
