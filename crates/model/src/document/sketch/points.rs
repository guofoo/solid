//! Free-standing points: the positions of a Hole placed by a sketch (N-080).
use super::*;
use super::loops::{curve_points, uses_removed};
use std::collections::HashSet;

impl Sketch {
    /// Points that stand on their own: not an end or centre of any curve (construction curves
    /// included), not a datum, not the corner kept by a sketch fillet and not the centre of a
    /// centre rectangle. In id order, which is the order they were made in.
    pub fn free_points(&self) -> Vec<(PointId, P2)> {
        let patterned: HashSet<_> = self.patterns.iter().flat_map(|p| p.hole_points()).collect();
        let patterned = &patterned;
        let mut used: HashSet<PointId> = self.curves.iter().flat_map(|&(id, c)| {
            curve_points(c).filter(move |p| !self.guides.contains(&id) || !patterned.contains(p))
        }).collect();
        for &(_, c) in &self.constraints {
            match c {
                solid_engine::Constraint::FilletCorner(p, _, _) => { used.insert(p); }
                solid_engine::Constraint::Midpoint(p, guide) if self.guides.contains(&guide) => { used.insert(p); }
                _ => {}
            }
        }
        let mut points: Vec<_> = self.points.iter().copied()
            .filter(|(id, _)| !used.contains(id) && !self.is_datum_point(*id)).collect();
        points.sort_by_key(|p| p.0);
        points
    }
}

impl Document {
    /// A free-standing point, with relations such as a snap to the part. One undo step.
    pub fn sketch_add_point(&mut self, sketch: ItemId, at: P2, relations: &[DrawRelation]) -> Result<PointId, String> {
        solid_engine::check_coordinate(at)?;
        let (id, _) = self.edit_sketch(sketch, Some(SketchEdit::NewGeometry), |s, ids| {
            let first = ids[0];
            let id = s.add_point(at, ids)?;
            s.draw_relations(&[], &[id], relations, first, ids)?;
            Ok(id)
        })?;
        self.name_last_edit("Point");
        Ok(id)
    }

    /// Remove free-standing points and the relations and dimensions on them. One undo step.
    pub fn sketch_remove_points(&mut self, sketch: ItemId, points: &[PointId]) -> Result<(), String> {
        let free: HashSet<_> = self.sketch_hole_points(sketch).into_iter().map(|p| p.0).collect();
        if points.is_empty() || !points.iter().all(|p| free.contains(p)) {
            return Err("Select points that stand on their own.".into());
        }
        let removed: HashSet<_> = points.iter().copied().collect();
        self.edit_sketch(sketch, None, |s, _| {
            s.points.retain(|(p, _)| !removed.contains(p));
            s.constraints.retain(|(_, c)| !uses_removed(*c, &removed, &HashSet::new()));
            Ok(())
        })?;
        Ok(())
    }

}
