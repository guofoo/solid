//! Properties edits use the ordinary sketch transaction and its final, settled pose.
use super::*;
mod pose;
pub(super) use pose::Typed;

impl Document {
    /// A field supplies corners in order, even if a coordinate happens to be
    /// that of a different old corner. Only a change of topology replaces sides.
    pub fn sketch_outline_field(
        &mut self,
        sketch: ItemId,
        id: OutlineId,
        outline: &Outline,
        accept: impl Fn(&Outline) -> bool,
    ) -> Result<bool, String> {
        self.set_outline_checked(sketch, id, outline, true, accept)
    }

    pub(super) fn set_outline_checked(
        &mut self,
        sketch: ItemId,
        id: OutlineId,
        outline: &Outline,
        ordered: bool,
        accept: impl Fn(&Outline) -> bool,
    ) -> Result<bool, String> {
        if self.sketch(sketch).is_some_and(|s| {
            s.outlines.iter().find(|r| r.0 == id).is_some_and(|r| r.1.iter().any(|&c| s.is_part_curve(c)))
        }) {
            return Err("This outline follows the part. Release the reference before changing its size.".into());
        }
        let old = self.sketch_outline(sketch, id);
        outline.check_input_coordinates(old.as_ref())?;
        let s = self.sketch(sketch).ok_or("The selected item is not a sketch.")?;
        let size = old.as_ref().filter(|_| ordered).and_then(|old| s.size_field(id, old, outline));
        let resizing = size.is_some();
        let seed;
        let (outline, preference) = if let Some((placed, curve, points)) = size {
            placed.check_input_coordinates(old.as_ref())?;
            seed = placed;
            (&seed, Some(SketchEdit::Size(curve, points)))
        } else {
            let circle = s.outlines.iter().find(|(key, _)| *key == id).and_then(|(_, edges)| {
                let [curve] = edges[..] else { return None };
                Some(SketchEdit::RetypeCircle(curve, s.curve(curve)?.center()?))
            });
            (outline, circle.filter(|_| matches!(outline, Outline::Circle { .. })))
        };
        let try_edit = |doc: &mut Self, preference| {
            let held = matches!(preference, Some(SketchEdit::Corners(_)));
            doc.edit_sketch_checked(
                sketch,
                ordered.then_some(Typed::Outline(id)),
                preference,
                |s, ids| s.set_outline(id, outline, ids, ordered),
                |prior, candidate| {
                    if ordered {
                        // Only Corners may change topology. Even there, do not
                        // discard a dimension or snap with a removed side.
                        if matches!(outline, Outline::Path { .. })
                            && (candidate.constraints != prior.constraints
                                || candidate.datums != prior.datums
                                || !prior.keeps_recipe(candidate, id))
                        {
                            return Err("Changing those corners would remove or change a constraint.".into());
                        }
                        let actual = candidate.typed_outline(id).ok_or("The outline would be lost.")?;
                        if !accept(&actual) || (held && !prior.keeps_construction(candidate, id)) {
                            return Err("The sketch cannot take that shape.".into());
                        }
                    }
                    Ok(())
                },
            )
            .map(|(_, changed)| changed)
        };

        // Try the ordinary solve first. It can adjust rounded coordinates
        // within field precision, including slanted sides and equal lengths.
        let ordinary = try_edit(self, preference);
        if ordinary.is_ok() || !ordered {
            return ordinary;
        }
        let hold = match outline {
            Outline::Path { .. } => true,
            Outline::Rect { .. } => !resizing && self.sketch(sketch).unwrap().touches_offset(Typed::Outline(id)),
            Outline::Circle { .. } => false,
        };
        if hold {
            try_edit(self, Some(SketchEdit::Corners(id)))
        } else {
            ordinary
        }
    }

