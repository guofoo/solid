//! A preferred pcurve controls the edge. Check its lift on the STEP surface against the
//! 3D curve, including traversal direction, before using the 3D curve as the kernel trim.
mod envelope;
use super::{
    flux::Support,
    geometry::{Explain, Geometry},
    part21::*,
};
use makepad_csg_brep::{
    curve::{curve::Curve, ellipse::Ellipse},
    geom::extent1d::Extent1d,
    kernel::Kernel,
    math::{Vec2, Vec3},
};
use std::f64::consts::TAU;

enum ParamCurve {
    Line {
        origin: Vec3,
        direction: Vec3,
    },
    Finite {
        curve: Curve,
        seeds: Vec<(f64, Vec3)>,
    },
}

fn xy(g: &Geometry, id: Id, kind: &str) -> R<Vec3> {
    let v = g.file.fields(id, kind)?.at(1)?.nums()?;
    let [x, y] = v[..] else {
        return Err(format!("expected two coordinates at #{id}"));
    };
    Ok(Vec3::new(x, y, 0.))
}

impl ParamCurve {
    fn read(k: &Kernel, g: &Geometry, id: Id) -> R<Self> {
        let kind = g.file.kind(id)?;
        let a = g.file.fields(id, kind)?;
        let direction = |id| -> R<Vec3> {
            let v = xy(g, id, "DIRECTION")?;
            if v.length() <= 0. {
                return Err("zero direction in parameter space".into());
            }
            Ok(v * (1. / v.length()))
        };
        let curve = match kind {
            "LINE" => {
                let v = g.file.fields(a.at(2)?.id()?, "VECTOR")?;
                let magnitude = v.at(2)?.num()?;
                if magnitude <= 0. {
                    return Err("the pcurve vector needs a positive length".into());
                }
                return Ok(Self::Line {
                    origin: xy(g, a.at(1)?.id()?, "CARTESIAN_POINT")?,
                    direction: direction(v.at(1)?.id()?)?,
                });
            }
            "CIRCLE" | "ELLIPSE" => {
                let axis = g.file.fields(a.at(1)?.id()?, "AXIS2_PLACEMENT_2D")?;
                let origin = xy(g, axis.at(1)?.id()?, "CARTESIAN_POINT")?;
                let x = match axis.at(2)? {
                    Value::Omitted => Vec3::new(1., 0., 0.),
                    v => direction(v.id()?)?,
                };
                let rx = a.at(2)?.num()?;
                let ry = if kind == "CIRCLE" {
                    rx
                } else {
                    a.at(3)?.num()?
                };
                if rx <= 0. || ry <= 0. {
                    return Err("non-positive pcurve radius".into());
                }
                Ellipse::new(
                    k,
                    origin,
                    x,
                    Vec3::new(-x.y, x.x, 0.),
                    Extent1d::from_raw(0., 360.),
                    rx,
                    ry,
                    &Default::default(),
                )
                .msg()?
                .into()
            }
            _ if g.file.has(id, "B_SPLINE_CURVE_WITH_KNOTS") => {
                g.spline_points(id, |i| xy(g, i, "CARTESIAN_POINT"))?
            }
            _ => {
                return Err(format!(
                    "the 2D {kind} trim is unsupported. Export the part with 3D edge curves."
                ))
            }
        };
        let iv = curve.natural_interval();
        let seeds = (0..=48)
            .map(|i| {
                let t = iv.min() + (iv.max() - iv.min()) * i as f64 / 48.;
                Ok((t, curve.evaluate_point(k, t).msg()?))
            })
            .collect::<R<_>>()?;
        Ok(Self::Finite { curve, seeds })
    }

