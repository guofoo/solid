//! An offset constrains the signed difference between two concentric radii.
//! A point on each positive X radius converts that difference to a native DistanceX row.
use super::*;

impl Adapter {
    pub(super) fn offset_rim(&mut self, curve: CurveId) -> Result<cad::PointId, String> {
        if let Some(p) = self.offset_rims.get(&curve) {
            return Ok(*p);
        }
        let r = self.round(curve)?;
        let center = self.system.circles[r.0].center;
        let [x, y] = self.system.at(center);
        let p = self.system.point([x + self.system.radius(r), y]);
        self.system.constrain(cad::Constraint::DistanceY(center, p, 0.));
        self.system.constrain(cad::Constraint::PointOnCircle(p, r));
        self.offset_rims.insert(curve, p);
        Ok(p)
    }
    pub(super) fn offset_relation(&self, a: CurveId, b: CurveId, d: f64) -> Result<cad::Constraint, String> {
        if a == b || !d.is_finite() || d == 0. {
            return Err("Offset needs two rounds and a nonzero distance.".into());
        }
        let (r, s) = (self.round(a)?, self.round(b)?);
        if self.system.circles[r.0].center != self.system.circles[s.0].center {
            return Err("Offset rounds must share their centre point.".into());
        }
        Ok(cad::Constraint::DistanceX(
            self.offset_rims[&a],
            self.offset_rims[&b],
            d,
        ))
    }

    pub(super) fn check_offsets(&self, constraints: &[(ConstraintId, Constraint)]) -> Result<(), SolveError> {
        for &(id, c) in constraints {
            if let Constraint::OffsetRadius(a, b, d) = c {
                let (r, s) = (self.system.radius(self.round(a)?), self.system.radius(self.round(b)?));
                if (s - r - d).abs() > 1e-6 {
                    return Err(SolveError {
                        message: "The offset would cross the centre of its round.".into(),
                        collapsed_curve: None,
                        failing: vec![id],
                    });
                }
            }
        }
        Ok(())
    }
}
