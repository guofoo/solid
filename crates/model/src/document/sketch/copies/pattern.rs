use super::*;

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
    /// Older files store the links of a row but no editable group. Recognize
    /// the original pair of relations and the corresponding drawing curve.
    pub fn is_legacy_row_curve(&self, id: CurveId) -> bool {
        let Some(curve) = self.curve(id) else { return false; };
        if self.is_construction(id) || self.sketch_pattern(id).is_some() { return false; }
        let links: BTreeSet<_> = self.constraints.windows(2).filter_map(|pair| {
            let [(first, x), (second, y)] = pair else { return None; };
            if first.checked_add(1) != Some(*second) { return None; }
            match (*x, *y) {
                (Constraint::TranslationX(a, b, _), Constraint::TranslationY(p, q, _))
                    if (a, b) == (p, q) => Some((a, b)),
                (Constraint::Angle(_, guide, 0. | 180.), Constraint::Length(sized, _))
                    if guide == sized && self.guides.contains(&guide) => self.curve(guide)?.ends(),
                _ => None,
            }
        }).collect();
        !links.is_empty() && self.curves.iter().any(|&(other, copy)| {
            if other == id || self.is_construction(other)
                || std::mem::discriminant(&curve) != std::mem::discriminant(&copy) {
                return false;
            }
            let pairs = || loops::curve_points(curve).zip(loops::curve_points(copy));
            pairs().all(|pair| links.contains(&pair))
                || pairs().all(|(a, b)| links.contains(&(b, a)))
        })
    }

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
