//! Copies share vertices within each instance. The relations also apply when the source is edited.
use super::*;

mod mirror;
mod pattern;
mod editable;
pub use editable::{SketchPattern, SketchPatternLayout, SketchPatternMember, SketchRowDirection};
pub(crate) use editable::PatternEntities;

impl Document {
    fn sketch_copies(
        &mut self,
        sketch: ItemId,
        curves: &[CurveId],
        count: usize,
        name: &str,
        reflected: bool,
        mut place: impl FnMut(&mut Sketch, PointId, usize, &mut SketchIds) -> Result<PointId, String>,
    ) -> Result<Vec<CurveId>, String> {
        if !(2..=200).contains(&count) {
            return Err("Enter a count from 2 to 200, including the original.".into());
        }
        let (copied, _) = self.edit_sketch(sketch, Some(SketchEdit::NewGeometry), |s, ids| {
            let unique: Vec<_> = curves.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();
            let originals = s.pattern_originals(&unique)?;
            let mut copies = Vec::new();
            let vertices: BTreeSet<_> = originals.iter().flat_map(|(_, c)| loops::curve_points(*c)).collect();
            for i in 1..count {
                let mut points = BTreeMap::new();
                for &p in &vertices {
                    points.insert(p, place(s, p, i, ids)?);
                }
                copies.extend(s.copy_curves(&originals, &points, reflected, ids)?);
            }
            Ok(copies)
        })?;
        self.name_last_edit(name);
        Ok(copied)
    }
}

impl Sketch {
    fn pattern_originals(&self, curves: &[CurveId]) -> Result<Vec<(CurveId, Curve)>, String> {
        if curves.is_empty() {
            return Err("Pick the curves to copy.".into());
        }
        curves.iter().map(|&id| {
            let curve = self.curve(id).ok_or("A picked curve is missing.")?;
            if self.is_construction(id) {
                return Err("Pick drawing curves to copy.".into());
            }
            Ok((id, curve))
        }).collect()
    }

    pub(super) fn guide(&mut self, a: PointId, b: PointId, ids: &mut SketchIds) -> Result<CurveId, String> {
        let id = self.add_curve(Curve::Line { a, b }, ids)?;
        self.construction.insert(id);
        self.guides.insert(id);
        Ok(id)
    }

    fn copy_point(&mut self, at: P2, ids: &mut SketchIds) -> Result<PointId, String> {
        solid_engine::check_coordinate(at)?;
        self.add_point(at, ids)
    }

    fn line_direction(&self, id: CurveId) -> Result<(P2, P2), String> {
        let Some(Curve::Line { a, b }) = self.curve(id) else {
            return Err("Pick a straight line for the direction.".into());
        };
        let (a, b) = (self.point(a)?, self.point(b)?);
        let delta = [b[0] - a[0], b[1] - a[1]];
        let len = delta[0].hypot(delta[1]);
        if len == 0. {
            return Err("The direction line has no length.".into());
        }
        Ok((a, delta.map(|x| x / len)))
    }

    fn copy_curves(
        &mut self,
        curves: &[(CurveId, Curve)],
        points: &BTreeMap<PointId, PointId>,
        reflected: bool,
        ids: &mut SketchIds,
    ) -> Result<Vec<CurveId>, String> {
        let mut copied = Vec::new();
        for &(id, curve) in curves {
            let copy = match curve {
                Curve::Line { a, b } => Curve::Line {
                    a: points[&a],
                    b: points[&b],
                },
                Curve::Circle { center, radius } => Curve::Circle {
                    center: points[&center],
                    radius,
                },
                Curve::Arc {
                    center,
                    start,
                    end,
                    clockwise,
                } => Curve::Arc {
                    center: points[&center],
                    start: points[&start],
                    end: points[&end],
                    clockwise: clockwise ^ reflected,
                },
            };
            if copy == curve {
                return Err("A picked curve would coincide with its copy.".into());
            }
            let new = self.add_curve(copy, ids)?;
            if matches!(curve, Curve::Circle { .. }) {
                self.add_constraint(Constraint::Equal(id, new), ids)?;
            }
            copied.push(new);
        }
        Ok(copied)
    }
}
