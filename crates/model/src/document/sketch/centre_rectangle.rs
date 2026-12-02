//! A construction diagonal gives the centre a lasting, solvable relationship to the corners.
use super::*;

impl Document {
    /// Snap targets 0 through 3 are perimeter corners. Target 4 is the
    /// midpoint of the construction diagonal, which represents the first click.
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
            let first_new_point = ids[0];
            let mut perimeter = Vec::new();
            let mut center_links = Vec::new();
            for &relation in corner {
                match relation {
                    DrawRelation::Coincident(4,p) => center_links.push(DrawRelation::Coincident(0,p)),
                    DrawRelation::PointOn(4,c) => center_links.push(DrawRelation::PointOn(0,c)),
                    other => perimeter.push(other),
                }
            }
            let center_id = match shared {
                Some(point) => {
                    s.point(point)?;
                    point
                }
                None => s.add_point(center, ids)?,
            };
            s.append_outline(id, &outline, &perimeter, ids, false)?;
            let edges = &s.outlines.last().unwrap().1;
            let a = s.curve(edges[0]).unwrap().ends().unwrap().0;
            let b = s.curve(edges[2]).unwrap().ends().unwrap().0;
            let diagonal = s.guide(a, b, ids)?;
            s.add_constraint(Constraint::Midpoint(center_id, diagonal), ids)?;
            s.draw_relations(&[], &[center_id], &center_links, first_new_point, ids)?;
            if center_links.is_empty() && fix_origin && center == [0.; 2] && !s.constraints.iter().any(|(_, c)| *c == Constraint::Fix(center_id)) {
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
