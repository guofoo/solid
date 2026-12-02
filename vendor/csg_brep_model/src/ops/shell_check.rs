//! Certify the supporting surfaces of a Shell before publishing it. Trimmed
//! faces on the same analytic support obey the offset equation everywhere.
use super::{Body, BrepError, FaceId, Kernel, Point3, Vec3};
use makepad_csg_brep::{
    curve::curve::CurveKind,
    intersect::point_class::PointClassType,
    query::api_queries::{face_classify_uv, face_internal_point, surface_closest_point},
    surface::{
        cone::Cone,
        sphere::Sphere,
        surface::{Surface, SurfaceKind},
        torus::Torus,
    },
    topology::{brep::p1, edge},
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
        let Some(s) = Carrier::read(k, source, id)? else {
            return Ok(why());
        };
        if open.contains(&id) && !matches!(s.kind, SurfaceType::Plane) {
            return Ok(Some("the selected shell opening is not a flat face".into()));
        }
        parents.push((id, s));
    }
    let mut outer = HashSet::new();
    let mut inner = HashSet::new();
    let mut swept = Vec::new();
    let mut rims = Vec::new();
    let mut unverified = false;
    for id in p1::faces(shell, None)? {
        let Some(surface) = Carrier::read(k, shell, id)? else {
            unverified = true;
            continue;
        };
        let mut outside = false;
        for &(parent, s) in &parents {
            if s.matches(surface, 0.) {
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
            .any(|(id, s)| !open.contains(id) && s.matches(surface, t))
            || surface.rolls_about(k, source, t)?
        {
            inner.insert(id);
        } else {
            let p = face_internal_point(k, shell, id)?;
            let mut rim = false;
            for &(parent, plane) in &parents {
                if open.contains(&parent) && swept_rim(k, source, parent, plane, surface, p, t)? {
                    swept.push((parent, plane, id));
                    rim = true;
                }
            }
            unverified |= !rim;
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
    if open.iter().any(|f| !opened.contains(f)) {
        return Ok(Some(
            "the inward offset does not reach the selected shell opening".into(),
        ));
    }
    Ok(if inner.is_empty() || unverified {
        why()
    } else {
        None
    })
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
