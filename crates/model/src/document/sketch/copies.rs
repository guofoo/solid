//! Copies share vertices within each instance. The relations also apply when the source is edited.
use super::*;

#[derive(Clone, Copy, Debug)]
pub enum SketchRowDirection {
    X,
    Y,
    Line(CurveId),
}

#[derive(Clone, Copy)]
enum Transform {
    Mirror(CurveId),
    Row(SketchRowDirection, f64),
    Ring(PointId, f64),
}

impl Document {
    pub fn sketch_mirror(&mut self, sketch: ItemId, curves: &[CurveId], axis: CurveId) -> Result<Vec<CurveId>, String> {
        self.sketch_copies(sketch, curves, 2, |_| Transform::Mirror(axis), "Sketch Mirror")
    }

    pub fn sketch_row(
        &mut self,
        sketch: ItemId,
        curves: &[CurveId],
        count: usize,
        spacing: f64,
        direction: SketchRowDirection,
    ) -> Result<Vec<CurveId>, String> {
        if !spacing.is_finite() || spacing == 0. {
            return Err("Enter a finite, nonzero spacing for the row.".into());
        }
        self.sketch_copies(
            sketch,
            curves,
            count,
            |i| Transform::Row(direction, spacing * i as f64),
            "Sketch Row",
        )
    }

    pub fn sketch_ring(
        &mut self,
        sketch: ItemId,
        curves: &[CurveId],
        count: usize,
        pivot: PointId,
    ) -> Result<Vec<CurveId>, String> {
        self.sketch_copies(
            sketch,
            curves,
            count,
            |i| Transform::Ring(pivot, std::f64::consts::TAU * i as f64 / count as f64),
            "Sketch Ring",
        )
    }

    fn sketch_copies(
        &mut self,
        sketch: ItemId,
        curves: &[CurveId],
        count: usize,
        transform: impl Fn(usize) -> Transform,
        name: &str,
    ) -> Result<Vec<CurveId>, String> {
        if !(2..=200).contains(&count) {
            return Err("Enter a count from 2 to 200, including the original.".into());
        }
        let (copied, _) = self.edit_sketch(sketch, Some(SketchEdit::NewGeometry), |s, ids| {
            if curves.is_empty() {
                return Err("Pick the curves to copy.".into());
            }
            let originals: Vec<_> = curves
                .iter()
                .copied()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .map(|id| {
                    let curve = s.curve(id).ok_or("A picked curve is missing.")?;
                    if s.is_construction(id) {
                        return Err("Pick drawing curves to copy.".to_owned());
                    }
                    Ok((id, curve))
                })
                .collect::<Result<_, String>>()?;
            let mut copies = Vec::new();
            for i in 1..count {
                copies.extend(s.copy_instance(&originals, transform(i), ids)?);
            }
            Ok(copies)
        })?;
        self.name_last_edit(name);
        Ok(copied)
    }
}

impl Sketch {
    pub(super) fn guide(&mut self, a: PointId, b: PointId, ids: &mut SketchIds) -> Result<CurveId, String> {
        let id = self.add_curve(Curve::Line { a, b }, ids)?;
        self.construction.insert(id);
        self.guides.insert(id);
        Ok(id)
    }

