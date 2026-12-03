use crate::{
    display::{dot, sub},
    footprint::clip_by,
    sketch::footprint::Area,
    P3,
};

// In the tool frame a generator is a straight line. The chord seen along
// the sweep is sqrt(r² - d²) on either side of the cylinder's centre plane.
#[derive(Clone, Copy)]
pub(super) struct Cylinder {
    pub(super) center: P3,
    pub(super) axis: P3,
    pub(super) radius: f64,
    pub(super) taper: f64,
    pub(super) branch: f64,
}

impl Cylinder {
    // Insert the cylinder's true silhouette where a facet straddles a generator
    // tangent to the cutting direction. Its chord can otherwise hide a narrow
    // strip of the bore. Interpolate in surface parameters, not in screen x/y.
    pub(super) fn split_silhouette(&self, tri: [P3; 3]) -> Option<Vec<[P3; 3]>> {
        use std::f64::consts::{PI, TAU};
        let [x, y, z] = self.axis;
        let span = x.hypot(y);
        let e = [-y / span, x / span, 0.];
        let v = [-z * x / span, -z * y / span, span];
        let mut uv = tri.map(|p| {
            let delta = sub(p, self.center);
            [dot(delta, v).atan2(dot(delta, e)), dot(delta, self.axis), 0.]
        });
        let start = uv[0][0];
        for p in &mut uv {
            p[0] = start + (p[0] - start + PI).rem_euclid(TAU) - PI;
        }
        let lo = uv.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
        let hi = uv.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        let tangent = (lo / PI).ceil() * PI;
        if tangent - lo < 1e-12 || hi - tangent < 1e-12 {
            return None;
        }
        let world = |p: P3| {
            [0, 1, 2]
                .map(|i| self.center[i] + p[1] * self.axis[i] + (self.radius + self.taper * p[1]) * (p[0].cos() * e[i] + p[0].sin() * v[i]))
        };
        let mut pieces = Vec::new();
        for sign in [-1., 1.] {
            let poly = clip_by(uv.to_vec(), |p| sign * (p[0] - tangent));
            for i in 1..poly.len() - 1 {
                pieces.push([poly[0], poly[i], poly[i + 1]].map(world));
            }
        }
        Some(pieces)
    }

    pub(super) fn depth_range(&self, tool: &Area<'_>, poly: &[P3]) -> Option<[f64; 2]> {
        let [x, y, z] = self.axis;
        let span = x.hypot(y);
        let across = [-y / span, x / span];

        let relative = |p: [f64; 2], gradient: [f64; 2]| {
            (p[0] - self.center[0]) * gradient[0] + (p[1] - self.center[1]) * gradient[1]
        };
        if z.abs() <= 16. * f64::EPSILON {
            let [lo, hi] = tool.range(poly, across, |p| relative(p, across))?;
            let radii = if self.taper == 0. { [self.radius; 2] } else {
                // Bound r(s) and the transverse offset over this clipped cell. The
                // independent extrema enclose every exact square root, including
                // a partial tool over the silhouette of a cone.
                let along = [x/span,y/span];
                let [a,b] = tool.range(poly, along, |p| relative(p,along))?
                    .map(|s| self.radius + self.taper*s/span);
                [if a*b <= 0. { 0. } else { a.abs().min(b.abs()) }, a.abs().max(b.abs())]
            };
            let chord = |r: f64, d: f64| ((r - d.abs()).max(0.) * (r + d.abs())).sqrt() / span;
            let short = chord(radii[0], lo.abs().max(hi.abs()));
            let long = chord(radii[1], lo.max(-hi).max(0.));
            let [low, high] = if self.branch > 0. { [short, long] } else { [-long, -short] };
            return Some([self.center[2] + low, self.center[2] + high]);
        }

        // With a tilted axis the height changes strictly along its projection.
        // Both extrema are on the boundary of the footprint/cell intersection.
        let along = [x / span, y / span];
        let line_peak = |a, b| {
            let delta = relative(b, across) - relative(a, across);
            if delta == 0. {
                return None;
            }
            let rise = z * (relative(b, along) - relative(a, along));
            let d = self.radius * rise * (self.branch * delta).signum() / rise.hypot(delta);
            Some((d - relative(a, across)) / delta)
        };
        let arc_peaks = |center, r: f64, add: &mut dyn FnMut(f64)| {
            // Let t = sin(angle) in the along/across basis. The distance across
            // the cylinder is b+r*t. Squaring the condition for zero height
            // derivative gives (b+r*t)^2*(1-span^2*t^2) = z^2*R^2*t^2.
            let b = relative(center, across);
            let k = span * span;
            let coefficients =
                [b * b, 2. * b * r, r * r - k * b * b - z * z * self.radius * self.radius, -2. * k * b * r, -k * r * r];
            let scale = coefficients.iter().fold(0_f64, |m, a| m.max(a.abs()));
            let roots = makepad_csg_brep::geom::polynomial::solve_quartic(&coefficients.map(|v| v / scale), 1e-14);
            let heading = y.atan2(x);
            for &t in roots.iter().filter(|v| v.abs() <= 1. + 1e-12) {
                let angle = t.clamp(-1., 1.).asin();
                add(heading + angle);
                add(heading + std::f64::consts::PI - angle);
            }
        };
        tool.range_with(poly, |p| self.height(p), line_peak, arc_peaks)
    }
    pub(super) fn height(&self, p: [f64; 2]) -> f64 {
        let [x, y, z] = self.axis;
        let span = x.hypot(y);
        let [u, v] = [p[0] - self.center[0], p[1] - self.center[1]];
        let d = (-y * u + x * v) / span;
        let radius = (self.radius + self.taper * (x*u+y*v)/(span*span)).abs();
        self.center[2]
            + z * (x * u + y * v) / (span * span)
            + self.branch * ((radius - d.abs()).max(0.) * (radius + d.abs())).sqrt() / span
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sketch::footprint::Footprint, Outline, Profile};

    #[test]
    fn a_tilted_bore_measures_its_height_on_the_tool_instead_of_its_bounding_box() {
        let surface = Cylinder { center: [0.; 3], axis: [0.8, 0., 0.6], radius: 12., taper: 0., branch: 1. };
        let tool = Footprint::new(&Profile { outlines: vec![Outline::Circle { center: [0., 7.], radius: 2. }] });
        let cell = [[-3., 4., 0.], [3., 4., 0.], [3., 10., 0.], [-3., 10., 0.]];
        let measured = surface.depth_range(&tool.area(&[]), &cell).unwrap();
        let mut expected = [f64::INFINITY, f64::NEG_INFINITY];
        for i in 0..10000 {
            let angle = (i as f64) * std::f64::consts::TAU / 10000.;
            let z = surface.height([2. * angle.cos(), 7. + 2. * angle.sin()]);
            expected = [expected[0].min(z), expected[1].max(z)];
        }
        for i in 0..2 {
            assert!((measured[i] - expected[i]).abs() < 1e-6, "{measured:?} != {expected:?}");
        }
    }
}
