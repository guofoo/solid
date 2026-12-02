use super::*;
use crate::display::{cross, dot, sub, unit};
use brep::curve::curve::{Curve, CurveKind};
use brep::geom::axis2_placement::Axis2Placement;
use brep::kernel::Kernel;
use brep::math::{Point3, Vec3};
use brep::nurbs::b_spline_curve::BSplineCurve;
use brep::nurbs::b_spline_surface::BSplineSurface;
use brep::surface::{
    cone::Cone,
    sphere::Sphere,
    surface::{Surface, SurfaceKind},
    torus::Torus,
};
use brep::topology::{Brep, FaceId};
use makepad_csg_brep as brep;

pub(super) fn p(p: Point3) -> P3 {
    [p.x, p.y, p.z]
}
fn v(p: Vec3) -> P3 {
    [p.x, p.y, p.z]
}
fn normalized(a: P3) -> Result<P3> {
    unit(a).ok_or_else(|| invalid("A STEP axis has no direction"))
}
fn scale(a: P3, s: f64) -> P3 {
    a.map(|x| x * s)
}
fn minus(a: P3) -> P3 {
    scale(a, -1.)
}

fn recognise(k: &Kernel, net: &BSplineSurface) -> Option<Surface> {
    Cone::is_nurb_surface_cone(k, net, 1.)
        .ok()
        .flatten()
        .map(Surface::from)
        .or_else(|| {
            Sphere::is_nurb_surface_sphere(k, net, 1.)
                .ok()
                .flatten()
                .map(Surface::from)
        })
        .or_else(|| {
            Torus::is_nurb_surface_torus(k, net, 1.)
                .ok()
                .flatten()
                .map(Surface::from)
        })
}

fn pole_count(degree: usize, multiplicities: &[usize], knots: &[f64]) -> Result<usize> {
    if degree == 0
        || knots.len() < 2
        || multiplicities.len() != knots.len()
        || multiplicities.contains(&0)
        || !knots.iter().all(|x| x.is_finite())
        || knots.windows(2).any(|w| w[0] >= w[1])
    {
        return Err(invalid("Invalid STEP spline knots"));
    }
    multiplicities
        .iter()
        .sum::<usize>()
        .checked_sub(degree + 1)
        .filter(|n| *n > degree)
        .ok_or_else(|| invalid("Invalid STEP spline degree"))
}
fn check_weights(weights: &mut [f64], count: usize) -> Result<()> {
    if !weights.is_empty() && weights.len() != count {
        return Err(invalid("Invalid STEP spline weights"));
    }
    for w in weights {
        // In a mixed net GetCanonical leaves zero in the slots for ordinary
        // Euclidean poles. STEP requires their explicit homogeneous weight one.
        if *w == 0. {
            *w = 1.;
        }
        if !w.is_finite() || *w < 0. {
            return Err(invalid("Invalid STEP spline weight"));
        }
    }
    Ok(())
}

impl Records {
    fn frame(&mut self, f: &Axis2Placement, reverse: bool) -> Result<usize> {
        let z = v(f.z_axis());
        self.axis(
            p(f.origin()),
            if reverse { minus(z) } else { z },
            v(f.x_axis()),
        )
    }

