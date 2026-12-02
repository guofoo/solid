//! A construction diagonal gives the centre a lasting, solvable relationship to the corners.
use super::*;

impl Document {
    pub fn sketch_centre_rectangle(
        &mut self,
        sketch: ItemId,
        center: P2,
        size: P2,
        shared: Option<PointId>,
        fix_origin: bool,
        corner: &[DrawRelation],
    ) -> Result<OutlineId, String> {
        let outline = Outline::Rect { center, size };
        outline.check_input_coordinates(None)?;
        let id = self.new_outline(sketch, |s, id, ids| {
            let center_id = match shared {
                Some(point) => {
                    s.point(point)?;
                    point
                }
                None => s.add_point(center, ids)?,
            };
            s.append_outline(id, &outline, corner, ids, false)?;
            let edges = &s.outlines.last().unwrap().1;
            let a = s.curve(edges[0]).unwrap().ends().unwrap().0;
            let b = s.curve(edges[2]).unwrap().ends().unwrap().0;
            let diagonal = s.add_curve(Curve::Line { a, b }, ids)?;
            s.construction.insert(diagonal);
            s.add_constraint(Constraint::Midpoint(center_id, diagonal), ids)?;
            if fix_origin && center == [0.; 2] && !s.constraints.iter().any(|(_, c)| *c == Constraint::Fix(center_id)) {
                s.add_constraint(Constraint::Fix(center_id), ids)?;
            }
            Ok(())
        })?;
        self.name_last_edit("Centre Rectangle");
        Ok(id)
    }
}

impl Sketch {
    pub(super) fn rectangle_center_point(&self, edges: &[CurveId]) -> Option<PointId> {
        if edges.len() != 4 {
            return None;
        }
        let ends = [self.curve(edges[0])?.ends()?.0, self.curve(edges[2])?.ends()?.0];
        self.constraints.iter().find_map(|(_, c)| {
            let Constraint::Midpoint(p, diagonal) = *c else {
                return None;
            };
            let (a, b) = self.curve(diagonal)?.ends()?;
            (self.is_construction(diagonal) && ([a, b] == ends || [b, a] == ends)).then_some(p)
        })
    }
}