    fn copy_instance(
        &mut self,
        curves: &[(CurveId, Curve)],
        transform: Transform,
        ids: &mut SketchIds,
    ) -> Result<Vec<CurveId>, String> {
        use Constraint::*;
        let axis = match transform {
            Transform::Mirror(id) => {
                if !self.is_construction(id) {
                    return Err("Mirror needs a centreline.".into());
                }
                Some(id)
            }
            Transform::Row(SketchRowDirection::Line(id), _) => Some(id),
            _ => None,
        };
        let (anchor, unit) = if let Some(id) = axis {
            let Some(Curve::Line { a, b }) = self.curve(id) else {
                return Err("Pick a straight line for the direction.".into());
            };
            let (a, b) = (self.point(a)?, self.point(b)?);
            let v = [b[0] - a[0], b[1] - a[1]];
            let length = v[0].hypot(v[1]);
            if length == 0. {
                return Err("The direction line has no length.".into());
            }
            (a, v.map(|x| x / length))
        } else {
            (
                [0., 0.],
                if matches!(transform, Transform::Row(SketchRowDirection::Y, _)) {
                    [0., 1.]
                } else {
                    [1., 0.]
                },
            )
        };
        let mut points = BTreeMap::new();
        for p in curves
            .iter()
            .flat_map(|(_, curve)| loops::curve_points(*curve))
            .collect::<BTreeSet<_>>()
        {
            let a = self.point(p)?;
            let b = match transform {
                Transform::Mirror(axis) => {
                    let normal = [-unit[1], unit[0]];
                    let h = (a[0] - anchor[0]) * normal[0] + (a[1] - anchor[1]) * normal[1];
                    if h.abs() <= 1e-9 {
                        if !self.curve(axis).unwrap().ends().is_some_and(|(u, v)| u == p || v == p)
                            && !self.constraints.iter().any(|(_, c)| *c == PointOn(p, axis))
                        {
                            self.add_constraint(PointOn(p, axis), ids)?;
                        }
                        points.insert(p, p);
                        continue;
                    }
                    std::array::from_fn(|j| a[j] - 2. * h * normal[j])
                }
                Transform::Row(_, d) => std::array::from_fn(|j| a[j] + d * unit[j]),
                Transform::Ring(pivot, angle) => {
                    let center = self.point(pivot)?;
                    let (x, y) = (a[0] - center[0], a[1] - center[1]);
                    if p == pivot {
                        points.insert(p, p);
                        continue;
                    }
                    if x.hypot(y) <= 1e-9 {
                        return Err("The ring centre coincides with a different sketch point.".into());
                    }
                    let (sin, cos) = angle.sin_cos();
                    [center[0] + cos * x - sin * y, center[1] + sin * x + cos * y]
                }
            };
            solid_engine::check_coordinate(b)?;
            let q = self.add_point(b, ids)?;
            points.insert(p, q);
            match transform {
                Transform::Mirror(axis) => {
                    self.add_constraint(Symmetric(p, q, axis), ids)?;
                }
                Transform::Row(SketchRowDirection::Line(line), d) => {
                    let guide = self.guide(p, q, ids)?;
                    self.add_constraint(Parallel(line, guide), ids)?;
                    self.add_constraint(Length(guide, d.abs()), ids)?;
                }
                Transform::Row(_, d) => {
                    self.add_constraint(TranslationX(p, q, d * unit[0]), ids)?;
                    self.add_constraint(TranslationY(p, q, d * unit[1]), ids)?;
                }
                Transform::Ring(pivot, angle) if (angle - std::f64::consts::PI).abs() < 1e-10 => {
                    let diameter = self.guide(p, q, ids)?;
                    self.add_constraint(Midpoint(pivot, diameter), ids)?;
                }
                Transform::Ring(pivot, angle) => {
                    let base = self.curves.iter().find_map(|&(id, c)| {
                        (self.is_construction(id) && c == (Curve::Line { a: pivot, b: p })).then_some(id)
                    });
                    let base = match base {
                        Some(id) => id,
                        None => self.guide(pivot, p, ids)?,
                    };
                    let ray = self.guide(pivot, q, ids)?;
                    self.add_constraint(Equal(base, ray), ids)?;
                    let degrees = angle.to_degrees();
                    self.add_constraint(Angle(base, ray, degrees.min(360. - degrees)), ids)?;
                }
            }
        }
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
                    clockwise: clockwise ^ matches!(transform, Transform::Mirror(_)),
                },
            };
            if copy == curve {
                return Err("A picked curve would coincide with its copy.".into());
            }
            let new = self.add_curve(copy, ids)?;
            if matches!(curve, Curve::Circle { .. }) {
                self.add_constraint(Equal(id, new), ids)?;
            }
            copied.push(new);
        }
        Ok(copied)
    }
}
