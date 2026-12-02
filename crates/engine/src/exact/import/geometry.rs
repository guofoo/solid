use super::part21::*;
use k::{
    curve::{curve::Curve, ellipse::Ellipse, line::Line},
    geom::{extent1d::Extent1d, extent2d::Extent2d},
    kernel::Kernel,
    math::{Vec2, Vec3},
    nurbs::{
        b_spline_curve::{BSplineCurve, CanonicalData},
        b_spline_surface::{BSplineSurface, CanonicalSurfaceData},
    },
    surface::{cone::Cone, plane::Plane, sphere::Sphere, surface::Surface, torus::Torus},
};
use makepad_csg_brep as k;

pub(super) trait Explain<T> {
    fn msg(self) -> R<T>;
}
impl<T, E: std::fmt::Display> Explain<T> for Result<T, E> {
    fn msg(self) -> R<T> {
        self.map_err(|e| e.to_string())
    }
}
fn unit(v: Vec3) -> R<Vec3> {
    let l = v.length();
    if l.is_finite() && l > 1e-15 {
        Ok(v * (1. / l))
    } else {
        Err("a direction has zero or invalid length".into())
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub o: Vec3,
    pub x: Vec3,
    pub y: Vec3,
    pub z: Vec3,
}
pub struct Geometry<'a> {
    pub file: &'a File,
    pub mm: f64,
    pub angle: f64,
    pub tol: f64,
    pub unverified_trims: std::cell::RefCell<Vec<(Id, Id, Id)>>,
}
fn ints(v: &Value) -> R<Vec<usize>> {
    v.nums()?
        .into_iter()
        .map(|n| {
            if (1.0..=33.).contains(&n) && n.fract() == 0. {
                Ok(n as usize)
            } else {
                Err("invalid spline knot multiplicity".into())
            }
        })
        .collect()
}
fn degree(v: &Value) -> R<usize> {
    let n = v.num()?;
    if (1.0..=32.).contains(&n) && n.fract() == 0. {
        Ok(n as usize)
    } else {
        Err("unsupported spline degree".into())
    }
}
fn knots(n: usize, d: usize, m: &[usize], u: &[f64]) -> R<()> {
    if n <= d
        || m.len() != u.len()
        || u.len() < 2
        || u.windows(2).any(|a| a[0] >= a[1])
        || m.iter().sum::<usize>() != n + d + 1
    {
        return Err("inconsistent spline degree, poles or knots".into());
    }
    Ok(())
}
impl Frame {
    /// Part 42 first_proj_axis: the omitted reference is global X projected
    /// perpendicular to Z. Global Y is the fallback only at a parallel pole.
    pub(super) fn from_axes(o: Vec3, z: Vec3, reference: Option<Vec3>) -> R<Self> {
        let reference = reference.unwrap_or_else(|| {
            if z.y == 0. && z.z == 0. {
                Vec3::new(0., 1., 0.)
            } else {
                Vec3::new(1., 0., 0.)
            }
        });
        let y = unit(z.cross(reference)).map_err(|_| "the placement has parallel axes")?;
        Ok(Self {
            o,
            x: y.cross(z),
            y,
            z,
        })
    }
}

