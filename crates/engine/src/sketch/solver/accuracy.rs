//! Check the pose that will actually be stored, including restored fixed anchors and
//! radii reconstructed from arc endpoints. Tolerances do not depend on the sketch extent.
use super::{cad, directed, wrapped, SolveError, P2};
const MM: f64 = crate::SMALLEST_LENGTH;
const DEGREES: f64 = crate::SMALLEST_ANGLE;

fn sub(p: P2, q: P2) -> P2 {
    [p[0] - q[0], p[1] - q[1]]
}
fn len(v: P2) -> f64 {
    v[0].hypot(v[1])
}
fn distance(a: P2, b: P2) -> f64 {
    len(sub(a, b))
}

// Makepad multiplies its stopping tolerance by the largest point span or circle diameter.
// Cap the resulting length tolerance before solving; verify the final stored pose separately.
pub(super) fn scale(system: &cad::System) -> f64 {
    let mut low = [f64::INFINITY; 2];
    let mut high = [f64::NEG_INFINITY; 2];
    for &i in &system.points {
        for k in 0..2 {
            low[k] = low[k].min(system.x[i + k]);
            high[k] = high[k].max(system.x[i + k]);
        }
    }
    let mut scale = (high[0] - low[0]).max(high[1] - low[1]).max(1.);
    for c in &system.circles {
        scale = scale.max(2. * system.x[c.r]);
    }
    scale
}

pub(super) fn options(system: &cad::System) -> cad::Options {
    let scale = scale(system);
    let mut options = cad::Options::default();
    options.tolerance = options.tolerance.min(MM * 0.25 / scale);
    options
}

pub(super) fn verify(
    system: &cad::System,
    ids: &[(u32, super::Constraint)],
    owner: impl Fn(usize) -> Option<usize>,
) -> Result<(), SolveError> {
    use cad::Constraint::*;
    let at = |id| system.at(id);
    let line = |id: cad::LineId| {
        let l = system.lines[id.0];
        (at(l.a), sub(at(l.b), at(l.a)))
    };
    let round = |id: cad::CircleId| (at(system.circles[id.0].center), system.radius(id));
    let to_line = |p: P2, l| {
        let (a, v) = line(l);
        let w = sub(p, a);
        let u = v.map(|x| x / len(v));
        (u[0] * w[1] - u[1] * w[0]).abs()
    };
    let mut failing = Vec::new();
    let mut invalid_arc = false;
    for (i, &c) in system.constraints.iter().enumerate() {
        let met = match c {
            Fix(p, a) => distance(at(p), a) <= MM,
            Coincident(p, q) => distance(at(p), at(q)) <= MM,
            Midpoint(p,l) => {
                let (a,v) = line(l);
                distance(at(p), [a[0]+0.5*v[0],a[1]+0.5*v[1]]) <= MM
            }
            Symmetric(p,q,l) => {
                let a=at(p); let b=at(q); let (_,axis)=line(l);
                let delta=sub(a,b);
                to_line([(a[0]+b[0])*0.5,(a[1]+b[1])*0.5],l)<=MM
                    && ((delta[0]*axis[0]+delta[1]*axis[1])/len(axis)).abs()<=MM
            }
            DistanceX(p,q,x) => (at(q)[0]-at(p)[0]-x).abs()<=MM,
            DistanceY(p,q,y) => (at(q)[1]-at(p)[1]-y).abs()<=MM,
            Horizontal(l) => {
                let [x, y] = line(l).1;
                y.abs() <= MM && y.abs().atan2(x.abs()).to_degrees() <= DEGREES
            }
            Vertical(l) => {
                let [x, y] = line(l).1;
                x.abs() <= MM && x.abs().atan2(y.abs()).to_degrees() <= DEGREES
            }
            PointOnLine(p, l) => to_line(at(p), l) <= MM,
            PointLineDistance(p, l, v) => (to_line(at(p), l) - v).abs() <= MM,
            Distance(p, q, v) => (distance(at(p), at(q)) - v).abs() <= MM,
            Length(l, v) => (len(line(l).1) - v).abs() <= MM,
            EqualLength(l, m) => (len(line(l).1) - len(line(m).1)).abs() <= MM,
            EqualRadius(a, b) => (round(a).1 - round(b).1).abs() <= MM,
            Radius(c, v) => (round(c).1 - v).abs() <= MM,
            PointOnCircle(p, c) => {
                let (ctr, r) = round(c);
                (distance(at(p), ctr) - r).abs() <= MM
            }
            Tangent(l, c) => {
                let (ctr, r) = round(c);
                (to_line(ctr, l) - r).abs() <= MM
            }
            TangentAt(l, c, p) => (directed(line(l).1, sub(at(p), round(c).0)).abs() - 90.).abs() <= DEGREES,
            TangentCircles(a, b) => {
                let (p, r) = round(a);
                let (q, s) = round(b);
                let d = distance(p, q);
                (d - (r + s)).abs().min((d - (r - s).abs()).abs()) <= MM
            }
            Parallel(a, b) => {
                let angle = directed(line(a).1, line(b).1).abs();
                angle.min(180. - angle) <= DEGREES
            }
            Perpendicular(a, b) => (directed(line(a).1, line(b).1).abs() - 90.).abs() <= DEGREES,
            Angle(a, b, v) => wrapped(directed(line(a).1, line(b).1) - v.to_degrees()).abs() <= DEGREES,
            _ => unreachable!("only constraints emitted by the sketch adapter"),
        };
        if !met {
            match owner(i) {
                None => invalid_arc = true,
                Some(user) if !failing.contains(&ids[user].0) => failing.push(ids[user].0),
                Some(_) => {}
            }
        }
    }
    if failing.is_empty() && !invalid_arc {
        Ok(())
    } else {
        Err(SolveError {
            collapsed_curve: None,
            message: EXCEEDS_TOLERANCE.into(),
            failing,
        })
    }
}

