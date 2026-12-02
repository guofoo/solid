//! Bounds for the deviation from a chord. On a smooth span with |C''| <= A,
//! linear interpolation differs from C by at most A h²/8. Knot boundaries
//! are explicit stations. Positive-weight rational splines are bounded by
//! differentiating the homogeneous control net, then applying the quotient rule.
use super::*;
use makepad_csg_brep::curve::curve::CurveKind;

#[derive(Clone, Copy)]
pub(super) struct Motion {
    pub speed: f64,
    pub acceleration: f64,
}

type HPoint = (Vec3, f64);

struct Net {
    points: Vec<HPoint>,
    counts: [usize; 2],
    degrees: [usize; 2],
    knots: [Vec<f64>; 2],
}
fn expanded(knots: &[f64], multiplicities: &[usize]) -> Vec<f64> {
    knots
        .iter()
        .zip(multiplicities)
        .flat_map(|(&t, &n)| std::iter::repeat_n(t, n))
        .collect()
}
impl Net {
    fn derivative(&self, axis: usize) -> Self {
        let mut counts = self.counts;
        let mut degrees = self.degrees;
        let mut knots = self.knots.clone();
        let p = degrees[axis];
        if p == 0 {
            return Self {
                points: vec![(Vec3::ZERO, 0.); self.points.len()],
                counts,
                degrees,
                knots,
            };
        }
        counts[axis] -= 1;
        degrees[axis] -= 1;
        let mut points = Vec::with_capacity(counts[0] * counts[1]);
        for u in 0..counts[0] {
            for v in 0..counts[1] {
                let i = [u, v][axis];
                let h = knots[axis][i + p + 1] - knots[axis][i + 1];
                let a = u * self.counts[1] + v;
                let b = a + [self.counts[1], 1][axis];
                let (x, w) = self.points[a];
                let (y, z) = self.points[b];
                let f = if h == 0. { 0. } else { p as f64 / h };
                points.push(((y - x) * f, (z - w) * f));
            }
        }
        knots[axis].pop();
        knots[axis].remove(0);
        Self {
            points,
            counts,
            degrees,
            knots,
        }
    }
    fn max_norms(&self) -> (f64, f64) {
        self.points
            .iter()
            .fold((0.0_f64, 0.0_f64), |(a, b), (x, w)| {
                (a.max(x.length()), b.max(w.abs()))
            })
    }
}
struct Derivatives {
    first: [f64; 2],
    second: [[f64; 2]; 2],
}
fn derivatives(
    points: &[Vec3],
    weights: &[f64],
    counts: [usize; 2],
    degrees: [usize; 2],
    knots: [Vec<f64>; 2],
) -> R<Derivatives> {
    if points.is_empty() || counts[0].checked_mul(counts[1]) != Some(points.len()) {
        return Err("invalid spline net".into());
    }
    let radius = points
        .iter()
        .map(|&p| p.distance(points[0]))
        .fold(0., f64::max);
    let mut min_w = f64::INFINITY;
    let points = points
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let w = weights.get(i).copied().unwrap_or(1.);
            min_w = min_w.min(w);
            ((p - points[0]) * w, w)
        })
        .collect();
    let n = Net {
        points,
        counts,
        degrees,
        knots,
    };
    let nets = [n.derivative(0), n.derivative(1)];
    let homogeneous = nets.each_ref().map(Net::max_norms);
    let first = homogeneous.map(|(x, w)| (x + w * radius) / min_w);
    let second = std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let (x, w) = nets[i].derivative(j).max_norms();
            (x + w * radius + homogeneous[i].1 * first[j] + homogeneous[j].1 * first[i]) / min_w
        })
    });
    Ok(Derivatives { first, second })
}

pub(super) fn curve(curve: &Curve, k: &Kernel) -> R<(Motion, Vec<f64>)> {
    let (speed, acceleration, knots) = match curve.kind() {
        CurveKind::Line(_) => (
            curve
                .evaluate(k, curve.natural_interval().min(), 1, false, true)
                .msg()?[1]
                .length(),
            0.,
            vec![],
        ),
        CurveKind::Ellipse(_) | CurveKind::BSpline(_) => {
            // The kernel evaluates a conic in the rational spline parameter, not degrees.
            let c = match curve.kind() {
                CurveKind::Ellipse(e) => e.base().canonical(),
                CurveKind::BSpline(b) => b.canonical(),
                _ => unreachable!(),
            }
            .msg()?;
            if c.knot_multiplicities[1..c.knots.len() - 1]
                .iter()
                .any(|&m| m > c.degree)
            {
                return Err("the spline is discontinuous".into());
            }
            let d = derivatives(
                &c.control_points,
                &c.weights,
                [c.control_points.len(), 1],
                [c.degree, 0],
                [expanded(&c.knots, &c.knot_multiplicities), vec![0., 1.]],
            )?;
            (d.first[0], d.second[0][0], c.knots)
        }
        _ => return Err("unsupported spatial curve for trim comparison".into()),
    };
    Ok((
        Motion {
            speed,
            acceleration,
        },
        knots,
    ))
}

