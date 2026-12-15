//! Properties edits use the ordinary sketch transaction and its final, settled pose.
use super::*;

impl Document {
    /// A field supplies corners in order, even if a coordinate happens to be
    /// that of a different old corner. Only a change of topology replaces sides.
    pub fn sketch_outline_field(
        &mut self,
        sketch: ItemId,
        id: OutlineId,
        outline: &Outline,
        accept: impl FnOnce(&Outline) -> bool,
    ) -> Result<bool, String> {
        self.set_outline_checked(sketch, id, outline, true, accept)
    }

    pub(super) fn set_outline_checked(
        &mut self,
        sketch: ItemId,
        id: OutlineId,
        outline: &Outline,
        ordered: bool,
        accept: impl FnOnce(&Outline) -> bool,
    ) -> Result<bool, String> {
        if self.sketch(sketch).is_some_and(|s| {
            s.outlines.iter().find(|r| r.0 == id).is_some_and(|r| r.1.iter().any(|&c| s.is_part_curve(c)))
        }) {
            return Err("This outline follows the part. Release the reference before changing its size.".into());
        }
        outline.check_input_coordinates(self.sketch_outline(sketch, id).as_ref())?;
        let preference = self.sketch(sketch).and_then(|s| {
            if !matches!(outline, Outline::Circle { .. }) {
                return None;
            }
            let (_, edges) = s.outlines.iter().find(|(key, _)| *key == id)?;
            let [curve] = edges[..] else { return None };
            Some(SketchEdit::RetypeCircle(curve, s.curve(curve)?.center()?))
        });
        self.edit_sketch_checked(
            sketch,
            preference,
            |s, ids| s.set_outline(id, outline, ids, ordered),
            |prior, candidate| {
                if ordered {
                    // Only Corners may change topology. Even there, do not
                    // discard a dimension or snap with a removed side.
                    if matches!(outline, Outline::Path { .. })
                        && (candidate.constraints != prior.constraints || candidate.datums != prior.datums)
                    {
                        return Err("Changing those corners would remove or change a constraint.".into());
                    }
                    let actual = candidate.typed_outline(id).ok_or("The outline would be lost.")?;
                    if !accept(&actual) {
                        return Err("The sketch cannot take that shape.".into());
                    }
                }
                Ok(())
            },
        )
        .map(|(_, changed)| changed)
    }

    /// Use the same anchors and drag as the pointer. A typed coordinate, unlike
    /// the pointer, cannot commit a partial move or turn a rectangle into a path.
    pub fn sketch_point_field(
        &mut self,
        sketch: ItemId,
        point: PointId,
        target: P2,
        accept: impl FnOnce(P2) -> bool,
    ) -> Result<(), String> {
        if self.sketch(sketch).is_some_and(|s| s.is_part_point(point)) {
            return Err("This point follows the part.".into());
        }
        self.edit_sketch_checked(
            sketch,
            Some(SketchEdit::Drag(point, target)),
            |_, _| Ok(()),
            |prior, candidate| {
                if !accept(candidate.point(point)?) {
                    return Err("The constraints prevent that move.".into());
                }
                for &(id, ref edges) in &prior.outlines {
                    if prior.rectangles.contains(&id)
                        && edges
                            .iter()
                            .any(|&c| prior.curve(c).is_some_and(|c| loops::curve_points(c).any(|p| p == point)))
                        && matches!(prior.typed_outline(id), Some(Outline::Rect { .. }))
                        && !matches!(candidate.typed_outline(id), Some(Outline::Rect { .. }))
                    {
                        return Err("That move would skew the rectangle.".into());
                    }
                }
                Ok(())
            },
        )
        .map(|_| ())
    }
}

impl Sketch {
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
