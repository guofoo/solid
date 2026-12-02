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
