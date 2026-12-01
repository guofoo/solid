//! Express the sketch in the kernel's radial/axial coordinates, then place the turn back.
use super::{plane_axes, Outline, Plane, Profile, Segment, P2};
use crate::{placement_from_matrix, BuildError, P3};

fn mapped(outline: &Outline, map: &impl Fn(P2) -> P2) -> Outline {
    match outline {
        Outline::Circle { center, radius } => Outline::Circle { center: map(*center), radius: *radius },
        Outline::Rect { .. } => {
            let [[l, b], [r, t]] = outline.bounds();
            Outline::Path {
                start: map([l, b]),
                segments: [[r, b], [r, t], [l, t]].map(|p| Segment::Line { to: map(p) }).to_vec(),
            }
        }
        Outline::Path { start, segments } => Outline::Path {
            start: map(*start),
            segments: segments
                .iter()
                .map(|s| match s {
                    Segment::Line { to } => Segment::Line { to: map(*to) },
                    Segment::Arc { through, to } => Segment::Arc { through: map(*through), to: map(*to) },
                })
                .collect(),
        },
    }
}

impl Profile {
    /// Profile in (positive radius, axial distance), and the rigid placement of that XY
    /// frame back into model coordinates. The directed line determines positive rotation.
    pub fn revolve_frame(&self, plane: Plane, [a, b]: [P2; 2]) -> Result<(Profile, P3, P3), BuildError> {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let length = dx.hypot(dy);
        if !length.is_finite() || length == 0. {
            return Err(BuildError::new("The revolve axis needs two different finite points."));
        }
        let (dx, dy) = (dx / length, dy / length);
        let project = |p: P2| {
            let (x, y) = (p[0] - a[0], p[1] - a[1]);
            [dy * x - dx * y, dx * x + dy * y]
        };
        let mut outlines = Vec::with_capacity(self.outlines.len());
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for o in &self.outlines {
            o.shape()?; // In particular, reject invalid rectangle sizes before converting to corners.
            let o = mapped(o, &project);
            let [min, max] = o.bounds();
            low = low.min(min[0]);
            high = high.max(max[0]);
            outlines.push(o);
        }
        // The kernel welds radii within 1e-9 mm of the axis.
        if low < -1e-9 && high > 1e-9 {
            let message = if [a, b] == [[0., 0.], [0., 1.]] {
                "The outline must lie on one side of the axis it turns about (the sketch's vertical axis)"
            } else {
                "The whole profile must lie on one side of the revolve axis."
            };
            return Err(BuildError::new(message));
        }
        let side = if high <= 1e-9 && low < 0. {
            outlines = outlines.iter().map(|o| mapped(o, &|[r, h]| [-r, h])).collect();
            -1.
        } else {
            1.
        };
        let (u, v, n) = plane_axes(plane);
        let (at, rotate) = placement_from_matrix(std::array::from_fn(|i| {
            [side * (dy * u[i] - dx * v[i]), dx * u[i] + dy * v[i], side * n[i], a[0] * u[i] + a[1] * v[i]]
        }));
        Ok((Profile { outlines }, at, rotate))
    }
}
