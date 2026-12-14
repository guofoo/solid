//! Common normals of trimmed lines and circles. Only interior, overlapping
//! portions compete: the taper at a tangent end is a fillet termination.
use super::{Body, Kernel, P3, TOL, cross, dot, len, scale, sub, unit};
use makepad_csg_brep::{
    curve::{
        curve::{Curve, CurveKind},
        line::Line,
    },
    math::Point3,
    topology::{FaceId, face},
};
use makepad_csg_brep_model::query;

fn at(p: P3, n: P3, t: f64) -> P3 {
    std::array::from_fn(|i| p[i] + n[i] * t)
}
fn point(p: P3) -> Point3 {
    Point3::new(p[0], p[1], p[2])
}

pub(super) struct Section {
    pub start: P3,
    pub end: P3,
}

impl Section {
    pub fn on_face(&self, k: &Kernel, b: &mut Body, f: FaceId) -> bool {
        let Ok(line) = Line::create_line_segment(3, point(self.start), point(self.end), None)
        else {
            return false;
        };
        let curve = [Some(Curve::from(line))];
        let Ok(parts) =
            face::p2::create_curves_by_trimming(k, b, f, None, Some(&curve), None, true, false)
        else {
            return false;
        };
        parts.curves_3d.into_iter().flatten().any(|c| {
            let iv = c.natural_interval();
            let (Ok(a), Ok(z)) = (c.evaluate_point(k, iv.min()), c.evaluate_point(k, iv.max()))
            else {
                return false;
            };
            len(sub(a.to_array(), self.start)) < 1e-7 && len(sub(z.to_array(), self.end)) < 1e-7
        })
    }
}

pub(super) enum Trim {
    Line { a: P3, b: P3 },
    Ring(Ring),
}
pub(super) struct Ring {
    center: P3,
    pub axis: P3,
    radius: f64,
    directions: [P3; 3],
    closed: bool,
}
impl Ring {
    fn contains(&self, v: P3) -> bool {
        if self.closed {
            return true;
        }
        let [a, m, b] = self.directions;
        let angle = |v| {
            dot(cross(a, v), self.axis)
                .atan2(dot(a, v))
                .rem_euclid(std::f64::consts::TAU)
        };
        let (v, m, b) = (angle(v), angle(m), angle(b));
        if m < b {
            v > TOL && v < b - TOL
        } else {
            v > b + TOL && v < std::f64::consts::TAU - TOL
        }
    }

    fn overlap(&self, other: &Ring) -> Vec<P3> {
        let x = self.directions[1];
        let y = cross(self.axis, x);
        let mut angles = vec![0., std::f64::consts::TAU];
        for p in self.directions.iter().chain(&other.directions) {
            angles.push(
                dot(*p, y)
                    .atan2(dot(*p, x))
                    .rem_euclid(std::f64::consts::TAU),
            );
        }
        angles.sort_by(f64::total_cmp);
        angles
            .windows(2)
            .filter(|w| w[1] - w[0] > TOL)
            .filter_map(|w| {
                let (s, c) = (0.5 * (w[0] + w[1])).sin_cos();
                let dir = at(scale(x, c), y, s);
                (self.contains(dir) && other.contains(dir)).then_some(dir)
            })
            .collect()
    }

    fn section(&self, dir: P3, end: P3) -> Section {
        let start = at(self.center, dir, self.radius);
        Section { start, end }
    }
}

impl Trim {
    /// Two trims of one curve: pieces of one line, or of one circle. A tangent chain's pieces
    /// of the curve a person picked are that edge to them, not edges reached by running on.
    pub fn same_curve(&self, other: &Self) -> bool {
        const NEAR: f64 = 1e-6;
        let on_line = |a: P3, b: P3, p: P3| {
            let d = sub(b, a);
            len(cross(d, sub(p, a))) <= NEAR * len(d).max(1.)
        };
        match (self, other) {
            (Trim::Line { a, b }, Trim::Line { a: c, b: d }) => on_line(*a, *b, *c) && on_line(*a, *b, *d),
            (Trim::Ring(r), Trim::Ring(q)) => len(sub(r.center, q.center)) <= NEAR
                && (r.radius - q.radius).abs() <= NEAR
                && len(cross(r.axis, q.axis)) <= NEAR,
            _ => false,
        }
    }

