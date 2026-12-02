use super::*;

impl Document {
    pub fn sketch_mirror(&mut self, sketch: ItemId, curves: &[CurveId], axis: CurveId) -> Result<Vec<CurveId>, String> {
        let s = self.sketch(sketch).ok_or("Select a sketch.")?;
        if curves.contains(&axis) {
            return Err("Pick the mirror line separately from the curves to copy.".into());
        }
        if !matches!(s.curve(axis), Some(Curve::Line { .. })) {
            return Err("Mirror about a straight line: pick a sketch axis or a centreline, or pick a straight line last.".into());
        }
        let (anchor, unit) = s.line_direction(axis)?;
        let normal = [-unit[1], unit[0]];
        let (u, v) = s.curve(axis).unwrap().ends().unwrap();
        self.sketch_copies(sketch, curves, 2, "Sketch Mirror", true, |s, p, _, ids| {
            let a = s.point(p)?;
            let h = (a[0] - anchor[0]) * normal[0] + (a[1] - anchor[1]) * normal[1];
            if h.abs() <= 1e-9 {
                if p != u && p != v && !s.constraints.iter().any(|(_, c)| *c == Constraint::PointOn(p, axis)) {
                    s.add_constraint(Constraint::PointOn(p, axis), ids)?;
                }
                return Ok(p);
            }
            let reflected = s.copy_point(std::array::from_fn(|j| a[j] - 2. * h * normal[j]), ids)?;
            s.add_constraint(Constraint::Symmetric(p, reflected, axis), ids)?;
            Ok(reflected)
        })
    }
}
