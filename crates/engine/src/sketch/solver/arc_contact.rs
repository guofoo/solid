//! A point on a trimmed circle may continue to slide only over the surviving arc.
use super::*;

impl Adapter {
    pub(super) fn check_arc_contacts(&self, sketch: &SketchGeometry) -> Result<(), SolveError> {
        for &(id, relation) in &sketch.constraints {
            let Constraint::ArcContact(p, arc) = relation else {
                continue;
            };
            let Some(Curve::Arc {
                center,
                start,
                end,
                clockwise,
            }) = sketch.curves.iter().find(|(k, _)| *k == arc).map(|v| v.1)
            else {
                return Err("Trim contact needs an arc.".to_owned().into());
            };
            let at = |p| self.system.at(self.points[&p]);
            let center = at(center);
            let relative = |p| {
                let q = at(p);
                [q[0] - center[0], q[1] - center[1]]
            };
            let start_vector = relative(start);
            let sign = if clockwise { -1. } else { 1. };
            let angle = |p| (sign * directed(start_vector, relative(p))).rem_euclid(360.);
            let tolerance = 1e-6;
            let q = angle(p);
            if q > angle(end) + tolerance && 360. - q > tolerance {
                return Err(SolveError {
                    message: "The point would leave the trimmed arc.".into(),
                    failing: vec![id],
                    collapsed_curve: None,
                });
            }
        }
        Ok(())
    }
}
