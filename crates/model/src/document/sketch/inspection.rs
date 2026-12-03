//! Undo and build snapshots share the inspection with the exact inputs it describes.
use super::*;
use std::{
    ops::{Deref, DerefMut},
    sync::OnceLock,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SketchInputs {
    pub points: Vec<(PointId, P2)>,
    pub curves: Vec<(CurveId, Curve)>,
    pub constraints: Vec<(ConstraintId, Constraint)>,
    pub part_curves: Vec<(CurveId, Option<PointId>)>,
}

#[derive(Debug, Default)]
pub(super) struct Inspected {
    inputs: SketchInputs,
    report: OnceLock<Option<Solved>>,
}

// Arc::make_mut forks the inputs on the first write. The new pose has no report.
impl Clone for Inspected {
    fn clone(&self) -> Self {
        Self {
            inputs: self.inputs.clone(),
            report: OnceLock::new(),
        }
    }
}

impl PartialEq for Inspected {
    fn eq(&self, other: &Self) -> bool {
        self.inputs == other.inputs
    }
}

impl Deref for Inspected {
    type Target = SketchInputs;

    fn deref(&self) -> &Self::Target {
        &self.inputs
    }
}

impl Deref for Sketch {
    type Target = SketchInputs;
    fn deref(&self) -> &Self::Target {
        &self.inputs
    }
}

impl DerefMut for Sketch {
    fn deref_mut(&mut self) -> &mut Self::Target {
        let pose = Arc::make_mut(&mut self.inputs);
        pose.report.take();
        &mut pose.inputs
    }
}

impl Sketch {
    pub(super) fn cached_inspection(&self) -> Option<Option<&Solved>> {
        self.inputs.report.get().map(Option::as_ref)
    }

    pub(super) fn inspect(&self) -> Option<&Solved> {
        self.inputs
            .report
            .get_or_init(|| {
                let mut geometry = self.geometry();
                self.hold_part(&mut geometry);
                geometry.inspect(None).ok()
            })
            .as_ref()
    }
    /// Describe one motion the solver's current rank still permits.
    pub fn free_motion(&self, solved: &Solved) -> Option<String> {
        if solved.freedom == 0 { return None; }
        let free = |point| solved.free_points.contains(&point);
        if let Some((arc, centre)) = self.curves.iter().find_map(|&(id, curve)| {
            let Curve::Arc { center, start, end, .. } = curve else { return None };
            (!solved.free_radii.contains(&id) && (free(center) || free(start) || free(end))).then_some((id, center))
        }) {
            let name = self.curve_name(arc)?;
            return Some(if free(centre) { format!("{name} still has a free centre") }
                else { format!("{name} can still turn about its centre") });
        }
        if let Some(&curve) = solved.free_radii.first() {
            return Some(format!("{} can still change radius", self.curve_name(curve)?));
        }
        let &point = solved.free_points.first()?;
        Some(format!("{} can still move", self.point_name(point)))
    }
}

impl Document {
    pub fn sketch_free_motion(&self, id: ItemId) -> Option<String> {
        let sketch = self.item(id)?.sketch()?;
        sketch.free_motion(sketch.inspect()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_solver_input_invalidates_the_report_and_readers_keep_their_snapshot() {
        let mut sketch = Sketch::new(Plane::Xy);
        sketch.points.push((1, [1., 2.]));
        sketch.curves.push((
            2,
            Curve::Circle {
                center: 1,
                radius: 3.,
            },
        ));
        let snapshot = sketch.clone();
        assert!(std::ptr::eq(
            sketch.inspect().unwrap(),
            snapshot.inspect().unwrap()
        ));
        sketch.points[0].1 = [4., 5.];
        assert_eq!(sketch.inspect().unwrap().points[0].1, [4., 5.]);
        assert_eq!(snapshot.inspect().unwrap().points[0].1, [1., 2.]);
        sketch.curves[0].1 = Curve::Circle {
            center: 1,
            radius: 8.,
        };
        assert_eq!(sketch.inspect().unwrap().radii, [(2, 8.)]);
        sketch.constraints.push((3, Constraint::Fix(1)));
        assert_eq!(sketch.inspect().unwrap().freedom, 1);
        sketch.part_curves.push((2, None));
        assert_eq!(sketch.inspect().unwrap().freedom, 0);
        sketch.part_curves.clear();
        assert_eq!(sketch.inspect().unwrap().free_radii, [2]);
        sketch.constraints.push((4, Constraint::Fix(99)));
        assert!(sketch.inspect().is_none());
        sketch.constraints.pop();
        assert!(sketch.inspect().is_some());
    }
}