    fn reference(&self) -> Vec3 {
        match self {
            Self::Line { origin, .. } => *origin,
            Self::Finite { seeds, .. } => seeds[0].1,
        }
    }
    fn project(&self, k: &Kernel, p: Vec3) -> R<(Vec3, Vec3, f64)> {
        match self {
            Self::Line { origin, direction } => Ok((
                *origin + *direction * (p - *origin).dot(*direction),
                *direction,
                (p - *origin).dot(*direction),
            )),
            Self::Finite { curve, seeds } => {
                let mut t = seeds
                    .iter()
                    .min_by(|(_, a), (_, b)| a.distance(p).total_cmp(&b.distance(p)))
                    .unwrap()
                    .0;
                let iv = curve.natural_interval();
                for _ in 0..24 {
                    let g = curve.evaluate(k, t, 1, false, true).msg()?;
                    let m = g[1].dot(g[1]);
                    if m <= 0. {
                        break;
                    }
                    let next = (t + (p - g[0]).dot(g[1]) / m).clamp(iv.min(), iv.max());
                    if t == next {
                        break;
                    }
                    t = next;
                }
                let v = curve.evaluate(k, t, 1, false, true).msg()?;
                Ok((v[0], v[1], t))
            }
        }
    }
}

// STEP parameter lengths are in the representation's unit. Angles use the plane-angle
// unit. The conical meridian parameter is distance along the generator.
pub(super) fn check(
    k: &Kernel,
    g: &Geometry,
    id: Id,
    c: &Curve,
    interval: Extent1d,
    same: bool,
    preferred: bool,
) -> R<Option<Id>> {
    let a = g.file.fields(id, "PCURVE")?;
    let sid = a.at(1)?.id()?;
    if g.file.normalized_uv.contains(&sid) {
        // An implicit knot sequence does not specify a numeric UV scale for an
        // auxiliary pcurve. Only the spatial curve is authoritative in this case.
        if !preferred {
            return Ok(Some(sid));
        }
        return Err(format!("surface #{sid} has implicit uniform knots. Export explicit knots or use its 3D edge curves as the preferred trims."));
    }
    let rep = g
        .file
        .fields(a.at(2)?.id()?, "DEFINITIONAL_REPRESENTATION")?;
    let ids = rep.at(1)?.ids()?;
    let [trim] = ids[..] else {
        return Err("the preferred trim needs one 2D curve".into());
    };
    let trim = ParamCurve::read(k, g, trim)?;
    let kind = g.file.kind(sid)?;
    let spline;
    let support = if g.file.has(sid, "B_SPLINE_SURFACE_WITH_KNOTS") {
        spline = g.surface(k, sid, &[])?;
        Support::new(k, g, sid, &spline)?
    } else {
        Support::analytic(g, sid)?
    };
    let (su, sv, wrap_u, wrap_v) = match &support {
        Support::Plane(_) => (g.mm, g.mm, false, false),
        Support::Sphere(..) => (g.angle, g.angle, true, false),
        Support::Torus(..) => (g.angle, g.angle, true, true),
        Support::Cone(_, _, slope) => (g.angle, g.mm / (1. + slope * slope).sqrt(), true, false),
        Support::Spline { .. } => (1., 1., false, false),
    };
    let center = trim.reference();
    let neighbors = |value: f64, ref_value: f64, wrap: bool| {
        if !wrap {
            return vec![value];
        }
        let period = TAU / g.angle;
        let near = value + period * ((ref_value - value) / period).round();
        vec![near, near - period, near + period]
    };
    // Projection supplies candidate corresponding stations, not proof of agreement.
    let mut stations: Vec<(f64, f64)> = Vec::new();
    let period = match &trim {
        ParamCurve::Finite { curve, .. }
            if matches!(
                curve.kind(),
                makepad_csg_brep::curve::curve::CurveKind::Ellipse(_)
            ) =>
        {
            let iv = curve.natural_interval();
            Some(iv.max() - iv.min())
        }
        _ => None,
    };
    for sample in 0..=32 {
        let t = interval.min() + (interval.max() - interval.min()) * sample as f64 / 32.;
        let v = c.evaluate(k, t, 1, false, true).msg()?;
        let uv = support.uv(k, v[0], g.tol)?;
        let mut matched = None;
        for u in neighbors(uv.x / su, center.x, wrap_u) {
            for y in neighbors(uv.y / sv, center.y, wrap_v) {
                let (p, d, mut param) = trim.project(k, Vec3::new(u, y, 0.))?;
                let (point, du, dv) = support.at(k, Vec2::new(p.x * su, p.y * sv))?;
                if point.distance(v[0]) > g.tol {
                    continue;
                }
                let tangent = du * (d.x * su) + dv * (d.y * sv);
                if sample == 0
                    || sample == 32
                    || v[1].dot(tangent) * (if same { 1. } else { -1. }) > 0.
                {
                    if let Some(&(_, previous)) = stations.last() {
                        if let Some(period) = period {
                            param += period * f64::round((previous - param) / period);
                        }
                        if (param - previous) * (if same { 1. } else { -1. }) < -1e-10 {
                            continue;
                        }
                        if matched.is_some_and(|other: f64| {
                            (other - previous).abs() < (param - previous).abs()
                        }) {
                            continue;
                        }
                    }
                    if stations.is_empty() && matched.is_some() {
                        continue;
                    }
                    matched = Some(param);
                }
            }
        }
        if let Some(p) = matched {
            stations.push((t, p));
        } else {
            return Err(format!("its path or direction on {kind} disagrees with the 3D edge. Export matching 3D curves and pcurves."));
        }
    }
    let (space_motion, space_knots) = envelope::curve(c, k)?;
    let (uv_motion, mut uv_knots) = match &trim {
        ParamCurve::Line { .. } => (
            envelope::Motion {
                speed: 1.,
                acceleration: 0.,
            },
            vec![],
        ),
        ParamCurve::Finite { curve, .. } => envelope::curve(curve, k)?,
    };
    let eval_uv = |t: f64| -> R<Vec3> {
        match &trim {
            ParamCurve::Line { origin, direction } => Ok(*origin + *direction * t),
            ParamCurve::Finite { curve, .. } => curve
                .evaluate_point(
                    k,
                    period.map_or(t, |h| {
                        (t - curve.natural_interval().min()).rem_euclid(h)
                            + curve.natural_interval().min()
                    }),
                )
                .msg(),
        }
    };
    if let Some(h) = period {
        let original = uv_knots.clone();
        uv_knots.extend(original.iter().map(|t| t - h));
        uv_knots.extend(original.iter().map(|t| t + h));
        uv_knots.sort_by(f64::total_cmp);
        uv_knots.dedup();
    }
    let mut max_v = 0.0_f64;
    for pair in stations.windows(2) {
        max_v = max_v
            .max(eval_uv(pair[0].1)?.y.abs() + uv_motion.speed * (pair[1].1 - pair[0].1).abs());
    }
    let lift = envelope::Lift::new(&support, max_v * sv)?.motion(uv_motion, su, sv);
    let mut budget = 500_000;
    let poly_error = g.tol / 8.;
    for pair in stations.windows(2) {
        let [(a, u), (b, v)] = [pair[0], pair[1]];
        let (space, space_error) = envelope::polygon(
            a,
            b,
            &space_knots,
            space_motion,
            poly_error,
            &mut budget,
            |t| c.evaluate_point(k, t).msg(),
        )?;
        let (lifted, lift_error) =
            envelope::polygon(u, v, &uv_knots, lift, poly_error, &mut budget, |t| {
                let uv = eval_uv(t)?;
                Ok(support.at(k, Vec2::new(uv.x * su, uv.y * sv))?.0)
            })?;
        if !envelope::agree(&space, &lifted, g.tol - space_error - lift_error) {
            return Err(format!("its path or direction on {kind} disagrees with the 3D edge. Export matching 3D curves and pcurves."));
        }
    }
    Ok(None)
}
