//! Exact tensor-product surfaces for STEP's swept supports. Extrusion translates a
//! control polygon. Revolution takes its tensor product with the rational unit circle.
use super::{
    geometry::{Explain, Geometry},
    part21::*,
};
use makepad_csg_brep::{
    curve::curve::CurveKind,
    math::Vec3,
    nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData},
    surface::surface::Surface,
};

struct Basis {
    degree: usize,
    knots: Vec<f64>,
    mults: Vec<usize>,
    poles: Vec<Vec3>,
    weights: Vec<f64>,
}
const CIRCLE: [(f64, f64); 9] = [
    (1., 0.),
    (1., 1.),
    (0., 1.),
    (-1., 1.),
    (-1., 0.),
    (-1., -1.),
    (0., -1.),
    (1., -1.),
    (1., 0.),
];
fn circle_weight(i: usize) -> f64 {
    if i % 2 == 0 {
        1.
    } else {
        std::f64::consts::FRAC_1_SQRT_2
    }
}
fn bounds(pts: &[Vec3], axis: Vec3) -> (f64, f64) {
    pts.iter()
        .map(|p| p.dot(axis))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| {
            (a.min(p), b.max(p))
        })
}

enum Sweep {
    Linear(Vec3),
    Around { origin: Vec3, z: Vec3 },
}
impl Geometry<'_> {
    fn generator(&self, id: Id, points: &[Vec3], sweep: &Sweep) -> R<Basis> {
        let kind = self.file.kind(id)?;
        let args = self.file.fields(id, kind)?;
        if self.file.has(id, "B_SPLINE_CURVE_WITH_KNOTS") {
            let c = self.spline_curve(id)?;
            let CurveKind::BSpline(b) = c.kind() else {
                unreachable!()
            };
            let (poles, mut weights) = b.control_polygon().msg()?;
            if weights.is_empty() {
                weights.resize(poles.len(), 1.)
            } else {
                for w in &mut weights {
                    if *w == 0. {
                        *w = 1.
                    }
                }
            }
            let (knots, mults) = b.knots(None).msg()?;
            return Ok(Basis {
                degree: b.degree().msg()?,
                poles,
                weights,
                knots,
                mults,
            });
        }
        match kind {
            "LINE" => {
                let o = self.point(args.at(1)?.id()?)?;
                let v = self.vector(args.at(2)?.id()?)?;
                let q = v * (1. / v.length());
                // For an unbounded generator the trim gives the useful part of the line.
                let parameter = match sweep {
                    Sweep::Linear(d) => {
                        let t = q - *d * q.dot(*d);
                        let n = t.dot(t);
                        if n < 1e-20 {
                            return Err("the extrusion follows its own line".into());
                        }
                        t * (1. / n)
                    }
                    Sweep::Around { z, .. } => {
                        let n = q.dot(*z);
                        if n.abs() < 1e-12 {
                            return Err("an unbounded radial generator needs a trimmed curve before revolution".into());
                        }
                        *z * (1. / n)
                    }
                };
                let (lo, hi) = bounds(points, parameter);
                let offset = o.dot(parameter);
                let a = o + q * (lo - offset);
                let b = o + q * (hi - offset);
                if a.distance(b) < 1e-12 {
                    return Err("the swept line spans no length".into());
                }
                Ok(Basis {
                    degree: 1,
                    knots: vec![0., 1.],
                    mults: vec![2, 2],
                    poles: vec![a, b],
                    weights: vec![1., 1.],
                })
            }
            "CIRCLE" | "ELLIPSE" => {
                let f = self.frame(args.at(1)?.id()?)?;
                let rx = args.at(2)?.num()? * self.mm;
                let ry = if kind == "ELLIPSE" {
                    args.at(3)?.num()? * self.mm
                } else {
                    rx
                };
                if rx <= 0. || ry <= 0. {
                    return Err("the swept conic needs positive radii".into());
                }
                Ok(Basis {
                    degree: 2,
                    knots: vec![0., 1., 2., 3., 4.],
                    mults: vec![3, 2, 2, 2, 3],
                    poles: CIRCLE
                        .iter()
                        .map(|(x, y)| f.o + f.x * (rx * x) + f.y * (ry * y))
                        .collect(),
                    weights: (0..9).map(circle_weight).collect(),
                })
            }
            _ => Err(format!(
                "swept curve #{id} uses {kind}, which this version does not read"
            )),
        }
    }
    pub(super) fn vector(&self, id: Id) -> R<Vec3> {
        let args = self.file.fields(id, "VECTOR")?;
        let m = args.at(2)?.num()? * self.mm;
        if !m.is_finite() || m <= 0. {
            return Err(format!("vector #{id} has zero or invalid length"));
        }
        Ok(self.dir(args.at(1)?.id()?)? * m)
    }
    pub(super) fn swept(&self, id: Id, points: &[Vec3]) -> R<Surface> {
        let kind = self.file.kind(id)?;
        let a = self.file.fields(id, kind)?;
        let target = a.at(2)?.id()?;
        let sweep = if kind == "SURFACE_OF_LINEAR_EXTRUSION" {
            let d = self.vector(target)?;
            Sweep::Linear(d * (1. / d.length()))
        } else {
            let ax = self.file.fields(target, "AXIS1_PLACEMENT")?;
            let o = self.point(ax.at(1)?.id()?)?;
            let z = match ax.at(2)? {
                Value::Omitted => Vec3::new(0., 0., 1.),
                v => self.dir(v.id()?)?,
            };
            Sweep::Around { origin: o, z }
        };
        let b = self.generator(a.at(1)?.id()?, points, &sweep)?;
        let mut pts = vec![];
        let mut weights = vec![];
        let (du, dv, u, v, mu, mv) = match sweep {
            Sweep::Linear(d) => {
                let (lo, hi) = bounds(points, d);
                let (p, q) = bounds(&b.poles, d);
                let (l, h) = (lo - q, hi - p);
                if h <= l {
                    return Err("the extrusion spans no height".into());
                }
                for (pole, w) in b.poles.iter().zip(&b.weights) {
                    for t in [l, h] {
                        pts.push(*pole + d * t);
                        weights.push(*w)
                    }
                }
                (b.degree, 1, b.knots, vec![0., 1.], b.mults, vec![2, 2])
            }
            Sweep::Around { origin, z } => {
                for (i, (x, y)) in CIRCLE.iter().enumerate() {
                    for (pole, w) in b.poles.iter().zip(&b.weights) {
                        let c = origin + z * (*pole - origin).dot(z);
                        let radial = *pole - c;
                        pts.push(c + radial * (*x) + z.cross(radial) * (*y));
                        weights.push(*w * circle_weight(i));
                    }
                }
                (
                    2,
                    b.degree,
                    vec![0., 1., 2., 3., 4.],
                    b.knots,
                    vec![3, 2, 2, 2, 3],
                    b.mults,
                )
            }
        };
        Ok(BSplineSurface::create_canonical(&CanonicalSurfaceData {
            u_degree: du,
            v_degree: dv,
            control_points: &pts,
            weights: Some(&weights),
            u_knots: &u,
            v_knots: &v,
            u_multiplicities: &mu,
            v_multiplicities: &mv,
            form: Default::default(),
            knot_type: Default::default(),
            uv_domain: None,
        })
        .msg()?
        .into())
    }
}