    pub(super) fn surface(&mut self, k: &Kernel, b: &Brep, id: FaceId) -> Result<(usize, bool)> {
        let face = b.face(id)?;
        let s = face
            .surface
            .as_ref()
            .ok_or_else(|| invalid("A face has no surface"))?;
        let uv = face.uv_domain.mid();
        let (at, du, dv) = s.evaluate_1st_derivatives(k, uv, false, false)?;
        let (at, du, dv) = (p(at), v(du), v(dv));
        let same = makepad_csg_brep_model::tess::material_use(b, id)?.1;
        let n = normalized(cross(du, dv))?;
        let outward = if same { n } else { minus(n) };
        if matches!(s.kind(), SurfaceKind::Plane(_))
            || s.is_planar(k, 1e-10).is_ok_and(|p| p.is_planar)
        {
            let a = self.axis(at, outward, normalized(du)?)?;
            return Ok((self.entity(format!("PLANE('',#{a})")), true));
        }
        // The kernel can keep an analytic blend as its rational control net.
        // Use the kernel's recognisers before writing that net verbatim.
        let recognised = match s.kind_with_nurb(k)? {
            SurfaceKind::BSpline(net) => recognise(k, net),
            SurfaceKind::SurfOfRevolution(rev) => recognise(k, rev.base()),
            SurfaceKind::SurfOfExtrusion(ext) => recognise(k, ext.base()),
            _ => None,
        };
        let (name, f, r, angle, major) = match recognised.as_ref().map_or(s.kind(), Surface::kind) {
            SurfaceKind::Cone(c) => {
                let angle = c.semi_angle_deg().to_radians();
                (
                    if angle == 0. {
                        "CYLINDRICAL_SURFACE"
                    } else {
                        "CONICAL_SURFACE"
                    },
                    c.rev().position(),
                    c.base_radius(),
                    angle,
                    0.,
                )
            }
            SurfaceKind::Sphere(c) => {
                ("SPHERICAL_SURFACE", c.base().position(), c.radius(), 0., 0.)
            }
            SurfaceKind::Torus(c) => (
                "TOROIDAL_SURFACE",
                c.base().position(),
                c.minor_radius(),
                0.,
                c.major_radius(),
            ),
            _ => {
                let spline = match s.kind_with_nurb(k)? {
                    SurfaceKind::BSpline(s) => self.spline_surface(s)?,
                    SurfaceKind::SurfOfRevolution(s) => self.spline_surface(s.base())?,
                    SurfaceKind::SurfOfExtrusion(s) => self.spline_surface(s.base())?,
                    _ => {
                        return Err(invalid(
                            "This exact surface has no supported STEP representation",
                        ))
                    }
                };
                return Ok((spline, same));
            }
        };
        let z = v(f.z_axis());
        let q = sub(at, p(f.origin()));
        let radial = sub(q, scale(z, dot(q, z)));
        let normal = match name {
            "SPHERICAL_SURFACE" => q,
            "TOROIDAL_SURFACE" => sub(q, scale(normalized(radial)?, major)),
            _ => sub(normalized(radial)?, scale(z, angle.tan())),
        };
        let axis = self.frame(f, angle < 0.)?;
        let dimensions = match name {
            "TOROIDAL_SURFACE" => format!("{},{}", number(major), number(r)),
            "CONICAL_SURFACE" => format!("{},{}", number(r), number(angle.abs())),
            _ => number(r),
        };
        Ok((
            self.entity(format!("{name}('',#{axis},{dimensions})")),
            dot(normal, outward) > 0.,
        ))
    }

    pub(super) fn curve(
        &mut self,
        k: &Kernel,
        c: &Curve,
        lo: f64,
        hi: f64,
    ) -> Result<(usize, bool)> {
        let at = |t| c.evaluate_point(k, t).map(p);
        let a = at(lo)?;
        let b = at(hi)?;
        match c.kind() {
            CurveKind::Ellipse(e) => {
                let f = e.position();
                let (rx, ry) = (e.x_radius(), e.y_radius());
                let swapped = ry > rx;
                let axis = self.axis(
                    p(f.origin()),
                    v(f.z_axis()),
                    if swapped {
                        v(f.y_axis())
                    } else {
                        v(f.x_axis())
                    },
                )?;
                let id = if rx == ry {
                    self.entity(format!("CIRCLE('',#{axis},{})", number(rx)))
                } else {
                    self.entity(format!(
                        "ELLIPSE('',#{axis},{},{})",
                        number(rx.max(ry)),
                        number(rx.min(ry))
                    ))
                };
                let t = (lo + hi) * 0.5;
                let tangent = c.evaluate(k, t, 1, false, true)?;
                let radial = sub(at(t)?, p(f.origin()));
                Ok((id, dot(cross(v(f.z_axis()), radial), p(tangent[1])) > 0.))
            }
            CurveKind::BSpline(s) => self.spline_curve(s).map(|id| (id, true)),
            CurveKind::Line(_) => self.line(a, b).map(|id| (id, true)),
            _ if c.is_linear(k, 1e-9, false).is_ok_and(|l| l.linear) => {
                self.line(a, b).map(|id| (id, true))
            }
            _ => Err(invalid("This exact edge has no supported STEP curve")),
        }
    }

