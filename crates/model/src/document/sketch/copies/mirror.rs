use super::*;

impl Document {
    pub fn sketch_mirror(&mut self, sketch: ItemId, curves: &[CurveId], axis: CurveId) -> Result<Vec<CurveId>, String> {
        let members: Vec<_> = curves.iter().copied().map(SketchPatternMember::Curve).collect();
        self.sketch_mirror_members(sketch, &members, axis).map(|copies| copies.into_iter().map(|copy| {
            match copy { SketchPatternMember::Curve(id) => id, SketchPatternMember::Point(_) => unreachable!() }
        }).collect())
    }

    pub fn sketch_mirror_members(
        &mut self, sketch: ItemId, members: &[SketchPatternMember], axis: CurveId,
    ) -> Result<Vec<SketchPatternMember>, String> {
        let s = self.sketch(sketch).ok_or("Select a sketch.")?;
        if members.contains(&SketchPatternMember::Curve(axis)) {
            return Err("Pick the mirror line separately from the curves to copy.".into());
        }
        if members.is_empty() { return Err("Pick curves or free-standing points to mirror.".into()); }
        if !matches!(s.curve(axis), Some(Curve::Line { .. })) {
            return Err("Mirror about a straight line: pick a sketch axis or a centreline, or pick a straight line last.".into());
        }
        let (anchor, unit) = s.line_direction(axis)?;
        let normal = [-unit[1], unit[0]];
        let (u, v) = s.curve(axis).unwrap().ends().unwrap();
        let mut curves = BTreeSet::new();
        let mut seeds = BTreeSet::new();
        let free: BTreeSet<_> = s.free_points().into_iter().map(|(p, _)| p).collect();
        for &member in members {
            match member {
                SketchPatternMember::Curve(id) => { curves.insert(id); }
                SketchPatternMember::Point(id) if free.contains(&id) => { seeds.insert(id); }
                SketchPatternMember::Point(_) => return Err("Pick free-standing points to mirror. For a corner or centre, pick its curve.".into()),
            }
        }
        let originals = if curves.is_empty() { vec![] } else { s.pattern_originals(&curves.into_iter().collect::<Vec<_>>())? };
        let vertices: BTreeSet<_> = originals.iter().flat_map(|(_, c)| loops::curve_points(*c))
            .chain(seeds.iter().copied()).collect();
        let (copied, _) = self.edit_sketch(sketch, Some(SketchEdit::NewGeometry), |s, ids| {
            let mut points = BTreeMap::new();
            for p in vertices {
                let a = s.point(p)?;
                let h = (a[0] - anchor[0]) * normal[0] + (a[1] - anchor[1]) * normal[1];
                if h.abs() <= 1e-9 {
                    if seeds.contains(&p) {
                        return Err("A point on the mirror line would make a second hole at the same position. Pick a point off the line.".into());
                    }
                    if p != u && p != v && !s.constraints.iter().any(|(_, c)| *c == Constraint::PointOn(p, axis)) {
                        s.add_constraint(Constraint::PointOn(p, axis), ids)?;
                    }
                    points.insert(p, p);
                    continue;
                }
                let reflected = s.copy_point(std::array::from_fn(|j| a[j] - 2. * h * normal[j]), ids)?;
                s.add_constraint(Constraint::Symmetric(p, reflected, axis), ids)?;
                points.insert(p, reflected);
            }
            let curves = s.copy_curves(&originals, &points, true, ids)?;
            Ok(curves.into_iter().map(SketchPatternMember::Curve).chain(
                seeds.into_iter().map(|seed| SketchPatternMember::Point(points[&seed]))
            ).collect())
        })?;
        self.name_last_edit("Sketch Mirror");
        Ok(copied)
    }
}