/// The largest distance (mm) by which the pose in `system` misses its dimensions and relations
/// (N-088): what [`verify`] holds to 0.000001 mm, measured rather than checked. An angle that
/// misses by a turns a line's far end by a times the sketch's extent ([`scale`]). Reads the
/// pose; changes nothing about how it was solved.
pub(super) fn miss(system: &cad::System) -> f64 {
    use cad::Constraint::*;
    let at = |id| system.at(id);
    let line = |id: cad::LineId| {
        let l = system.lines[id.0];
        (at(l.a), sub(at(l.b), at(l.a)))
    };
    let round = |id: cad::CircleId| (at(system.circles[id.0].center), system.radius(id));
    let to_line = |p: P2, l| {
        let (a, v) = line(l);
        let w = sub(p, a);
        let u = v.map(|x| x / len(v));
        (u[0] * w[1] - u[1] * w[0]).abs()
    };
    let reach = scale(system);
    let turn = |degrees: f64| degrees.abs().to_radians() * reach;
    let mut worst = 0f64;
    for &c in &system.constraints {
        let off = match c {
            Fix(p, a) => distance(at(p), a),
            Coincident(p, q) => distance(at(p), at(q)),
            Midpoint(p, l) => {
                let (a, v) = line(l);
                distance(at(p), [a[0] + 0.5 * v[0], a[1] + 0.5 * v[1]])
            }
            Symmetric(p, q, l) => {
                let (a, b) = (at(p), at(q));
                let (_, axis) = line(l);
                let delta = sub(a, b);
                to_line([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5], l).max(((delta[0] * axis[0] + delta[1] * axis[1]) / len(axis)).abs())
            }
            DistanceX(p, q, x) => (at(q)[0] - at(p)[0] - x).abs(),
            DistanceY(p, q, y) => (at(q)[1] - at(p)[1] - y).abs(),
            Horizontal(l) => line(l).1[1].abs(),
            Vertical(l) => line(l).1[0].abs(),
            PointOnLine(p, l) => to_line(at(p), l),
            PointLineDistance(p, l, v) => (to_line(at(p), l) - v).abs(),
            Distance(p, q, v) => (distance(at(p), at(q)) - v).abs(),
            Length(l, v) => (len(line(l).1) - v).abs(),
            EqualLength(l, m) => (len(line(l).1) - len(line(m).1)).abs(),
            EqualRadius(a, b) => (round(a).1 - round(b).1).abs(),
            Radius(c, v) => (round(c).1 - v).abs(),
            PointOnCircle(p, c) => {
                let (ctr, r) = round(c);
                (distance(at(p), ctr) - r).abs()
            }
            Tangent(l, c) => {
                let (ctr, r) = round(c);
                (to_line(ctr, l) - r).abs()
            }
            TangentAt(l, c, p) => turn((directed(line(l).1, sub(at(p), round(c).0)).abs() - 90.).abs()),
            TangentCircles(a, b) => {
                let (p, r) = round(a);
                let (q, s) = round(b);
                let d = distance(p, q);
                (d - (r + s)).abs().min((d - (r - s).abs()).abs())
            }
            Parallel(a, b) => {
                let angle = directed(line(a).1, line(b).1).abs();
                turn(angle.min(180. - angle))
            }
            Perpendicular(a, b) => turn((directed(line(a).1, line(b).1).abs() - 90.).abs()),
            Angle(a, b, v) => turn(wrapped(directed(line(a).1, line(b).1) - v.to_degrees())),
            _ => 0.,
        };
        if off.is_finite() {
            worst = worst.max(off);
        }
    }
    worst
}

pub(super) const EXCEEDS_TOLERANCE: &str = "The sketch exceeds the absolute tolerance of 0.000001 mm or 0.000001 degrees.";
