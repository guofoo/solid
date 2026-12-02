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
        if !spacing.is_finite() {
            return Err("Enter a finite, nonzero spacing for the row.".into());
        }
        if spacing.abs() < solid_engine::SMALLEST_LENGTH {
            return Err(format!(
                "Enter a spacing of at least {:.6} mm for the row: a smaller one puts the copies on the original.",
                solid_engine::SMALLEST_LENGTH,
            ));
        }
        let unit = match direction {
            SketchRowDirection::X => [1., 0.],
            SketchRowDirection::Y => [0., 1.],
            SketchRowDirection::Line(id) => self.sketch(sketch).ok_or("Select a sketch.")?.line_direction(id)?.1,
        };
        let mut row_angles = BTreeMap::new();
        self.sketch_copies(sketch, curves, count, "Sketch Row", false, |s, p, i, ids| {
            let a = s.point(p)?;
            let d = spacing * i as f64;
            let shift = unit.map(|u| u * d);
            let q = s.copy_point([a[0] + shift[0], a[1] + shift[1]], ids)?;
            if let SketchRowDirection::Line(line) = direction {
                let guide = s.guide(p, q, ids)?;
                // Each instance of a seed vertex has the same directed turn to the guide.
                let angle = if let Some(&angle) = row_angles.get(&p) {
                    angle
                } else {
                    let angle = row_angle(&s.geometry(), line, guide)?;
                    row_angles.insert(p, angle);
                    angle
                };
                s.add_constraint(Constraint::Angle(line, guide, angle), ids)?;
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

// Angle uses the outgoing rays at a shared corner and the stored directions
// elsewhere. Snap the measured angle to the exact parallel or antiparallel value.
fn row_angle(geometry: &SketchGeometry, direction: CurveId, guide: CurveId) -> Result<f64, String> {
    let degrees = geometry
        .line_angle(direction, guide)
        .map_err(|e| e.message)?;
    Ok(if (90. ..270.).contains(&degrees) {
        180.
    } else {
        0.
    })
}

impl Sketch {
    /// v0.25 created each row guide with consecutive Parallel and Length rows.
    /// Take its direction from the saved pose before any edit or part reprojection.
    pub(crate) fn upgrade_row_directions(&mut self) -> Result<(), String> {
        if self.guides.is_empty() { return Ok(()); }
        let mut rows = Vec::new();
        for (i, pair) in self.constraints.windows(2).enumerate() {
            let [(id, Constraint::Parallel(direction, guide)), (next, Constraint::Length(sized, _))] =
                pair
            else {
                continue;
            };
            if guide != sized
                || id.checked_add(1) != Some(*next)
                || !self.guides.contains(guide)
                || self.datum_axis(*guide).is_some()
            {
                continue;
            }
            // A manually constrained centreline or an existing fillet, ring or
            // offset guide is not a row created by this pair of relations.
            let guide_set = std::collections::HashSet::from([*guide]);
            let points = std::collections::HashSet::new();
            if !self.constraints[..i]
                .iter()
                .any(|r| loops::uses_removed(r.1, &points, &guide_set))
            {
                rows.push((i, *direction, *guide));
            }
        }
        if !rows.is_empty() {
            let geometry = self.geometry();
            for (index, direction, guide) in rows {
                self.constraints[index].1 =
                    Constraint::Angle(direction, guide, row_angle(&geometry, direction, guide)?);
            }
        }
        Ok(())
    }
}
