//! How far a body's measures can be off, so that the window writes only the digits that are
//! true (N-088).
//!
//! An exact body's volume, area and centre come from the kernel's integral over its faces at a
//! relative accuracy of 1e-9 (the one the acceptance checks use, so it costs nothing more). The
//! integrator holds each face to that accuracy of the face's own scale (its area times a length),
//! so its error grows with the area and size of the faces it cannot integrate in closed form,
//! not with the volume: a thin shell is held no tighter than the solid it was made from. A flat
//! face trimmed by straight edges only is a polynomial the integrator takes exactly; it carries
//! rounding alone. Measured against the same integral at 1e-11 on every part of the table of
//! volumes and on tori, cones, spheres and spline faces, alone and cut (`tests/digits.rs`), the
//! bounds below hold with ten times to spare.
use crate::Mesh;

/// An exact volume's error, as a share of the area (mm2) of its faces that are curved or have
/// a curved edge, times the body's size (mm).
pub const EXACT_VOLUME_ERROR: f64 = 1e-11;
/// An exact volume's rounding, as a share of the body's whole area times its size.
pub const EXACT_ROUNDING: f64 = 1e-14;
/// An exact area's error, as a share of the area.
pub const EXACT_AREA_ERROR: f64 = 1e-9;
/// A body built from triangles is written to the whole mm3 and the whole mm2, and says "about":
/// its round faces are facets (72 a turn), so no decimal of its volume or area is true. Its
/// mass carries no more digits than that volume (half a mm3 either way).
pub const APPROXIMATE_VOLUME_ERROR: f64 = 0.5;
/// A body built from triangles: its centre is written to a tenth of a mm, not to three decimals.
pub const APPROXIMATE_CENTRE_ERROR: f64 = 0.05;

impl Mesh {
    /// The body's size: the diagonal of its box (mm).
    fn size(&self) -> f64 {
        let [lo, hi] = self.exact_bounds.unwrap_or_else(|| [self.min, self.max].map(|p| p.map(f64::from)));
        (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt()
    }

    /// The area of the faces the integral cannot take exactly: every face but a flat one with
    /// straight edges. All of it when the faces are not known.
    fn integrated_area(&self) -> f64 {
        if self.face_info.is_empty() || self.face_boundaries.len() != self.face_info.len() {
            return self.area.abs();
        }
        self.face_info
            .iter()
            .zip(&self.face_boundaries)
            .filter(|(face, boundary)| face.normal.is_none() || !boundary.curved_trims.is_empty())
            .map(|(face, _)| face.area.abs())
            .sum()
    }

    /// How far [`Mesh::volume`] can be from the volume of the body it stands for (mm3), when
    /// the body is exact. `None` for a body built from triangles.
    pub fn volume_error(&self) -> Option<f64> {
        let size = self.size();
        self.exact.then(|| (EXACT_VOLUME_ERROR * self.integrated_area() + EXACT_ROUNDING * self.area.abs()) * size)
    }

    /// How far [`Mesh::area`] can be off (mm2), when the body is exact.
    pub fn area_error(&self) -> Option<f64> {
        self.exact.then(|| EXACT_AREA_ERROR * self.area.abs())
    }

    /// How far each coordinate of [`Mesh::centre`] can be off (mm), when the body is exact: the
    /// first moments carry the volume's error times the size, and the division by the volume
    /// carries it once more.
    pub fn centre_error(&self) -> Option<f64> {
        let volume = self.volume.abs();
        let error = self.volume_error()?;
        (volume > 0.).then(|| 2. * error * self.size() / volume)
    }
}

/// The step a number that can be off by `error` is written to: the smallest power of ten, and
/// no finer than 0.001, that is at least twice the error. A number rounded to it is within
/// one step of the truth.
pub fn shown_step(error: f64) -> f64 {
    const FINEST: f64 = 1e-3;
    if !(error.is_finite() && error > 0.) {
        return FINEST;
    }
    let step = 10f64.powf((2. * error).log10().ceil());
    step.max(FINEST)
}

/// `value` rounded to the step [`shown_step`] gives for `error`.
pub fn rounded_within(value: f64, error: f64) -> f64 {
    let step = shown_step(error);
    if step <= 1e-3 {
        return value;
    }
    (value / step).round() * step
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_is_the_smallest_power_of_ten_at_least_twice_the_error_and_no_finer_than_a_thousandth() {
        assert_eq!(shown_step(0.), 1e-3);
        assert_eq!(shown_step(f64::NAN), 1e-3);
        assert_eq!(shown_step(5.4e-6), 1e-3);
        assert_eq!(shown_step(4e-4), 1e-3);
        assert_eq!(shown_step(6e-4), 1e-2);
        assert_eq!(shown_step(6.65), 100.);
        assert_eq!(shown_step(4.9), 10.);
        assert_eq!(rounded_within(38288.160465625, 5.4e-6), 38288.160465625);
        assert_eq!(rounded_within(63_999_999_937.168, 4.9), 63_999_999_940.);
        assert!((rounded_within(1234.5678, 0.004) - 1234.57).abs() < 1e-9);
    }
}
