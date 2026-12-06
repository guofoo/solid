//! Parameters increase in the stored curve direction. A circle wraps at its positive X ray.
use super::*;
use std::f64::consts::TAU;

pub(super) const EPS: f64 = 1e-7;
pub(super) fn delta(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
pub(super) fn add(a: P2, u: P2, t: f64) -> P2 {
    [a[0] + u[0] * t, a[1] + u[1] * t]
}
pub(super) fn norm(u: P2) -> f64 {
    u[0].hypot(u[1])
}
pub(super) fn dot(u: P2, v: P2) -> f64 {
    u[0] * v[0] + u[1] * v[1]
}
pub(super) fn cross(u: P2, v: P2) -> f64 {
    u[0] * v[1] - u[1] * v[0]
}

#[derive(Clone, Copy)]
pub(super) enum Span {
    Line { a: P2, u: P2 },
    Round { c: P2, r: f64, start: f64, sweep: f64 },
}
impl Span {
    pub fn new(s: &Sketch, curve: Curve) -> Result<Self, String> {
        Ok(match curve {
            Curve::Line { a, b } => Self::Line {
                a: s.point(a)?,
                u: delta(s.point(b)?, s.point(a)?),
            },
            Curve::Circle { center, radius } => Self::Round {
                c: s.point(center)?,
                r: radius,
                start: 0.,
                sweep: TAU,
            },
            Curve::Arc {
                center,
                start,
                end,
                clockwise,
            } => {
                let c = s.point(center)?;
                let (a, b) = (delta(s.point(start)?, c), delta(s.point(end)?, c));
                let sign = if clockwise { -1. } else { 1. };
                Self::Round {
                    c,
                    r: norm(a),
                    start: a[1].atan2(a[0]),
                    sweep: sign * (sign * cross(a, b).atan2(dot(a, b))).rem_euclid(TAU),
                }
            }
        })
    }

    pub fn at(self, t: f64) -> P2 {
        match self {
            Self::Line { a, u } => add(a, u, t),
            Self::Round { c, r, start, sweep } => {
                let (sin, cos) = (start + t * sweep).sin_cos();
                add(c, [cos, sin], r)
            }
        }
    }

    pub fn parameter(self, p: P2) -> f64 {
        if norm(delta(self.at(0.), p)) <= EPS {
            return 0.;
        }
        if norm(delta(self.at(1.), p)) <= EPS {
            return 1.;
        }
        match self {
            Self::Line { a, u } => dot(delta(p, a), u) / dot(u, u),
            Self::Round { c, start, sweep, .. } => {
                let v = delta(p, c);
                ((v[1].atan2(v[0]) - start) * sweep.signum()).rem_euclid(TAU) / sweep.abs()
            }
        }
    }

    pub fn contains(self, at:P2) -> bool {
        let t=self.parameter(at).clamp(0.,1.);
        norm(delta(self.at(t),at))<=EPS
    }

    pub fn support_crossings(self, other: Self) -> Vec<P2> {
        use Span::*;
        match (self, other) {
            (Line { a, u }, Line { a: b, u: v }) => {
                let det = cross(u, v);
                if det.abs() <= 1e-12 * norm(u) * norm(v) {
                    return Vec::new();
                }
                vec![add(a, u, cross(delta(b, a), v) / det)]
            }
            (Line { a, u }, Round { c, r, .. }) | (Round { c, r, .. }, Line { a, u }) => {
                let foot = add(a, u, dot(delta(c, a), u) / dot(u, u));
                let h = norm(delta(foot, c));
                if h > r + EPS {
                    return Vec::new();
                }
                if (h - r).abs() <= EPS {
                    return vec![foot];
                }
                let t = ((r - h) * (r + h)).sqrt() / norm(u);
                vec![add(foot, u, -t), add(foot, u, t)]
            }
            (Round { c, r, .. }, Round { c: q, r: s, .. }) => {
                let v = delta(q, c);
                let d = norm(v);
                if d <= EPS || d > r + s + EPS || d < (r - s).abs() - EPS {
                    return Vec::new();
                }
                let u = v.map(|x| x / d);
                let along = (d * d + (r - s) * (r + s)) / (2. * d);
                let foot = add(c, u, along);
                let off = ((r - along) * (r + along)).max(0.).sqrt();
                if off <= EPS {
                    return vec![foot];
                }
                let normal = [-u[1], u[0]];
                vec![add(foot, normal, off), add(foot, normal, -off)]
            }
        }
    }

    /// Where the two curves meet: a crossing, or a touch (a tangent point) within the
    /// sketch's tolerance. A touch cuts a curve as a crossing does.
    pub fn intersections(self, other: Self) -> Vec<P2> {
        self.support_crossings(other).into_iter().filter(|&p| self.reaches(p) && other.reaches(p)).collect()
    }

    /// The one place where two curves said to be tangent touch, as the relation says it, even
    /// when the solved pose puts them a hair apart (or a hair across).
    pub fn touch(self, other: Self) -> Option<P2> {
        use Span::*;
        let p = match (self, other) {
            (Line { a, u }, Round { c, .. }) | (Round { c, .. }, Line { a, u }) => add(a, u, dot(delta(c, a), u) / dot(u, u)),
            (Round { c, r, .. }, Round { c: q, r: s, .. }) => {
                let v = delta(q, c);
                let d = norm(v);
                if d <= EPS {
                    return None;
                }
                let outside = (d - (r + s)).abs() <= (d - (r - s).abs()).abs();
                add(c, v, if outside || r >= s { r / d } else { -r / d })
            }
            _ => return None,
        };
        (self.reaches(p) && other.reaches(p)).then_some(p)
    }

    /// The distance from the point to the drawn curve, between its ends.
    pub fn distance(self, p: P2) -> f64 {
        let t = self.parameter(p);
        if (0. ..=1.).contains(&t) {
            norm(delta(self.at(t), p))
        } else {
            norm(delta(self.at(0.), p)).min(norm(delta(self.at(1.), p)))
        }
    }

    fn reaches(self, p: P2) -> bool {
        (0. ..=1.).contains(&self.parameter(p))
    }
}