pub(super) struct Lift {
    du: f64,
    dv: f64,
    duu: f64,
    duv: f64,
    dvv: f64,
    smooth: bool,
}
impl Lift {
    pub fn new(s: &Support<'_>, max_v: f64) -> R<Self> {
        let (du, dv, duu, duv, dvv, smooth) = match s {
            Support::Plane(_) => (1., 1., 0., 0., 0., true),
            Support::Cone(_, r, m) => {
                let rho = r.abs() + max_v * m.abs();
                (rho, 1f64.hypot(*m), rho, m.abs(), 0., true)
            }
            Support::Sphere(_, r) => (*r, *r, *r, *r, *r, true),
            Support::Torus(_, r, t) => (r + t, *t, r + t, *t, *t, true),
            Support::Spline { surface, .. } => {
                use makepad_csg_brep::surface::surface::SurfaceKind;
                let SurfaceKind::BSpline(b) = surface.kind() else {
                    return Err("unsupported spline support".into());
                };
                let c = b.canonical().msg()?;
                let uk = expanded(&c.u_knots, &c.u_multiplicities);
                let vk = expanded(&c.v_knots, &c.v_multiplicities);
                let counts = [uk.len() - 1 - c.u_degree, vk.len() - 1 - c.v_degree];
                let d = derivatives(
                    &c.control_points,
                    &c.weights,
                    counts,
                    [c.u_degree, c.v_degree],
                    [uk, vk],
                )?;
                let smooth = [
                    (&c.u_multiplicities, c.u_degree),
                    (&c.v_multiplicities, c.v_degree),
                ]
                .into_iter()
                .all(|(m, p)| m[1..m.len() - 1].iter().all(|&n| n < p));
                if [
                    (&c.u_multiplicities, c.u_degree),
                    (&c.v_multiplicities, c.v_degree),
                ]
                .into_iter()
                .any(|(m, p)| m[1..m.len() - 1].iter().any(|&n| n > p))
                {
                    return Err("discontinuous pcurve support".into());
                }
                (
                    d.first[0],
                    d.first[1],
                    d.second[0][0],
                    d.second[0][1],
                    d.second[1][1],
                    smooth,
                )
            }
        };
        Ok(Self {
            du,
            dv,
            duu,
            duv,
            dvv,
            smooth,
        })
    }
    pub fn motion(&self, uv: Motion, su: f64, sv: f64) -> Motion {
        let jac = self.du * su + self.dv * sv;
        Motion {
            speed: jac * uv.speed,
            acceleration: if self.smooth {
                jac * uv.acceleration
                    + (self.duu * su * su + 2. * self.duv * su * sv + self.dvv * sv * sv)
                        * uv.speed.powi(2)
            } else {
                f64::INFINITY
            },
        }
    }
}

/// The endpoints constitute a polyline with a known error bound on each segment.
/// A large or ill-conditioned input is refused if the bound cannot be established.
pub(super) fn polygon(
    a: f64,
    b: f64,
    knots: &[f64],
    motion: Motion,
    error: f64,
    budget: &mut usize,
    eval: impl Fn(f64) -> R<Vec3>,
) -> R<(Vec<Vec3>, f64)> {
    let mut cuts = vec![a];
    cuts.extend(
        knots
            .iter()
            .copied()
            .filter(|&t| t > a.min(b) && t < a.max(b)),
    );
    if b < a {
        cuts[1..].reverse();
    }
    cuts.push(b);
    if !motion.speed.is_finite() || motion.acceleration.is_nan() {
        return Err("non-finite derivative bound for the trim".into());
    }
    let mut bound = 0.0_f64;
    let mut points = vec![eval(a)?];
    for pair in cuts.windows(2) {
        let h = (pair[1] - pair[0]).abs();
        // The speed-only bound also holds across a C0 surface knot.
        let n = (h * (motion.acceleration / (8. * error)).sqrt())
            .min(h * motion.speed / (2. * error))
            .ceil()
            .max(1.);
        if !n.is_finite() || n > *budget as f64 {
            return Err("cannot certify the whole trim at the file tolerance".into());
        }
        let n = n as usize;
        *budget -= n;
        let step = h / n as f64;
        bound = bound.max((step * step * motion.acceleration / 8.).min(step * motion.speed / 2.));
        for i in 1..=n {
            points.push(eval(pair[0] + (pair[1] - pair[0]) * i as f64 / n as f64)?);
        }
    }
    Ok((points, bound))
}

// Compare both polygonal paths at every vertex of either, in traversal order.
// Between consecutive stations the difference is linear, so its norm takes its
// maximum at an endpoint. This comparison covers both directions, including loops.
pub(super) fn agree(a: &[Vec3], b: &[Vec3], tol: f64) -> bool {
    fn stations(points: &[Vec3]) -> Vec<f64> {
        let mut s = vec![0.];
        for p in points.windows(2) {
            s.push(s.last().unwrap() + p[0].distance(p[1]));
        }
        let len = *s.last().unwrap();
        if len > 0. {
            for n in &mut s {
                *n /= len;
            }
        }
        s
    }
    let sa = stations(a);
    let sb = stations(b);
    fn vertices(a: &[Vec3], sa: &[f64], b: &[Vec3], sb: &[f64], tol: f64) -> bool {
        let mut j = 0;
        for (&p, &s) in a.iter().zip(sa) {
            while j + 2 < sb.len() && sb[j + 1] < s {
                j += 1;
            }
            let h = sb[j + 1] - sb[j];
            let t = if h > 0. {
                ((s - sb[j]) / h).clamp(0., 1.)
            } else {
                0.
            };
            if !(p.distance(b[j] + (b[j + 1] - b[j]) * t) <= tol) {
                return false;
            }
        }
        true
    }
    vertices(a, &sa, b, &sb, tol) && vertices(b, &sb, a, &sa, tol)
}