    /// Use the same drag and anchors as the pointer, but require the typed
    /// coordinate. Return whether a rectangle became a path in Properties.
    pub fn sketch_point_field(
        &mut self,
        sketch: ItemId,
        point: PointId,
        target: P2,
        accept: impl FnOnce(P2) -> bool,
    ) -> Result<bool, String> {
        if self.sketch(sketch).is_some_and(|s| s.is_part_point(point)) {
            return Err("This point follows the part.".into());
        }
        let mut became_path = false;
        self.edit_sketch_checked(
            sketch,
            Some(Typed::Point(point)),
            Some(SketchEdit::Drag(point, target)),
            |_, _| Ok(()),
            |prior, candidate| {
                if !accept(candidate.point(point)?) {
                    return Err("The constraints prevent that move.".into());
                }
                became_path = prior.outlines.iter().any(|(id, edges)| {
                    prior.rectangles.contains(id)
                        && edges
                            .iter()
                            .any(|&c| prior.curve(c).is_some_and(|c| loops::curve_points(c).any(|p| p == point)))
                        && matches!(prior.typed_outline(*id), Some(Outline::Rect { .. }))
                        && matches!(candidate.typed_outline(*id), Some(Outline::Path { .. }))
                });
                Ok(())
            },
        )?;
        Ok(became_path)
    }
}

impl Sketch {
    fn keeps_recipe(&self, next: &Self, id: OutlineId) -> bool {
        if self.patterns != next.patterns {
            return false;
        }
        let Some((_, edges)) = self.outlines.iter().find(|r| r.0 == id) else { return false };
        if next.outlines.iter().any(|r| r.0 == id && &r.1 == edges) {
            return true;
        }
        // Mirror stores point pairs, Offset uses parallel sides and
        // distances or linked radii. No new side may escape those links.
        let points: BTreeSet<_> = edges.iter().filter_map(|&e| self.curve(e)).flat_map(loops::curve_points).collect();
        !self.touches_offset(Typed::Outline(id))
            && !self.constraints.iter().any(|&(_, c)| match c {
                Constraint::Symmetric(a, b, _) => points.contains(&a) != points.contains(&b),
                Constraint::OffsetRadius(a, b, _) => edges.contains(&a) || edges.contains(&b),
                _ => false,
            })
    }

    pub(super) fn solve_corners(&mut self, id: OutlineId, first: u64) -> Result<(Profile, Vec<PointId>), String> {
        // Read the loop after retyping. A linked loop or a fillet's original
        // corner must stay free. Shared centres only need one hold.
        let (_, edges) = self.outlines.iter().find(|(key, _)| *key == id).ok_or("Missing outline.")?;
        let mut vertices = BTreeSet::new();
        let mut centers = BTreeSet::new();
        for &edge in edges {
            let curve = self.curve(edge).ok_or("Missing side.")?;
            vertices.insert(curve.ends().ok_or("Expected a line or arc.")?.0);
            centers.extend(curve.center());
        }
        let mut held: Vec<_> = vertices.iter().copied().collect();
        let n = held.len();
        held.extend(centers.difference(&vertices));
        let solve =
            |s: &mut Sketch, points: &[PointId]| s.solve_with(false, |g| g.solve_edit_holding(first, points, None));
        // A through-point rounded to field precision can reconstruct a
        // slightly different centre. Let the permanent relations recover it
        // with every vertex held. The full tuple still has to match.
        if held.len() != n {
            let mut trial = self.clone();
            if let Ok(profile) = solve(&mut trial, &held) {
                *self = trial;
                return Ok((profile, held));
            }
        }
        let profile = solve(self, &held[..n])?;
        Ok((profile, held))
    }