impl Geometry<'_> {
    /// Edge tolerance also controls the kernel's projection used to integrate trimmed faces.
    /// Keep the working precision finer than the file's allowance for boundary residuals.
    pub fn working_tolerance(&self) -> f64 {
        self.tol.min(1e-9)
    }
    fn xyz(&self, id: Id, kind: &str) -> R<Vec3> {
        let a = self.file.fields(id, kind)?.at(1)?.nums()?;
        let [x, y, z] = a[..] else {
            return Err(format!("#{id} is not three-dimensional"));
        };
        Ok(Vec3::new(x, y, z))
    }
    pub fn point(&self, id: Id) -> R<Vec3> {
        Ok(self.xyz(id, "CARTESIAN_POINT")? * self.mm)
    }
    pub(super) fn dir(&self, id: Id) -> R<Vec3> {
        unit(self.xyz(id, "DIRECTION")?)
    }
    pub fn vertex(&self, id: Id) -> R<Vec3> {
        self.point(self.file.fields(id, "VERTEX_POINT")?.at(1)?.id()?)
    }
    pub fn frame(&self, id: Id) -> R<Frame> {
        let a = self.file.fields(id, "AXIS2_PLACEMENT_3D")?;
        let o = self.point(a.at(1)?.id()?)?;
        let z = match a.at(2)? {
            Value::Omitted => Vec3::new(0., 0., 1.),
            v => self.dir(v.id()?)?,
        };
        let reference = match a.at(3)? {
            Value::Omitted => None,
            v => Some(self.dir(v.id()?)?),
        };
        Frame::from_axes(o, z, reference)
    }
    pub(super) fn spline_parts(&self, id: Id, kind: &str, base: usize) -> R<(&[Value], &[Value])> {
        let knots = if kind == "B_SPLINE_CURVE" {
            "B_SPLINE_CURVE_WITH_KNOTS"
        } else {
            "B_SPLINE_SURFACE_WITH_KNOTS"
        };
        let w = self.file.fields(id, knots)?;
        if let Ok(b) = self.file.fields(id, kind) {
            Ok((b, w))
        } else if w.len() > base {
            Ok((&w[1..1 + base], &w[1 + base..]))
        } else {
            Err(format!("incomplete spline #{id}"))
        }
    }
    pub(super) fn spline_curve(&self, id: Id) -> R<Curve> {
        self.spline_points(id, |point| self.point(point))
    }
    pub(super) fn spline_points(&self, id: Id, point: impl Fn(Id) -> R<Vec3>) -> R<Curve> {
        let (a, b) = self.spline_parts(id, "B_SPLINE_CURVE", 5)?;
        let d = degree(a.at(0)?)?;
        let pts = a
            .at(1)?
            .ids()?
            .into_iter()
            .map(point)
            .collect::<R<Vec<_>>>()?;
        let m = ints(b.at(0)?)?;
        let u = b.at(1)?.nums()?;
        knots(pts.len(), d, &m, &u)?;
        let weights = self
            .file
            .fields(id, "RATIONAL_B_SPLINE_CURVE")
            .ok()
            .map(|x| x.at(0)?.nums())
            .transpose()?;
        if weights
            .as_ref()
            .is_some_and(|w| w.len() != pts.len() || w.iter().any(|n| *n <= 0.))
        {
            return Err("invalid spline weights".into());
        }
        Ok(BSplineCurve::create_canonical(&CanonicalData {
            dim: 3,
            degree: d,
            control_points: &pts,
            weights: weights.as_deref(),
            knots: &u,
            knot_multiplicities: &m,
            form: Default::default(),
            knot_type: Default::default(),
            trim: None,
        })
        .msg()?
        .into())
    }
    fn spline_surface(&self, id: Id) -> R<Surface> {
        let (a, b) = self.spline_parts(id, "B_SPLINE_SURFACE", 7)?;
        let du = degree(a.at(0)?)?;
        let dv = degree(a.at(1)?)?;
        let rows = a.at(2)?.list()?;
        let nu = rows.len();
        let nv = rows.first().ok_or("empty control net")?.list()?.len();
        let mut pts = Vec::new();
        for row in rows {
            let ids = row.ids()?;
            if ids.len() != nv {
                return Err("ragged control net".into());
            }
            for id in ids {
                pts.push(self.point(id)?)
            }
        }
        let mu = ints(b.at(0)?)?;
        let mv = ints(b.at(1)?)?;
        let u = b.at(2)?.nums()?;
        let v = b.at(3)?.nums()?;
        knots(nu, du, &mu, &u)?;
        knots(nv, dv, &mv, &v)?;
        let mut weights = Vec::new();
        if let Ok(a) = self.file.fields(id, "RATIONAL_B_SPLINE_SURFACE") {
            let rows = a.at(0)?.list()?;
            if rows.len() != nu {
                return Err("wrong number of spline weight rows".into());
            }
            for row in rows {
                let v = row.nums()?;
                if v.len() != nv || v.iter().any(|x| *x <= 0.) {
                    return Err("invalid spline weight net".into());
                }
                weights.extend(v);
            }
        }
        Ok(BSplineSurface::create_canonical(&CanonicalSurfaceData {
            u_degree: du,
            v_degree: dv,
            control_points: &pts,
            weights: (!weights.is_empty()).then_some(weights.as_slice()),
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

    pub fn edge_curve(
        &self,
        k: &Kernel,
        edge: Id,
        mut id: Id,
        a: Vec3,
        b: Vec3,
        same: bool,
        closed: bool,
    ) -> R<(Curve, Extent1d)> {
        let file = self.file;
        let seam = file.has(id, "SEAM_CURVE");
        let mut trims = Vec::new();
        if matches!(file.kind(id)?, "SEAM_CURVE" | "SURFACE_CURVE") {
            let wrapper = &file.row(id)?[0].1;
            let pref = match wrapper.at(3)? {
                Value::Enum(pref) => pref.as_str(),
                _ => {
                    return Err(format!(
                        "surface curve #{id} has no preferred representation"
                    ))
                }
            };
            let side = match pref {
                "CURVE_3D" => None,
                "PCURVE_S1" => Some(0),
                "PCURVE_S2" => Some(1),
                _ => return Err(format!("unknown preferred representation {pref} at #{id}")),
            };
            if let Some(side) = side {
                let master = wrapper.at(2)?.list()?.at(side)?.id()?;
                if !file.has(master, "PCURVE") { return Err(format!("expected preferred pcurve #{master}")); }
            }
            for (index, value) in wrapper.at(2)?.list()?.iter().enumerate() {
                let trim=value.id()?;
                file.row(trim)?;
                if file.has(trim, "PCURVE") { trims.push((trim,Some(index)==side)); }
            }
            id = wrapper.at(1)?.id()?;
        }
        let (start, end) = if same { (a, b) } else { (b, a) };
        let kind = file.kind(id)?;
        let mut curve: Curve = match kind {
            "LINE" => {
                let args = file.fields(id, kind)?;
                let org = self.point(args.at(1)?.id()?)?;
                let vector = self.vector(args.at(2)?.id()?)?;
                let axis = unit(vector)?;
                if (start - org).cross(axis).length() > self.tol
                    || (end - org).cross(axis).length() > self.tol
                    || (end - start).dot(axis) <= 0.
                {
                    return Err(format!("edge vertices or sense disagree with line #{id}"));
                }
                Line::from_points(start, end, 3).into()
            }
            "CIRCLE" | "ELLIPSE" => {
                let args = file.fields(id, kind)?;
                let f = self.frame(args.at(1)?.id()?)?;
                let rx = args.at(2)?.num()? * self.mm;
                let ry = if kind == "CIRCLE" {
                    rx
                } else {
                    args.at(3)?.num()? * self.mm
                };
                if rx <= 0. || ry <= 0. {
                    return Err("a conic has a non-positive radius".into());
                }
                let angle = |p: Vec3| {
                    ((p - f.o).dot(f.y) / ry)
                        .atan2((p - f.o).dot(f.x) / rx)
                        .to_degrees()
                        .rem_euclid(360.)
                };
                let lo = angle(start);
                let span = if closed {
                    360.
                } else {
                    (angle(end) - lo).rem_euclid(360.)
                };
                Ellipse::new(
                    k,
                    f.o,
                    f.x,
                    f.y,
                    Extent1d::from_raw(lo, lo + span),
                    rx,
                    ry,
                    &Default::default(),
                )
                .msg()?
                .into()
            }
            _ if file.has(id, "B_SPLINE_CURVE_WITH_KNOTS") => self.spline_curve(id)?,
            _ => {
                return Err(format!(
                    "edge #{id} uses {kind}, which this version does not read"
                ))
            }
        };
        let mut span = curve.natural_interval();
        if file.has(id, "B_SPLINE_CURVE_WITH_KNOTS") {
            let project = |point: Vec3, guess: f64| -> R<f64> {
                let lo = span.min();
                let hi = span.max();
                if curve.evaluate_point(k, guess).msg()?.distance(point) <= self.tol * 0.01 {
                    return Ok(guess);
                }
                let mut best = guess;
                let mut error = f64::INFINITY;
                for i in 0..=96 {
                    let t = lo + (hi - lo) * i as f64 / 96.;
                    let e = curve.evaluate_point(k, t).msg()?.distance(point);
                    if e < error {
                        error = e;
                        best = t
                    }
                }
                for _ in 0..32 {
                    let v = curve.evaluate(k, best, 1, false, true).msg()?;
                    let dd = v[1].dot(v[1]);
                    if dd <= 1e-30 {
                        break;
                    }
                    let next = (best - (v[0] - point).dot(v[1]) / dd).clamp(lo, hi);
                    if next == best {
                        break;
                    }
                    best = next;
                }
                Ok(best)
            };
            let lo = project(start, span.min())?;
            let hi = project(end, span.max())?;
            if hi <= lo {
                return Err("unsupported spline trim across its seam".into());
            }
            span = Extent1d::from_raw(lo, hi);
        }
        if !same {
            span = curve.reverse_parameterization(k, &span).msg()?
        }
        if curve.evaluate_point(k, span.min()).msg()?.distance(a) > self.tol
            || curve.evaluate_point(k, span.max()).msg()?.distance(b) > self.tol
        {
            return Err(format!("a boundary vertex is off curve #{id}"));
        }
        trims.sort_by_key(|(_, preferred)| !*preferred);
        for (trim,preferred) in trims {
            let implicit = super::pcurve::check(k, self, trim, &curve, span, same, preferred)
                .map_err(|e| format!("{}{}pcurve #{trim}: {e}", if seam {"seam "}else{""}, if preferred {"preferred "} else {""}))?;
            if let Some(surface) = implicit {
                self.unverified_trims.borrow_mut().push((edge, trim, surface));
            }
        }
        Ok((curve, span))
    }

    pub fn surface(&self, k: &Kernel, id: Id, points: &[Vec3]) -> R<Surface> {
        if self.file.has(id, "B_SPLINE_SURFACE_WITH_KNOTS") {
            return self.spline_surface(id);
        }
        let kind = self.file.kind(id)?;
        let a = self.file.fields(id, kind)?;
        if matches!(
            kind,
            "SURFACE_OF_LINEAR_EXTRUSION" | "SURFACE_OF_REVOLUTION"
        ) {
            return self.swept(id, points);
        }
        if !matches!(
            kind,
            "PLANE"
                | "CYLINDRICAL_SURFACE"
                | "CONICAL_SURFACE"
                | "SPHERICAL_SURFACE"
                | "TOROIDAL_SURFACE"
        ) {
            return Err(format!("lies on {kind}, which this version does not read"));
        }
        let f = self.frame(a.at(1)?.id()?)?;
        let bounds = |v: Vec3| {
            points
                .iter()
                .map(|p| (*p - f.o).dot(v))
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), t| {
                    (lo.min(t), hi.max(t))
                })
        };
        let edge_tol = self.tol;
        let radius = |i| -> R<f64> {
            let n = a.at(i)?.num()? * self.mm;
            if n < 0. {
                Err("negative surface radius".into())
            } else {
                Ok(n)
            }
        };
        Ok(match kind {
            "PLANE" => {
                let (xlo, xhi) = bounds(f.x);
                let (ylo, yhi) = bounds(f.y);
                Plane::new(
                    f.o,
                    f.x,
                    f.y,
                    Vec2::new(1., 1.),
                    &Extent2d::from_bounds(
                        xlo - edge_tol,
                        ylo - edge_tol,
                        xhi + edge_tol,
                        yhi + edge_tol,
                    ),
                )
                .into()
            }
            "CYLINDRICAL_SURFACE" | "CONICAL_SURFACE" => {
                let (mut lo, mut hi) = bounds(f.z);
                let slope = if kind == "CONICAL_SURFACE" {
                    (a.at(3)?.num()? * self.angle).tan()
                } else {
                    0.
                };
                let r = radius(2)?;
                if slope > 0. {
                    lo = lo.max(-r / slope)
                } else if slope < 0. {
                    hi = hi.min(-r / slope)
                }
                let (r0, r1) = (r + lo * slope, r + hi * slope);
                if hi <= lo || r0 < -edge_tol || r1 < -edge_tol {
                    return Err("cone or cylinder has invalid axial bounds".into());
                }
                Cone::new_bounded(
                    f.o + f.z * lo,
                    f.x,
                    f.y,
                    r0.max(0.),
                    r1.max(0.),
                    0.,
                    360.,
                    hi - lo,
                    false,
                    false,
                    true,
                )
                .into()
            }
            "SPHERICAL_SURFACE" => Sphere::new(
                k,
                f.o,
                f.x,
                f.y,
                Extent2d::from_bounds(0., -90., 360., 90.),
                radius(2)?,
                Default::default(),
            )
            .msg()?
            .into(),
            _ => Torus::new(
                k,
                f.o,
                f.x,
                f.y,
                Extent2d::from_bounds(0., 0., 360., 360.),
                radius(2)?,
                radius(3)?,
                Default::default(),
            )
            .msg()?
            .into(),
        })
    }
}
