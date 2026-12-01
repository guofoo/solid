use super::{Curve, CurveId, SketchGeometry};
use crate::BuildError;

/// A half turn reverses the incoming side so both rays leave their common endpoint.
pub(super) fn corner_offset<T: PartialEq>((a, b): (T, T), (c, d): (T, T)) -> Option<f64> {
    if a == c || b == d {
        Some(0.)
    } else if a == d || b == c {
        Some(180.)
    } else {
        None
    }
}
pub(super) fn wrapped(value: f64) -> f64 {
    if (-180. ..=180.).contains(&value) {
        value
    } else {
        (value + 180.).rem_euclid(360.) - 180.
    }
}
pub(super) fn directed(a: [f64; 2], b: [f64; 2]) -> f64 {
    // Normalize before multiplying so short, distinct lines still have a measurable angle.
    let u = a.map(|x| x / a[0].hypot(a[1]));
    let v = b.map(|x| x / b[0].hypot(b[1]));
    (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).to_degrees()
}
impl SketchGeometry {
    /// Measure an unsigned corner at a shared vertex, or the CCW turn (0 to 360 degrees) between
    /// the stored directions of two separate lines, in degrees.
    pub fn line_angle(&self, a: CurveId, b: CurveId) -> Result<f64, BuildError> {
        let line = |id| {
            let Curve::Line { a, b } = self.curve(id)? else {
                return Err(BuildError::new("Angle needs two lines."));
            };
            let (p, q) = (self.point(a)?, self.point(b)?);
            Ok(((a, b), [q[0] - p[0], q[1] - p[1]]))
        };
        let (l, u) = line(a)?;
        let (m, v) = line(b)?;
        let phi = directed(u, v);
        if !phi.is_finite() {
            return Err(BuildError::new("Angle needs two nonzero finite lines."));
        }
        Ok(corner_offset(l, m).map_or(phi.rem_euclid(360.), |offset| wrapped(phi + offset).abs()))
    }
}