    /// The temporary hold takes its measure from the seeded line or circle.
    /// A fixed corner cannot be reseeded. Place the entire rectangle from
    /// that corner, even when its H/V relations have been removed. All other
    /// holds (including a point on a line) are left to the solver.
    fn size_field(&self, id: OutlineId, old: &Outline, wanted: &Outline) -> Option<(Outline, CurveId, Vec<PointId>)> {
        let (_, edges) = self.outlines.iter().find(|(key, _)| *key == id)?;
        match (old, wanted) {
            (Outline::Circle { radius: a, .. }, Outline::Circle { radius: b, .. }) if a != b => {
                let [curve] = edges[..] else { return None };
                Some((wanted.clone(), curve, vec![self.curve(curve)?.center()?]))
            }
            (Outline::Rect { center, size: prior }, Outline::Rect { size, .. }) => {
                let axis = (0..2).find(|&i| size[i] != prior[i])?;
                let mut corners = vec![];
                let mut side = None;
                for &edge in edges {
                    let (a, b) = self.curve(edge)?.ends()?;
                    corners.push(a);
                    if (self.point(a).ok()?[axis] - self.point(b).ok()?[axis]).abs() > prior[axis] / 2. {
                        side = Some(edge);
                    }
                }
                let fixed = |p| self.is_part_point(p) || self.constraints.iter().any(|&(_, c)| c == Constraint::Fix(p));
                let mut center = *center;
                for &p in &corners {
                    let tied = self.constraints.iter().any(|&(_, c)| match c {
                        Constraint::Coincident(a, b) => a == p && fixed(b) || b == p && fixed(a),
                        _ => false,
                    });
                    if fixed(p) || tied {
                        let at = self.point(p).ok()?[axis];
                        center[axis] = at + (size[axis] / 2.).copysign(center[axis] - at);
                        break;
                    }
                }
                Some((Outline::Rect { center, size: *size }, side?, corners))
            }
            _ => None,
        }
    }

    /// Names for a field receipt. These are the local relations, not a claim
    /// that the solver proved a minimal conflicting set.
    pub fn field_holds(&self, outline: Option<OutlineId>, point: Option<PointId>) -> String {
        let mut points: BTreeSet<_> = point.into_iter().collect();
        let mut curves = BTreeSet::new();
        for (id, edges) in &self.outlines {
            if Some(*id) == outline {
                points.extend(self.rectangle_center_point(edges));
                for &edge in edges {
                    curves.insert(edge);
                    if let Some(c) = self.curve(edge) {
                        points.extend(loops::curve_points(c));
                    }
                }
            }
        }
        if let Some(p) = point {
            curves
                .extend(self.curves.iter().filter_map(|&(id, c)| loops::curve_points(c).any(|q| q == p).then_some(id)));
        }
        let mut holds = Vec::new();
        let mut directions = Vec::new();
        for &(id, c) in &self.constraints {
            let (ps, cs) = c.operands();
            if !ps.iter().any(|p| points.contains(p)) && !cs.iter().any(|c| curves.contains(c)) {
                continue;
            }
            if self.is_reference_dimension(c) {
                continue;
            }
            let Some(mut label) = self.constraint_label(id, c) else {
                continue;
            };
            if let Constraint::PointOn(p, _) = c {
                if self.constraints.iter().any(|&(_, c)| c == Constraint::Fix(p)) {
                    label.push_str(&format!(" ({} fixed)", self.point_name(p)));
                }
            }
            if let Constraint::Coincident(a, b) = c {
                if let Some(fixed) = [a, b].into_iter().find(|p| {
                    !points.contains(p)
                        && !self.is_datum_point(*p)
                        && self.constraints.iter().any(|&(_, c)| c == Constraint::Fix(*p))
                }) {
                    label.push_str(&format!(" ({} fixed)", self.point_name(fixed)));
                }
            }
            if ps.iter().any(|&p| self.is_part_point(p)) || cs.iter().any(|&c| self.is_part_curve(c)) {
                label.push_str(" on the part");
            }
            if matches!(c, Constraint::Horizontal(_) | Constraint::Vertical(_)) {
                directions.push(label);
            } else {
                holds.push(label);
            }
        }
        if holds.is_empty() {
            holds = directions;
        }
        holds.join(", ")
    }
}
