//! Certify the supporting surfaces of a Shell before publishing it. Trimmed
//! faces on the same analytic support obey the offset equation everywhere.
#[path = "bernstein.rs"]
mod bernstein;

use bernstein::{
    bern1_clip, bern1_deriv, bern1_eval, bern1_mul, Bern2, VecBern2, MAX_BERN_DEG,
};
use super::{Body, BrepError, FaceId, Kernel, Point3, Vec3};
use makepad_csg_brep::{
    curve::curve::CurveKind,
    intersect::point_class::PointClassType,
    math::Point2,
    nurbs::{
        math::{CPoint, NOW},
        nurbs_srf::decompose_srf,
        srf_basic::Surface as NurbSurface,
    },
    query::api_queries::{
        edge_parameter_range, face_classify_uv, face_internal_point, surface_closest_point,
    },
    surface::{
        cone::Cone,
        sphere::Sphere,
        surf_of_revolution::SurfOfRevolution,
        surface::{Surface, SurfaceKind},
        torus::Torus,
    },
    topology::{brep::p1, edge, face},
};
use std::collections::HashSet;

const DIST: f64 = 1e-6;
const ANGLE: f64 = 1e-10;

#[derive(Clone, Copy, Debug)]
enum SurfaceType {
    Plane,
    Cone { radius: f64, slope: f64 },
    Sphere { radius: f64 },
    Torus { major: f64, minor: f64 },
}

#[derive(Clone, Copy, Debug)]
struct Carrier {
    kind: SurfaceType,
    origin: Point3,
    axis: Vec3,
    // +1 when the material's outward normal points towards increasing radius.
    sign: f64,
}

