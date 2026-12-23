//! Certify the supporting surfaces of a Shell before publishing it. Trimmed
//! faces on the same analytic support obey the offset equation everywhere.
//! The bounded route checks a common reference over the face UV boxes.
//! Plane and cylinder splines use both net tangents. For a revolution
//! against a cone we check both the generator and the stored net (distance,
//! oriented normal). The pair shares 1e-6 mm and 1e-10 rad, plus one
//! coordinate spacing per net divided by its own meridian width. These
//! are bounds on the mathematical surfaces stored in doubles. Individual
//! floating-point derivative evaluations can be noisier. The quick
//! cone/sphere/torus comparisons and rolling and rim tests are carrier
//! tests and do not certify the normals of their rational nets.
#[path = "cone_net.rs"]
mod cone_net;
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
        edge_parameter_range, face_bounding_box, face_classify_uv, face_internal_point,
        surface_closest_point,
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
    // True when the surface is a plane by its kind (`SurfaceKind::Plane`); false for a
    // spline read as planar within `DIST * 0.01`, which lies near some plane but not in the
    // plane through `origin` normal to `axis`.
    flat: bool,
    // For a plane by kind, how far `origin` (the kernel's evaluation at the face's middle) can
    // lie off the plane as stored (`plane_eval_round`); `0` otherwise.
    eval: f64,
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
                flat: matches!(surface.kind(), SurfaceKind::Plane(_)),
                eval: match surface.kind() {
                    SurfaceKind::Plane(pl) => plane_eval_round(pl.position().origin(), at),
                    _ => 0.0,
                },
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
            flat: false,
            eval: 0.0,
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
    // `reach` bounds the distance from `result.origin` to every point of the result face
    // (`face_reach`); only a plane against a plane reads it (law V, review CQ's second read).
    fn matches(self, result: Self, wall: f64, reach: f64) -> bool {
        let inner = wall > 0.;
        let shift = result.origin - self.origin;
        let parallel = self.axis.cross(result.axis).length() <= ANGLE;
        match (self.kind, result.kind) {
            (SurfaceType::Plane, SurfaceType::Plane) => {
                // When both are planes by kind (`flat`), the result face lies in the plane
                // through `result.origin` with unit normal `result.axis`, and the parent's
                // plane passes through `self.origin` with unit normal `self.axis`;
                // `plane_face_within` bounds the distance over the whole face, not at
                // `result.origin` alone. A spline read as planar is not in that plane (only
                // within `DIST * 0.01` of some plane), so it is left to the bounded route,
                // which proves a spline over its Bezier patches (`build_parent_ref`,
                // `matches_parent_bounded`).
                self.flat
                    && result.flat
                    && plane_face_within(
                        self.origin,
                        self.axis,
                        self.eval,
                        result.origin,
                        result.axis,
                        result.eval,
                        wall,
                        reach,
                        DIST,
                        ANGLE,
                    )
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

/// How far a plane's point, as the kernel evaluates it, can lie off the plane as stored, for
/// the point `at` of a plane stored with origin `o` (`Plane::evaluate`:
/// `o + (s x) c_u + (t y) c_v` per component, `x`, `y` the stored unit axes, `c_u`, `c_v` its
/// scale). Each product term carries two roundings (relative `2u`), each of the two sums one
/// on its running total, so a component is off by at most `2u |o_i| + 4u (|a x_i| + |b y_i|)`
/// with `a = s c_u`, `b = t c_v`; over the three components that is at most
/// `2u |o| + 4u (|a| + |b|) <= 2u |o| + 4 sqrt(2) u |at - o|`, and `4 sqrt(2) < 6`.
fn plane_eval_round(o: Point3, at: Point3) -> f64 {
    UNIT_ROUND * (2.0 * o.length() + 6.0 * (at - o).length())
}

/// The bound on a plane's normal as `Carrier::read` and `face_point_normal` compute it, against
/// the stored plane's: `du = x c_u` and `dv = y c_v` (`u` each), their cross product (each
/// component two products and a difference, at most `2 sqrt(2) u |du| |dv|` in all, so with
/// `du`, `dv` the direction is within `(2 + 2 sqrt(2)) u < 5u`), its length (`3u`) and the
/// division and products that scale it (`2u`, and `u` per component): `11u` on the unit vector.
const PLANE_NORMAL_ROUND: f64 = 11.0 * UNIT_ROUND;

/// Law V bound for a planar result face against a parent's plane (review CQ's second and
/// third reads; N-629, N-658). Hypotheses, each a quantity below:
/// - the parent's plane passes within `eval_o` of `origin` and its unit normal is within
///   `PLANE_NORMAL_ROUND` of `normal`; the face is to lie at signed distance `-wall` from it
///   (`wall` is `0` for the outer skin, `t` for the cavity skin, whose normal is reversed);
/// - the result face lies in a plane passing within `eval_p` of `p_mid` whose unit normal is
///   within `PLANE_NORMAL_ROUND` of `n_mid` (`eval_o`, `eval_p` from `plane_eval_round` for a
///   plane the kernel evaluated, `0` for a reference plane that these numbers define);
/// - every point `p` of the result face is within `reach` of `p_mid` (`face_reach`).
///
/// Exactly: with `P` the result plane's point nearest `p_mid`, `N`, `N_r` the two planes'
/// unit normals and `O` the parent plane's point nearest `origin`, a point `p` of the face
/// has `(p - P) . N_r = 0`, so its signed distance to the offset plane is
/// `d(p) = (P - O) . N + wall + (p - P) . N`, and
/// `|(p - P) . N| <= |p - P| |N x N_r| <= (reach + eval_p) (tilt + 25u)`.
///
/// The count, each step a bound on what it adds (`u = UNIT_ROUND`):
/// 1. `p_mid` off its plane: `eval_p`; `origin` off its plane: `eval_o`.
/// 2. `normal` against `N`: `11u` on the unit vector, which on
///    `(p_mid - origin) . normal` is `11u |diff|`, `diff = p_mid - origin`.
/// 3. the difference `diff`, one rounding a component: `u |diff|`.
/// 4. the dot product, three products and two sums: `3u |diff|`.
/// 5. adding `wall`: `u (|diff| + |wall|)`.
/// 6. the tilt `|normal x n_mid|`: both normals' `11u` and the cross product and its length,
///    `3u`: `25u`, an angle; times `reach` on the distance.
/// The sum is `eval_o + eval_p + 16u |diff| + u |wall| + 25u reach` (and `eval_p (tilt +
/// 25u)`, far below `eval_p`); it is doubled for the second-order terms the count leaves out:
/// `d_round`. The angle is held to `tilt + 2 (25u)`.
///
/// The place enters only through `eval_o` and `eval_p`, at `2u` on the stored origin: the
/// kernel adds the stored origin to products of the face's own size (`plane_eval_round`), so
/// the large coordinate is rounded in the two sums and in no product. A count that charged the
/// evaluation `10u |p_mid|` (about `30u X` doubled, with the rest) charged the products as if
/// they were of the size of `X`. `diff`, `wall` and `reach` are the part's own sizes.
///
/// So `|d(p)| <= |d_mid| + reach * tilt + d_round` at every point of the face, and the tilt
/// and the side of `n_mid` (`n_mid . normal` positive on the outer skin, negative on the
/// cavity skin) hold over the whole face as at `p_mid`, a plane's normal being the same
/// everywhere.
///
/// **The limit.** For a small part (`diff`, `wall`, `reach` a few hundred mm) at distance `X`
/// from the world origin, each plane stored with its origin on its face (as the kernel
/// stores a sketched and extruded part's: a corner of the face), `eval` is about `2u X` each
/// and `d_round` about `2 (2u X + 2u X) = 8u X`, which is the whole of `DIST = 1e-6` mm at
/// `X = 1.1e9` mm: **beyond 1.1e9 mm (1100 km) from the origin a plane cannot be verified
/// against a plane**, whatever the part. (The kernel's own inward offset of a block fails
/// first, from about 2e8 mm.) A plane stored with its origin anywhere within `X` of the
/// world origin has `eval <= u (2X + 6 * 2X) = 14u X` and `d_round <= 56u X`: such planes
/// are verified to 1.6e8 mm.
#[allow(clippy::too_many_arguments)]
fn plane_face_within(
    origin: Point3,
    normal: Vec3,
    eval_o: f64,
    p_mid: Point3,
    n_mid: Vec3,
    eval_p: f64,
    wall: f64,
    reach: f64,
    budget_d: f64,
    budget_a: f64,
) -> bool {
    if !(reach.is_finite() && reach >= 0.0 && eval_o.is_finite() && eval_p.is_finite()) {
        return false;
    }
    let sign_out = if wall > 0.0 { -1.0 } else { 1.0 };
    let diff = p_mid - origin;
    let d_mid = (diff.dot(normal) + wall).abs();
    let tilt = normal.cross(n_mid).length();
    let tilt_round = 2.0 * PLANE_NORMAL_ROUND + 3.0 * UNIT_ROUND;
    let d_round = 2.0
        * (eval_o
            + eval_p
            + 16.0 * UNIT_ROUND * diff.length()
            + UNIT_ROUND * wall.abs()
            + tilt_round * reach);
    tilt + 2.0 * tilt_round <= budget_a
        && n_mid.dot(normal) * sign_out > 0.0
        && d_mid + reach * tilt + d_round <= budget_d
}

/// Upper bound on the distance from `from` to every point of `body`'s face `id`: the
/// farthest corner of the face's box. Hypothesis: the kernel's face box holds the face. For
/// a face whose surface is linear in one direction (a plane among them) that box is the
/// union of the boxes of its vertices and of its edges, each widened by its tolerance; a
/// line's box is that of its end points, and a B-spline's (a conic is carried as one) holds
/// its control points, which hold the curve. `None` when the box is empty or not finite: the
/// caller then makes no acceptance that needs it.
fn face_reach(k: &Kernel, body: &Body, id: FaceId, from: Point3) -> Result<Option<f64>, BrepError> {
    let bb = face_bounding_box(k, body, id, false)?;
    if !(0..3).all(|i| {
        bb.min_at(i).is_finite() && bb.max_at(i).is_finite() && bb.min_at(i) <= bb.max_at(i)
    }) {
        return Ok(None);
    }
    let reach = bb
        .corners()
        .iter()
        .map(|&c| (c - from).length())
        .fold(0.0_f64, f64::max);
    Ok(reach.is_finite().then_some(reach))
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
    /// Whole-face upper bound on |dist(parent, surface)|.
    dist_bound: f64,
    /// Whole-face angular charge after any storage allowance.
    ang_bound: f64,
}

#[derive(Clone, Copy, Debug)]
enum RefSurface {
    /// Plane through `origin` with unit outward material normal `normal`. For a plane the
    /// kernel evaluated (a parent that is a plane by kind), `eval` bounds how far `origin`
    /// lies off it (`plane_eval_round`); `0` for a reference plane these numbers define.
    Plane { origin: Point3, normal: Vec3, eval: f64 },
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
            RefSurface::Plane { origin, normal, .. } => {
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

    let Some(surf) = body.face(id)?.surface.as_ref() else {
        return Ok(None);
    };
    // `Cone::evaluate_point` evaluates via polar STEP conversion rather than `nurb.eval(u, v)`,
    // so bound a `Cone` over its NURB's whole knot box (a superset of any trimmed face on it)
    // and pad for polar-evaluation rounding (`origin + R * cos/sin`). Other NURB-backed kinds
    // (`BSpline`, `SurfOfExtrusion`, `SurfOfRevolution`) evaluate directly on the NURB itself.
    let (whole_knot_box, eval_round) = match surf.kind() {
        SurfaceKind::Cone(c) => (
            true,
            16.0 * UNIT_ROUND * (c.rev().position().origin().length() + c.base_radius().abs()),
        ),
        _ => (false, 0.0),
    };
    let Some(nurb) = face_nurb(k, body, id)? else {
        return Ok(None);
    };
    let (p, q) = nurb.degrees();
    if p == 0 || q == 0 || p > MAX_BERN_DEG || q > MAX_BERN_DEG {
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
    let (u0, u1, v0, v1) = if whole_knot_box {
        if !(u_hi > u_lo && v_hi > v_lo) {
            return Ok(None);
        }
        (u_lo, u_hi, v_lo, v_hi)
    } else {
        let dom = body.face(id)?.uv_domain;
        let (u0, u1) = (dom.min().x, dom.max().x);
        let (v0, v1) = (dom.min().y, dom.max().y);
        if !(u1 > u0 && v1 > v0) {
            return Ok(None);
        }
        // Face UV domain must stay inside the NURB's own knot domain (no unverified extrapolation).
        let tol_u = 1e-9 * (u_hi - u_lo).max(1.0);
        let tol_v = 1e-9 * (v_hi - v_lo).max(1.0);
        if u0 < u_lo - tol_u || u1 > u_hi + tol_u || v0 < v_lo - tol_v || v1 > v_hi + tol_v {
            return Ok(None);
        }
        (u0, u1, v0, v1)
    };
    let effective_budget_d = budget_d - eval_round;
    if effective_budget_d <= 0.0 {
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
                effective_budget_d,
                budget_a,
                0,
                max_depth,
            ) else {
                return Ok(None);
            };
            max_d = max_d.max(pd + eval_round);
            max_a = max_a.max(pa);
            total_leaves += leaves;
        }
    }
    Ok(covered.then_some((max_d, max_a, total_leaves)))
}

/// Law V whole-face proof (surface of revolution against a cone): when the revolution axis
/// and cone axis differ by lateral shift `shift_axis` and angle `ang_axis`, revolving a
/// generator point at height `z` and radius `r` moves against the cone by at most
/// `2 * (shift_axis + (z_max + |slope| * r_max) * ang_axis)`; decomposing the 1D generator
/// curve clipped strictly inside its knot range into Bezier segments and checking every
/// control point's radial-axial offset plus that axis-mismatch term and the 1D meridian
/// hodograph bounds distance and normal tilt over the whole revolved surface by convex hull.
/// The two axes enter the angle as well: the normal turned about the other axis
/// (`axis_turn`), the generator's normal before the turn (`base_turn`) and the cone's normal
/// at the moved point (`bearing_turn`). The
/// normal's side, checked at the face midpoint, holds over the face because the generator
/// runs one way along the cone's line on every span (each span's hodograph coefficients).
/// That proves the ideal turn. The final ConeNet check separately bounds the stored
/// rational surface and the side of its normal over every clipped patch.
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
    // `budget_a < 1/2` is a hypothesis of the angle bound below (`asin(x) <= x (1 + x)` and
    // `base_turn`); every caller's is at most `ANGLE`, and a larger one is refused (review
    // CQ's third read), not only one at or above 1/2. A NaN is refused too.
    if !(budget_d > 0.0 && budget_a > 0.0 && budget_a <= ANGLE) {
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
        let tol_g = 1e-9 * (k_hi - k_lo).max(1.0);
        // Refuse if the face's generator range is empty or leaves the curve's knot range (v2).
        if !(g1 > g0) || g0 < k_lo - tol_g || g1 > k_hi + tol_g {
            return Ok(None);
        }
        let rat = nurb.is_rational();
        let mut out = Vec::new();
        for seg in bez {
            let ks = seg.knots();
            let (ka, kb) = (ks[0], *ks.last().unwrap());
            if kb <= g0 + 1e-14 || ka >= g1 - 1e-14 {
                continue;
            }
            if !(kb > ka) {
                return Ok(None);
            }
            let (s0, s1) = (
                ((g0 - ka) / (kb - ka)).clamp(0.0, 1.0),
                ((g1 - ka) / (kb - ka)).clamp(0.0, 1.0),
            );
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
                if !(g1 > g0) {
                    return Ok(None);
                }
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

    // Check the normal's side at the face midpoint here. It holds over the whole face only
    // with the generator running one way along the cone's line on every span (`sense`
    // below): the angle bound holds the tangent to the line, not to its sense.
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
    // The way the generator runs along the cone's line, the same on every span.
    let mut sense: Option<f64> = None;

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
        let mut r_max = 0.0_f64;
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
            r_max = r_max.max(x.hypot(y));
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
        // Revolving a point at axial distance `z` and radius `r` about a shifted/tilted axis
        // can move it by up to `2 * (shift_axis + z_max * ang_axis)` radially and
        // `2 * r_max * ang_axis` axially (projected by `|slope|` into cone normal distance).
        let axis_err = 2.0 * (shift_axis + (z_max + slope.abs() * r_max) * ang_axis);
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
        // The normal's side over the whole span (review CQ's second read, finding 3, N-629).
        // `t_gen` is the hodograph's part along the cone's line in this span's meridian,
        // direction `(slope * u_perp + axis) / hyp`; it is linear in the hodograph, so its
        // Bernstein coefficients are combinations of `tx`, `tz` and bound it on the whole
        // span (for a rational span `T = W H' - W' H` is `W^2` times the derivative, the
        // same sign). When every coefficient is beyond the coefficients' rounding
        // (`64 u t_max`) on one side, the generator runs one way along the line on the whole
        // span; every span must run the same way. The face's normal is `mat_sign` times the
        // cross product of the generator's and the turn's derivatives; the turn's runs one
        // way (the radius stays above `x_min > 0`), so with one sense on every span and the
        // angle within `budget_a` of the cone's normal line, the normal's side is the side
        // `point_within` checked at the face midpoint, at every point of the face. A span
        // that runs back (a fold at a break), stops (a zero coefficient) or turns inside the
        // span (coefficients of both signs) is refused.
        let t_round = 64.0 * UNIT_ROUND * t_max;
        let t_gen: Vec<f64> = (0..tx.len())
            .map(|i| (slope * tx[i] + tz[i]) / hyp)
            .collect();
        let span_sense = if t_gen.iter().all(|&g| g > t_round) {
            1.0
        } else if t_gen.iter().all(|&g| g < -t_round) {
            -1.0
        } else {
            return Ok(None);
        };
        if *sense.get_or_insert(span_sense) != span_sense {
            return Ok(None);
        }
        let a_round = 128.0 * UNIT_ROUND * (t_max / t_min + 1.0);
        // Two axes in the angle (review CQ's second read, finding 2, N-629; the architect's
        // read of round 3). The face turns the generator about its own axis (`r_origin`,
        // `r_axis`); the cone is symmetric about (`origin`, `axis`). Let `a` be `axis` or
        // `-axis`, whichever is on `r_axis`'s side, and `alpha <= pi/2` the angle between
        // `a` and `r_axis`: `ang_axis = |r_axis x axis| = sin(alpha)`. `shift_axis` is the
        // part of `r_origin - origin` across `axis`. Take a point `g` of the span, the
        // generator's derivative `T` there and any turn `theta`; the face's point is
        // `F = r_origin + R_f (g - r_origin)`, `R_f = R(r_axis, theta)`; set beside it
        // `C = origin + R_c (g - origin)`, `R_c = R(a, theta)`, the point of the generator
        // turned about the cone's own axis. With `N(P)` the cone's normal line at `P`, the
        // angle at `F` is at most the sum of three, one triangle:
        //   angle(n_F, N(F)) <= angle(n_C, N(C)) + angle(n_F, n_C) + angle(N(C), N(F)).
        // Over the span's convex hull: `|g - r_origin| <= z_max + r_max + shift_axis`
        // (`z_max` along `axis` from `r_origin`, `r_max` across `axis` from `origin`,
        // `shift_axis` between the two), `g` is at least `x_min` from `axis`, and
        // `delta = 2 shift_axis + 2 ang_axis (z_max + r_max + shift_axis)`.
        // (i) `angle(n_C, N(C))`: the terms above, `t_mer_max / t_min + t_y_max / t_min +
        //     y_max / x_min` (the generator turned about the cone's own axis; the cone is the
        //     same at every `theta`).
        // (ii) `angle(n_F, n_C)`. The face's derivatives at `F` are `R_f T` and
        //     `R_f d_f`, `d_f = r_axis x (g - r_origin)`, so `n_F` is the line of
        //     `R_f (T x d_f)`; likewise `n_C` of `R_c (T x d_c)`, `d_c = a x (g - origin)`.
        //     - `axis_turn`: for a unit `v`, `|R_f v - R_c v| <= 2 sin(alpha)`, so turning
        //       one vector by `R_f` and by `R_c` parts them by at most `2 alpha` and
        //       `2 alpha = 2 asin(ang_axis) <= 2 ang_axis (1 + ang_axis)` (`asin(x) <=
        //       x (1 + x)` on `[0, 1/2]`; `ang_axis <= budget_a < 1/2`).
        //     - `base_turn`, between `T x d_f` and `T x d_c`:
        //       `d_f - d_c = (r_axis - a) x (g - r_origin) - a x (r_origin - origin)`, at most
        //       `2 sin(alpha / 2) |g - r_origin| + shift_axis <= delta` in length, so
        //       `|T x d_f - T x d_c| <= |T| delta`. `d_c` is across the meridian plane through
        //       `g`, of length `|g's radius| >= x_min`; `T`'s part along `d_c` is at most
        //       `|T| (y_max / x_min + t_y_max / t_min)` (`|T| >= t_min`, `|T . w_perp| <=
        //       t_y_max`, `|y| <= y_max`), at most `|T| budget_a` when the bound below is
        //       met, so `|T x d_c| >= |T| x_min (1 - budget_a)`. Two vectors at most `e`
        //       times the first's length apart (`e < 1`) are at most `asin(e) <= e / (1 - e)`
        //       apart: `base_turn = delta / (x_min (1 - budget_a) - delta)`.
        // (iii) `angle(N(C), N(F))`: `F - C = (I - R_c)(r_origin - origin) + (R_f - R_c)
        //     (g - r_origin)`, at most `delta`. `C` is `g`'s radius `>= x_min` from `axis`, so
        //     the bearing of `F` about `axis` is within `asin(delta / x_min) <= delta /
        //     (x_min - delta)` of `C`'s; the cone's normal at `F` is the one at `C` turned
        //     about `axis` by that bearing, which turns it by no more: `bearing_turn`.
        // This is the shift the distance bound carries and the angle bound did not (a shift
        // `s` turns the radial normal by up to about `s / r` at the base and `2 s / r` at a
        // half turn). Refused unless `delta < x_min / 2`, so every denominator is above
        // `x_min / 2 - budget_a x_min > 0`.
        let delta = 2.0 * shift_axis + 2.0 * ang_axis * (z_max + r_max + shift_axis);
        if !(delta < 0.5 * x_min) {
            return Ok(None);
        }
        let axis_turn = 2.0 * ang_axis * (1.0 + ang_axis);
        let base_turn = delta / (x_min * (1.0 - budget_a) - delta);
        let bearing_turn = delta / (x_min - delta);
        let a_bound = t_mer_max / t_min
            + t_y_max / t_min
            + y_max / x_min
            + axis_turn
            + base_turn
            + bearing_turn
            + a_round;
        if a_bound > budget_a {
            return Ok(None);
        }
        max_d = max_d.max(d_bound);
        max_a = max_a.max(a_bound);
    }
    // Use the same cone as the generator, on the net the kernel actually
    // differentiates. Charge the larger of the two bounds, never their sum.
    let Some(net) = face_nurb(k, body, id)? else { return Ok(None) };
    let check = cone_net::ConeNet { origin, axis, radius, slope, sign, wall, material: mat_sign };
    let Some(bound) = check.bound(&net, [dom.min().x, dom.max().x, dom.min().y, dom.max().y])
    else { return Ok(None) };
    if bound.distance > budget_d || bound.charge() > budget_a {
        return Ok(None);
    }
    max_a = max_a.max(bound.charge());
    max_d = max_d.max(bound.distance);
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
                    eval: c.eval,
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
                let normal = n_perp * (1.0 / n_perp.length());
                let kappa = c.sign / radius;
                // Cone::evaluate_rows keeps the rational derivatives even
                // when replacing the point by its analytic evaluation.
                let Some((pd, pa)) = nurb_bound_against_cylinder(
                    k, source, parent, mid, normal, axis, kappa, 0., DIST, ANGLE,
                )? else { return Ok(None) };
                Ok(Some(ParentRef {
                    surface: RefSurface::Cylinder { mid, normal, axis, kappa },
                    dist_bound: pd,
                    ang_bound: pa,
                }))
            } else {
                let Some(net) = face_nurb(k, source, parent)? else { return Ok(None) };
                let check = cone_net::ConeNet {
                    origin: c.origin, axis: c.axis, radius, slope, sign: c.sign,
                    wall: 0., material: mat_sign,
                };
                let dom = face.uv_domain;
                let Some(bound) = check.bound(&net, [dom.min().x, dom.max().x, dom.min().y, dom.max().y])
                else { return Ok(None) };
                if bound.distance > DIST || bound.charge() > ANGLE {
                    return Ok(None);
                }
                Ok(Some(ParentRef {
                    surface: RefSurface::Cone {
                        origin: c.origin,
                        axis: c.axis,
                        radius,
                        slope,
                        sign: c.sign,
                    },
                    dist_bound: bound.distance,
                    ang_bound: bound.charge(),
                }))
            }
        }
        SurfaceKind::SurfOfRevolution(rev) => {
            if let Some(c) = carrier {
                match c.kind {
                    SurfaceType::Plane => {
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
                                eval: 0.0,
                            },
                            dist_bound: pd,
                            ang_bound: pa,
                        }));
                    }
                    SurfaceType::Cone { radius, slope } => {
                        // The reference cone stands on the revolution's own axis, not on the
                        // axis `Carrier::read` recognised from the rational net: that one is
                        // off by rounding that grows with the distance from the world origin
                        // (6.5e-11 rad at 1e6 mm, 4.5e-10 at 1e7), and the angle bound would
                        // charge it twice, once on the parent and once on each shell face
                        // (`axis_turn`, `base_turn`, `bearing_turn`), refusing a chamfered
                        // cylinder from 1e5 mm. The recognised cone's origin is projected onto
                        // that axis; its radius and slope are kept. Nothing is assumed of the
                        // move: `rev_bound_against_cone` measures every control point against
                        // the cone it is given.
                        let r_axis = rev.position().z_axis();
                        let axis = if r_axis.dot(c.axis) < 0.0 { -r_axis } else { r_axis };
                        let r_origin = rev.position().origin();
                        let origin = r_origin + axis * (c.origin - r_origin).dot(axis);
                        let Some((pd, pa)) = rev_bound_against_cone(
                            k, source, parent, rev, origin, axis, radius, slope, c.sign, 0.0,
                            DIST, ANGLE,
                        )?
                        else {
                            return Ok(None);
                        };
                        return Ok(Some(ParentRef {
                            surface: RefSurface::Cone {
                                origin,
                                axis,
                                radius,
                                slope,
                                sign: c.sign,
                            },
                            dist_bound: pd,
                            ang_bound: pa,
                        }));
                    }
                    _ => return Ok(None),
                }
            }
            // A revolved cone parent whose generator is multi-span or higher-degree misses
            // `Carrier::read`; fit the cone from its axis and generator endpoints and verify
            // the whole parent generator with `rev_bound_against_cone` (v3).
            let Some(gen_curve) = rev.gen_curve() else {
                return Ok(None);
            };
            let dom = face.uv_domain;
            let (g0, g1) = if rev.swap_uv() {
                (dom.min().x, dom.max().x)
            } else {
                (dom.min().y, dom.max().y)
            };
            if !(g1 > g0) {
                return Ok(None);
            }
            let p0 = gen_curve.evaluate_point(k, g0)?;
            let p1 = gen_curve.evaluate_point(k, g1)?;
            let pos = rev.position();
            let origin = pos.origin();
            let axis = pos.z_axis();
            let rz = |p: Point3| {
                let d = p - origin;
                let z = d.dot(axis);
                let r = (d - axis * z).length();
                (r, z)
            };
            let (r0, z0) = rz(p0);
            let (r1, z1) = rz(p1);
            let dz = z1 - z0;
            if dz.abs() <= DIST {
                return Ok(None);
            }
            let slope = (r1 - r0) / dz;
            let radius = r0 - slope * z0;
            let Some((p_mid, n_mid)) = face_point_normal(k, source, parent, dom.mid(), mat_sign)?
            else {
                return Ok(None);
            };
            let d_mid = p_mid - origin;
            let rad_mid = d_mid - axis * d_mid.dot(axis);
            if rad_mid.length() <= DIST {
                return Ok(None);
            }
            let sign = n_mid.dot(rad_mid).signum();
            if sign == 0.0 {
                return Ok(None);
            }
            let Some((pd, pa)) = rev_bound_against_cone(
                k, source, parent, rev, origin, axis, radius, slope, sign, 0.0, DIST, ANGLE,
            )?
            else {
                return Ok(None);
            };
            Ok(Some(ParentRef {
                surface: RefSurface::Cone {
                    origin,
                    axis,
                    radius,
                    slope,
                    sign,
                },
                dist_bound: pd,
                ang_bound: pa,
            }))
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
                RefSurface::Plane { origin: at, normal, eval: 0.0 }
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
                            eval: 0.0,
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
                surface: RefSurface::Plane { origin: at, normal, eval: 0.0 },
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
        RefSurface::Plane { origin, normal, eval } => {
            let budget_a = ANGLE - parent_ref.ang_bound;
            if budget_a <= 0.0 {
                return Ok(false);
            }
            if let SurfaceKind::Plane(pl) = cand_surface.kind() {
                // A planar candidate through `mid_sample.0` with unit normal `mid_sample.1`,
                // within `reach` of `mid_sample.0` at every point: `plane_face_within` bounds
                // its distance over the whole face against `budget_d` (the parent's own
                // `dist_bound` already taken off) and its tilt against `budget_a`.
                let Some(reach) = face_reach(k, shell, id, mid_sample.0)? else {
                    return Ok(false);
                };
                return Ok(plane_face_within(
                    origin,
                    normal,
                    eval,
                    mid_sample.0,
                    mid_sample.1,
                    plane_eval_round(pl.position().origin(), mid_sample.0),
                    wall,
                    reach,
                    budget_d,
                    budget_a,
                ));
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
    // An unverified face that lies on an offset of its parent at its middle (`point_within`):
    // it is where it should be, and only the bound over the whole face was not met.
    let mut unproved = false;
    for id in p1::faces(shell, None)? {
        let surface = Carrier::read(k, shell, id)?;
        // Fast path: analytic carrier comparison may accept a face, never refuse one (N-523).
        let mut outside = false;
        if let Some(surface) = surface {
            // A plane is compared over its whole face (law V): how far the face reaches from
            // the carrier's origin. Without a box no plane is accepted here.
            let reach = match surface.kind {
                SurfaceType::Plane => {
                    face_reach(k, shell, id, surface.origin)?.unwrap_or(f64::INFINITY)
                }
                _ => 0.0,
            };
            for &(parent, s) in &parents {
                if s.is_some_and(|s| s.matches(surface, 0., reach)) {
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
                .any(|&(parent, s)| {
                    !open.contains(&parent) && s.is_some_and(|s| s.matches(surface, t, reach))
                })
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
        if !rim {
            unverified = true;
            if let Some((p_mid, n_mid)) = mid_sample {
                for (idx, &(parent, _)) in parents.iter().enumerate() {
                    if let Some(Some(pref)) = parent_refs[idx] {
                        let at_t = !open.contains(&parent) && pref.surface.point_within(p_mid, n_mid, t);
                        if at_t || pref.surface.point_within(p_mid, n_mid, 0.) {
                            unproved = true;
                        }
                    }
                }
            }
        }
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
    // A face that lies on its offset at its middle but could not be verified over the whole
    // face is reported in its own words before the openings are read: it is in neither
    // `outer` nor `inner`, so it makes no rim, and an opening it borders would read as not
    // reached (review CQ's third read: nine of its ten far-out rows). The opening's sentence
    // stays for an opening that is not reached: the faces that would close it are not on any
    // offset (`a_picked_small_cap_never_seals_the_cavity`).
    if unproved {
        return Ok(Some(format!(
            "the exact kernel could not verify a normal offset of {} on every shell face (one \
             is on its offset at its middle and not proven over the whole face)",
            super::mm(t)
        )));
    }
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

    /// Item C (N-608): verify over real bodies across every bounded surface kind that:
    /// - for `BSpline`, `SurfOfExtrusion`, and `SurfOfRevolution`, `surface.evaluate_point(uv)`
    ///   agrees with `nurb.eval(uv)` to `<= 1e-9 mm` at the 7x7 thirds/sevenths grid and every
    ///   edge trim projects within `<= 1e-9` of `uv_domain`;
    /// - for `Cone`, every edge trim projects within `<= 1e-9` of `uv_domain` and `uv_domain`
    ///   lies inside the NURB's whole knot box (which the Cone proof bounds in full).
    #[test]
    fn law_v_nurb_map_and_trims_match_uv_domain_across_real_kinds() {
        use makepad_csg_brep::nurbs::knots::Side;

        run_guarded(|k| {
            let fracs = [
                1.0 / 7.0,
                2.0 / 7.0,
                1.0 / 3.0,
                4.0 / 7.0,
                2.0 / 3.0,
                5.0 / 7.0,
                6.0 / 7.0,
            ];
            let check_face = |k: &Kernel, body: &Body, id: FaceId, label: &str| -> Result<&'static str, BrepError> {
                let face = body.face(id)?;
                let surf = face.surface.as_ref().expect("surface");
                let kind = match surf.kind() {
                    SurfaceKind::BSpline(_) => "BSpline",
                    SurfaceKind::SurfOfExtrusion(_) => "SurfOfExtrusion",
                    SurfaceKind::SurfOfRevolution(_) => "SurfOfRevolution",
                    SurfaceKind::Cone(_) => "Cone",
                    _ => return Ok("Other"),
                };
                let nurb = face_nurb(k, body, id)?.expect("nurb");
                let dom = face.uv_domain;
                let (u0, u1) = (dom.min().x, dom.max().x);
                let (v0, v1) = (dom.min().y, dom.max().y);
                let du = (u1 - u0).max(1e-15);
                let dv = (v1 - v0).max(1e-15);

                if kind != "Cone" {
                    let mut max_diff = 0.0_f64;
                    for &fu in &fracs {
                        let u = u0 + (u1 - u0) * fu;
                        for &fv in &fracs {
                            let v = v0 + (v1 - v0) * fv;
                            let ps = surf.evaluate_point(k, Point2::new(u, v))?;
                            let pn = nurb.eval(u, v, Side::Right, Side::Right)?;
                            max_diff = max_diff.max((ps - pn).length());
                        }
                    }
                    assert!(
                        max_diff <= 1e-9,
                        "{label} ({kind} {id:?}): |surface(uv) - nurb(uv)| = {max_diff:e} > 1e-9 mm"
                    );
                } else {
                    // Cone is bounded over its NURB's whole knot box; verify uv_domain lies inside it.
                    let (p, q) = nurb.degrees();
                    let (n_idx, m_idx, _, _) = nurb.array_sizes();
                    let (u_lo, u_hi) = (nurb.u_knots()[p], nurb.u_knots()[n_idx + 1]);
                    let (v_lo, v_hi) = (nurb.v_knots()[q], nurb.v_knots()[m_idx + 1]);
                    let tu = 1e-9 * (u_hi - u_lo).max(1.0);
                    let tv = 1e-9 * (v_hi - v_lo).max(1.0);
                    assert!(
                        u0 >= u_lo - tu && u1 <= u_hi + tu && v0 >= v_lo - tv && v1 <= v_hi + tv,
                        "{label} (Cone {id:?}): uv_domain leaves NURB whole knot box"
                    );
                }

                // 9 stations along every edge of the face: projection UV must stay inside uv_domain.
                let mut max_rel_excess = 0.0_f64;
                for e in face::p4::edges(body, id, None, false, None)? {
                    let Some(curve) = edge::curve(body, e)? else {
                        continue;
                    };
                    let range = edge_parameter_range(body, e)?;
                    let (a, b) = (range.min(), range.max());
                    for s in 0..=8 {
                        let p = curve.evaluate_point(k, a + (b - a) * (s as f64 / 8.0))?;
                        let proj = surface_closest_point(k, surf, p)?;
                        let mut best: Option<f64> = None;
                        for uv in proj.uvs {
                            if let Ok(q) = surf.evaluate_point(k, uv) {
                                if (q - p).length() <= 1e-4 {
                                    let ex_u = (u0 - uv.x).max(uv.x - u1).max(0.0);
                                    let ex_v = (v0 - uv.y).max(uv.y - v1).max(0.0);
                                    let rel = (ex_u / du).max(ex_v / dv);
                                    best = Some(best.map_or(rel, |cur| cur.min(rel)));
                                }
                            }
                        }
                        if let Some(rel) = best {
                            max_rel_excess = max_rel_excess.max(rel);
                        }
                    }
                }
                assert!(
                    max_rel_excess <= 1e-9,
                    "{label} ({kind} {id:?}): edge trim UV excess = {max_rel_excess:e} > 1e-9 of box"
                );
                Ok(kind)
            };

            let mut seen = HashSet::new();
            // 1. Shallow arcs covering SurfOfExtrusion, BSpline, and Cone.
            for (label, w, h, d, sag, t) in [
                ("shallow_mid", 40.0, 20.0, 10.0, 0.001, 2.0),
                ("shallow_nonrat", 20.0, 10.0, 10.0, 1e-5, 1.0),
                ("shallow_bspline", 5.0, 5.0, 5.0, -1e-5, 0.5),
            ] {
                let mut src = shallow_arc_stock(k, w, h, d, sag)?;
                let open = open_z_top(k, &mut src, d)?;
                let sh = ops::shell(k, &src, t, &open)?;
                for f in p1::faces(&src, None)? {
                    if !matches!(src.face(f)?.surface.as_ref().unwrap().kind(), SurfaceKind::Plane(_)) {
                        seen.insert(check_face(k, &src, f, label)?);
                    }
                }
                for f in p1::faces(&sh, None)? {
                    if !matches!(sh.face(f)?.surface.as_ref().unwrap().kind(), SurfaceKind::Plane(_)) {
                        seen.insert(check_face(k, &sh, f, label)?);
                    }
                }
            }
            // 2. Chamfered cylinder bevel covering SurfOfRevolution (candidate & parent).
            let mut cyl = makepad_csg_brep::primitive::api_primitives::create_cylinder(
                k,
                Point3::new(0., 0., 0.),
                12.0,
                20.0,
            )?;
            let top_edge = p1::edges(&cyl, None)?
                .into_iter()
                .find(|&e| {
                    crate::query::sampled(k, &cyl, e, 4)
                        .ok()
                        .flatten()
                        .is_some_and(|pts| pts.iter().all(|p| (p[2] - 20.0).abs() < 1e-4))
                })
                .expect("top circular edge");
            ops::chamfer(k, &mut cyl, &[top_edge], 1.5)?;
            let mut open_z0 = Vec::new();
            for f in p1::faces(&cyl, None)? {
                if face_internal_point(k, &mut cyl, f)?.z.abs() < 1e-4 {
                    open_z0.push(f);
                }
            }
            let sh_cyl = ops::shell(k, &cyl, 2.0, &open_z0)?;
            for (tag, body) in [("cyl_parent", &cyl), ("cyl_cand", &sh_cyl)] {
                for f in p1::faces(body, None)? {
                    if matches!(
                        body.face(f)?.surface.as_ref().unwrap().kind(),
                        SurfaceKind::SurfOfRevolution(_)
                    ) {
                        seen.insert(check_face(k, body, f, tag)?);
                    }
                }
            }
            for req in ["BSpline", "SurfOfExtrusion", "SurfOfRevolution", "Cone"] {
                assert!(seen.contains(req), "expected to verify kind {req}, saw {seen:?}");
            }
            Ok(())
        });
    }

    /// Exact 1D homogeneous Bezier degree elevation by one step.
    fn elevate_bez_1d(pts: &[(Vec3, f64)]) -> Vec<(Vec3, f64)> {
        let p = pts.len(); // new degree
        (0..=p)
            .map(|i| {
                let a = i as f64 / p as f64;
                let (p_prev, w_prev) = if i > 0 { pts[i - 1] } else { (Vec3::ZERO, 0.0) };
                let (p_curr, w_curr) = if i < pts.len() { pts[i] } else { (Vec3::ZERO, 0.0) };
                (p_prev * a + p_curr * (1.0 - a), w_prev * a + w_curr * (1.0 - a))
            })
            .collect()
    }

    /// Build a 3-span `BSplineCurve` from a 1-span Bezier curve `(euclid_pts, weights, rat)` on
    /// `[k0, k1]`, split exactly at fractions `[a, b]`, optionally degree-elevated by `elev`, and
    /// displaced on span 1 (`[a, b]`) along unit `normal` so the exact peak at `(a+b)/2` is `height`.
    #[allow(clippy::too_many_arguments)]
    fn make_3span_bumped_curve(
        k0: f64,
        k1: f64,
        orig_pts: &[Vec3],
        orig_ws: &[f64],
        rat: bool,
        a: f64,
        b: f64,
        elev: usize,
        normal: Vec3,
        height: f64,
    ) -> Result<makepad_csg_brep::nurbs::b_spline_curve::BSplineCurve, BrepError> {
        use makepad_csg_brep::nurbs::b_spline_curve::BSplineCurve;

        let to_hom = |pts: &[Vec3], ws: &[f64]| -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
            (
                pts.iter().zip(ws).map(|(p, &w)| p.x * w).collect(),
                pts.iter().zip(ws).map(|(p, &w)| p.y * w).collect(),
                pts.iter().zip(ws).map(|(p, &w)| p.z * w).collect(),
                ws.to_vec(),
            )
        };
        let (hx, hy, hz, hw) = to_hom(orig_pts, orig_ws);
        let spans_01 = [(0.0, a), (a, b), (b, 1.0)];
        let mut span_hom: Vec<Vec<(Vec3, f64)>> = Vec::with_capacity(3);
        for &(s0, s1) in &spans_01 {
            let cx = bern1_clip(&hx, s0, s1);
            let cy = bern1_clip(&hy, s0, s1);
            let cz = bern1_clip(&hz, s0, s1);
            let cw = bern1_clip(&hw, s0, s1);
            let mut seg: Vec<(Vec3, f64)> = (0..cw.len())
                .map(|i| (Vec3::new(cx[i], cy[i], cz[i]), cw[i]))
                .collect();
            for _ in 0..elev {
                seg = elevate_bez_1d(&seg);
            }
            span_hom.push(seg);
        }
        let p = span_hom[0].len() - 1;
        // Lift interior control point(s) of span 1 so the rational shift at s = 0.5 equals `height`.
        let lifted: Vec<usize> = match p {
            1 => panic!("cannot bump interior of degree-1 span"),
            2 => vec![1],
            3 => vec![1, 2],
            4 => vec![2],
            5 => vec![2, 3],
            _ => vec![p / 2],
        };
        if height != 0.0 {
            let seg = &mut span_hom[1];
            let mut denom = 0.0_f64;
            let mut numer = 0.0_f64;
            let scale = 0.5_f64.powi(p as i32);
            for (i, &(_, wi)) in seg.iter().enumerate() {
                let bi = bernstein::binom(p, i) * scale;
                denom += wi * bi;
                if lifted.contains(&i) {
                    numer += wi * bi;
                }
            }
            let lift = height * denom / numer;
            for &idx in &lifted {
                let wi = seg[idx].1;
                seg[idx].0 = seg[idx].0 + normal * (lift * wi);
            }
        }
        // Join the 3 Bezier spans into one C^0 B-spline with multiplicities [p+1, p, p, p+1].
        let mut cpts: Vec<CPoint> = Vec::with_capacity(3 * p + 1);
        for (si, seg) in span_hom.iter().enumerate() {
            let start = if si == 0 { 0 } else { 1 };
            for &(hp, wi) in &seg[start..] {
                if rat {
                    cpts.push(CPoint::new(hp.x, hp.y, hp.z, wi));
                } else {
                    cpts.push(CPoint::new(hp.x / wi, hp.y / wi, hp.z / wi, NOW));
                }
            }
        }
        let ks = [k0, k0 + (k1 - k0) * a, k0 + (k1 - k0) * b, k1];
        let mult = [p + 1, p, p, p + 1];
        let mut knots = Vec::new();
        for (i, &kv) in ks.iter().enumerate() {
            knots.extend(std::iter::repeat_n(kv, mult[i]));
        }
        let n = cpts.len() - 1;
        let m = knots.len() - 1;
        Ok(BSplineCurve::from_data(3, n, m, p, &cpts, &knots)?)
    }

    /// Item D — cylinder reference (N-608): generated table on two real `matrix60` shallow-arc
    /// Shells (middle `w=40, s=0.001` and shallowest `w=40, s=1e-5`), replacing either the
    /// candidate inner arc or the parent outer arc with a 3-span spline bumped on `[0.10, 0.15]`
    /// (between the old 5x5 stations), at heights `2e-6, 1e-5, 1e-3, 0.08` mm and at both native
    /// degree and +1 elevated degree. All 32 bumped cells are refused; all 8 unbumped controls pass.
    #[test]
    fn law_v_cylinder_class_refuses_hidden_bumps() {
        use makepad_csg_brep::{
            curve::curve::Curve,
            geom::extent2d::Extent2d,
            nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData},
            surface::surf_of_extrusion::SurfOfExtrusion,
        };

        run_guarded(|k| {
            let cases = [
                ("mid_40_1e-3", 40.0, 20.0, 10.0, 0.001, 2.0),
                ("shallowest_40_1e-5", 40.0, 20.0, 10.0, 1e-5, 2.0),
            ];
            let sides = [("candidate", false), ("parent", true)];
            let elevs = [("native_deg", 0_usize), ("elevated_deg", 1_usize)];
            let heights = [0.0_f64, 2e-6, 1e-5, 1e-3, 0.08];

            let mut bumped_tested = 0usize;
            let mut control_tested = 0usize;

            for &(case_name, w, h, d, sag, t) in &cases {
                for &(side_name, on_parent) in &sides {
                    for &(deg_name, elev) in &elevs {
                        for &height in &heights {
                            let mut src = shallow_arc_stock(k, w, h, d, sag)?;
                            let open = open_z_top(k, &mut src, d)?;
                            let mut out = ops::shell(k, &src, t, &open)?;

                            let body = if on_parent { &mut src } else { &mut out };
                            let fid = p1::faces(body, None)?
                                .into_iter()
                                .find(|&f| {
                                    let face = body.face(f).unwrap();
                                    let s = face.surface.as_ref().unwrap();
                                    if matches!(s.kind(), SurfaceKind::Plane(_)) {
                                        return false;
                                    }
                                    let pt = s.evaluate_point(k, face.uv_domain.mid()).unwrap();
                                    if on_parent { pt.y > h - 0.5 } else { pt.y < h - 0.5 }
                                })
                                .expect("target curved shallow-arc face");

                            let dom = body.face(fid)?.uv_domain;
                            let (u0, u1) = (dom.min().x, dom.max().x);
                            let (v0, v1) = (dom.min().y, dom.max().y);
                            let orig_surf = body.face(fid)?.surface.as_ref().unwrap().clone();
                            let orig_nurb = face_nurb(k, body, fid)?.expect("nurb");
                            let (p0, q0) = orig_nurb.degrees();
                            let rat = orig_nurb.is_rational();
                            let uk = orig_nurb.u_knots();
                            let vk = orig_nurb.v_knots();
                            let (n_idx, m_idx, _, _) = orig_nurb.array_sizes();
                            let (u_lo, u_hi) = (uk[p0], uk[n_idx + 1]);
                            let (v_lo, v_hi) = (vk[q0], vk[m_idx + 1]);
                            let su0 = ((u0 - u_lo) / (u_hi - u_lo)).clamp(0.0, 1.0);
                            let su1 = ((u1 - u_lo) / (u_hi - u_lo)).clamp(0.0, 1.0);
                            let sv0 = ((v0 - v_lo) / (v_hi - v_lo)).clamp(0.0, 1.0);
                            let sv1 = ((v1 - v_lo) / (v_hi - v_lo)).clamp(0.0, 1.0);

                            // Peak UV sits inside span [0.10, 0.15] (between 0 and 0.25).
                            let (a, b) = (0.10, 0.15);
                            let peak_uv = Point2::new(
                                u0 + (u1 - u0) * (0.5 * (a + b)),
                                v0 + (v1 - v0) * 0.5,
                            );
                            let mat_sign = if crate::tess::material_use(body, fid)?.1 {
                                1.0
                            } else {
                                -1.0
                            };
                            let (orig_peak_pt, orig_peak_n) =
                                face_point_normal(k, body, fid, peak_uv, mat_sign)?
                                    .expect("peak point normal");
                            let owner = orig_surf.owner().or_else(|| {
                                p1::faces(body, None)
                                    .ok()?
                                    .into_iter()
                                    .find_map(|f| body.face(f).ok()?.surface.as_ref()?.owner())
                            });
                            let tol = body.face(fid)?.tolerance;

                            let mut repl = if on_parent {
                                // Rebuild SurfOfExtrusion with 3-span bumped generator curve.
                                let SurfaceKind::SurfOfExtrusion(ext) = orig_surf.kind() else {
                                    panic!("expected SurfOfExtrusion parent");
                                };
                                let ev = ext.extrusion_vector();
                                let mut pts_u = Vec::with_capacity(p0 + 1);
                                let mut ws_u = Vec::with_capacity(p0 + 1);
                                for i in 0..=p0 {
                                    let cp = orig_nurb.cpt(i, 0)?;
                                    let wi = if rat && cp.w != NOW { cp.w } else { 1.0 };
                                    pts_u.push(cp.to_euclid());
                                    ws_u.push(wi);
                                }
                                // Clip original 1D U curve to [su0, su1], then build 3-span curve on [u0, u1].
                                let hx = bern1_clip(&pts_u.iter().zip(&ws_u).map(|(p, &w)| p.x * w).collect::<Vec<_>>(), su0, su1);
                                let hy = bern1_clip(&pts_u.iter().zip(&ws_u).map(|(p, &w)| p.y * w).collect::<Vec<_>>(), su0, su1);
                                let hz = bern1_clip(&pts_u.iter().zip(&ws_u).map(|(p, &w)| p.z * w).collect::<Vec<_>>(), su0, su1);
                                let hw = bern1_clip(&ws_u, su0, su1);
                                let clip_pts: Vec<Vec3> = (0..hw.len())
                                    .map(|i| Vec3::new(hx[i] / hw[i], hy[i] / hw[i], hz[i] / hw[i]))
                                    .collect();
                                let gen = make_3span_bumped_curve(
                                    u0,
                                    u1,
                                    &clip_pts,
                                    &hw,
                                    rat,
                                    a,
                                    b,
                                    elev,
                                    orig_peak_n,
                                    height,
                                )?;
                                let anal_dom = Extent2d::from_bounds(u0, v0, u1, v1);
                                let mut new_ext = SurfOfExtrusion::new(
                                    k,
                                    Curve::from(gen),
                                    ext.origin(),
                                    ev,
                                    anal_dom,
                                    false,
                                )?;
                                new_ext.make_nurb(k)?;
                                Surface::from(new_ext)
                            } else {
                                // Rebuild candidate as 3-span U BSplineSurface clipped to [su0..su1] x [sv0..sv1].
                                let count = (p0 + 1) * (q0 + 1);
                                let mut wc = Vec::with_capacity(count);
                                let mut xc = Vec::with_capacity(count);
                                let mut yc = Vec::with_capacity(count);
                                let mut zc = Vec::with_capacity(count);
                                for i in 0..=p0 {
                                    for j in 0..=q0 {
                                        let cp = orig_nurb.cpt(i, j)?;
                                        let wi = if rat && cp.w != NOW { cp.w } else { 1.0 };
                                        let pt = cp.to_euclid();
                                        wc.push(wi);
                                        xc.push(pt.x * wi);
                                        yc.push(pt.y * wi);
                                        zc.push(pt.z * wi);
                                    }
                                }
                                let wb = Bern2::new(p0, q0, wc).clip(su0, su1, sv0, sv1);
                                let xb = Bern2::new(p0, q0, xc).clip(su0, su1, sv0, sv1);
                                let yb = Bern2::new(p0, q0, yc).clip(su0, su1, sv0, sv1);
                                let zb = Bern2::new(p0, q0, zc).clip(su0, su1, sv0, sv1);
                                // For each V column j, build the 3-span bumped U curve.
                                let mut col_curves = Vec::with_capacity(q0 + 1);
                                for j in 0..=q0 {
                                    let pts_u: Vec<Vec3> = (0..=p0)
                                        .map(|i| {
                                            let w = wb.get(i, j);
                                            Vec3::new(xb.get(i, j) / w, yb.get(i, j) / w, zb.get(i, j) / w)
                                        })
                                        .collect();
                                    let ws_u: Vec<f64> = (0..=p0).map(|i| wb.get(i, j)).collect();
                                    col_curves.push(make_3span_bumped_curve(
                                        u0,
                                        u1,
                                        &pts_u,
                                        &ws_u,
                                        rat,
                                        a,
                                        b,
                                        elev,
                                        orig_peak_n,
                                        height,
                                    )?);
                                }
                                let new_p = p0 + elev;
                                let nu = 3 * new_p + 1;
                                let mut cpts = Vec::with_capacity(nu * (q0 + 1));
                                let mut ws = Vec::with_capacity(nu * (q0 + 1));
                                for i in 0..nu {
                                    for j in 0..=q0 {
                                        let cp = col_curves[j].gw_nurb().unwrap().cpts()[i];
                                        let wi = if rat && cp.w != NOW { cp.w } else { 1.0 };
                                        cpts.push(cp.to_euclid());
                                        ws.push(wi);
                                    }
                                }
                                let uk_new = [u0, u0 + (u1 - u0) * a, u0 + (u1 - u0) * b, u1];
                                let mult_u = [new_p + 1, new_p, new_p, new_p + 1];
                                let surf = BSplineSurface::create_canonical(&CanonicalSurfaceData {
                                    u_degree: new_p,
                                    v_degree: q0,
                                    control_points: &cpts,
                                    weights: if rat { Some(&ws) } else { None },
                                    u_knots: &uk_new,
                                    v_knots: &[v0, v1],
                                    u_multiplicities: &mult_u,
                                    v_multiplicities: &[q0 + 1, q0 + 1],
                                    form: Default::default(),
                                    knot_type: Default::default(),
                                    uv_domain: None,
                                })?;
                                Surface::from(surf)
                            };
                            if let Some(o) = owner {
                                let _ = repl.set_owner(Some(o));
                            }
                            repl.set_owner_zone_tol_3d(Some(tol));
                            body.face_mut(fid)?.surface = Some(repl);

                            let cls = face_classify_uv(k, body, fid, peak_uv)?;
                            assert_eq!(
                                cls,
                                PointClassType::Face,
                                "{case_name} {side_name} {deg_name} h={height:e}: peak must be on Face"
                            );
                            let new_peak = body
                                .face(fid)?
                                .surface
                                .as_ref()
                                .unwrap()
                                .evaluate_point(k, peak_uv)?;
                            let measured_h = (new_peak - orig_peak_pt).dot(orig_peak_n);
                            assert!(
                                (measured_h - height).abs() <= 1e-8,
                                "{case_name} {side_name} {deg_name}: expected bump {height:e}, measured {measured_h:e}"
                            );

                            let verdict = verify(k, &mut src, &open, &mut out, t)?;
                            if height == 0.0 {
                                assert!(
                                    verdict.is_none(),
                                    "cylinder control {case_name} {side_name} {deg_name} must pass, got {verdict:?}"
                                );
                                control_tested += 1;
                            } else {
                                assert!(
                                    verdict.is_some(),
                                    "cylinder bump {case_name} {side_name} {deg_name} h={height:e} (measured={measured_h:e}) must be refused"
                                );
                                bumped_tested += 1;
                            }
                        }
                    }
                }
            }
            assert_eq!(control_tested, 8);
            assert_eq!(bumped_tested, 32);
            Ok(())
        });
    }

    /// Build the chamfered cylinder (`r = 12, h = 20, c = 1.5`, open at `z = 0`, shelled `t = 2.0`)
    /// whose surviving inside bevel cone is kept by K, returning `(stock, open, shell, parent_bevel, cand_bevel)`.
    fn chamfered_cylinder_bevel_bodies(
        k: &mut Kernel,
    ) -> Result<(Body, Vec<FaceId>, Body, FaceId, FaceId), BrepError> {
        bevel_at(k, 0.)
    }

    fn bevel_at(
        k: &mut Kernel,
        y: f64,
    ) -> Result<(Body, Vec<FaceId>, Body, FaceId, FaceId), BrepError> {
        let src = makepad_csg_brep::primitive::api_primitives::create_cylinder(
            k,
            Point3::new(0., y, 0.),
            12.0,
            20.0,
        )?;
        bevel_on(k, src)
    }

    fn bevel_on(
        k: &mut Kernel,
        mut src: Body,
    ) -> Result<(Body, Vec<FaceId>, Body, FaceId, FaceId), BrepError> {
        let top_edge = p1::edges(&src, None)?
            .into_iter()
            .find(|&e| {
                crate::query::sampled(k, &src, e, 4)
                    .ok()
                    .flatten()
                    .is_some_and(|pts| pts.iter().all(|p| (p[2] - 20.0).abs() < 1e-4))
            })
            .expect("top circular edge");
        ops::chamfer(k, &mut src, &[top_edge], 1.5)?;
        let mut open = Vec::new();
        for f in p1::faces(&src, None)? {
            if face_internal_point(k, &mut src, f)?.z.abs() < 1e-4 {
                open.push(f);
            }
        }
        let mut out = ops::shell(k, &src, 2.0, &open)?;
        let parent_bevel = p1::faces(&src, None)?
            .into_iter()
            .find(|&f| {
                matches!(
                    src.face(f).unwrap().surface.as_ref().unwrap().kind(),
                    SurfaceKind::SurfOfRevolution(_)
                )
            })
            .expect("parent bevel cone");
        let cand_bevel = p1::faces(&out, None)?
            .into_iter()
            .find(|&f| {
                let s = out.face(f).unwrap().surface.as_ref().unwrap();
                matches!(s.kind(), SurfaceKind::SurfOfRevolution(_))
                    && face_internal_point(k, &mut out, f)
                        .map(|p| p.z < 18.2)
                        .unwrap_or(false)
            })
            .expect("surviving inside bevel cone");
        Ok((src, open, out, parent_bevel, cand_bevel))
    }

    // Review CQ's four real sketches. Compare the interval bound with
    // one spacing over the hand leg, independently of the net's hull.
    // None of the four can be proved within the base angle alone.
    #[test]
    fn law_v_cone_charges_one_spacing_over_the_surviving_leg() {
        run_guarded(|k| {
            let leg = 1.5 - 2. * (2. - 2f64.sqrt());
            for y in [262_144f64, 262_160., 500_000., 3_500_000.] {
                let sketch = Sketch::new(vec![Shape::Circle { center: [0., y], r: 12. }]);
                let body = ops::extrude(k, &sketch, &xy_frame(), [0., 0., 1.], 20.)?;
                let (src, _, out, parent, id) = bevel_on(k, body)?;
                let reference = build_parent_ref(k, &src, parent, Carrier::read(k, &src, parent)?)?
                    .expect("stock cone");
                let RefSurface::Cone { origin, axis, radius, slope, sign } = reference.surface
                else { panic!("expected a cone") };
                let material = if crate::tess::material_use(&out, id)?.1 { 1. } else { -1. };
                let check = cone_net::ConeNet { origin, axis, radius, slope, sign, wall: 2., material };
                let d = out.face(id)?.uv_domain;
                let net = face_nurb(k, &out, id)?.expect("stored inner bevel");
                let b = check.bound(&net, [d.min().x, d.max().x, d.min().y, d.max().y]).unwrap();
                let spacing = (y.next_up() - y) / leg;
                assert!((b.spacing_angle / spacing - 1.).abs() < 1e-6, "Y={y}");
                assert!(b.angle > ANGLE && b.angle + reference.ang_bound <= ANGLE + spacing, "Y={y} angle {}", b.angle);
                assert!(b.distance + reference.dist_bound <= DIST, "Y={y} wall");
            }
            Ok(())
        });
    }

    // Isolate the distance cutoff from earlier refusals (building the
    // Chamfer or offset, or the midpoint). Move a finished stock bevel
    // and ask with two distance budgets and the same angular budget.
    #[test]
    fn law_v_cone_net_spacing_does_not_relax_distance() {
        run_guarded(|k| {
            for (x, y) in [(4e7, 0.), (0., 4e7), (3e7, 3e7)] {
                let (mut body, _, _, id, _) = bevel_at(k, 0.)?;
                // Keep cancellation at the midpoint below ANGLE. On X
                // put the seam on Y, on the diagonal stay below 2^25.
                let (u, v) = if y == 0. {
                    ([0., 1., 0.], [-1., 0., 0.])
                } else {
                    ([1., 0., 0.], [0., 1., 0.])
                };
                ops::place_frame(k, &mut body, [x, y, 0.], u, v)?;
                let SurfaceKind::SurfOfRevolution(rev) = body.face(id)?.surface.as_ref().unwrap().kind()
                else { unreachable!() };
                let check = |distance| rev_bound_against_cone(
                    k, &body, id, rev, Point3::new(x, y, 18.5), Vec3::new(0., 0., 1.),
                    12., -1., 1., 0., distance, ANGLE,
                );
                assert!(check(DIST)?.is_none(), "({x},{y})");
                let (d, _) = check(2. * DIST)?.expect("same tilt, enough distance");
                assert!(d > DIST && d <= 2. * DIST, "({x},{y}) {d}");
            }
            Ok(())
        });
    }

    // Keep the generator, its axis, both end circles and the middle
    // unchanged. Change only the cubic net's first derivative at the
    // seam. For a 45 degree line of leg h the turn is 3 dz / (2 h)
    // to first order. Both copies of the seam must agree.
    #[test]
    fn law_v_cone_holds_the_net_on_both_sides_of_the_spacing_limit() {
        run_guarded(|k| {
            let leg = 1.5 - 2. * (2. - 2f64.sqrt());
            let mut wrong = Vec::new();
            for y in [0f64, 262_160.] {
                for ratio in [0.98, 1.02] {
                    let (mut src, open, mut out, parent, candidate) = bevel_at(k, y)?;
                    assert_eq!(verify(k, &mut src, &open, &mut out, 2.)?, None);
                    let reference = build_parent_ref(k, &src, parent, Carrier::read(k, &src, parent)?)?
                        .expect("parent bevel");
                    let place = y.max(18.);
                    let limit = ANGLE - reference.ang_bound + (place.next_up() - place) / leg;
                    let s = out.face_mut(candidate)?.surface.as_mut().unwrap();
                    let SurfaceKind::SurfOfRevolution(rev) = s.kind_mut() else { unreachable!() };
                    let net = rev.base_mut().get_or_create_gw_nurb()?;
                    assert_eq!((net.n(), net.m(), net.degrees()), (8, 3, (2, 3)));
                    for i in [0, 8] {
                        net.cpt_mut(i, 1)?.z += ratio * limit * (2. * leg / 3.);
                    }
                    // Independently read the seam's meridian tangent.
                    // Its component along the reference normal is a lower
                    // bound on the sine of the net's turn at this corner.
                    let RefSurface::Cone { origin, axis, slope, .. } = reference.surface
                    else { unreachable!() };
                    let start = net.cpt(0, 0)?.to_euclid();
                    let tangent = net.cpt(0, 1)?.to_euclid() - start;
                    let delta = start - origin;
                    let radial = delta - axis * delta.dot(axis);
                    let n = (radial * (1. / radial.length()) - axis * slope) * (1. / slope.hypot(1.));
                    let sine = tangent.dot(n).abs() / tangent.length();
                    assert!((sine / limit - ratio).abs() < 0.01, "Y={y} sine={sine}, limit={limit}");
                    let verdict = verify(k, &mut src, &open, &mut out, 2.)?;
                    if verdict.is_some() != (ratio > 1.) {
                        wrong.push((y, ratio, limit, verdict));
                    }
                }
            }
            assert!(wrong.is_empty(), "net tilt (Y, factor, rad, refusal): {wrong:?}");
            Ok(())
        });
    }

    // Analytic cones also use rational derivatives. Exercise the bounded
    // parent route directly, with the same carrier before and after the
    // edit. The quick carrier comparison is a separate check.
    #[test]
    fn law_v_cone_checks_the_parent_net_including_a_cylinder() {
        run_guarded(|k| {
            for top in [12., 10.] {
                let mut b = makepad_csg_brep::primitive::api_primitives::create_cone(
                    k, Point3::ZERO, 12., top, 20.,
                )?;
                let id = p1::faces(&b, None)?.into_iter().find(|&id| {
                    matches!(b.face(id).unwrap().surface.as_ref().unwrap().kind(), SurfaceKind::Cone(_))
                }).unwrap();
                let c = Carrier::read(k, &b, id)?;
                assert!(build_parent_ref(k, &b, id, c)?.is_some(), "control {top}");
                let surface = b.face_mut(id)?.surface.as_mut().unwrap();
                let SurfaceKind::Cone(cone) = surface.kind_mut() else { unreachable!() };
                let net = cone.base_mut().get_or_create_gw_nurb()?;
                let p = net.cpt_mut(1, 0)?;
                p.x *= 1. + 1e-8;
                assert!(build_parent_ref(k, &b, id, c)?.is_none(), "edited {top}");
            }
            Ok(())
        });
    }

    /// Item D — cone reference (N-608): surviving inside bevel of the `shelldrop1` chamfered
    /// cylinder (`r = 12, h = 20, c = 1.5, t = 2.0`), replacing either the candidate or parent
    /// `SurfOfRevolution`'s 1D generator curve with a 3-span spline bumped on `[0.10, 0.15]`
    /// (leaving endpoints and midpoint untouched) at heights `2e-6, 1e-5, 1e-3, 0.08` mm.
    /// All 8 bumped cells are refused; both unbumped controls pass.
    #[test]
    fn law_v_cone_class_refuses_hidden_bumps() {
        use makepad_csg_brep::{
            curve::curve::Curve,
            surface::surf_of_revolution::SurfOfRevolution,
        };

        run_guarded(|k| {
            let sides = [("candidate", false), ("parent", true)];
            let heights = [0.0_f64, 2e-6, 1e-5, 1e-3, 0.08];
            let (a, b) = (0.10, 0.15);

            let mut bumped_tested = 0usize;
            let mut control_tested = 0usize;

            for &(side_name, on_parent) in &sides {
                for &height in &heights {
                    let (mut src, open, mut out, parent_bevel, cand_bevel) =
                        chamfered_cylinder_bevel_bodies(k)?;
                    let (body, fid) = if on_parent {
                        (&mut src, parent_bevel)
                    } else {
                        (&mut out, cand_bevel)
                    };
                    let dom = body.face(fid)?.uv_domain;
                    let orig_surf = body.face(fid)?.surface.as_ref().unwrap().clone();
                    let SurfaceKind::SurfOfRevolution(rev) = orig_surf.kind() else {
                        panic!("expected SurfOfRevolution");
                    };
                    let pos = rev.position();
                    let swap_uv = rev.swap_uv();
                    let (g0, g1) = if swap_uv {
                        (dom.min().x, dom.max().x)
                    } else {
                        (dom.min().y, dom.max().y)
                    };
                    let gen_curve = rev.gen_curve().expect("generator curve");
                    let CurveKind::BSpline(gen_bs) = gen_curve.kind() else {
                        panic!("expected BSpline generator");
                    };
                    let gen_nurb = gen_bs.gw_nurb().expect("generator nurb");
                    let rat = gen_nurb.is_rational();
                    let p0 = gen_nurb.degree() as usize;
                    let orig_pts: Vec<Vec3> =
                        gen_nurb.cpts().iter().map(|c| c.to_euclid()).collect();
                    let orig_ws: Vec<f64> = gen_nurb
                        .cpts()
                        .iter()
                        .map(|c| if rat && c.w != NOW { c.w } else { 1.0 })
                        .collect();

                    // Elevate a degree-1 generator to degree 2 so span 1 ([a, b]) has an interior
                    // control point to lift while leaving endpoints and midpoint on the cone.
                    let peak_g = g0 + (g1 - g0) * (0.5 * (a + b));
                    let peak_uv = if swap_uv {
                        Point2::new(peak_g, dom.mid().y)
                    } else {
                        Point2::new(dom.mid().x, peak_g)
                    };
                    let mat_sign = if crate::tess::material_use(body, fid)?.1 {
                        1.0
                    } else {
                        -1.0
                    };
                    // Outward meridian normal of the generator in its meridian plane.
                    let p_start = orig_pts[0];
                    let p_end = *orig_pts.last().unwrap();
                    let axis = pos.z_axis();
                    let rel0 = p_start - pos.origin();
                    let u_rad = (rel0 - axis * rel0.dot(axis)).unitize()?;
                    let tang_g = (p_end - p_start).unitize()?;
                    // Meridian normal perpendicular to generator tangent in (u_rad, axis) plane.
                    let n_mer = (u_rad - tang_g * u_rad.dot(tang_g)).unitize()?;
                    let (orig_peak_pt, orig_peak_n) =
                        face_point_normal(k, body, fid, peak_uv, mat_sign)?
                            .expect("peak point normal");
                    let bump_dir_gen = if n_mer.dot(u_rad) >= 0.0 { n_mer } else { -n_mer };

                    let new_gen = make_3span_bumped_curve(
                        g0,
                        g1,
                        &orig_pts,
                        &orig_ws,
                        rat,
                        a,
                        b,
                        if p0 < 2 { 2 - p0 } else { 0 },
                        bump_dir_gen,
                        height,
                    )?;

                    let mut new_rev = SurfOfRevolution::new(
                        k,
                        Curve::from(new_gen),
                        pos.origin(),
                        pos.x_axis(),
                        pos.y_axis(),
                        rev.step_uv_domain(),
                        swap_uv,
                    )?;
                    new_rev.make_nurb(k)?;
                    let owner = orig_surf.owner();
                    let tol = body.face(fid)?.tolerance;
                    let mut repl = Surface::from(new_rev);
                    if let Some(o) = owner {
                        let _ = repl.set_owner(Some(o));
                    }
                    repl.set_owner_zone_tol_3d(Some(tol));
                    body.face_mut(fid)?.surface = Some(repl);

                    let cls = face_classify_uv(k, body, fid, peak_uv)?;
                    assert_eq!(
                        cls,
                        PointClassType::Face,
                        "cone {side_name} h={height:e}: peak must lie on Face"
                    );
                    let new_peak = body
                        .face(fid)?
                        .surface
                        .as_ref()
                        .unwrap()
                        .evaluate_point(k, peak_uv)?;
                    let measured_h = (new_peak - orig_peak_pt).dot(orig_peak_n).abs();
                    assert!(
                        (measured_h - height).abs() <= 1e-8,
                        "cone {side_name}: expected bump {height:e}, measured {measured_h:e}"
                    );

                    let verdict = verify(k, &mut src, &open, &mut out, 2.0)?;
                    if height == 0.0 {
                        assert!(
                            verdict.is_none(),
                            "cone control {side_name} must pass, got {verdict:?}"
                        );
                        control_tested += 1;
                    } else {
                        assert!(
                            verdict.is_some(),
                            "cone bump {side_name} h={height:e} (measured={measured_h:e}) must be refused"
                        );
                        bumped_tested += 1;
                    }
                }
            }
            assert_eq!(control_tested, 2);
            assert_eq!(bumped_tested, 8);
            Ok(())
        });
    }

    /// Item A (N-608): a revolved face whose generator UV range extends past its generator
    /// curve's knot bounds has an unbounded extrapolated region and must be refused (v2).
    #[test]
    fn law_v_cone_refuses_face_range_past_generator_knots() {
        use makepad_csg_brep::geom::extent2d::Extent2d;

        run_guarded(|k| {
            let (mut src, open, mut out, _, cand_bevel) = chamfered_cylinder_bevel_bodies(k)?;
            // Control: unchanged surviving inside bevel passes verify().
            assert!(verify(k, &mut src, &open, &mut out, 2.0)?.is_none());

            // Extend the revolved face's generator UV domain past the generator curve's knot range.
            let dom = out.face(cand_bevel)?.uv_domain;
            let expanded = Extent2d::from_bounds(
                dom.min().x,
                dom.min().y - 0.05,
                dom.max().x,
                dom.max().y + 0.05,
            );
            out.face_mut(cand_bevel)?.uv_domain = expanded;

            let verdict = verify(k, &mut src, &open, &mut out, 2.0)?;
            assert!(
                verdict.is_some(),
                "revolved face with uv_domain past generator knots must be refused (Item A, v2)"
            );
            Ok(())
        });
    }

    /// Put `surface` on `body`'s face `f`, keeping the old surface's owner and the face's
    /// zone tolerance.
    fn install_surface(body: &mut Body, f: FaceId, surface: Surface) -> Result<(), BrepError> {
        let owner = body.face(f)?.surface.as_ref().unwrap().owner();
        let tol = body.face(f)?.tolerance;
        let mut s = surface;
        if let Some(o) = owner {
            let _ = s.set_owner(Some(o));
        }
        s.set_owner_zone_tol_3d(Some(tol));
        body.face_mut(f)?.surface = Some(s);
        Ok(())
    }

    /// The face of `body` whose interior point is at height `z` (within 1e-5).
    fn face_at_z(k: &Kernel, body: &mut Body, z: f64) -> Result<FaceId, BrepError> {
        let mut found = Vec::new();
        for fid in p1::faces(body, None)? {
            if (face_internal_point(k, body, fid)?.z - z).abs() < 1e-5 {
                found.push(fid);
            }
        }
        assert_eq!(found.len(), 1, "one face at z = {z}");
        Ok(found[0])
    }

    /// Replace the planar face `f` by a biquadratic spline over its own UV box: every control
    /// point raised by `rise` in z and the middle one by `4 * centre` more (the surface's
    /// middle then moves by `rise + centre`, its corners by `rise`).
    fn biquadratic_floor(
        k: &Kernel,
        body: &mut Body,
        f: FaceId,
        rise: f64,
        centre: f64,
    ) -> Result<(), BrepError> {
        use makepad_csg_brep::nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData};
        let dom = body.face(f)?.uv_domain;
        let (lo, hi) = (dom.min(), dom.max());
        let (o, du, dv) = body
            .face(f)?
            .surface
            .as_ref()
            .unwrap()
            .evaluate_1st_derivatives(k, lo, false, false)?;
        let mut cp = Vec::new();
        for i in 0..3 {
            for j in 0..3 {
                let mut p = o
                    + du * ((hi.x - lo.x) * i as f64 / 2.)
                    + dv * ((hi.y - lo.y) * j as f64 / 2.);
                p.z += rise;
                if i == 1 && j == 1 {
                    p.z += 4. * centre;
                }
                cp.push(p);
            }
        }
        let spline = BSplineSurface::create_canonical(&CanonicalSurfaceData {
            u_degree: 2,
            v_degree: 2,
            control_points: &cp,
            weights: None,
            u_knots: &[lo.x, hi.x],
            v_knots: &[lo.y, hi.y],
            u_multiplicities: &[3, 3],
            v_multiplicities: &[3, 3],
            form: Default::default(),
            knot_type: Default::default(),
            uv_domain: None,
        })?;
        install_surface(body, f, Surface::from(spline))
    }

    /// Review CQ's second read, finding 1 (`review_cq2_wedge.rs`): a `len x len x 10` box
    /// centred at `at`, open at its top, wall 2; the cavity floor is a plane at
    /// `z = -3 + dc + tilt * y / (len / 2 - 2)` cut by a Boolean; with `bow != 0` the stock's
    /// underside and the result's underside are both the same biquadratic spline lowered by
    /// `bow` in the middle (a parent the carrier cannot read). Returns `verify`'s answer and
    /// the largest gap between the underside and the floor measured at nine stations of the
    /// underside whose feet lie inside both faces.
    fn plane_wedge(
        k: &mut Kernel,
        len: f64,
        dc: f64,
        tilt: f64,
        bow: f64,
        at: [f64; 3],
    ) -> Result<(Option<String>, f64), BrepError> {
        let mut src = ops::make_box(k, [len, len, 10.])?;
        ops::place(k, &mut src, at, [0.; 3])?;
        let open = vec![face_at_z(k, &mut src, at[2] + 5.)?];
        let w = len / 2. - 2.;
        let sk = Sketch::new(vec![Shape::Path {
            start: [-w, -3. + dc - tilt],
            segs: vec![
                Seg::Line([w, -3. + dc + tilt]),
                Seg::Line([w, 8.]),
                Seg::Line([-w, 8.]),
            ],
        }]);
        let frame = Frame {
            origin: [-w, 0., 0.],
            u: [0., 1., 0.],
            v: [0., 0., 1.],
        };
        let mut cut = ops::extrude(k, &sk, &frame, [1., 0., 0.], 2. * w)?;
        ops::place(k, &mut cut, at, [0.; 3])?;
        let base = ops::copy_body(k, &src, 1)?;
        let mut out = ops::boolean(k, ops::BoolMode::Difference, base, cut)?;
        let under = face_at_z(k, &mut src, at[2] - 5.)?;
        if bow != 0. {
            biquadratic_floor(k, &mut src, under, 0., -bow)?;
            let under_out = face_at_z(k, &mut out, at[2] - 5.)?;
            biquadratic_floor(k, &mut out, under_out, 0., -bow)?;
        }
        let floor = face_at_z(k, &mut out, at[2] - 3.)?;
        let mut gap = 0.0_f64;
        let d = src.face(under)?.uv_domain;
        for fu in [0.05, 0.5, 0.95] {
            for fv in [0.05, 0.5, 0.95] {
                let uv = Point2::new(
                    d.min().x + fu * (d.max().x - d.min().x),
                    d.min().y + fv * (d.max().y - d.min().y),
                );
                let pt = src.face(under)?.surface.as_ref().unwrap().evaluate_point(k, uv)?;
                let proj =
                    surface_closest_point(k, out.face(floor)?.surface.as_ref().unwrap(), pt)?;
                if face_classify_uv(k, &mut src, under, uv)? == PointClassType::Face
                    && face_classify_uv(k, &mut out, floor, proj.uvs[0])? == PointClassType::Face
                {
                    gap = gap.max(proj.closest.distance);
                }
            }
        }
        let verdict = verify(k, &mut src, &open, &mut out, 2.)?;
        Ok((verdict, gap))
    }

    /// Law V, a plane against a plane over the whole face (review CQ's second read,
    /// finding 1, N-629). The reviewer's case (a 40000 mm box, the floor tilted by 0.70e-6
    /// over 19998 mm under a spline underside the carrier cannot read: 2.000001258 mm at the
    /// far edge) is refused; so are the tilt the other way, the same far from the origin on
    /// all three axes (N-602), and the strictly planar box (both faces planes, the fast
    /// path, which `main` accepts at 2.00000125 mm). Each untilted control, whose floor
    /// stands at 2.00000062 mm everywhere, still passes.
    #[test]
    fn law_v_plane_against_plane_holds_over_the_whole_face() {
        run_guarded(|k| {
            let far = [100000., 100000., 100000.];
            let cases: [(&str, f64, f64, f64, [f64; 3], bool); 7] = [
                ("review_cq2_tilted_floor_spline_underside", 0.62e-6, 0.70e-6, 0.04e-6, [0.; 3], false),
                ("control_untilted_floor_spline_underside", 0.62e-6, 0., 0.04e-6, [0.; 3], true),
                ("tilted_the_other_way", 0.62e-6, -0.70e-6, 0.04e-6, [0.; 3], false),
                ("tilted_far_from_the_origin", 0.62e-6, 0.70e-6, 0.04e-6, far, false),
                ("control_untilted_far_from_the_origin", 0.62e-6, 0., 0.04e-6, far, true),
                ("strictly_planar_tilted_floor", 0.62e-6, 0.70e-6, 0., [0.; 3], false),
                ("control_strictly_planar_untilted", 0.62e-6, 0., 0., [0.; 3], true),
            ];
            let mut wrong = Vec::new();
            for (name, dc, tilt, bow, at, right) in cases {
                let (verdict, gap) = plane_wedge(k, 40000., dc, tilt, bow, at)?;
                // Each case is what its name says: a control within 2 + DIST, a case beyond.
                assert_eq!(gap <= 2. + DIST, right, "{name}: gap {gap} against 2 + DIST");
                if verdict.is_none() != right {
                    wrong.push(format!("{name} (gap {gap}): {verdict:?}"));
                }
            }
            assert!(wrong.is_empty(), "plane against plane, wrong answers (a control refused or a case passed): {wrong:?}");
            Ok(())
        });
    }

    /// A spline read as planar (`Carrier::read` within `DIST * 0.01`) is not the plane through
    /// its middle point: a 4000 mm box, wall 2, open at its top, whose cavity floor is a
    /// biquadratic spline standing 1.0045e-6 mm off the wall at its edges and 4.9e-9 mm
    /// lower in its middle (its control net 1.96e-8 mm thick, so it reads as a plane) is
    /// refused; the fast path took it on its middle point alone. Its control, the same
    /// spline 0.990e-6 mm off at its edges, passes by the bounded route.
    #[test]
    fn law_v_spline_read_as_planar_is_held_over_its_patches() {
        run_guarded(|k| {
            for (name, rise, right) in [
                ("spline_floor_off_at_its_edges", 1.0045e-6, false),
                ("control_spline_floor_within", 0.990e-6, true),
            ] {
                let mut src = ops::make_box(k, [4000., 4000., 10.])?;
                let open = vec![face_at_z(k, &mut src, 5.)?];
                let mut out = ops::shell(k, &src, 2., &open)?;
                let floor = face_at_z(k, &mut out, -3.)?;
                biquadratic_floor(k, &mut out, floor, rise, -4.9e-9)?;
                let car = Carrier::read(k, &out, floor)?;
                assert!(
                    matches!(car, Some(Carrier { kind: SurfaceType::Plane, flat: false, .. })),
                    "{name}: the floor must read as a plane that is not one by kind, got {car:?}"
                );
                let verdict = verify(k, &mut src, &open, &mut out, 2.)?;
                assert_eq!(
                    verdict.is_none(),
                    right,
                    "{name} (2 + {rise:e} mm at its edges, 2 + {:e} in its middle): {verdict:?}",
                    rise - 4.9e-9
                );
            }
            Ok(())
        });
    }

    /// Review CQ's second read, finding 2 (`review_cq2_closed.rs`): a cylinder of radius
    /// `r`, height 20, its top edge chamfered 1.5, hollowed with no opening by a Boolean
    /// with a cylinder of radius `r - 2`, height 16, from `z = 2`, its top edge chamfered
    /// `1.5 - 2 (2 - sqrt 2)` (the stock's bevel moved in by the wall of 2), the whole cutter
    /// moved by `shift`, the cutter's bevel then written as three spans. Returns `verify`'s
    /// answer and, at 33 turns across the cutter's bevel at its middle height, the largest
    /// angle between the face's normal and the stock bevel's reference cone's normal
    /// line.
    fn shifted_closed_bevel(
        k: &mut Kernel,
        r: f64,
        shift: [f64; 3],
    ) -> Result<(Option<String>, f64), BrepError> {
        let mut src = makepad_csg_brep::primitive::api_primitives::create_cylinder(
            k,
            Point3::new(0., 0., 0.),
            r,
            20.,
        )?;
        let top = |k: &Kernel, b: &Body, z: f64| {
            p1::edges(b, None)
                .unwrap()
                .into_iter()
                .find(|&e| {
                    crate::query::sampled(k, b, e, 4)
                        .ok()
                        .flatten()
                        .is_some_and(|pts| pts.iter().all(|p| (p[2] - z).abs() < 1e-4))
                })
                .expect("top circular edge")
        };
        let e = top(k, &src, 20.);
        ops::chamfer(k, &mut src, &[e], 1.5)?;
        let mut cut = makepad_csg_brep::primitive::api_primitives::create_cylinder(
            k,
            Point3::new(0., 0., 0.),
            r - 2.,
            16.,
        )?;
        let e = top(k, &cut, 16.);
        ops::chamfer(k, &mut cut, &[e], 1.5 - 2. * (2. - 2f64.sqrt()))?;
        ops::place(k, &mut cut, [shift[0], shift[1], 2. + shift[2]], [0.; 3])?;
        let copy = ops::copy_body(k, &src, 1)?;
        let mut out = ops::boolean(k, ops::BoolMode::Difference, copy, cut)?;
        let is_rev = |b: &Body, f: FaceId| {
            matches!(
                b.face(f).unwrap().surface.as_ref().unwrap().kind(),
                SurfaceKind::SurfOfRevolution(_)
            )
        };
        let parent = p1::faces(&src, None)?
            .into_iter()
            .find(|&f| is_rev(&src, f))
            .expect("stock bevel");
        let mut cand = None;
        for f in p1::faces(&out, None)? {
            if is_rev(&out, f) && face_internal_point(k, &mut out, f)?.z < 18.2 {
                cand = Some(f);
            }
        }
        let cand = cand.expect("cutter's bevel");
        // As the reviewer did: the same straight bevel written as three degree-4 spans
        // (breaks at 0.317 and 0.347), which the carrier cannot read, so the face takes the
        // bounded route (`rev_bound_against_cone`) about its own, moved, axis.
        let even = |a: f64, b: f64| -> [f64; 5] { std::array::from_fn(|j| a + (b - a) * j as f64 / 4.) };
        walked_bevel(k, &mut out, cand, 0.317, 0.347, [even(0., 0.317), even(0.317, 0.347), even(0.347, 1.)])?;
        assert!(Carrier::read(k, &out, cand)?.is_none(), "the three-span bevel must miss the carrier");
        let pref = build_parent_ref(k, &src, parent, Carrier::read(k, &src, parent)?)?
            .expect("the stock bevel's reference cone");
        let RefSurface::Cone { origin, axis, slope, sign, .. } = pref.surface else {
            panic!("expected a cone reference, got {pref:?}");
        };
        let mat = if crate::tess::material_use(&out, cand)?.1 { 1. } else { -1. };
        let d = out.face(cand)?.uv_domain;
        let mut angle = 0.0_f64;
        for j in 0..=32 {
            let u = d.min().x + (d.max().x - d.min().x) * j as f64 / 32.;
            let (pt, n) = face_point_normal(k, &out, cand, Point2::new(u, d.mid().y), mat)?
                .expect("bevel point");
            let rel = pt - origin;
            let radial = (rel - axis * rel.dot(axis)).unitize()?;
            let cone_n = (radial - axis * slope) * (sign / slope.hypot(1.));
            angle = angle.max(n.cross(cone_n).length());
        }
        let verdict = verify(k, &mut src, &[], &mut out, 2.)?;
        Ok((verdict, angle))
    }

    /// Law V, two axes in the cone's angle bound (review CQ's second read, finding 2,
    /// N-629). The reviewer's cutter moved 2.5e-7 mm in X (1.797e-8 rad measured where the
    /// bound certified 3.9e-13) and 1e-8 mm in X are refused, as are 2.5e-7 mm in Y and a
    /// cutter of radius 2 (its bevel's least radius 1.67 mm) moved 1e-8 mm; the unmoved
    /// cutters pass.
    #[test]
    fn law_v_cone_axis_shift_is_in_the_angle_bound() {
        run_guarded(|k| {
            let cases: [(&str, f64, [f64; 3], bool); 6] = [
                ("review_cq2_shift_x_2_5e-7", 12., [2.5e-7, 0., 0.], false),
                ("shift_x_1e-8", 12., [1e-8, 0., 0.], false),
                ("shift_y_2_5e-7", 12., [0., 2.5e-7, 0.], false),
                ("control_unshifted", 12., [0.; 3], true),
                ("least_radius_shift_x_1e-8", 4., [1e-8, 0., 0.], false),
                ("control_least_radius_unshifted", 4., [0.; 3], true),
            ];
            let mut wrong = Vec::new();
            for (name, r, shift, right) in cases {
                let (verdict, angle) = shifted_closed_bevel(k, r, shift)?;
                // Each case is what its name says: a control's normal within ANGLE of the
                // cone's everywhere measured, a moved cutter's beyond it somewhere.
                assert_eq!(angle <= ANGLE, right, "{name}: measured angle {angle:e} against ANGLE");
                if verdict.is_none() != right {
                    wrong.push(format!("{name} (angle {angle:e}): {verdict:?}"));
                }
            }
            assert!(wrong.is_empty(), "cone axis shift, wrong answers (a control refused or a case passed): {wrong:?}");
            Ok(())
        });
    }

    /// The words of a face not proven over the whole face (review CQ's third read): a
    /// 40 x 40 x 10 box open at its top, wall 2, the result's top ring replaced by a
    /// biquadratic spline on the parent's plane at its middle and 1.5e-6 mm above it at its
    /// corners. It is refused in its own words, not as an opening the offset does not reach
    /// (the ring makes no rim, and the opening it borders read as not reached). The same
    /// spline lying in the plane passes.
    #[test]
    fn a_face_not_proven_over_the_whole_face_is_not_an_unreached_opening() {
        run_guarded(|k| {
            for (name, rise) in [("raised_corners", 1.5e-6), ("control_in_the_plane", 0.)] {
                let mut src = ops::make_box(k, [40., 40., 10.])?;
                let open = vec![face_at_z(k, &mut src, 5.)?];
                let mut cut = ops::make_box(k, [36., 36., 10.])?;
                ops::place(k, &mut cut, [0., 0., 2.], [0.; 3])?;
                let base = ops::copy_body(k, &src, 1)?;
                let mut out = ops::boolean(k, ops::BoolMode::Difference, base, cut)?;
                let ring = face_at_z(k, &mut out, 5.)?;
                biquadratic_floor(k, &mut out, ring, rise, -rise)?;
                let verdict = verify(k, &mut src, &open, &mut out, 2.)?;
                if rise == 0. {
                    assert!(verdict.is_none(), "{name}: {verdict:?}");
                } else {
                    let words = verdict.unwrap_or_else(|| panic!("{name}: passed"));
                    assert!(
                        words.contains("on its offset at its middle and not proven over the whole face"),
                        "{name}: {words}"
                    );
                }
            }
            Ok(())
        });
    }

    /// The cone bound's guard (review CQ's third read): an angle budget above `ANGLE` is
    /// refused, not only one at or above 1/2, and a NaN; `ANGLE` itself is the control, on the
    /// `shelldrop1` chamfered cylinder's surviving inside bevel.
    #[test]
    fn the_cone_bound_refuses_an_angle_budget_above_angle() {
        run_guarded(|k| {
            let (src, _open, out, parent, cand) = chamfered_cylinder_bevel_bodies(k)?;
            let pref = build_parent_ref(k, &src, parent, Carrier::read(k, &src, parent)?)?
                .expect("the stock bevel's reference cone");
            let RefSurface::Cone { origin, axis, radius, slope, sign } = pref.surface else {
                panic!("expected a cone reference, got {pref:?}");
            };
            let SurfaceKind::SurfOfRevolution(rev) = out.face(cand)?.surface.as_ref().unwrap().kind() else {
                panic!("the inside bevel is a revolution");
            };
            let bound = |budget_a: f64| {
                rev_bound_against_cone(k, &out, cand, rev, origin, axis, radius, slope, sign, 2., DIST, budget_a)
            };
            assert!(bound(ANGLE)?.is_some(), "the control, a budget of ANGLE, is refused");
            for budget_a in [ANGLE * (1. + 1e-9), 2. * ANGLE, 1e-6, 0.25, f64::NAN] {
                assert!(bound(budget_a)?.is_none(), "an angle budget of {budget_a:e} must be refused");
            }
            Ok(())
        });
    }

    /// Law V, `base_turn` in the cone's angle bound (review CQ's third read, its isolate
    /// case): the cutter in the radius-12 stock moved 3.3e-10 mm in X. Its bevel's normal is
    /// measured within 2.4e-11 of the stock cone's at 33 turns, but the bound has no measure:
    /// it holds a generator turned about an axis 3.3e-10 mm off the cone's, and the turn of
    /// the generator's own normal (`base_turn`, about `delta / x_min` with
    /// `delta = 2 * 3.3e-10`) takes the sum past `ANGLE`. Without `base_turn` the bound
    /// passed this face at 6.8e-11. The unmoved cutter passes.
    #[test]
    fn law_v_cone_base_turn_is_in_the_angle_bound() {
        run_guarded(|k| {
            let (verdict, angle) = shifted_closed_bevel(k, 12., [3.3e-10, 0., 0.])?;
            assert!(angle <= ANGLE, "the moved bevel's measured angle {angle:e}");
            assert!(
                verdict.is_some(),
                "X shift 3.3e-10: the bound with base_turn must refuse (measured {angle:e}), verify passed"
            );
            let (control, _) = shifted_closed_bevel(k, 12., [0.; 3])?;
            assert!(control.is_none(), "the unmoved cutter is refused: {control:?}");
            Ok(())
        });
    }

    /// Replace the bevel generator of `body`'s revolved face `f` by a degree-4 spline of
    /// three spans with breaks at fractions `lo`, `hi` of the face's generator range, each
    /// span's five control points at the fractions `spans[i]` of the way from the old
    /// generator's start to its end (a straight bevel walked as the fractions say). Returns
    /// the normals at the face's middle turn at the middle of the middle span and at the
    /// face's middle (on one generator line of a cone, so equal on a right face).
    fn walked_bevel(
        k: &mut Kernel,
        body: &mut Body,
        f: FaceId,
        lo: f64,
        hi: f64,
        spans: [[f64; 5]; 3],
    ) -> Result<(Vec3, Vec3), BrepError> {
        use makepad_csg_brep::{
            curve::curve::Curve, nurbs::b_spline_curve::BSplineCurve,
            surface::surf_of_revolution::SurfOfRevolution,
        };
        let dom = body.face(f)?.uv_domain;
        let orig = body.face(f)?.surface.as_ref().unwrap().clone();
        let SurfaceKind::SurfOfRevolution(rev) = orig.kind() else {
            panic!("expected SurfOfRevolution");
        };
        let pos = rev.position();
        let swap = rev.swap_uv();
        let (g0, g1) = if swap {
            (dom.min().x, dom.max().x)
        } else {
            (dom.min().y, dom.max().y)
        };
        let gen = rev.gen_curve().expect("generator");
        let (a0, a1) = (gen.evaluate_point(k, g0)?, gen.evaluate_point(k, g1)?);
        let mut cp = Vec::new();
        for (i, span) in spans.iter().enumerate() {
            if i > 0 {
                assert_eq!(span[0], spans[i - 1][4], "spans must join");
            }
            for (j, &s) in span.iter().enumerate() {
                if i > 0 && j == 0 {
                    continue;
                }
                let v = a0 + (a1 - a0) * s;
                cp.push(CPoint::new(v.x, v.y, v.z, NOW));
            }
        }
        let mut knots = Vec::new();
        for (u, m) in [(0., 5), (lo, 4), (hi, 4), (1., 5)] {
            knots.extend(std::iter::repeat_n(g0 + (g1 - g0) * u, m));
        }
        let curve = BSplineCurve::from_data(3, cp.len() - 1, knots.len() - 1, 4, &cp, &knots)?;
        let mut new = SurfOfRevolution::new(
            k,
            Curve::from(curve),
            pos.origin(),
            pos.x_axis(),
            pos.y_axis(),
            rev.step_uv_domain(),
            swap,
        )?;
        new.make_nurb(k)?;
        install_surface(body, f, Surface::from(new))?;
        let at = |g: f64| {
            let g = g0 + (g1 - g0) * g;
            if swap {
                Point2::new(g, dom.mid().y)
            } else {
                Point2::new(dom.mid().x, g)
            }
        };
        let mat = if crate::tess::material_use(body, f)?.1 { 1. } else { -1. };
        let (_, n_span) = face_point_normal(k, body, f, at(0.5 * (lo + hi)), mat)?.expect("normal");
        let (_, n_mid) = face_point_normal(k, body, f, at(0.5), mat)?.expect("normal");
        Ok((n_span, n_mid))
    }

    /// Law V, the normal's side on every span (review CQ's second read, finding 3, N-629).
    /// The reviewer's generator (degree 4, breaks at 0.317 and 0.347, spans walking the bevel
    /// through fractions 0, 0.42, 0.30, 1: the middle span runs back and its normal is
    /// turned by pi) is refused on the candidate and on the parent, as are a generator that
    /// runs back inside its middle span (0.317, 0.40, 0.36, 0.30, 0.347) and one that stops
    /// at the first break and goes on (its derivative zero there; a right surface whose
    /// normal the parametrisation does not give at the stop: refused, as on `main`). The
    /// straight generator with the same breaks passes on both sides.
    #[test]
    fn law_v_cone_generator_runs_one_way_on_every_span() {
        run_guarded(|k| {
            let (lo, hi) = (0.317, 0.347);
            let even = |a: f64, b: f64| -> [f64; 5] {
                std::array::from_fn(|j| a + (b - a) * j as f64 / 4.)
            };
            let straight = [even(0., lo), even(lo, hi), even(hi, 1.)];
            let back = [even(0., 0.42), even(0.42, 0.30), even(0.30, 1.)];
            let back_inside = [even(0., lo), [lo, 0.40, 0.36, 0.30, hi], even(hi, 1.)];
            let stop = [[0., 0.1, 0.2, lo, lo], [lo, lo, 0.33, 0.34, hi], even(hi, 1.)];
            // (name, spans, the case is a right surface, verify must pass)
            let kinds: [(&str, [[f64; 5]; 3], bool, bool); 4] = [
                ("control_straight", straight, true, true),
                ("review_cq2_runs_back_across_a_break", back, false, false),
                ("runs_back_inside_a_span", back_inside, false, false),
                ("stops_and_goes_on", stop, true, false),
            ];
            let mut wrong = Vec::new();
            for (side, on_parent) in [("candidate", false), ("parent", true)] {
                for (name, spans, right_surface, pass) in kinds {
                    let (mut src, open, mut out, parent, cand) =
                        chamfered_cylinder_bevel_bodies(k)?;
                    let (n_span, n_mid) = if on_parent {
                        walked_bevel(k, &mut src, parent, lo, hi, spans)?
                    } else {
                        walked_bevel(k, &mut out, cand, lo, hi, spans)?
                    };
                    // A right surface keeps one normal along a generator line of the cone; a
                    // walk that runs back turns it by pi.
                    let along = n_span.dot(n_mid);
                    assert_eq!(along > 0., right_surface, "{side} {name}: normals' dot {along}");
                    let verdict = verify(k, &mut src, &open, &mut out, 2.)?;
                    if verdict.is_none() != pass {
                        wrong.push(format!("{side} {name} (normals' dot {along}): {verdict:?}"));
                    }
                }
            }
            assert!(wrong.is_empty(), "generator's sense, wrong answers (a control refused or a case passed): {wrong:?}");
            Ok(())
        });
    }
}