    pub fn read(k: &Kernel, b: &Body, e: &query::EdgeInfo) -> Option<Self> {
        let data = b.edge(e.id).ok()?;
        let curve = data.curve.as_ref()?;
        if e.shape == query::EdgeShape::Line && curve.is_linear(k, TOL, false).ok()?.linear {
            return Some(Self::Line {
                a: e.start,
                b: e.end,
            });
        }
        let (frame, radius) = match curve.kind() {
            CurveKind::Ellipse(e) if (e.x_radius() - e.y_radius()).abs() < TOL => {
                (e.position().clone(), e.x_radius())
            }
            CurveKind::BSpline(spline) => {
                // A circle fitted at sample points supplies a candidate, not a bound
                // on what lies between the samples. Certify the entire trimmed arc.
                let (f, r, _, _) = curve.is_arc(k, 16, TOL).ok()??;
                use makepad_csg_brep::nurbs::math::NOW;
                use makepad_csg_brep::nurbs::nurbs_crv::{create_bez_segments, crv_trim};
                let mut spline = spline.clone();
                let iv = data.interval;
                let part =
                    crv_trim(spline.get_or_create_gw_nurb().ok()?, iv.min(), iv.max()).ok()?;
                for span in create_bez_segments(&part).ok()? {
                    let poles: Vec<_> = span
                        .cpts()
                        .iter()
                        .map(|p| {
                            let w = if p.w == NOW { 1. } else { p.w };
                            (sub(p.to_euclid().to_array(), f.origin().to_array()), w)
                        })
                        .collect();
                    if !circular_span(&poles, f.z_axis().to_array(), r) {
                        return None;
                    }
                }
                (f, r)
            }
            _ => return None,
        };
        let center = frame.origin().to_array();
        Some(Self::Ring(Ring {
            center,
            axis: frame.z_axis().to_array(),
            radius,
            directions: [e.start, e.mid, e.end].map(|p| scale(sub(p, center), 1. / radius)),
            closed: data.vertices[0] == data.vertices[1],
        }))
    }

    pub fn sections(&self, other: &Self) -> Vec<Section> {
        let mut pairs = Vec::new();
        match (self, other) {
            (Self::Line { a, b }, Self::Line { a: c, b: d }) => {
                let (Some(u), Some(v)) = (unit(sub(*b, *a)), unit(sub(*d, *c))) else {
                    return pairs;
                };
                if len(cross(u, v)) > TOL {
                    return pairs;
                }
                let x = dot(sub(*c, *a), u);
                let y = dot(sub(*d, *a), u);
                let (lo, hi) = (x.min(y).max(0.), x.max(y).min(len(sub(*b, *a))));
                if lo + TOL < hi {
                    let start = at(*a, u, (lo + hi) * 0.5);
                    let v = sub(sub(*c, *a), scale(u, x));
                    pairs.push(Section {
                        start,
                        end: at(start, v, 1.),
                    });
                }
            }
            (Self::Ring(a), Self::Ring(b)) => {
                if len(cross(a.axis, b.axis)) > TOL {
                    return pairs;
                }
                let shift = sub(b.center, a.center);
                let lateral = sub(shift, scale(a.axis, dot(shift, a.axis)));
                if len(lateral) < TOL {
                    for dir in a.overlap(b) {
                        pairs.push(a.section(dir, at(b.center, dir, b.radius)));
                    }
                } else if let Some(u) = unit(lateral) {
                    for dir in [u, scale(u, -1.)].into_iter().filter(|d| a.contains(*d)) {
                        for v in [dir, scale(dir, -1.)]
                            .into_iter()
                            .filter(|d| b.contains(*d))
                        {
                            pairs.push(a.section(dir, at(b.center, v, b.radius)));
                        }
                    }
                }
            }
            (Self::Ring(r), Self::Line { a, b }) | (Self::Line { a, b }, Self::Ring(r)) => {
                let Some(u) = unit(sub(*b, *a)) else {
                    return pairs;
                };
                if dot(u, r.axis).abs() > TOL {
                    return pairs;
                }
                let t = dot(sub(r.center, *a), u);
                if t <= TOL || t >= len(sub(*b, *a)) - TOL {
                    return pairs;
                }
                let foot = at(*a, u, t);
                let dir = cross(r.axis, u);
                for d in [dir, scale(dir, -1.)]
                    .into_iter()
                    .filter(|d| r.contains(*d))
                {
                    let section = r.section(d, foot);
                    if matches!(self, Self::Ring(_)) {
                        pairs.push(section);
                    } else {
                        pairs.push(Section {
                            start: foot,
                            end: section.start,
                        });
                    }
                }
            }
        }
        pairs
    }
}

// In homogeneous Bezier coordinates a circle satisfies P.P - r²W² = 0.
// The largest Bernstein coefficient bounds the polynomial over the whole span.
fn circular_span(poles: &[(P3, f64)], axis: P3, r: f64) -> bool {
    if poles.is_empty() || poles.len() > 17 || r <= TOL {
        return false;
    }
    let mut least_weight = f64::INFINITY;
    for &(p, w) in poles {
        if w <= 0. || dot(p, axis).abs() > TOL {
            return false;
        }
        least_weight = least_weight.min(w);
    }
    let n = poles.len() - 1;
    let choose =
        |n: usize, i: usize| (1..=i.min(n - i)).fold(1., |v, j| v * (n + 1 - j) as f64 / j as f64);
    (0..=2 * n).all(|k| {
        let mut residual = 0.;
        for i in k.saturating_sub(n)..=n.min(k) {
            let j = k - i;
            let ((a, w), (b, v)) = (poles[i], poles[j]);
            residual += choose(n, i) * choose(n, j) * w * v * (dot(a, b) - r * r);
        }
        residual.abs() <= choose(2 * n, k) * least_weight.powi(2) * r * TOL
    })
}