impl Carrier {
    fn read(k: &Kernel, body: &Body, id: FaceId) -> Result<Option<Self>, BrepError> {
        let face = body.face(id)?;
        let Some(surface) = face.surface.as_ref() else {
            return Ok(None);
        };
        let (at, du, dv) =
            surface.evaluate_1st_derivatives(k, face.uv_domain.mid(), false, false)?;
        let cross = du.cross(dv);
        if cross.length() < 1e-16 {
            return Ok(None);
        }
        let normal = cross
            * (if crate::tess::material_use(body, id)?.1 {
                1.
            } else {
                -1.
            } / cross.length());
        if matches!(surface.kind(), SurfaceKind::Plane(_))
            || surface.is_planar(k, DIST * 0.01)?.is_planar
        {
            return Ok(Some(Self {
                kind: SurfaceType::Plane,
                origin: at,
                axis: normal,
                sign: 1.,
            }));
        }
        // Sweeps and blends can carry an analytic surface as its rational net.
        let recognised = match surface.kind() {
            SurfaceKind::Cone(_) | SurfaceKind::Sphere(_) | SurfaceKind::Torus(_) => None,
            _ => {
                let net = match surface.kind_with_nurb(k)? {
                    SurfaceKind::BSpline(s) => s,
                    SurfaceKind::SurfOfExtrusion(s) => s.base(),
                    SurfaceKind::SurfOfRevolution(s) => s.base(),
                    _ => return Ok(None),
                };
                Cone::is_nurb_surface_cone(k, net, 1.)?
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
        };
        let (frame, kind) = match recognised.as_ref().map_or(surface.kind(), Surface::kind) {
            SurfaceKind::Cone(c) => (
                c.rev().position(),
                SurfaceType::Cone {
                    radius: c.base_radius(),
                    slope: c.semi_angle_deg().to_radians().tan(),
                },
            ),
            SurfaceKind::Sphere(s) => (
                s.base().position(),
                SurfaceType::Sphere { radius: s.radius() },
            ),
            SurfaceKind::Torus(t) => (
                t.base().position(),
                SurfaceType::Torus {
                    major: t.major_radius(),
                    minor: t.minor_radius(),
                },
            ),
            _ => return Ok(None),
        };
        let origin = frame.origin();
        let axis = frame.z_axis();
        let delta = at - origin;
        let radial = delta - axis * delta.dot(axis);
        let increasing = match kind {
            SurfaceType::Sphere { .. } => delta,
            SurfaceType::Torus { major, .. } if radial.length() > DIST => {
                delta - radial * (major / radial.length())
            }
            SurfaceType::Cone { .. } => radial,
            _ => return Ok(None),
        };
        Ok(Some(Self {
            kind,
            origin,
            axis,
            sign: normal.dot(increasing).signum(),
        }))
    }

    // Exact Euclidean lower bound from `p` to the infinite supporting surface.
    fn min_distance(self, p: Point3) -> f64 {
        let d = p - self.origin;
        match self.kind {
            SurfaceType::Plane => d.dot(self.axis).abs(),
            SurfaceType::Sphere { radius } => (d.length() - radius).abs(),
            SurfaceType::Cone { radius, slope } => {
                let z = d.dot(self.axis);
                let r = (d - self.axis * z).length();
                ((r - (radius + slope * z)) / slope.hypot(1.0)).abs()
            }
            SurfaceType::Torus { major, minor } => {
                let z = d.dot(self.axis);
                let r = (d - self.axis * z).length();
                ((r - major).hypot(z) - minor).abs()
            }
        }
    }

    // The outer skin keeps its material normal. The cavity skin reverses it.
    fn matches(self, result: Self, wall: f64) -> bool {
        let inner = wall > 0.;
        let shift = result.origin - self.origin;
        let parallel = self.axis.cross(result.axis).length() <= ANGLE;
        match (self.kind, result.kind) {
            (SurfaceType::Plane, SurfaceType::Plane) => {
                parallel
                    && (self.axis.dot(result.axis) < 0.) == inner
                    && (shift.dot(self.axis) + wall).abs() <= DIST
            }
            _ if (self.sign != result.sign) != inner => false,
            (SurfaceType::Sphere { radius: a }, SurfaceType::Sphere { radius: b }) => {
                shift.length() <= DIST && (a - self.sign * wall - b).abs() <= DIST
            }
            (
                SurfaceType::Torus { major: a, minor: r },
                SurfaceType::Torus { major: b, minor: s },
            ) => {
                parallel
                    && shift.length() <= DIST
                    && (a - b).abs() <= DIST
                    && (r - self.sign * wall - s).abs() <= DIST
            }
            (
                SurfaceType::Cone {
                    radius: a,
                    slope: m,
                },
                SurfaceType::Cone {
                    radius: b,
                    slope: n,
                },
            ) => {
                parallel
                    && shift.cross(self.axis).length() <= DIST
                    && (m.atan() - self.axis.dot(result.axis).signum() * n.atan()).abs() <= ANGLE
                    && ((a + m * shift.dot(self.axis) - b) / m.hypot(1.) - self.sign * wall).abs()
                        <= DIST
            }
            _ => false,
        }
    }

    // A rolling transition is the envelope of spheres of radius t centred
    // on a source vertex, straight edge, or circular edge, respectively.
    fn rolls_about(self, k: &Kernel, b: &Body, t: f64) -> Result<bool, BrepError> {
        if self.sign < 0. {
            return Ok(false);
        }
        match self.kind {
            SurfaceType::Sphere { radius } if (radius - t).abs() <= DIST => {
                for v in p1::vertices(b, None)? {
                    if (b.vertex(v)?.point - self.origin).length() <= DIST {
                        return Ok(true);
                    }
                }
            }
            SurfaceType::Cone { radius, slope }
                if slope.abs() < ANGLE && (radius - t).abs() <= DIST =>
            {
                for e in p1::edges(b, None)? {
                    let Some(curve) = edge::curve(b, e)? else {
                        continue;
                    };
                    if matches!(curve.kind(), CurveKind::Line(_)) {
                        let range =
                            makepad_csg_brep::query::api_queries::edge_parameter_range(b, e)?;
                        let a = curve.evaluate_point(k, range.min())?;
                        let z = curve.evaluate_point(k, range.max())?;
                        if (z - a).length() > DIST
                            && (a - self.origin).cross(self.axis).length() <= DIST
                            && (z - self.origin).cross(self.axis).length() <= DIST
                        {
                            return Ok(true);
                        }
                    }
                }
            }
            SurfaceType::Torus { major, minor } if (minor - t).abs() <= DIST => {
                for e in p1::edges(b, None)? {
                    let Some(curve) = edge::curve(b, e)? else {
                        continue;
                    };
                    if let CurveKind::Ellipse(c) = curve.kind() {
                        let frame = c.position();
                        if (major - c.x_radius()).abs() <= DIST
                            && (major - c.y_radius()).abs() <= DIST
                            && (self.origin - frame.origin()).length() <= DIST
                            && self.axis.cross(frame.z_axis()).length() <= ANGLE
                        {
                            return Ok(true);
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(false)
    }
}

// With a tangent lip the original cap can vanish. The rim is then the
// cap's trim extruded inward along its normal, joining outer and inner skin.
fn swept_rim(
    k: &Kernel,
    b: &Body,
    cap: FaceId,
    plane: Carrier,
    rim: Carrier,
    p: Point3,
    t: f64,
) -> Result<bool, BrepError> {
    let depth = (plane.origin - p).dot(plane.axis);
    if depth < -DIST || depth > t + DIST {
        return Ok(false);
    }
    let top = p + plane.axis * depth;
    for e in p1::edges(b, None)? {
        if !crate::names::edge_faces(b, e)?.contains(&cap) {
            continue;
        }
        let Some(curve) = edge::curve(b, e)? else {
            continue;
        };
        let on_carrier = match rim.kind {
            SurfaceType::Plane if rim.axis.dot(plane.axis).abs() < ANGLE => {
                curve.is_linear(k, DIST, false)?.linear
            }
            SurfaceType::Cone { radius, slope }
                if slope.abs() < ANGLE && rim.axis.cross(plane.axis).length() < ANGLE =>
            {
                matches!(curve.kind(),CurveKind::Ellipse(c) if (c.x_radius()-radius).abs()<DIST &&
                    (c.y_radius()-radius).abs()<DIST && (c.position().origin()-rim.origin).cross(rim.axis).length()<DIST)
            }
            _ => false,
        };
        if !on_carrier {
            continue;
        }
        if matches!(rim.kind, SurfaceType::Plane) {
            let range = makepad_csg_brep::query::api_queries::edge_parameter_range(b, e)?;
            let a = curve.evaluate_point(k, range.min())?;
            let z = curve.evaluate_point(k, range.max())?;
            if (a - rim.origin).dot(rim.axis).abs() > DIST
                || (z - rim.origin).dot(rim.axis).abs() > DIST
            {
                continue;
            }
        }
        if makepad_csg_brep::query::api_queries::edge_closest_point(k, b, e, top)?
            .closest
            .distance
            <= DIST
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Maximum recursive de Casteljau subdivision depth (`2^4 x 2^4 = 256` sub-patches max per
/// Bezier span) to tighten a Bernstein hull when evaluated points already satisfy the budget.
/// Where `depth == MAX_SUBDIV_DEPTH` ends without a convex-hull proof, the face is refused (v2).
const MAX_SUBDIV_DEPTH: usize = 4;

/// IEEE-754 binary64 unit roundoff (`2^-53 ≈ 1.11e-16`), used to pad every Bernstein convex-hull
/// bound outward so floating-point rounding in sums/products can never accept a face past the edge.
const UNIT_ROUND: f64 = 0.5 * f64::EPSILON;

/// Conservative operation-count factor for outward rounding in `Bern2::mul`, `clip`, and up to
/// `MAX_SUBDIV_DEPTH` de Casteljau splits at degree `<= MAX_BERN_DEG` (`(8+1)^2 = 81` product
/// terms + at most `4 * 8` split stages + dot/sum steps < 256).
const ROUND_OPS: f64 = 256.0;

/// Verified analytic reference surface for a stock parent face (Law V, N-587).
#[derive(Clone, Copy, Debug)]
struct ParentRef {
    surface: RefSurface,
    /// Whole-face upper bound on |dist(parent, surface)| (0 for analytic primitives).
    dist_bound: f64,
    /// Whole-face upper bound on ||n_parent x n_surface|| (0 for analytic primitives).
    ang_bound: f64,
}

#[derive(Clone, Copy, Debug)]
enum RefSurface {
    /// Plane through `origin` with unit outward material normal `normal`.
    Plane { origin: Point3, normal: Vec3 },
    /// Circular cylinder in cancellation-free curvature form: passes through `mid`
    /// with unit outward material normal `normal` at `mid`, unit `axis` perp to `normal`,
    /// and signed curvature `kappa` (positive when `normal` points away from the centre;
    /// `kappa == 0` reduces smoothly to `Plane`).
    Cylinder {
        mid: Point3,
        normal: Vec3,
        axis: Vec3,
        kappa: f64,
    },
    /// Analytic cone (non-zero slope) with origin, unit axis, base radius, slope, and
    /// outward radial sign (+1 away from axis, -1 towards axis).
    Cone {
        origin: Point3,
        axis: Vec3,
        radius: f64,
        slope: f64,
        sign: f64,
    },
}

impl RefSurface {
    /// Point-and-normal check at a single point `(p, n_s)` for fast early rejection before
    /// running a whole-face Bernstein proof.
    fn point_within(self, p: Point3, n_s: Vec3, wall: f64) -> bool {
        let inner = wall > 0.0;
        let sign_out = if inner { -1.0 } else { 1.0 };
        match self {
            RefSurface::Plane { origin, normal } => {
                let d = (p - origin).dot(normal) + wall;
                d.abs() <= DIST
                    && normal.cross(n_s).length() <= ANGLE
                    && (normal.dot(n_s) * sign_out > 0.0)
            }
            RefSurface::Cylinder {
                mid,
                normal,
                axis,
                kappa,
            } => {
                let denom = 1.0 - kappa * wall;
                if denom <= 1e-6 {
                    return false;
                }
                let kappa_w = kappa / denom;
                let m_w = mid - normal * wall;
                let r = p - m_w;
                let r_perp = r - axis * r.dot(axis);
                let g = r_perp.dot(normal) + 0.5 * kappa_w * r_perp.length_squared();
                let disc = 1.0 + 2.0 * kappa_w * g;
                if disc <= 0.0 {
                    return false;
                }
                let d = 2.0 * g / (1.0 + disc.sqrt());
                if d.abs() > DIST {
                    return false;
                }
                let v = normal + r_perp * kappa_w;
                let vlen = v.length();
                if vlen <= 1e-12 {
                    return false;
                }
                let n_cyl = v * (1.0 / vlen);
                n_cyl.cross(n_s).length() <= ANGLE && (n_cyl.dot(n_s) * sign_out > 0.0)
            }
            RefSurface::Cone {
                origin,
                axis,
                radius,
                slope,
                sign,
            } => {
                let rel = p - origin;
                let z = rel.dot(axis);
                let rad_vec = rel - axis * z;
                let r = rad_vec.length();
                if r <= DIST {
                    return false;
                }
                let hyp = slope.hypot(1.0);
                let d = (r - (radius + slope * z)) / hyp + sign * wall;
                if d.abs() > DIST {
                    return false;
                }
                let u_rad = rad_vec * (1.0 / r);
                let n_cone = (u_rad - axis * slope) * (sign / hyp);
                n_cone.cross(n_s).length() <= ANGLE && (n_cone.dot(n_s) * sign_out > 0.0)
            }
        }
    }
}

/// Extract a face's underlying NURBS surface (if it is a NURB-backed kind).
fn face_nurb(k: &Kernel, body: &Body, id: FaceId) -> Result<Option<NurbSurface>, BrepError> {
    let Some(surf) = body.face(id)?.surface.as_ref() else {
        return Ok(None);
    };
    let nurb = match surf.kind_with_nurb(k)? {
        SurfaceKind::BSpline(s) => s.gw_nurb().cloned(),
        SurfaceKind::SurfOfExtrusion(s) => s.base().gw_nurb().cloned(),
        SurfaceKind::SurfOfRevolution(s) => s.base().gw_nurb().cloned(),
        SurfaceKind::Cone(s) => s.rev().base().gw_nurb().cloned(),
        SurfaceKind::Plane(s) => s.base().gw_nurb().cloned(),
        _ => None,
    };
    Ok(nurb)
}

/// Bound one clipped Bezier sub-patch `(w, r_vec)` against offset cylinder `(normal, axis, kappa_w)`
/// (or plane when `kappa_w == 0`). Returns `Some((max_dist, max_ang, leaves))` if proven within
/// `(budget_d, budget_a)` everywhere on `[0, 1]^2` with IEEE-754 outward rounding, or `None` if
/// violated or not provable within `max_depth` subdivisions.
///
/// Law V whole-face proof (plane / circular cylinder): on every Bezier patch covering the
/// face's UV domain, the algebraic signed-distance numerator `Q = W*(R_perp . n0) + (kappa_w/2)*||R_perp||^2`
/// (or `R . n0` for a plane) and the normal-orthogonality numerators `T_s . V` and `T_t . V` are exact
/// Bernstein polynomials whose outward-rounded convex hull and Euclidean Lagrange norm bound distance
/// and normal tilt over the whole patch, tightened only by exact de Casteljau subdivision when
/// evaluated points already pass; reaching `max_depth` without a hull proof refuses the face (v2).
#[allow(clippy::too_many_arguments)]
fn check_cylinder_bezier_patch(
    w: &Bern2,
    r: &VecBern2,
    rational: bool,
    pt_scale: f64,
    normal: Vec3,
    axis: Vec3,
    kappa_w: f64,
    orient: f64,
    budget_d: f64,
    budget_a: f64,
    depth: usize,
    max_depth: usize,
) -> Option<(f64, f64, usize)> {
    let w_min = w.min_val();
    let w_max = w.max_val();
    if !(w_min > 1e-12 && w_max.is_finite()) {
        return None;
    }
    let w_min_safe = w_min * (1.0 - 64.0 * UNIT_ROUND);
    if !(w_min_safe > 1e-12) {
        return None;
    }
    let is_plane = kappa_w == 0.0;
    // Project R perpendicular to cylinder axis (for plane, R . normal needs no projection).
    let r_perp = if is_plane {
        r.clone()
    } else {
        let r_ax = r.dot_const(axis);
        VecBern2 {
            x: r.x.sub(&r_ax.scale(axis.x)),
            y: r.y.sub(&r_ax.scale(axis.y)),
            z: r.z.sub(&r_ax.scale(axis.z)),
        }
    };
    let r_max = r_perp.max_norm();
    let rn = r_perp.dot_const(normal);
    let (q_poly, g_bound) = if is_plane {
        let q_round = ROUND_OPS * UNIT_ROUND * (w_max * pt_scale + r_max);
        let gb = (rn.max_abs() + q_round) / w_min_safe;
        (rn, gb)
    } else {
        let q = w.mul(&rn).add(&r_perp.norm_sq().scale(0.5 * kappa_w));
        let q_round = ROUND_OPS
            * UNIT_ROUND
            * (w_max * (w_max * pt_scale + r_max) + 0.5 * kappa_w.abs() * r_max * r_max);
        let gb = (q.max_abs() + q_round) / (w_min_safe * w_min_safe);
        (q, gb)
    };

    // Exact Euclidean distance upper bound from |g| <= g_bound (outward-rounded).
    let disc_lo = 1.0 - 2.0 * kappa_w.abs() * g_bound;
    let d_bound = if disc_lo > 0.0 {
        (2.0 * g_bound / (1.0 + disc_lo.sqrt())) * (1.0 + 16.0 * UNIT_ROUND)
    } else {
        f64::INFINITY
    };
    let dist_ok = disc_lo > 0.0 && d_bound <= budget_d;

    // Tangents T_s = W R_s - W_s R, T_t = W R_t - W_t R (for non-rational, W=1 so T_s = R_s).
    let (t_s, t_t) = if rational {
        let rs = r.deriv_u();
        let rt = r.deriv_v();
        let ws = w.deriv_u();
        let wt = w.deriv_v();
        (
            rs.scale_bern(w).sub(&r.scale_bern(&ws)),
            rt.scale_bern(w).sub(&r.scale_bern(&wt)),
        )
    } else {
        (r.deriv_u(), r.deriv_v())
    };

    // Unnormalized cylinder normal V = W n0 + kappa_w R_perp (constant n0 for plane).
    let v_poly = if is_plane {
        VecBern2 {
            x: Bern2::constant(normal.x),
            y: Bern2::constant(normal.y),
            z: Bern2::constant(normal.z),
        }
    } else {
        VecBern2 {
            x: w.scale(normal.x).add(&r_perp.x.scale(kappa_w)),
            y: w.scale(normal.y).add(&r_perp.y.scale(kappa_w)),
            z: w.scale(normal.z).add(&r_perp.z.scale(kappa_w)),
        }
    };

    // Exact lower bound on ||T_s x T_t|| and signed orientation (T_s x T_t) . (orient * V) > 0.
    let ts_mid = t_s.eval(0.5, 0.5);
    let tt_mid = t_t.eval(0.5, 0.5);
    let v_mid = v_poly.eval(0.5, 0.5);
    let ds = t_s.max_dist_from(ts_mid);
    let dt = t_t.max_dist_from(tt_mid);
    let dv = v_poly.max_dist_from(v_mid);
    let j_mid = ts_mid.cross(tt_mid);
    let j_mid_len = j_mid.length();
    let delta_j = ds * tt_mid.length() + ts_mid.length() * dt + ds * dt;
    let ts_max = t_s.max_norm();
    let tt_max = t_t.max_norm();
    let v_max = v_poly.max_norm();
    let j_min = j_mid_len - delta_j - 64.0 * UNIT_ROUND * ts_max * tt_max;
    let orient_min = j_mid.dot(v_mid * orient)
        - delta_j * v_mid.length()
        - (j_mid_len + delta_j) * dv
        - 64.0 * UNIT_ROUND * ts_max * tt_max * v_max;

    let mut ang_bound = f64::INFINITY;
    if dist_ok && j_min > 1e-16 && orient_min > 0.0 {
        let a_s = t_s.dot(&v_poly);
        let a_t = t_t.dot(&v_poly);
        let v_min = if is_plane {
            1.0 - 64.0 * UNIT_ROUND
        } else {
            w_min_safe * disc_lo.sqrt() * (1.0 - 64.0 * UNIT_ROUND)
        };
        if v_min > 1e-12 {
            let as_max = a_s.max_abs() + ROUND_OPS * UNIT_ROUND * ts_max * v_max;
            let at_max = a_t.max_abs() + ROUND_OPS * UNIT_ROUND * tt_max * v_max;
            let dot_st = t_s.dot(&t_t).max_abs() + ROUND_OPS * UNIT_ROUND * ts_max * tt_max;
            let num = (as_max * as_max * tt_max * tt_max
                + at_max * at_max * ts_max * ts_max
                + 2.0 * as_max * at_max * dot_st)
                .sqrt();
            ang_bound = (num / (j_min * v_min)) * (1.0 + 16.0 * UNIT_ROUND);
        }
    }

    if dist_ok && ang_bound <= budget_a {
        return Some((d_bound, ang_bound, 1));
    }

    // Immediate witness check at 3x3 patch stations: if any actual point fails, refuse at once.
    for &su in &[0.0, 0.5, 1.0] {
        for &tv in &[0.0, 0.5, 1.0] {
            let wv = w.eval(su, tv);
            if !(wv > 1e-12) {
                return None;
            }
            let qv = q_poly.eval(su, tv);
            let gv = if is_plane { qv / wv } else { qv / (wv * wv) };
            let disc = 1.0 + 2.0 * kappa_w * gv;
            if disc <= 0.0 {
                return None;
            }
            let d = (2.0 * gv / (1.0 + disc.sqrt())).abs();
            if d > budget_d {
                return None;
            }
            let ts = t_s.eval(su, tv);
            let tt = t_t.eval(su, tv);
            let j = ts.cross(tt);
            let jl = j.length();
            let vv = v_poly.eval(su, tv);
            let vl = vv.length();
            if !(jl > 1e-16 && vl > 1e-12) {
                return None;
            }
            if j.dot(vv * orient) <= 0.0 {
                return None;
            }
            let sin_a = j.cross(vv).length() / (jl * vl);
            if sin_a > budget_a {
                return None;
            }
        }
    }

    // Never accept on stations when the subdivision cap is reached without a hull proof (v2).
    if depth >= max_depth {
        return None;
    }

    // Exact de Casteljau 2x2 subdivision (only reached when evaluated points pass but hull is loose).
    let (wl, wr) = w.split_u(0.5);
    let (rl, rr) = r.split_u(0.5);
    let mut max_d = 0.0_f64;
    let mut max_a = 0.0_f64;
    let mut leaves = 0usize;
    for (wu, ru) in [(wl, rl), (wr, rr)] {
        let (w0, w1) = wu.split_v(0.5);
        let (r0, r1) = ru.split_v(0.5);
        for (ws, rs) in [(w0, r0), (w1, r1)] {
            let (sd, sa, sl) = check_cylinder_bezier_patch(
                &ws,
                &rs,
                rational,
                pt_scale,
                normal,
                axis,
                kappa_w,
                orient,
                budget_d,
                budget_a,
                depth + 1,
                max_depth,
            )?;
            max_d = max_d.max(sd);
            max_a = max_a.max(sa);
            leaves += sl;
        }
    }
    Some((max_d, max_a, leaves))
}

/// Prove over every Bezier patch overlapping `body`'s face `id`'s UV domain that the face lies
/// within `(budget_d, budget_a)` of the offset plane/cylinder `(mid, normal, axis, kappa)` at
/// signed inward distance `wall`. Returns exact whole-face `(max_dist, max_ang)` on success.
#[allow(clippy::too_many_arguments)]
fn nurb_bound_against_cylinder(
    k: &Kernel,
    body: &Body,
    id: FaceId,
    mid: Point3,
    normal: Vec3,
    axis: Vec3,
    kappa: f64,
    wall: f64,
    budget_d: f64,
    budget_a: f64,
) -> Result<Option<(f64, f64)>, BrepError> {
    Ok(nurb_bound_against_cylinder_with_depth(
        k,
        body,
        id,
        mid,
        normal,
        axis,
        kappa,
        wall,
        budget_d,
        budget_a,
        MAX_SUBDIV_DEPTH,
    )?
    .map(|(d, a, _)| (d, a)))
}

#[allow(clippy::too_many_arguments)]
fn nurb_bound_against_cylinder_with_depth(
    k: &Kernel,
    body: &Body,
    id: FaceId,
    mid: Point3,
    normal: Vec3,
    axis: Vec3,
    kappa: f64,
    wall: f64,
    budget_d: f64,
    budget_a: f64,
    max_depth: usize,
) -> Result<Option<(f64, f64, usize)>, BrepError> {
    let denom = 1.0 - kappa * wall;
    if denom <= 1e-6 || budget_d <= 0.0 || budget_a <= 0.0 {
        return Ok(None);
    }
    let kappa_w = kappa / denom;
    let m_w = mid - normal * wall;
    let mat_sign = if crate::tess::material_use(body, id)?.1 {
        1.0
    } else {
        -1.0
    };
    let sign_out = if wall > 0.0 { -1.0 } else { 1.0 };
    let orient = mat_sign * sign_out;

    let Some(nurb) = face_nurb(k, body, id)? else {
        return Ok(None);
    };
    let (p, q) = nurb.degrees();
    if p == 0 || q == 0 || p > MAX_BERN_DEG || q > MAX_BERN_DEG {
        return Ok(None);
    }
    let dom = body.face(id)?.uv_domain;
    let (u0, u1) = (dom.min().x, dom.max().x);
    let (v0, v1) = (dom.min().y, dom.max().y);
    if !(u1 > u0 && v1 > v0) {
        return Ok(None);
    }
    let uk = nurb.u_knots();
    let vk = nurb.v_knots();
    let (n_idx, m_idx, _, _) = nurb.array_sizes();
    if uk.len() <= n_idx + 1 || vk.len() <= m_idx + 1 {
        return Ok(None);
    }
    let (u_lo, u_hi) = (uk[p], uk[n_idx + 1]);
    let (v_lo, v_hi) = (vk[q], vk[m_idx + 1]);
    // Face UV domain must stay inside the NURB's own knot domain (no unverified extrapolation).
    let tol_u = 1e-9 * (u_hi - u_lo).max(1.0);
    let tol_v = 1e-9 * (v_hi - v_lo).max(1.0);
    if u0 < u_lo - tol_u || u1 > u_hi + tol_u || v0 < v_lo - tol_v || v1 > v_hi + tol_v {
        return Ok(None);
    }

    let patches = match decompose_srf(&nurb) {
        Ok(p) => p,
        Err(e) if e.is_unported() => return Err(e.into()),
        Err(_) => return Ok(None),
    };
    let rational = nurb.is_rational();
    let mut covered = false;
    let mut max_d = 0.0_f64;
    let mut max_a = 0.0_f64;
    let mut total_leaves = 0usize;

    for row in &patches {
        for patch in row {
            let pu = patch.u_knots();
            let pv = patch.v_knots();
            let (ua, ub) = (pu[0], *pu.last().unwrap());
            let (va, vb) = (pv[0], *pv.last().unwrap());
            if ub <= u0 + 1e-14 || ua >= u1 - 1e-14 || vb <= v0 + 1e-14 || va >= v1 - 1e-14 {
                continue;
            }
            if !(ub > ua && vb > va) {
                return Ok(None);
            }
            covered = true;
            let s0 = ((u0 - ua) / (ub - ua)).clamp(0.0, 1.0);
            let s1 = ((u1 - ua) / (ub - ua)).clamp(0.0, 1.0);
            let t0 = ((v0 - va) / (vb - va)).clamp(0.0, 1.0);
            let t1 = ((v1 - va) / (vb - va)).clamp(0.0, 1.0);
            if s1 <= s0 + 1e-14 || t1 <= t0 + 1e-14 {
                continue;
            }

            let count = (p + 1) * (q + 1);
            let mut wc = Vec::with_capacity(count);
            let mut rx = Vec::with_capacity(count);
            let mut ry = Vec::with_capacity(count);
            let mut rz = Vec::with_capacity(count);
            let mut pt_scale = m_w.length();
            for i in 0..=p {
                for j in 0..=q {
                    let cp: CPoint = patch.cpt(i, j)?;
                    let wi = if rational && cp.w != NOW { cp.w } else { 1.0 };
                    if !(wi > 1e-12 && wi.is_finite()) {
                        return Ok(None);
                    }
                    let pt = cp.to_euclid();
                    pt_scale = pt_scale.max(pt.length() + m_w.length());
                    let d = (pt - m_w) * wi;
                    wc.push(wi);
                    rx.push(d.x);
                    ry.push(d.y);
                    rz.push(d.z);
                }
            }
            let w_bern = Bern2::new(p, q, wc).clip(s0, s1, t0, t1);
            let r_bern = VecBern2 {
                x: Bern2::new(p, q, rx),
                y: Bern2::new(p, q, ry),
                z: Bern2::new(p, q, rz),
            }
            .clip(s0, s1, t0, t1);

            let Some((pd, pa, leaves)) = check_cylinder_bezier_patch(
                &w_bern,
                &r_bern,
                rational,
                pt_scale,
                normal,
                axis,
                kappa_w,
                orient,
                budget_d,
                budget_a,
                0,
                max_depth,
            ) else {
                return Ok(None);
            };
            max_d = max_d.max(pd);
            max_a = max_a.max(pa);
            total_leaves += leaves;
        }
    }
    Ok(covered.then_some((max_d, max_a, total_leaves)))
}

/// Law V whole-face proof (surface of revolution against a cone): when the revolution axis
/// coincides with the cone axis, decomposing the 1D generator curve into Bezier segments and
/// checking every control point's radial-axial offset and meridian hodograph bounds distance
/// and normal tilt over the whole revolved surface by the convex-hull property.
#[allow(clippy::too_many_arguments)]
fn rev_bound_against_cone(
    k: &Kernel,
    body: &Body,
    id: FaceId,
    rev: &SurfOfRevolution,
    origin: Point3,
    axis: Vec3,
    radius: f64,
    slope: f64,
    sign: f64,
    wall: f64,
    budget_d: f64,
    budget_a: f64,
) -> Result<Option<(f64, f64)>, BrepError> {
    if budget_d <= 0.0 || budget_a <= 0.0 {
        return Ok(None);
    }
    let pos = rev.position();
    let r_origin = pos.origin();
    let r_axis = pos.z_axis();
    let ang_axis = r_axis.cross(axis).length();
    let shift_axis = (r_origin - origin).cross(axis).length();
    if ang_axis > budget_a || shift_axis > budget_d {
        return Ok(None);
    }
    let Some(gen_curve) = rev.gen_curve() else {
        return Ok(None);
    };
    let dom = body.face(id)?.uv_domain;
    let (g0, g1) = if rev.swap_uv() {
        (dom.min().x, dom.max().x)
    } else {
        (dom.min().y, dom.max().y)
    };

    // Extract 1D Bezier segments of the generator curve: each is `(vec_pts, weights, rational)`.
    let clip_nurb_curve = |nurb: &makepad_csg_brep::nurbs::crv_basic::Curve| -> Result<Option<Vec<(Vec<Point3>, Vec<f64>, bool)>>, BrepError> {
        let p = nurb.degree() as usize;
        if p == 0 || p > MAX_BERN_DEG {
            return Ok(None);
        }
        let bez = match nurb.decompose_bez() {
            Ok(v) => v,
            Err(e) if e.is_unported() => return Err(e.into()),
            Err(_) => return Ok(None),
        };
        let k_all = nurb.knots();
        let k_lo = k_all[p];
        let k_hi = k_all[nurb.n() + 1];
        let clip_to_dom = g1 > g0
            && g0 >= k_lo - 1e-9 * (k_hi - k_lo).max(1.0)
            && g1 <= k_hi + 1e-9 * (k_hi - k_lo).max(1.0);
        let rat = nurb.is_rational();
        let mut out = Vec::new();
        for seg in bez {
            let ks = seg.knots();
            let (ka, kb) = (ks[0], *ks.last().unwrap());
            let (s0, s1) = if clip_to_dom {
                if kb <= g0 + 1e-14 || ka >= g1 - 1e-14 {
                    continue;
                }
                if !(kb > ka) {
                    return Ok(None);
                }
                (((g0 - ka) / (kb - ka)).clamp(0.0, 1.0), ((g1 - ka) / (kb - ka)).clamp(0.0, 1.0))
            } else {
                (0.0, 1.0)
            };
            if s1 <= s0 + 1e-14 {
                continue;
            }
            let cpts = seg.cpts();
            let w_of = |c: &CPoint| if rat && c.w != NOW { c.w } else { 1.0 };
            let xs = bern1_clip(&cpts.iter().map(|c| c.to_euclid().x * w_of(c)).collect::<Vec<_>>(), s0, s1);
            let ys = bern1_clip(&cpts.iter().map(|c| c.to_euclid().y * w_of(c)).collect::<Vec<_>>(), s0, s1);
            let zs = bern1_clip(&cpts.iter().map(|c| c.to_euclid().z * w_of(c)).collect::<Vec<_>>(), s0, s1);
            let ws = bern1_clip(&cpts.iter().map(w_of).collect::<Vec<_>>(), s0, s1);
            if ws.iter().any(|&w| !(w > 1e-12)) {
                return Ok(None);
            }
            let pts = (0..ws.len())
                .map(|i| Point3::new(xs[i] / ws[i], ys[i] / ws[i], zs[i] / ws[i]))
                .collect();
            out.push((pts, ws, rat));
        }
        Ok(Some(out))
    };
    let segs = match gen_curve.kind() {
        CurveKind::Line(l) => {
            if let Some(nurb) = l.base().gw_nurb() {
                let Some(v) = clip_nurb_curve(nurb)? else { return Ok(None) };
                v
            } else {
                vec![(vec![l.evaluate_point(g0), l.evaluate_point(g1)], vec![1.0, 1.0], false)]
            }
        }
        CurveKind::BSpline(b) => {
            let Some(nurb) = b.gw_nurb() else { return Ok(None) };
            let Some(v) = clip_nurb_curve(nurb)? else { return Ok(None) };
            v
        }
        _ => return Ok(None),
    };
    if segs.is_empty() {
        return Ok(None);
    }

    // Check normal orientation once at the face midpoint; once angle <= budget_a << pi/2
    // everywhere on the connected surface, the midpoint sign holds across the whole face.
    let mat_sign = if crate::tess::material_use(body, id)?.1 {
        1.0
    } else {
        -1.0
    };
    let Some((p_mid, n_mid)) = face_point_normal(k, body, id, dom.mid(), mat_sign)? else {
        return Ok(None);
    };
    let cone_ref = RefSurface::Cone {
        origin,
        axis,
        radius,
        slope,
        sign,
    };
    if !cone_ref.point_within(p_mid, n_mid, wall) {
        return Ok(None);
    }

    let hyp = slope.hypot(1.0);
    let mut max_d = 0.0_f64;
    let mut max_a = 0.0_f64;

    for (pts, ws, rat) in &segs {
        // Choose meridian half-plane from the control point farthest from the axis.
        let mut best_rad = Vec3::ZERO;
        let mut best_r = 0.0_f64;
        for &p in pts {
            let rel = p - origin;
            let rv = rel - axis * rel.dot(axis);
            let rl = rv.length();
            if rl > best_r {
                best_r = rl;
                best_rad = rv;
            }
        }
        if best_r <= DIST {
            return Ok(None);
        }
        let u_perp = best_rad * (1.0 / best_r);
        let w_perp = axis.cross(u_perp);

        let mut x_min = f64::INFINITY;
        let mut y_max = 0.0_f64;
        let mut e_max = 0.0_f64;
        let mut z_max = 0.0_f64;
        let mut p_scale = origin.length() + radius.abs() + wall.abs();
        let mut hx = Vec::with_capacity(pts.len());
        let mut hy = Vec::with_capacity(pts.len());
        let mut hz = Vec::with_capacity(pts.len());
        for (&p, &w) in pts.iter().zip(ws) {
            let rel = p - origin;
            let x = rel.dot(u_perp);
            let y = rel.dot(w_perp);
            let z = rel.dot(axis);
            p_scale = p_scale.max(p.length() + origin.length() + radius.abs() + (slope * z).abs() + wall.abs());
            x_min = x_min.min(x);
            y_max = y_max.max(y.abs());
            z_max = z_max.max((p - r_origin).dot(axis).abs());
            let e = (x - (radius + slope * z)) / hyp + sign * wall;
            e_max = e_max.max(e.abs());
            hx.push(x * w);
            hy.push(y * w);
            hz.push(z * w);
        }
        if x_min <= DIST {
            return Ok(None);
        }
        let axis_err = shift_axis + z_max * ang_axis;
        let d_round = 128.0 * UNIT_ROUND * p_scale;
        let d_bound = e_max + (y_max * y_max) / (2.0 * x_min * hyp) + axis_err + d_round;
        if d_bound > budget_d {
            return Ok(None);
        }

        // Exact 1D hodograph tangent T = W H' - W' H in meridian coordinates.
        let (tx, ty, tz) = if *rat {
            let wd = bern1_deriv(ws);
            let sub = |h: &[f64]| {
                let a = bern1_mul(ws, &bern1_deriv(h));
                let b = bern1_mul(&wd, h);
                a.into_iter().zip(b).map(|(u, v)| u - v).collect::<Vec<_>>()
            };
            (sub(&hx), sub(&hy), sub(&hz))
        } else {
            (bern1_deriv(&hx), bern1_deriv(&hy), bern1_deriv(&hz))
        };
        let t_mid = Vec3::new(bern1_eval(&tx, 0.5), bern1_eval(&ty, 0.5), bern1_eval(&tz, 0.5));
        let mut t_dev = 0.0_f64;
        let mut t_max = 0.0_f64;
        let mut t_mer_max = 0.0_f64;
        let mut t_y_max = 0.0_f64;
        for i in 0..tx.len() {
            let tv = Vec3::new(tx[i], ty[i], tz[i]);
            t_max = t_max.max(tv.length());
            t_dev = t_dev.max((tv - t_mid).length());
            t_mer_max = t_mer_max.max(((tx[i] - slope * tz[i]) / hyp).abs());
            t_y_max = t_y_max.max(ty[i].abs());
        }
        let t_min = t_mid.length() - t_dev - 64.0 * UNIT_ROUND * t_max;
        if t_min <= 1e-16 {
            return Ok(None);
        }
        let a_round = 128.0 * UNIT_ROUND * (t_max / t_min + 1.0);
        let a_bound = t_mer_max / t_min + t_y_max / t_min + y_max / x_min + ang_axis + a_round;
        if a_bound > budget_a {
            return Ok(None);
        }
        max_d = max_d.max(d_bound);
        max_a = max_a.max(a_bound);
    }
    Ok(Some((max_d, max_a)))
}

/// Build and verify a `ParentRef` for stock face `parent`, proving the parent itself stays
/// within `(dist_bound, ang_bound)` of that analytic reference over its whole UV domain (v3).
fn build_parent_ref(
    k: &Kernel,
    source: &Body,
    parent: FaceId,
    carrier: Option<Carrier>,
) -> Result<Option<ParentRef>, BrepError> {
    let face = source.face(parent)?;
    let Some(surface) = face.surface.as_ref() else {
        return Ok(None);
    };
    let mat_sign = if crate::tess::material_use(source, parent)?.1 {
        1.0
    } else {
        -1.0
    };
    match surface.kind() {
        SurfaceKind::Plane(_) => {
            let Some(c) = carrier else { return Ok(None) };
            Ok(Some(ParentRef {
                surface: RefSurface::Plane {
                    origin: c.origin,
                    normal: c.axis,
                },
                dist_bound: 0.0,
                ang_bound: 0.0,
            }))
        }
        SurfaceKind::Cone(cone) => {
            let Some(c) = carrier else { return Ok(None) };
            let SurfaceType::Cone { radius, slope } = c.kind else {
                return Ok(None);
            };
            if slope.abs() < ANGLE {
                let Some((mid, normal)) =
                    face_point_normal(k, source, parent, face.uv_domain.mid(), mat_sign)?
                else {
                    return Ok(None);
                };
                let axis = cone.rev().position().z_axis();
                let n_perp = normal - axis * normal.dot(axis);
                if n_perp.length() <= 1e-12 || radius <= DIST {
                    return Ok(None);
                }
                Ok(Some(ParentRef {
                    surface: RefSurface::Cylinder {
                        mid,
                        normal: n_perp * (1.0 / n_perp.length()),
                        axis,
                        kappa: c.sign / radius,
                    },
                    dist_bound: 0.0,
                    ang_bound: 0.0,
                }))
            } else {
                Ok(Some(ParentRef {
                    surface: RefSurface::Cone {
                        origin: c.origin,
                        axis: c.axis,
                        radius,
                        slope,
                        sign: c.sign,
                    },
                    dist_bound: 0.0,
                    ang_bound: 0.0,
                }))
            }
        }
        SurfaceKind::SurfOfRevolution(rev) => {
            let Some(c) = carrier else { return Ok(None) };
            match c.kind {
                SurfaceType::Plane => {
                    let Some((pd, pa)) = nurb_bound_against_cylinder(
                        k, source, parent, c.origin, c.axis, Vec3::ZERO, 0.0, 0.0, DIST, ANGLE,
                    )?
                    else {
                        return Ok(None);
                    };
                    Ok(Some(ParentRef {
                        surface: RefSurface::Plane {
                            origin: c.origin,
                            normal: c.axis,
                        },
                        dist_bound: pd,
                        ang_bound: pa,
                    }))
                }
                SurfaceType::Cone { radius, slope } => {
                    let Some((pd, pa)) = rev_bound_against_cone(
                        k, source, parent, rev, c.origin, c.axis, radius, slope, c.sign, 0.0, DIST,
                        ANGLE,
                    )?
                    else {
                        return Ok(None);
                    };
                    Ok(Some(ParentRef {
                        surface: RefSurface::Cone {
                            origin: c.origin,
                            axis: c.axis,
                            radius,
                            slope,
                            sign: c.sign,
                        },
                        dist_bound: pd,
                        ang_bound: pa,
                    }))
                }
                _ => Ok(None),
            }
        }
        SurfaceKind::SurfOfExtrusion(ext) => {
            let ev = ext.extrusion_vector();
            let ev_len = ev.length();
            if !(ev_len > 1e-12 && ev_len.is_finite()) {
                return Ok(None);
            }
            let axis = ev * (1.0 / ev_len);
            let dom = face.uv_domain;
            let mid_uv = dom.mid();
            let (at, du, dv) = surface.evaluate_1st_derivatives(k, mid_uv, false, false)?;
            let cross = du.cross(dv);
            let clen = cross.length();
            if !(clen > 1e-16 && clen.is_finite()) {
                return Ok(None);
            }
            let n_eval = cross * (mat_sign / clen);
            // Determine which parameter runs along the cross-section (perpendicular to axis).
            let du_perp = (du - axis * du.dot(axis)).length();
            let dv_perp = (dv - axis * dv.dot(axis)).length();
            let (uv0, uv1) = if du_perp >= dv_perp {
                (
                    Point2::new(dom.min().x, mid_uv.y),
                    Point2::new(dom.max().x, mid_uv.y),
                )
            } else {
                (
                    Point2::new(mid_uv.x, dom.min().y),
                    Point2::new(mid_uv.x, dom.max().y),
                )
            };
            let p0 = surface.evaluate_point(k, uv0)?;
            let p1 = surface.evaluate_point(k, uv1)?;
            let proj = |q: Point3| {
                let d = q - at;
                d - axis * d.dot(axis)
            };
            let u = proj(p0);
            let v = proj(p1);
            let u2 = u.length_squared();
            let v2 = v.length_squared();
            if !(u2 > 1e-12 && v2 > 1e-12) {
                return Ok(None);
            }
            // Exact circumcircle tangent and curvature at `at` through (p0, at, p1) in the
            // plane perp to `axis` (zero catastrophic cancellation for arbitrarily large R).
            let tang = v * (1.0 / v2) - u * (1.0 / u2);
            let n_raw = axis.cross(tang);
            let n_len = n_raw.length();
            if !(n_len > 1e-16 && n_len.is_finite()) {
                return Ok(None);
            }
            let mut normal = n_raw * (1.0 / n_len);
            if normal.dot(n_eval) < 0.0 {
                normal = -normal;
            }
            let kappa = -(u.dot(normal) / u2 + v.dot(normal) / v2);
            // Tighten the parent bound first when possible so an exact circular arc parent
            // does not spend the candidate's tolerance budget on a coarse depth-0 hull.
            let bounded = nurb_bound_against_cylinder(
                k,
                source,
                parent,
                at,
                normal,
                axis,
                kappa,
                0.0,
                DIST * 1e-2,
                ANGLE * 1e-2,
            )?;
            let bounded = match bounded {
                Some(b) => Some(b),
                None => nurb_bound_against_cylinder(
                    k, source, parent, at, normal, axis, kappa, 0.0, DIST, ANGLE,
                )?,
            };
            let Some((pd, pa)) = bounded else {
                return Ok(None);
            };
            let surf_ref = if kappa == 0.0 {
                RefSurface::Plane { origin: at, normal }
            } else {
                RefSurface::Cylinder {
                    mid: at,
                    normal,
                    axis,
                    kappa,
                }
            };
            Ok(Some(ParentRef {
                surface: surf_ref,
                dist_bound: pd,
                ang_bound: pa,
            }))
        }
        SurfaceKind::BSpline(_) => {
            if let Some(c) = carrier {
                if matches!(c.kind, SurfaceType::Plane) {
                    let Some((pd, pa)) = nurb_bound_against_cylinder(
                        k, source, parent, c.origin, c.axis, Vec3::ZERO, 0.0, 0.0, DIST, ANGLE,
                    )?
                    else {
                        return Ok(None);
                    };
                    return Ok(Some(ParentRef {
                        surface: RefSurface::Plane {
                            origin: c.origin,
                            normal: c.axis,
                        },
                        dist_bound: pd,
                        ang_bound: pa,
                    }));
                }
            }
            // Also check a flat B-spline parent within (DIST*0.01, DIST] against its midpoint plane;
            // any bumped parent fails the convex-hull check across its Bezier patches (v3).
            let Some((at, normal)) =
                face_point_normal(k, source, parent, face.uv_domain.mid(), mat_sign)?
            else {
                return Ok(None);
            };
            let Some((pd, pa)) = nurb_bound_against_cylinder(
                k, source, parent, at, normal, Vec3::ZERO, 0.0, 0.0, DIST, ANGLE,
            )?
            else {
                return Ok(None);
            };
            Ok(Some(ParentRef {
                surface: RefSurface::Plane { origin: at, normal },
                dist_bound: pd,
                ang_bound: pa,
            }))
        }
        _ => Ok(None),
    }
}

/// Law V whole-face offset verification: prove that `shell`'s face `id` lies within `DIST`
/// and `ANGLE` of the inward offset by `wall` (`0` for outer skin, `t` for cavity skin) of
/// `parent_ref` over its entire UV domain, combining the parent's own bound (`parent_ref`)
/// and the candidate's bound by the triangle inequality. Refuses any surface without a bound.
fn matches_parent_bounded(
    k: &Kernel,
    shell: &Body,
    id: FaceId,
    mid_sample: (Point3, Vec3),
    parent_ref: ParentRef,
    wall: f64,
) -> Result<bool, BrepError> {
    // Fast early reject on the face's midpoint before any Bezier decomposition.
    if !parent_ref.surface.point_within(mid_sample.0, mid_sample.1, wall) {
        return Ok(false);
    }
    let Some(cand_surface) = shell.face(id)?.surface.as_ref() else {
        return Ok(false);
    };
    let budget_d = DIST - parent_ref.dist_bound;
    if budget_d <= 0.0 {
        return Ok(false);
    }
    match parent_ref.surface {
        RefSurface::Plane { origin, normal } => {
            let budget_a = ANGLE - parent_ref.ang_bound;
            if budget_a <= 0.0 {
                return Ok(false);
            }
            if matches!(cand_surface.kind(), SurfaceKind::Plane(_)) {
                let sign_out = if wall > 0.0 { -1.0 } else { 1.0 };
                let d = ((mid_sample.0 - origin).dot(normal) + wall).abs();
                let a = normal.cross(mid_sample.1).length();
                return Ok(d <= budget_d && a <= budget_a && mid_sample.1.dot(normal) * sign_out > 0.0);
            }
            Ok(nurb_bound_against_cylinder(
                k, shell, id, origin, normal, Vec3::ZERO, 0.0, wall, budget_d, budget_a,
            )?
            .is_some())
        }
        RefSurface::Cylinder {
            mid,
            normal,
            axis,
            kappa,
        } => {
            let kw = kappa.abs() * (wall + DIST);
            if kw >= 0.5 {
                return Ok(false);
            }
            let lateral_ang = if wall > 0.0 && parent_ref.ang_bound > 0.0 {
                kw * parent_ref.ang_bound / (1.0 - kw)
            } else {
                0.0
            };
            let budget_a = ANGLE - parent_ref.ang_bound - lateral_ang;
            if budget_a <= 0.0 {
                return Ok(false);
            }
            Ok(nurb_bound_against_cylinder(
                k, shell, id, mid, normal, axis, kappa, wall, budget_d, budget_a,
            )?
            .is_some())
        }
        RefSurface::Cone {
            origin,
            axis,
            radius,
            slope,
            sign,
        } => {
            let budget_a = ANGLE - parent_ref.ang_bound;
            if budget_a <= 0.0 {
                return Ok(false);
            }
            let rev = match cand_surface.kind() {
                SurfaceKind::SurfOfRevolution(r) => r.as_ref(),
                SurfaceKind::Cone(c) => c.rev(),
                _ => return Ok(false),
            };
            Ok(rev_bound_against_cone(
                k, shell, id, rev, origin, axis, radius, slope, sign, wall, budget_d, budget_a,
            )?
            .is_some())
        }
    }
}

/// Unit outward material normal and 3D point on `body`'s face `id` at `uv`.
fn face_point_normal(
    k: &Kernel,
    body: &Body,
    id: FaceId,
    uv: Point2,
    mat_sign: f64,
) -> Result<Option<(Point3, Vec3)>, BrepError> {
    let face = body.face(id)?;
    let Some(surface) = face.surface.as_ref() else {
        return Ok(None);
    };
    let (at, du, dv) = surface.evaluate_1st_derivatives(k, uv, false, false)?;
    let cross = du.cross(dv);
    let len = cross.length();
    if !(len > 1e-16 && len.is_finite()) {
        return Ok(None);
    }
    Ok(Some((at, cross * (mat_sign / len))))
}

pub(super) fn verify(
    k: &Kernel,
    source: &mut Body,
    open: &[FaceId],
    shell: &mut Body,
    t: f64,
) -> Result<Option<String>, BrepError> {
    let why = || {
        Some(format!(
            "the exact kernel could not verify a normal offset of {} on every shell face",
            super::mm(t)
        ))
    };
    let mut parents = Vec::new();
    for id in p1::faces(source, None)? {
        let carrier = Carrier::read(k, source, id)?;
        if open.contains(&id) && !matches!(carrier, Some(Carrier { kind: SurfaceType::Plane, .. })) {
            return Ok(Some("the selected shell opening is not a flat face".into()));
        }
        parents.push((id, carrier));
    }
    // Lazily verified parent references (built only if a shell face misses the fast path).
    let mut parent_refs: Vec<Option<Option<ParentRef>>> = vec![None; parents.len()];
    let mut outer = HashSet::new();
    let mut inner = HashSet::new();
    let mut swept = Vec::new();
    let mut rims = Vec::new();
    let mut unverified = false;
    for id in p1::faces(shell, None)? {
        let surface = Carrier::read(k, shell, id)?;
        // Fast path: analytic carrier comparison may accept a face, never refuse one (N-523).
        let mut outside = false;
        if let Some(surface) = surface {
            for &(parent, s) in &parents {
                if s.is_some_and(|s| s.matches(surface, 0.)) {
                    outside = true;
                    if open.contains(&parent) {
                        let p = face_internal_point(k, shell, id)?;
                        let carrier = source.face(parent)?.surface.as_ref().unwrap();
                        let projected = surface_closest_point(k, carrier, p)?;
                        for uv in projected.uvs {
                            if face_classify_uv(k, source, parent, uv)? == PointClassType::Face {
                                rims.push((parent, id));
                                break;
                            }
                        }
                    }
                }
            }
            if outside {
                outer.insert(id);
                continue;
            }
            if parents
                .iter()
                .any(|&(parent, s)| !open.contains(&parent) && s.is_some_and(|s| s.matches(surface, t)))
                || surface.rolls_about(k, source, t)?
            {
                inner.insert(id);
                continue;
            }
        }
        // Fallback (Law V, N-587): whole-face bounded verification over every Bezier patch.
        let mat_sign = if crate::tess::material_use(shell, id)?.1 {
            1.0
        } else {
            -1.0
        };
        let mid_uv = shell.face(id)?.uv_domain.mid();
        let mid_sample = face_point_normal(k, shell, id, mid_uv, mat_sign)?;
        if let Some(mid_sample) = mid_sample {
            for (idx, &(parent, p_car)) in parents.iter().enumerate() {
                let pref = match parent_refs[idx] {
                    Some(cached) => cached,
                    None => {
                        let built = build_parent_ref(k, source, parent, p_car)?;
                        parent_refs[idx] = Some(built);
                        built
                    }
                };
                if let Some(pref) = pref {
                    if matches_parent_bounded(k, shell, id, mid_sample, pref, 0.)? {
                        outside = true;
                        if open.contains(&parent) {
                            let p = face_internal_point(k, shell, id)?;
                            let carrier = source.face(parent)?.surface.as_ref().unwrap();
                            let projected = surface_closest_point(k, carrier, p)?;
                            for uv in projected.uvs {
                                if face_classify_uv(k, source, parent, uv)? == PointClassType::Face {
                                    rims.push((parent, id));
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            if outside {
                outer.insert(id);
                continue;
            }
            let mut matched_inner = false;
            for (idx, &(parent, p_car)) in parents.iter().enumerate() {
                if open.contains(&parent) {
                    continue;
                }
                let pref = match parent_refs[idx] {
                    Some(cached) => cached,
                    None => {
                        let built = build_parent_ref(k, source, parent, p_car)?;
                        parent_refs[idx] = Some(built);
                        built
                    }
                };
                if let Some(pref) = pref {
                    if matches_parent_bounded(k, shell, id, mid_sample, pref, t)? {
                        matched_inner = true;
                        break;
                    }
                }
            }
            if matched_inner {
                inner.insert(id);
                continue;
            }
        }
        let mut rim = false;
        if let Some(surface) = surface {
            let p = face_internal_point(k, shell, id)?;
            for &(parent, plane) in &parents {
                if let Some(plane) = plane {
                    if open.contains(&parent) && swept_rim(k, source, parent, plane, surface, p, t)? {
                        swept.push((parent, plane, id));
                        rim = true;
                    }
                }
            }
        }
        unverified |= !rim;
    }
    // Each selected face must itself meet the cavity along an edge. A
    // coincident plane elsewhere, or an untouched cap over a void, cannot pass.
    let mut at_cavity = HashSet::new();
    if !open.is_empty() {
        for edge in p1::edges(shell, None)? {
            let neighbours = crate::names::edge_faces(shell, edge)?;
            if neighbours.iter().any(|f| inner.contains(f)) {
                at_cavity.extend(neighbours.iter().copied());
            }
            // A swept rim must also join original exterior skin at the lip
            // of this particular cap. A wall wholly inside a void cannot qualify.
            if neighbours.iter().any(|f| outer.contains(f)) {
                for &(parent, plane, rim) in &swept {
                    if !neighbours.contains(&rim) {
                        continue;
                    }
                    if let Some(points) = crate::query::sampled(k, shell, edge, 2)? {
                        if points.iter().all(|&[x, y, z]| {
                            (Point3::new(x, y, z) - plane.origin).dot(plane.axis).abs() <= DIST
                        }) {
                            rims.push((parent, rim));
                        }
                    }
                }
            }
        }
    }
    let opened: HashSet<_> = rims
        .into_iter()
        .filter(|(_, rim)| at_cavity.contains(rim))
        .map(|(parent, _)| parent)
        .collect();
    if open.iter().any(|f| !opened.contains(f)) {
        return Ok(Some(
            "the inward offset does not reach the selected shell opening".into(),
        ));
    }
    if inner.is_empty() || unverified {
        return Ok(why());
    }
    // Every sample on an inside face must lie at least `t - DIST` from every non-opening
    // stock face inside that stock face's trim (N-552 / N-567).
    if let Some(thin) = wall_too_thin(k, source, open, &parents, shell, &inner, t)? {
        return Ok(Some(thin));
    }
    Ok(None)
}

/// Measure whether any sample of an inside shell face (interior point plus 5 stations
/// along every edge of every inside face) lies nearer than `t - DIST` to a non-opening
/// stock face, strictly inside that stock face's trim.
fn wall_too_thin(
    k: &Kernel,
    source: &mut Body,
    open: &[FaceId],
    parents: &[(FaceId, Option<Carrier>)],
    shell: &mut Body,
    inner: &HashSet<FaceId>,
    t: f64,
) -> Result<Option<String>, BrepError> {
    let mut samples: Vec<Point3> = Vec::new();
    let mut push_unique = |pt: Point3| {
        if !samples.iter().any(|&q| (q - pt).length() <= 1e-9) {
            samples.push(pt);
        }
    };
    let mut seen_edges = HashSet::new();
    for &id in inner {
        if let Ok(p) = face_internal_point(k, shell, id) {
            push_unique(p);
        }
        for e in face::p4::edges(shell, id, None, false, None)? {
            if !seen_edges.insert(e) {
                continue;
            }
            let Some(curve) = edge::curve(shell, e)? else {
                continue;
            };
            let range = edge_parameter_range(shell, e)?;
            let (a, b) = (range.min(), range.max());
            for step in 0..=4 {
                let param = a + (b - a) * (step as f64 / 4.0);
                if let Ok(p) = curve.evaluate_point(k, param) {
                    push_unique(p);
                }
            }
        }
    }

    // Only use analytic carrier culling for exact analytic surfaces on `source`
    // (never for refitted NURBS/extrusion carriers whose centre can drift).
    let kept_parents: Vec<(FaceId, Option<Carrier>)> = parents
        .iter()
        .filter(|&&(parent, _)| !open.contains(&parent))
        .map(|&(parent, carrier)| {
            let exact_analytic = source
                .face(parent)
                .ok()
                .and_then(|f| f.surface.as_ref())
                .is_some_and(|s| {
                    matches!(
                        s.kind(),
                        SurfaceKind::Plane(_)
                            | SurfaceKind::Cone(_)
                            | SurfaceKind::Sphere(_)
                            | SurfaceKind::Torus(_)
                    )
                });
            (parent, exact_analytic.then_some(carrier).flatten())
        })
        .collect();

    let cull_limit = t - 0.5 * DIST;
    for p in samples {
        for &(parent, analytic) in &kept_parents {
            if let Some(c) = analytic {
                if c.min_distance(p) >= cull_limit {
                    continue;
                }
            }
            let Some(surface) = source.face(parent)?.surface.as_ref() else {
                continue;
            };
            let proj = match surface_closest_point(k, surface, p) {
                Ok(proj) => proj,
                Err(e) if e.is_unported() => return Err(e.into()),
                Err(_) => continue,
            };
            if proj.closest.distance >= t - DIST {
                continue;
            }
            let mut inside_trim = false;
            for uv in proj.uvs {
                if matches!(face_classify_uv(k, source, parent, uv), Ok(PointClassType::Face)) {
                    inside_trim = true;
                    break;
                }
            }
            if inside_trim {
                let d = proj.closest.distance;
                let measured = if (t - d).abs() < 1e-3 {
                    format!("{d:.6} mm")
                } else {
                    super::mm(d)
                };
                return Ok(Some(format!(
                    "the shell wall measures {measured} at {}, thinner than {}",
                    super::point([p.x, p.y, p.z]),
                    super::mm(t)
                )));
            }
        }
    }
    Ok(None)
}

// Near the apex the general offset can clamp the radius at the two cap
// planes independently, changing the slope. Intersect the translated
// generator with the inset cap planes and its own apex instead.
pub(super) fn closed_cone(k: &mut Kernel, b: &Body, t: f64) -> Result<Option<Body>, BrepError> {
    let ids = p1::faces(b, None)?;
    if !(2..=3).contains(&ids.len()) {
        return Ok(None);
    }
    let mut side = None;
    let mut caps = Vec::new();
    for id in ids {
        let Some(c) = Carrier::read(k, b, id)? else {
            return Ok(None);
        };
        match c.kind {
            SurfaceType::Plane => caps.push(c),
            SurfaceType::Cone { radius, slope }
                if slope.abs() > ANGLE && c.sign > 0. && side.is_none() =>
            {
                side = Some((c, radius, slope))
            }
            _ => return Ok(None),
        }
    }
    let Some((side, radius, slope)) = side else {
        return Ok(None);
    };
    let apex = -radius / slope;
    let (mut bottom, mut top) = (None, None);
    for cap in caps {
        if cap.axis.cross(side.axis).length() > ANGLE {
            return Ok(None);
        }
        let h = (cap.origin - side.origin).dot(side.axis);
        let slot = if cap.axis.dot(side.axis) < 0. {
            &mut bottom
        } else {
            &mut top
        };
        if slot.replace(h).is_some() {
            return Ok(None);
        }
    }
    let lo = bottom.unwrap_or(apex);
    let hi = top.unwrap_or(apex);
    let r0 = radius + slope * lo;
    let r1 = radius + slope * hi;
    let full = std::f64::consts::PI * (hi - lo) * (r0 * r0 + r0 * r1 + r1 * r1) / 3.;
    let mut stock = super::copy_body(k, b, 1)?;
    if full <= 0. || (crate::query::volume(k, &mut stock, 1e-9)? - full).abs() > full * 1e-8 {
        return Ok(None);
    }
    let base = radius - t * slope.hypot(1.);
    let tip = -base / slope;
    let mut lo = lo + if bottom.is_some() { t } else { 0. };
    let mut hi = hi - if top.is_some() { t } else { 0. };
    if slope > 0. {
        lo = lo.max(tip)
    } else {
        hi = hi.min(tip)
    }
    if hi - lo <= DIST {
        return Ok(None);
    }
    let body = makepad_csg_brep::primitive::api_primitives::create_cone(
        k,
        Point3::ZERO,
        (base + slope * lo).max(0.),
        (base + slope * hi).max(0.),
        hi - lo,
    )?;
    let mut cavity = body;
    let helper = if side.axis.x.abs() < 0.9 {
        Vec3::new(1., 0., 0.)
    } else {
        Vec3::new(0., 1., 0.)
    };
    let x = helper.cross(side.axis);
    let x = x * (1. / x.length());
    let y = side.axis.cross(x);
    let at = side.origin + side.axis * lo;
    super::place_frame(
        k,
        &mut cavity,
        [at.x, at.y, at.z],
        [x.x, x.y, x.z],
        [y.x, y.y, y.z],
    )?;
    Ok(Some(super::boolean(
        k,
        super::BoolMode::Difference,
        stock,
        cavity,
    )?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{guard, new_kernel, ops, profile::Frame, stack_size, CancelToken};
    use makepad_csg_cad::{Seg, Shape, Sketch};

    fn run_guarded(f: impl FnOnce(&mut Kernel) -> Result<(), BrepError> + Send + 'static) {
        std::thread::Builder::new()
            .stack_size(stack_size())
            .spawn(move || {
                guard::guarded(stack_size(), &CancelToken::new(), None, || {
                    let mut k = new_kernel();
                    f(&mut k)
                })
            })
            .unwrap()
            .join()
            .unwrap()
            .unwrap();
    }

    fn xy_frame() -> Frame {
        Frame {
            origin: [0., 0., 0.],
            u: [1., 0., 0.],
            v: [0., 1., 0.],
        }
    }

    fn shallow_arc_stock(k: &mut Kernel, w: f64, h: f64, d: f64, sag: f64) -> Result<Body, BrepError> {
        let sk = Sketch::new(vec![Shape::Path {
            start: [0., 0.],
            segs: vec![
                Seg::Line([w, 0.]),
                Seg::Line([w, h]),
                Seg::ArcThrough {
                    through: [w * 0.5, h + sag],
                    to: [0., h],
                },
            ],
        }]);
        ops::extrude(k, &sk, &xy_frame(), [0., 0., 1.], d)
    }

    fn open_z_top(k: &Kernel, body: &mut Body, d: f64) -> Result<Vec<FaceId>, BrepError> {
        let mut open = Vec::new();
        for fid in p1::faces(body, None)? {
            let p = face_internal_point(k, body, fid)?;
            if (p.z - d).abs() < 1e-5 {
                open.push(fid);
            }
        }
        assert_eq!(open.len(), 1);
        Ok(open)
    }

    fn cavity_body(
        k: &mut Kernel,
        x0: f64,
        x1: f64,
        y0: f64,
        y_end: f64,
        top: Seg,
        z0: f64,
        z1: f64,
    ) -> Result<Body, BrepError> {
        let sk = Sketch::new(vec![Shape::Path {
            start: [x0, y0],
            segs: vec![Seg::Line([x1, y0]), Seg::Line([x1, y_end]), top],
        }]);
        let frame = Frame {
            origin: [0., 0., z0],
            u: [1., 0., 0.],
            v: [0., 1., 0.],
        };
        ops::extrude(k, &sk, &frame, [0., 0., 1.], z1 - z0)
    }

    #[test]
    fn shallow_arc_shell_is_accepted_and_wrong_offsets_are_refused() {
        run_guarded(|k| {
            let (w, h, d, sag, t) = (40.0, 20.0, 10.0, 0.001, 2.0);
            let mut src = shallow_arc_stock(k, w, h, d, sag)?;
            let open = open_z_top(k, &mut src, d)?;
            let mut good = ops::shell(k, &src, t, &open)?;
            assert!(
                verify(k, &mut src, &open, &mut good, t)?.is_none(),
                "exact shallow-arc shell must pass sampled verification"
            );

            // 1. Wall off by 2e-6, 1e-5, and 1e-3 mm (both signs): every one refused.
            for &delta in &[2e-6, 1e-5, 1e-3] {
                for &sign in &[-1.0, 1.0] {
                    let wrong_t = t + sign * delta;
                    assert!(
                        verify(k, &mut src, &open, &mut good, wrong_t)?.is_some(),
                        "wall off by {:+.1e} mm must be refused",
                        sign * delta
                    );
                }
            }

            // Concentric inner arc geometry for constructing synthetic bad cavities.
            let r_out = (w * w * 0.25 + sag * sag) / (2.0 * sag);
            let r_in = r_out - t;
            let yc = h + sag - r_out;
            let x0 = t;
            let x1 = w - t;
            let u = w * 0.5 - t;
            let y_end = yc + (r_in * r_in - u * u).sqrt();
            let y_mid = yc + r_in; // = h + sag - t

            // Sanity: a synthetically constructed concentric cavity at exact wall t passes.
            {
                let cav = cavity_body(
                    k,
                    x0,
                    x1,
                    t,
                    y_end,
                    Seg::ArcThrough {
                        through: [w * 0.5, y_mid],
                        to: [x0, y_end],
                    },
                    t,
                    d + 1.0,
                )?;
                let stock = ops::copy_body(k, &src, 1)?;
                let mut cand = ops::boolean(k, ops::BoolMode::Difference, stock, cav)?;
                assert!(
                    verify(k, &mut src, &open, &mut cand, t)?.is_none(),
                    "exact synthetic concentric cavity must pass"
                );
            }

            // 2. Synthetic cavities with inner wall shifted by 2e-6, 1e-5, 1e-3 mm: refused.
            for (idx, &delta) in [2e-6, 1e-5, 1e-3].iter().enumerate() {
                let r_bad = r_out - (t - delta);
                let y_end_bad = yc + (r_bad * r_bad - u * u).sqrt();
                let y_mid_bad = yc + r_bad;
                let cav = cavity_body(
                    k,
                    x0,
                    x1,
                    t,
                    y_end_bad,
                    Seg::ArcThrough {
                        through: [w * 0.5, y_mid_bad],
                        to: [x0, y_end_bad],
                    },
                    t,
                    d + 1.0,
                )?;
                let stock = ops::copy_body(k, &src, 10 + idx as u64)?;
                let mut cand = ops::boolean(k, ops::BoolMode::Difference, stock, cav)?;
                assert!(
                    verify(k, &mut src, &open, &mut cand, t)?.is_some(),
                    "synthetic inner wall shifted by {delta:e} mm must be refused"
                );
            }

            // 3. Inner face tilted: both a large tilt (0.05 deg) and a tiny tilt (5e-6 deg)
            //    whose point displacement over the 8 mm cavity depth stays under DIST (1e-6 mm)
            //    so only the ANGLE check catches it.
            for (idx, &tilt_deg) in [0.05_f64, 5e-6_f64].iter().enumerate() {
                let mut cav = cavity_body(
                    k,
                    x0,
                    x1,
                    t,
                    y_end,
                    Seg::ArcThrough {
                        through: [w * 0.5, y_mid],
                        to: [x0, y_end],
                    },
                    t,
                    d + 1.0,
                )?;
                // Rotate about X through (w/2, y_mid, (t + d)/2).
                let pivot_y = y_mid;
                let pivot_z = 0.5 * (t + d);
                ops::place(k, &mut cav, [0.0, -pivot_y, -pivot_z], [0.0; 3])?;
                ops::place(k, &mut cav, [0.0; 3], [tilt_deg, 0.0, 0.0])?;
                ops::place(k, &mut cav, [0.0, pivot_y, pivot_z], [0.0; 3])?;
                let stock = ops::copy_body(k, &src, 20 + idx as u64)?;
                let mut cand = ops::boolean(k, ops::BoolMode::Difference, stock, cav)?;
                assert!(
                    verify(k, &mut src, &open, &mut cand, t)?.is_some(),
                    "inner face tilted by {tilt_deg} deg must be refused"
                );
            }

            // 4. Offset right at the ends (x = t and x = w - t) and wrong in the middle:
            //    (a) flattened to a straight chord between the true inner endpoints (off by 0.00081 mm at midspan),
            //    (b) bowed with half the true inner sagitta (off by 0.000405 mm at midspan).
            let mid_variants = [
                ("flat chord between true endpoints", Seg::Line([x0, y_end])),
                (
                    "half-sagitta arc between true endpoints",
                    Seg::ArcThrough {
                        through: [w * 0.5, 0.5 * (y_end + y_mid)],
                        to: [x0, y_end],
                    },
                ),
            ];
            for (idx, (label, top_seg)) in mid_variants.into_iter().enumerate() {
                let cav = cavity_body(k, x0, x1, t, y_end, top_seg, t, d + 1.0)?;
                let stock = ops::copy_body(k, &src, 30 + idx as u64)?;
                let mut cand = ops::boolean(k, ops::BoolMode::Difference, stock, cav)?;
                assert!(
                    verify(k, &mut src, &open, &mut cand, t)?.is_some(),
                    "offset right at ends and wrong in middle ({label}) must be refused"
                );
            }
            Ok(())
        });
    }

    #[test]
    fn sampled_check_refuses_wrong_cylinder_and_cone_offsets() {
        run_guarded(|k| {
            let t = 2.0;
            let bounded_match = |k: &Kernel, src: &Body, parent: FaceId, cand: &Body, id: FaceId, wall: f64| -> Result<bool, BrepError> {
                let p_car = Carrier::read(k, src, parent)?;
                let Some(pref) = build_parent_ref(k, src, parent, p_car)? else {
                    return Ok(false);
                };
                let mat_sign = if crate::tess::material_use(cand, id)?.1 { 1.0 } else { -1.0 };
                let Some(mid) = face_point_normal(k, cand, id, cand.face(id)?.uv_domain.mid(), mat_sign)? else {
                    return Ok(false);
                };
                matches_parent_bounded(k, cand, id, mid, pref, wall)
            };

            // Cylinder of radius 10, height 20: find its lateral face.
            let cyl = ops::make_cylinder(k, 10.0, 20.0)?;
            let cyl_side = p1::faces(&cyl, None)?
                .into_iter()
                .find(|&f| {
                    matches!(
                        Carrier::read(k, &cyl, f).ok().flatten(),
                        Some(Carrier {
                            kind: SurfaceType::Cone { .. },
                            ..
                        })
                    )
                })
                .expect("cylinder lateral face");

            // Good offset cavity of radius 8.0 passes matches_parent_bounded.
            let good_cyl = ops::shell(k, &cyl, t, &[])?;
            let good_inner = p1::faces(&good_cyl, None)?
                .into_iter()
                .find(|&f| {
                    matches!(
                        Carrier::read(k, &good_cyl, f).ok().flatten(),
                        Some(Carrier {
                            kind: SurfaceType::Cone { radius, .. },
                            sign,
                            ..
                        }) if sign < 0. && (radius - 8.0).abs() < 1e-3
                    )
                })
                .expect("inner cylinder face");
            assert!(bounded_match(k, &cyl, cyl_side, &good_cyl, good_inner, t)?);

            // Wrong wall by 2e-6, 1e-5, 1e-3 mm on cylinder: all refused.
            for &delta in &[2e-6, 1e-5, 1e-3] {
                assert!(!bounded_match(k, &cyl, cyl_side, &good_cyl, good_inner, t + delta)?);
                assert!(!bounded_match(k, &cyl, cyl_side, &good_cyl, good_inner, t - delta)?);
            }

            // Shifted cylinder cavity (by 2e-6 mm in X) and tilted cylinder cavity (by 5e-6 deg): refused.
            let mut shifted_cav = ops::make_cylinder(k, 8.0, 16.0)?;
            ops::place(k, &mut shifted_cav, [2e-6, 0.0, 0.0], [0.0; 3])?;
            let stock = ops::copy_body(k, &cyl, 1)?;
            let shifted = ops::boolean(k, ops::BoolMode::Difference, stock, shifted_cav)?;
            let sh_inner = p1::faces(&shifted, None)?
                .into_iter()
                .find(|&f| {
                    matches!(
                        Carrier::read(k, &shifted, f).ok().flatten(),
                        Some(Carrier {
                            kind: SurfaceType::Cone { radius, .. },
                            sign,
                            ..
                        }) if sign < 0. && (radius - 8.0).abs() < 1e-3
                    )
                })
                .expect("shifted inner cylinder");
            assert!(!bounded_match(k, &cyl, cyl_side, &shifted, sh_inner, t)?);

            let mut tilted_cav = ops::make_cylinder(k, 8.0, 16.0)?;
            ops::place(k, &mut tilted_cav, [0.0; 3], [5e-6, 0.0, 0.0])?;
            let stock = ops::copy_body(k, &cyl, 2)?;
            let tilted = ops::boolean(k, ops::BoolMode::Difference, stock, tilted_cav)?;
            let ti_inner = p1::faces(&tilted, None)?
                .into_iter()
                .find(|&f| {
                    matches!(
                        Carrier::read(k, &tilted, f).ok().flatten(),
                        Some(Carrier {
                            kind: SurfaceType::Cone { radius, .. },
                            sign,
                            ..
                        }) if sign < 0. && (radius - 8.0).abs() < 1e-3
                    )
                })
                .expect("tilted inner cylinder");
            assert!(!bounded_match(k, &cyl, cyl_side, &tilted, ti_inner, t)?);

            // Frustum cone (base r=12, top r=6, h=20): wrong slope and wrong offset refused.
            let cone = ops::make_cone(k, 12.0, 6.0, 20.0)?;
            let cone_side = p1::faces(&cone, None)?
                .into_iter()
                .find(|&f| {
                    matches!(
                        Carrier::read(k, &cone, f).ok().flatten(),
                        Some(Carrier {
                            kind: SurfaceType::Cone { slope, .. },
                            ..
                        }) if slope.abs() > ANGLE
                    )
                })
                .expect("cone lateral face");
            let good_cone = ops::shell(k, &cone, t, &[])?;
            let gc_inner = p1::faces(&good_cone, None)?
                .into_iter()
                .find(|&f| {
                    matches!(
                        Carrier::read(k, &good_cone, f).ok().flatten(),
                        Some(Carrier {
                            kind: SurfaceType::Cone { slope, .. },
                            sign,
                            ..
                        }) if sign < 0. && slope.abs() > ANGLE
                    )
                })
                .expect("inner cone face");
            assert!(bounded_match(k, &cone, cone_side, &good_cone, gc_inner, t)?);
            assert!(!bounded_match(k, &cone, cone_side, &good_cone, gc_inner, t + 2e-6)?);
            assert!(!bounded_match(k, &cone, cone_side, &good_cone, gc_inner, t - 2e-6)?);

            // Cone cavity with slightly wrong top radius (right at bottom, wrong slope/top).
            let slope = -6.0_f64 / 20.0;
            let shift_r = t * slope.hypot(1.0);
            let r_bot_in = 12.0 + slope * t - shift_r;
            let r_top_in = 6.0 - slope * t - shift_r;
            let bad_cone_cav = ops::make_cone(k, r_bot_in, r_top_in + 1e-4, 20.0 - 2.0 * t)?;
            let stock = ops::copy_body(k, &cone, 3)?;
            let bad_cone = ops::boolean(k, ops::BoolMode::Difference, stock, bad_cone_cav)?;
            let bc_inner = p1::faces(&bad_cone, None)?
                .into_iter()
                .find(|&f| {
                    matches!(
                        Carrier::read(k, &bad_cone, f).ok().flatten(),
                        Some(Carrier {
                            kind: SurfaceType::Cone { slope, .. },
                            sign,
                            ..
                        }) if sign < 0. && slope.abs() > ANGLE
                    )
                })
                .expect("bad inner cone face");
            assert!(!bounded_match(k, &cone, cone_side, &bad_cone, bc_inner, t)?);
            Ok(())
        });
    }

    #[test]
    fn wall_check_refuses_dropped_inside_bevel_and_accepts_full_wall() {
        run_guarded(|k| {
            let t = 2.0;
            let c = 1.5;
            let sk = Sketch::new(vec![Shape::Path {
                start: [0., 0.],
                segs: vec![
                    Seg::Line([10., 0.]),
                    Seg::Line([10., 10. - c]),
                    Seg::Line([10. - c, 10.]),
                    Seg::Line([0., 10.]),
                ],
            }]);
            let mut src = ops::extrude(k, &sk, &xy_frame(), [0., 0., 1.], 10.0)?;
            let mut open = Vec::new();
            for fid in p1::faces(&src, None)? {
                let p = face_internal_point(k, &mut src, fid)?;
                if p.z.abs() < 1e-5 {
                    open.push(fid);
                }
            }
            assert_eq!(open.len(), 1);

            // Synthetic shell with the surviving inside bevel omitted: corner wall is 1.768 mm < 2 mm.
            let cav_sk = Sketch::new(vec![Shape::Path {
                start: [t, t],
                segs: vec![
                    Seg::Line([10. - t, t]),
                    Seg::Line([10. - t, 10. - t]),
                    Seg::Line([t, 10. - t]),
                ],
            }]);
            let cav_frame = Frame {
                origin: [0., 0., -1.0],
                u: [1., 0., 0.],
                v: [0., 1., 0.],
            };
            let cav = ops::extrude(k, &cav_sk, &cav_frame, [0., 0., 1.], 10.0 - t + 1.0)?;
            let stock = ops::copy_body(k, &src, 1)?;
            let mut dropped = ops::boolean(k, ops::BoolMode::Difference, stock, cav)?;
            let err = verify(k, &mut src, &open, &mut dropped, t)?
                .expect("dropped inside bevel (wall 1.768 mm < 2 mm) must be refused");
            assert!(
                err.contains("thinner than 2 mm") && err.contains("1.768 mm"),
                "unexpected wall refusal sentence: {err}"
            );

            // Real shell from ops::shell keeps the bevel (wall 2 mm everywhere) and passes.
            let mut good = ops::shell(k, &src, t, &open)?;
            assert!(verify(k, &mut src, &open, &mut good, t)?.is_none());
            Ok(())
        });
    }

    #[derive(Clone, Copy, Debug)]
    enum BumpMode {
        /// Isolated bump on `[ua, ub] x [va, vb]` on the whole 40x40 floor.
        Whole { ua: f64, ub: f64, va: f64, vb: f64 },
        /// Isolated bump on `[ua, ub] x [va, vb]` with a centred through bore of radius 15.5.
        Bore { ua: f64, ub: f64, va: f64, vb: f64 },
        /// Full-width ridge across the floor along one axis, with both crossing edges bowed to match.
        RidgeBowedEdges { along_v: bool, a: f64, b: f64 },
    }

    /// Build a 40x40x10 box (optionally with a centred r=15.5 through bore), shell 2 mm open +Z,
    /// and replace either the cavity floor (`z = -3`, `on_parent = false`) or the parent underside
    /// (`z = -5`, `on_parent = true`) with a 3-span degree-`deg` B-spline raised by `height` mm on
    /// a span holding no 5x5 grid sample. Returns `(verify_result, volume_of_out, actual_peak_dz)`.
    fn run_bump_case(
        k: &mut Kernel,
        deg: usize,
        height: f64,
        on_parent: bool,
        mode: BumpMode,
    ) -> Result<(Option<String>, f64, f64), BrepError> {
        use makepad_csg_brep::{
            curve::curve::Curve,
            nurbs::{
                b_spline_curve::BSplineCurve,
                b_spline_surface::{BSplineSurface, CanonicalSurfaceData},
                math::CPoint,
            },
        };

        let hole = matches!(mode, BumpMode::Bore { .. });
        let mut src = ops::make_box(k, [40., 40., 10.])?;
        if hole {
            let tool = makepad_csg_brep::primitive::api_primitives::create_cylinder(
                k,
                Point3::new(0., 0., -7.),
                15.5,
                14.,
            )?;
            src = ops::boolean(k, ops::BoolMode::Difference, src, tool)?;
        }
        let open = open_z_top(k, &mut src, 5.)?;
        let mut out = ops::shell(k, &src, 2., &open)?;
        let z_base = if on_parent { -5. } else { -3. };
        let body = if on_parent { &mut src } else { &mut out };
        let f = p1::faces(body, None)?
            .into_iter()
            .find(|&fid| {
                face_internal_point(k, body, fid)
                    .map(|p| (p.z - z_base).abs() < 1e-6)
                    .unwrap_or(false)
            })
            .expect("target horizontal face");

        let dom = body.face(f)?.uv_domain;
        let (lo, hi) = (dom.min(), dom.max());
        let uv_at = |x: f64, y: f64| Point2::new(lo.x + (hi.x - lo.x) * x, lo.y + (hi.y - lo.y) * y);
        let (origin, du, dv) = body
            .face(f)?
            .surface
            .as_ref()
            .unwrap()
            .evaluate_1st_derivatives(k, lo, false, false)?;
        let at = |u: f64, v: f64| origin + du * ((hi.x - lo.x) * u) + dv * ((hi.y - lo.y) * v);

        // Span knots and interior lifted control indices on span 1 (`deg..=2*deg`).
        let (u_knots_01, v_knots_01, ridge_u, ridge_v) = match mode {
            BumpMode::Whole { ua, ub, va, vb } | BumpMode::Bore { ua, ub, va, vb } => {
                ([0., ua, ub, 1.], [0., va, vb, 1.], false, false)
            }
            BumpMode::RidgeBowedEdges { along_v, a, b } => {
                if along_v {
                    ([0., a, b, 1.], [0., 0.3, 0.7, 1.], true, false)
                } else {
                    ([0., 0.3, 0.7, 1.], [0., a, b, 1.], false, true)
                }
            }
        };
        let mult = [deg + 1, deg, deg, deg + 1];
        let build_params = |ks: [f64; 4]| {
            let mut ps = vec![0.0];
            for pair in ks.windows(2) {
                for j in 1..=deg {
                    ps.push(pair[0] + (pair[1] - pair[0]) * (j as f64 / deg as f64));
                }
            }
            ps
        };
        let u_params = build_params(u_knots_01);
        let v_params = build_params(v_knots_01);
        // Interior control indices in span 1 (`deg..=2*deg`) and their Bernstein sum at s = 0.5.
        let (lifted_idx, mid_basis): (Vec<usize>, f64) = match deg {
            3 => (vec![deg + 1, deg + 2], 0.75),
            4 => (vec![deg + 2], 0.375),
            5 => (vec![deg + 2, deg + 3], 0.625),
            _ => unreachable!(),
        };
        let lift = if ridge_u || ridge_v {
            height / mid_basis
        } else {
            height / (mid_basis * mid_basis)
        };

        let mut cp = Vec::with_capacity(u_params.len() * v_params.len());
        for (i, &u) in u_params.iter().enumerate() {
            for (j, &v) in v_params.iter().enumerate() {
                let mut p = at(u, v);
                let hit = if ridge_u {
                    lifted_idx.contains(&i)
                } else if ridge_v {
                    lifted_idx.contains(&j)
                } else {
                    lifted_idx.contains(&i) && lifted_idx.contains(&j)
                };
                if hit {
                    p.z += lift;
                }
                cp.push(p);
            }
        }
        let u_knots = u_knots_01.map(|x| uv_at(x, 0.).x);
        let v_knots = v_knots_01.map(|y| uv_at(0., y).y);
        let spline = BSplineSurface::create_canonical(&CanonicalSurfaceData {
            u_degree: deg,
            v_degree: deg,
            control_points: &cp,
            weights: None,
            u_knots: &u_knots,
            v_knots: &v_knots,
            u_multiplicities: &mult,
            v_multiplicities: &mult,
            form: Default::default(),
            knot_type: Default::default(),
            uv_domain: None,
        })?;

        if ridge_u || ridge_v {
            let (ridge_ks, ridge_ps, ridge_dir) = if ridge_u {
                (u_knots_01, &u_params, du)
            } else {
                (v_knots_01, &v_params, dv)
            };
            let mut replaced = 0;
            for e in face::p4::edges(body, f, None, false, None)? {
                let r = edge_parameter_range(body, e)?;
                let curve = edge::curve(body, e)?.unwrap();
                let a_pt = curve.evaluate_point(k, r.min())?;
                let b_pt = curve.evaluate_point(k, r.max())?;
                let dir = ridge_dir.dot(b_pt - a_pt);
                if dir.abs() < 1e-8 {
                    continue;
                }
                let mut pts = Vec::with_capacity(ridge_ps.len());
                for (idx, &t_frac) in ridge_ps.iter().enumerate() {
                    let mut p = a_pt + (b_pt - a_pt) * t_frac;
                    if lifted_idx.contains(&idx) {
                        p.z += lift;
                    }
                    pts.push(CPoint::new(p.x, p.y, p.z, 1.0));
                }
                let mut knots = Vec::new();
                for (ki, &x) in ridge_ks.iter().enumerate() {
                    let frac = if dir > 0. { x } else { 1.0 - ridge_ks[3 - ki] };
                    knots.extend(std::iter::repeat_n(
                        r.min() + (r.max() - r.min()) * frac,
                        mult[ki],
                    ));
                }
                let n = pts.len() - 1;
                let m = knots.len() - 1;
                body.edge_mut(e)?.curve = Some(Curve::from(BSplineCurve::from_data(
                    3, n, m, deg, &pts, &knots,
                )?));
                replaced += 1;
            }
            assert_eq!(replaced, 2, "expected 2 bowed bounding edges for ridge");
        }

        let owner = body.face(f)?.surface.as_ref().unwrap().owner().unwrap();
        let mut replace = Surface::from(spline);
        let _ = replace.set_owner(Some(owner));
        replace.set_owner_zone_tol_3d(Some(body.face(f)?.tolerance));
        body.face_mut(f)?.surface = Some(replace);

        let peak_uv = uv_at(
            0.5 * (u_knots_01[1] + u_knots_01[2]),
            0.5 * (v_knots_01[1] + v_knots_01[2]),
        );
        let cls = face_classify_uv(k, body, f, peak_uv)?;
        assert_eq!(
            cls,
            PointClassType::Face,
            "bump peak must lie strictly inside trimmed face"
        );
        let peak_pt = body
            .face(f)?
            .surface
            .as_ref()
            .unwrap()
            .evaluate_point(k, peak_uv)?;
        let actual_dz = peak_pt.z - z_base;
        assert!(
            (actual_dz - height).abs() <= 1e-8,
            "expected bump peak {height}, got {actual_dz}"
        );

        let verdict = verify(k, &mut src, &open, &mut out, 2.0)?;
        let vol = crate::query::volume(k, &mut out, 1e-9)?;
        Ok((verdict, vol, actual_dz))
    }

    #[test]
    fn law_v_refuses_review_cq_four_synthetic_bumps() {
        run_guarded(|k| {
            // Review CQ's 4 blocking cases by name (synthetic5.rs, N-587).
            let cq_cases = [
                (
                    "cq_case1_floor_bump_at_corner_span",
                    false,
                    BumpMode::Whole { ua: 0.10, ub: 0.15, va: 0.10, vb: 0.15 },
                    5632.073728_f64,
                ),
                (
                    "cq_case2_floor_bump_with_through_bore",
                    false,
                    BumpMode::Bore { ua: 0.10, ub: 0.15, va: 0.10, vb: 0.15 },
                    5781.299379_f64,
                ),
                (
                    "cq_case3_ridge_across_floor_with_bowed_edges",
                    false,
                    BumpMode::RidgeBowedEdges { along_v: true, a: 0.10, b: 0.15 },
                    5634.764800_f64,
                ),
                (
                    "cq_case4_bump_on_parent_underside_flat_candidate",
                    true,
                    BumpMode::Whole { ua: 0.10, ub: 0.15, va: 0.10, vb: 0.15 },
                    5632.0_f64,
                ),
            ];
            for (name, on_parent, mode, expected_vol) in cq_cases {
                let (verdict, vol, dz) = run_bump_case(k, 4, 0.08, on_parent, mode)?;
                assert!(
                    (vol - expected_vol).abs() < 1e-3,
                    "{name}: built volume {vol:.6} differs from {expected_vol:.6} (peak dz={dz})"
                );
                let msg = verdict.unwrap_or_else(|| {
                    panic!("{name} (vol={vol:.6}, dz={dz}): Law V must refuse hidden bump")
                });
                assert!(
                    msg.contains("could not verify a normal offset of 2 mm"),
                    "{name}: unexpected refusal message: {msg}"
                );
            }
            Ok(())
        });
    }

    #[test]
    fn law_v_generated_class_table_refuses_every_hidden_bump() {
        run_guarded(|k| {
            let degrees = [3_usize, 4, 5];
            let heights = [2e-6_f64, 1e-5, 1e-3, 0.08];
            let sides = [("candidate", false), ("parent", true)];
            let modes = [
                ("whole_u_span", BumpMode::Whole { ua: 0.10, ub: 0.15, va: 0.30, vb: 0.45 }),
                ("whole_v_span", BumpMode::Whole { ua: 0.30, ub: 0.45, va: 0.10, vb: 0.15 }),
                ("whole_corner", BumpMode::Whole { ua: 0.10, ub: 0.15, va: 0.10, vb: 0.15 }),
                ("bore_corner", BumpMode::Bore { ua: 0.10, ub: 0.15, va: 0.10, vb: 0.15 }),
                ("ridge_u_bowed_edges", BumpMode::RidgeBowedEdges { along_v: true, a: 0.10, b: 0.15 }),
                ("ridge_v_bowed_edges", BumpMode::RidgeBowedEdges { along_v: false, a: 0.10, b: 0.15 }),
            ];

            // Control: flat (height = 0) multi-span degree-3/4/5 B-splines on either side pass.
            for &deg in &degrees {
                for &(side_name, on_parent) in &sides {
                    let (verdict, _, _) = run_bump_case(
                        k,
                        deg,
                        0.0,
                        on_parent,
                        BumpMode::Whole { ua: 0.10, ub: 0.15, va: 0.10, vb: 0.15 },
                    )?;
                    assert!(
                        verdict.is_none(),
                        "flat multi-span deg={deg} on {side_name} must pass, got {verdict:?}"
                    );
                }
            }

            // Generated class: 6 modes x 2 sides x 3 degrees x 4 heights = 144 bumped cells.
            let mut tested = 0usize;
            for &(mode_name, mode) in &modes {
                for &(side_name, on_parent) in &sides {
                    for &deg in &degrees {
                        for &height in &heights {
                            let (verdict, vol, dz) =
                                run_bump_case(k, deg, height, on_parent, mode)?;
                            assert!(
                                verdict.is_some(),
                                "cell {mode_name} side={side_name} deg={deg} height={height:e} (vol={vol:.6}, dz={dz:e}) must be refused"
                            );
                            tested += 1;
                        }
                    }
                }
            }
            assert_eq!(tested, 144);
            Ok(())
        });
    }

    #[test]
    fn law_v_refuses_degree_above_cap_and_depth_above_cap() {
        use makepad_csg_brep::nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData};

        run_guarded(|k| {
            // 1. Degree cap (MAX_BERN_DEG = 8): on a 3000x3000x10 box open +Z (wall 2, floor
            //    width L = 2996 mm), replace the floor with z(s) = -3 + 6e-8 * 4*s*(1-s).
            //    Max height is 6e-8 mm (> DIST*0.01 so Carrier::read returns None, < DIST) and
            //    max slope is 2.4e-7 / 2996 = 8.01e-11 rad < ANGLE. Exact degree elevation to
            //    u_degree = 8 passes verify(); elevating one step further to u_degree = 9 on
            //    the identical geometric surface is refused under Law V (v2).
            let mut dsrc = ops::make_box(k, [3000., 3000., 10.])?;
            let dopen = open_z_top(k, &mut dsrc, 5.)?;
            // Degree-2 Bernstein coeffs of 6e-8 * 4*s*(1-s) are [0, 12e-8, 0]; elevate exactly.
            let elevate_1d = |target_p: usize| -> Vec<f64> {
                let mut b = vec![0.0, 12e-8, 0.0];
                while b.len() - 1 < target_p {
                    let p = b.len();
                    let mut next = vec![0.0; p + 1];
                    for i in 0..=p {
                        let a = i as f64 / p as f64;
                        let prev = if i > 0 { b[i - 1] } else { 0.0 };
                        let curr = if i < b.len() { b[i] } else { 0.0 };
                        next[i] = a * prev + (1.0 - a) * curr;
                    }
                    b = next;
                }
                b
            };
            for (deg, expect_ok) in [(8_usize, true), (9_usize, false)] {
                let mut cand = ops::shell(k, &dsrc, 2., &dopen)?;
                let floor = p1::faces(&cand, None)?
                    .into_iter()
                    .find(|&fid| {
                        face_internal_point(k, &mut cand, fid)
                            .map(|p| (p.z + 3.).abs() < 1e-6)
                            .unwrap_or(false)
                    })
                    .expect("cavity floor");
                let dom = cand.face(floor)?.uv_domain;
                let (lo, hi) = (dom.min(), dom.max());
                let (origin, du, dv) = cand
                    .face(floor)?
                    .surface
                    .as_ref()
                    .unwrap()
                    .evaluate_1st_derivatives(k, lo, false, false)?;
                let bz = elevate_1d(deg);
                let mut cp = Vec::with_capacity((deg + 1) * 2);
                for i in 0..=deg {
                    let su = i as f64 / deg as f64;
                    for j in 0..=1 {
                        let tv = j as f64;
                        let mut p =
                            origin + du * ((hi.x - lo.x) * su) + dv * ((hi.y - lo.y) * tv);
                        p.z += bz[i];
                        cp.push(p);
                    }
                }
                let surf = BSplineSurface::create_canonical(&CanonicalSurfaceData {
                    u_degree: deg,
                    v_degree: 1,
                    control_points: &cp,
                    weights: None,
                    u_knots: &[lo.x, hi.x],
                    v_knots: &[lo.y, hi.y],
                    u_multiplicities: &[deg + 1, deg + 1],
                    v_multiplicities: &[2, 2],
                    form: Default::default(),
                    knot_type: Default::default(),
                    uv_domain: None,
                })?;
                let owner = cand.face(floor)?.surface.as_ref().unwrap().owner().unwrap();
                let mut repl = Surface::from(surf);
                let _ = repl.set_owner(Some(owner));
                repl.set_owner_zone_tol_3d(Some(cand.face(floor)?.tolerance));
                cand.face_mut(floor)?.surface = Some(repl);
                assert!(
                    Carrier::read(k, &cand, floor)?.is_none(),
                    "degree-{deg} surface should enter fallback"
                );
                let verdict = verify(k, &mut dsrc, &dopen, &mut cand, 2.0)?;
                assert_eq!(
                    verdict.is_none(),
                    expect_ok,
                    "degree-{deg} floor: expected ok={expect_ok}, got {verdict:?}"
                );
            }

            // 2. Subdivision cap (MAX_SUBDIV_DEPTH = 4): a 1000x1000x10 box open +Z, wall 2,
            //    floor replaced by a single-span cubic z(s) = -3 + alpha * (s - 3/4*(s-1/3)^3 - 1/36)
            //    with alpha = 0.998e-10 * L (L = 996 mm). Everywhere on [0,1], |dz| <= 7.5e-8 mm
            //    (above DIST*0.01 so Carrier::read returns None, below DIST) and |dz/dx| <= 0.998e-10
            //    rad < ANGLE, peaking at the non-dyadic point s = 1/3. At depth 4 the Bernstein
            //    quadratic overshoot of dz/ds exceeds ANGLE so verify() refuses (v2); at depth 5
            //    the exact Bernstein hull drops below ANGLE and proves it.
            let mut bsrc = ops::make_box(k, [1000., 1000., 10.])?;
            let bopen = open_z_top(k, &mut bsrc, 5.)?;
            let mut bout = ops::shell(k, &bsrc, 2., &bopen)?;
            let floor_id = p1::faces(&bout, None)?
                .into_iter()
                .find(|&fid| {
                    face_internal_point(k, &mut bout, fid)
                        .map(|p| (p.z + 3.).abs() < 1e-6)
                        .unwrap_or(false)
                })
                .expect("cavity floor");
            let dom = bout.face(floor_id)?.uv_domain;
            let (lo, hi) = (dom.min(), dom.max());
            let (origin, du, dv) = bout
                .face(floor_id)?
                .surface
                .as_ref()
                .unwrap()
                .evaluate_1st_derivatives(k, lo, false, false)?;
            let u_len = (du * (hi.x - lo.x)).length();
            let alpha = 0.998e-10 * u_len;
            // Cubic f(s) = s - 0.75*(s - 1/3)^3 - 1/36 = 0.75*s + 0.75*s^2 - 0.75*s^3,
            // so f'(s) = 1 - 2.25*(s - 1/3)^2 <= 1 with peak 1 at s = 1/3.
            // In degree-3 Bernstein form on [0, 1]: [0, 0.25, 0.75, 0.75].
            let b_u = [0.0, 0.25, 0.75, 0.75];
            let mut cp = Vec::with_capacity(8);
            for i in 0..=3 {
                let su = i as f64 / 3.0;
                for j in 0..=1 {
                    let tv = j as f64;
                    let mut p = origin + du * ((hi.x - lo.x) * su) + dv * ((hi.y - lo.y) * tv);
                    p.z += alpha * b_u[i];
                    cp.push(p);
                }
            }
            let wave = BSplineSurface::create_canonical(&CanonicalSurfaceData {
                u_degree: 3,
                v_degree: 1,
                control_points: &cp,
                weights: None,
                u_knots: &[lo.x, hi.x],
                v_knots: &[lo.y, hi.y],
                u_multiplicities: &[4, 4],
                v_multiplicities: &[2, 2],
                form: Default::default(),
                knot_type: Default::default(),
                uv_domain: None,
            })?;
            let owner = bout.face(floor_id)?.surface.as_ref().unwrap().owner().unwrap();
            let mut repl = Surface::from(wave);
            let _ = repl.set_owner(Some(owner));
            repl.set_owner_zone_tol_3d(Some(bout.face(floor_id)?.tolerance));
            bout.face_mut(floor_id)?.surface = Some(repl);
            assert!(
                Carrier::read(k, &bout, floor_id)?.is_none(),
                "depth-5 wave must miss Carrier::read planar fast path"
            );
            // verify() (MAX_SUBDIV_DEPTH = 4) must refuse per v2.
            assert!(
                verify(k, &mut bsrc, &bopen, &mut bout, 2.0)?.is_some(),
                "face needing depth 5 must be refused at MAX_SUBDIV_DEPTH = 4 (v2)"
            );
            // Confirm it really is depth-5 (not geometrically invalid): depth 5 proves it!
            let proven_d5 = nurb_bound_against_cylinder_with_depth(
                k,
                &bout,
                floor_id,
                Point3::new(0., 0., -5.),
                Vec3::new(0., 0., -1.),
                Vec3::ZERO,
                0.0,
                2.0,
                DIST,
                ANGLE,
                5,
            )?;
            assert!(
                proven_d5.is_some(),
                "same face must be proven when max_depth = 5"
            );
            Ok(())
        });
    }
}
