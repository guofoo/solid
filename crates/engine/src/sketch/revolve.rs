//! Express the sketch in the kernel's radial/axial coordinates, then place the turn back.
use super::{cad, contact::Anchor, plane_axes, Outline, Plane, Profile, Segment, P2};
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
        self.radial_geometry(plane, [a, b], None, &|| false)
    }

    /// Use the same projected profile and axis tolerance as the turn itself.
    pub fn touches_revolve_axis(&self, plane: Plane, axis: [P2; 2]) -> Option<bool> {
        self.revolve_inner_radius(plane, axis).map(|r| r <= crate::SMALLEST_LENGTH)
    }

    /// The minimum radius of the revolved section.
    pub fn revolve_inner_radius(&self, plane: Plane, axis: [P2; 2]) -> Option<f64> {
        let (radial, _, _) = self.revolve_frame(plane, axis).ok()?;
        radial.outlines.iter().map(|o| o.bounds()[0][0]).reduce(f64::min)
    }

    pub(crate) fn revolve_sketch(&self, plane: Plane, axis: [P2; 2], stop: &dyn Fn() -> bool)
        -> Result<(cad::Sketch, P3, P3, Profile), BuildError>
    {
        let simple = self.simple_outlines(stop)?;
        let (issue, anchors) = simple.mesh_contacts(stop)?;
        if let Some(issue) = issue { return Err(issue.error()); }
        let (radial, at, rotate) = simple.radial_geometry(plane, axis, Some(&anchors), stop)?;
        let shapes = radial.outlines.iter().map(|o| {
            crate::mesh_engine::check_cancelled(stop)?;
            o.contour(false, stop).map(|(shape, _)| shape)
        }).collect::<Result<Vec<_>, BuildError>>()?;
        if shapes.is_empty() { return Err(BuildError::new("The sketch is empty")); }
        Ok((cad::Sketch::new(shapes), at, rotate, radial))
    }

    fn radial_geometry(&self, plane: Plane, [a, b]: [P2; 2], anchors: Option<&[Vec<Anchor>]>, stop: &dyn Fn() -> bool)
        -> Result<(Profile, P3, P3), BuildError>
    {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let length = dx.hypot(dy);
        if !length.is_finite() || length == 0. {
            return Err(BuildError::new("The revolve axis needs two different finite points."));
        }
        let (dx, dy) = (dx / length, dy / length);
        // A point the sketch puts on the axis is on it. Its solver stops within
        // SMALLEST_LENGTH, and a hair left off the axis turns an edge along it into a
        // sliver of cone the kernel cannot close.
        let project = |p: P2| {
            let (x, y) = (p[0] - a[0], p[1] - a[1]);
            let r = dy * x - dx * y;
            [if r.abs() <= crate::SMALLEST_LENGTH { 0. } else { r }, dx * x + dy * y]
        };
        let mut outlines = Vec::with_capacity(self.outlines.len());
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for (i, o) in self.outlines.iter().enumerate() {
            o.shape()?; // In particular, reject invalid rectangle sizes before converting to corners.
            let radial = mapped(o, &project);
            let [min, max] = radial.bounds();
            low = low.min(min[0]);
            high = high.max(max[0]);
            // A rigid projection can round a tangent pair into a crossing. Carry
            // the shared sample through the same transform as both boundaries.
            if let Some(points) = anchors.map(|a| &a[i]).filter(|p| !p.is_empty()) {
                let (_, ring) = o.anchored_contour(points, false, stop)?;
                outlines.push(Outline::Path { start: project(ring[0]),
                    segments: ring[1..].iter().map(|&p| Segment::Line { to: project(p) }).collect() });
            } else {
                if anchors.is_some() { o.contour(false, stop)?; }
                outlines.push(radial);
            }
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

impl Outline {
    /// The radial first moment of the section times its angle is the swept volume.
    /// Integrate each chord exactly, then add each signed circular segment's moment.
    /// A straight edge on the axis sweeps no face; every other edge sweeps one.
    pub(crate) fn partial_turn(&self, angle: f64) -> (f64, usize, Vec<f64>) {
        let mut moment = 0.;
        let mut faces = 2; // end caps
        let mut cylinders = Vec::new();
        for edge in super::boundary(self) {
            let [a, b] = match edge {
                super::Boundary::Line(a, b) => {
                    if a[0] == b[0] {
                        if a[0] == 0. { continue; }
                        cylinders.push(a[0]);
                    }
                    [a, b]
                }
                super::Boundary::Round(arc) => {
                    let half = 0.5 * arc.sweep;
                    let area = 0.5 * arc.radius.powi(2) * (arc.sweep - arc.sweep.sin());
                    let half_chord = arc.radius * half.sin();
                    moment += arc.center[0] * area
                        + (2. / 3.) * half_chord.powi(3) * (arc.start + half).cos();
                    arc.endpoints
                }
            };
            faces += 1;
            moment += (b[1] - a[1]) * (a[0]*a[0] + a[0]*b[0] + b[0]*b[0]) / 6.;
        }
        (moment.abs() * angle.to_radians(), faces, cylinders)
    }
}
