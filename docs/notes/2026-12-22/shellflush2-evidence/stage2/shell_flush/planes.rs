//! Independent section integrals. u is zero on the outside, wall on the inside.
use super::cases::{Case, Shape::*};
use std::f64::consts::{FRAC_PI_2, PI};

pub fn figures(case: Case) -> [f64; 2] {
    let (volume, area, _) = skin(case, 0.);
    let (cavity, inside, mouth) = skin(case, case.wall);
    [volume - cavity, area + inside - 2. * mouth]
}

// A quadratic section in z, with trapezoids for the four side faces.
fn stock(case: Case, u: f64) -> (f64, f64, f64) {
    let k = case.slope;
    let left = if matches!(case.shape, Wedge | Loft | Draft) {
        k
    } else {
        0.
    };
    let side = match case.shape {
        Loft => 0.175,
        Draft => k,
        _ => 0.,
    };
    let (s, b, c) = (k.hypot(1.), left.hypot(1.), side.hypot(1.));
    let z0 = if case.open_bottom() { 0. } else { u };
    let z1 = 40. - u;
    let h = z1 - z0;
    if case.shape == Chamfer {
        // x+z <= 110-sqrt(2)u.
        let w = 160. - 2. * u;
        let d = 140. - 2. * u;
        let cut = 10. - (2. - s) * u;
        let section = w * h - cut * cut / 2.;
        return (
            section * d,
            2. * section + (2. * (w + h) + (s - 2.) * cut) * d,
            w * d,
        );
    }
    let width = |z| 160. - (s + b) * u - (k + left) * z;
    let depth = |z| 140. - 2. * c * u - 2. * side * z;
    let mid = (z0 + z1) / 2.;
    let bottom = width(z0) * depth(z0);
    let top = width(z1) * depth(z1);
    let volume = h * (bottom + 4. * width(mid) * depth(mid) + top) / 6.;
    let area =
        bottom + top + h * ((depth(z0) + depth(z1)) * (s + b) / 2. + (width(z0) + width(z1)) * c);
    (volume, area, if case.open_bottom() { bottom } else { 0. })
}

fn upper_slope(case: Case) -> f64 {
    if case.shape == TwoSlopes {
        0.1
    } else {
        0.
    }
}

// Difference between the deck height and the intersection of the two
// parallel offsets, measured up the step.
fn rise(case: Case, u: f64) -> f64 {
    let k = case.slope;
    let p = upper_slope(case);
    u * (1. - (k.hypot(1.) - p.hypot(1.)) / (k - p))
}

fn skin(case: Case, u: f64) -> (f64, f64, f64) {
    let (v, a, mut mouth) = stock(case, u);
    let k = case.slope;
    let s = k.hypot(1.);
    let h = case.height;
    match case.shape {
        Bare => return (v, a, mouth),
        Cylinder => {
            let (dv, da) = post(case, u);
            return (v + dv, a + da, mouth);
        }
        Pocket => {
            // The pocket grows beyond the slope. Clip the triangular overrun.
            let width = case.width + 2. * u;
            let over = (s + 1. - k) * u;
            let drop = over / k;
            let section = (case.length + 2. * u) * h - over * drop / 2.;
            return (
                v - section * width,
                a + 2. * section + width * (2. * h + over - (1. + s) * drop),
                mouth,
            );
        }
        _ => {}
    }
    let p = upper_slope(case);
    let front = p.hypot(1.);
    let height = h + if case.open_top() { u } else { 0. };
    let width = case.width - 2. * u;
    let length = case.length - (1. + front - p) * u;
    let cap = length - height * p;
    if case.open_top() {
        mouth += cap * width;
    }
    // Integrate the XZ polygon. An overhang has an underside 2u above
    // the inner deck. A flush boss continues up the slope to the new edge.
    let (base, up, under, section) = if case.inset < 0. {
        let up = 2. * u;
        let base = length + case.inset + (1. + k - s) * u;
        (
            base,
            up,
            length - base + k * up,
            length * height - (length - base + k * up / 2.) * up,
        )
    } else if case.inset == 0. && k > 0. {
        let up = rise(case, u);
        let base = length + (k - p) * up;
        (
            base,
            up,
            0.,
            (length + cap) * height / 2. + (base - length) * up / 2.,
        )
    } else {
        (length, 0., 0., length * height)
    };
    let perimeter_change = cap - base + under + height + front * (height - up) + s * up;
    (
        v + section * width,
        a + 2. * section + width * perimeter_change,
        mouth,
    )
}

// The round control has a rolling root. At angle theta its radius is
// r-u sin(theta), height 40-u cos(theta). Integrate the circular segment
// retained by the slope, splitting at tangency to avoid a moving cutoff.
fn post(case: Case, u: f64) -> (f64, f64) {
    let r = case.width / 2.;
    let k = case.slope;
    let s = k.hypot(1.);
    let tangent = (1. / k).atan();
    let angle = |theta: f64| {
        if theta < tangent {
            ((r - u * s + k * u * theta.cos()) / (r - u * theta.sin()))
                .clamp(-1., 1.)
                .acos()
        } else {
            0.
        }
    };
    let section = |radius: f64, phi: f64| radius * radius * (PI - phi + phi.sin() * phi.cos());
    let cap = PI * (r - u).powi(2);
    let mut volume = cap * (case.height - u);
    let mut area = cap - section(r, angle(0.)) + 2. * PI * (r - u) * (case.height - u);
    if u > 0. {
        const N: usize = 20_000;
        for (start, end) in [(0., tangent), (tangent, FRAC_PI_2)] {
            let dt = (end - start) / N as f64;
            for i in 0..N {
                let theta = start + (i as f64 + 0.5) * dt;
                let phi = angle(theta);
                let radius = r - u * theta.sin();
                volume += section(radius, phi) * u * theta.sin() * dt;
                area += 2. * radius * u * dt * ((PI - phi) + s * phi.sin() * theta.sin());
            }
        }
    }
    (volume, area)
}

pub fn seam(case: Case) -> Vec<[f64; 3]> {
    let (x, t, k) = (case.right(), case.wall, case.slope);
    let s = k.hypot(1.);
    let deck = x + (k - s) * t;
    let half = case.width / 2. - t;
    let mut points = Vec::new();
    match case.shape {
        Bare => return points,
        Pocket => {
            for y in [-half - 2. * t, half + 2. * t] {
                points.push([deck, y, 40. - t]);
                points.push([x + t, y, 40. - (s + 1.) * t / k]);
            }
            return points;
        }
        Cylinder => {
            let dy = ((s - k) * t * (case.width - (s - k) * t)).sqrt();
            return vec![
                [deck, -dy, 40. - t],
                [deck, dy, 40. - t],
                [x - t / s, 0., 40. - t * k / s],
            ];
        }
        _ => {}
    }
    let ends = if case.half() {
        [t, 70. - t]
    } else {
        [-half, half]
    };
    for y in ends {
        if case.shape != Step && !(case.half() && y > t) {
            let lower = if case.inset > 0. {
                x - case.inset - t
            } else {
                deck
            };
            points.push([lower, y, 40. - t]);
        }
        if case.inset <= 0. && k > 0. {
            let up = if case.inset < 0. {
                2. * t
            } else {
                rise(case, t)
            };
            points.push([deck - k * up, y, 40. - t + up]);
            if case.inset < 0. {
                points.push([x - case.inset - t, y, 40. + t]);
            }
        }
    }
    if case.shape == MirrorX {
        for p in &mut points {
            p[0] = -p[0];
        }
    }
    points
}