    fn line(&mut self, a: P3, b: P3) -> Result<usize> {
        let d = self.xyz(normalized(sub(b, a))?, false)?;
        let v = self.entity(format!("VECTOR('',#{d},1.)"));
        let p = self.xyz(a, true)?;
        Ok(self.entity(format!("LINE('',#{p},#{v})")))
    }

    fn spline_curve(&mut self, s: &BSplineCurve) -> Result<usize> {
        let (pts, mut weights) = s.control_polygon()?;
        check_weights(&mut weights, pts.len())?;
        let cp = pts
            .into_iter()
            .map(|q| self.xyz(p(q), true))
            .collect::<Result<Vec<_>>>()?;
        let (knots, mults) = s.knots(None)?;
        let degree = s.degree()?;
        if pole_count(degree, &mults, &knots)? != cp.len() {
            return Err(invalid("Invalid STEP spline control polygon"));
        }
        let args = format!("{degree},{},.UNSPECIFIED.,.U.,.U.", refs(&cp));
        let tail = format!(
            "{},{},.UNSPECIFIED.",
            list(mults.iter().map(usize::to_string)),
            list(knots.into_iter().map(number))
        );
        Ok(self.entity(if weights.is_empty() || weights.iter().all(|&x|x==1.) {
            format!("B_SPLINE_CURVE_WITH_KNOTS('',{args},{tail})")
        } else {
            let w=list(weights.into_iter().map(number));
            format!("(BOUNDED_CURVE() B_SPLINE_CURVE({args}) B_SPLINE_CURVE_WITH_KNOTS({tail}) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE({w}) REPRESENTATION_ITEM(''))")
        }))
    }

    fn spline_surface(&mut self, s: &BSplineSurface) -> Result<usize> {
        let mut c = s.canonical()?;
        check_weights(&mut c.weights, c.control_points.len())?;
        let nu = pole_count(c.u_degree, &c.u_multiplicities, &c.u_knots)?;
        let nv = pole_count(c.v_degree, &c.v_multiplicities, &c.v_knots)?;
        if nu.checked_mul(nv) != Some(c.control_points.len()) {
            return Err(invalid("Invalid STEP spline net"));
        }
        let cp = c
            .control_points
            .into_iter()
            .map(|q| self.xyz(p(q), true))
            .collect::<Result<Vec<_>>>()?;
        let args = format!(
            "{},{},{},.UNSPECIFIED.,.U.,.U.,.U.",
            c.u_degree,
            c.v_degree,
            list(cp.chunks(nv).map(refs))
        );
        let tail = format!(
            "{},{},{},{},.UNSPECIFIED.",
            list(c.u_multiplicities.iter().map(usize::to_string)),
            list(c.v_multiplicities.iter().map(usize::to_string)),
            list(c.u_knots.into_iter().map(number)),
            list(c.v_knots.into_iter().map(number))
        );
        Ok(self.entity(if c.weights.is_empty() || c.weights.iter().all(|&w|w==1.) {
            format!("B_SPLINE_SURFACE_WITH_KNOTS('',{args},{tail})")
        }else{
            let w=list(c.weights.chunks(nv).map(|row|list(row.iter().copied().map(number))));
            format!("(BOUNDED_SURFACE() B_SPLINE_SURFACE({args}) B_SPLINE_SURFACE_WITH_KNOTS({tail}) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE({w}) REPRESENTATION_ITEM('') SURFACE())")
        }))
    }
}
