//! Certify the supporting surfaces of a Shell before publishing it. Trimmed
//! faces on the same analytic support obey the offset equation everywhere.
use super::{Body, BrepError, FaceId, Kernel, Point3, Vec3};
use makepad_csg_brep::{
    curve::curve::CurveKind,
    intersect::point_class::PointClassType,
    math::Point2,
    query::api_queries::{
        edge_parameter_range, face_classify_uv, face_internal_point, surface_closest_point,
    },
    surface::{
        cone::Cone,
        sphere::Sphere,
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

/// Sample points and outward material normals on `shell`'s face `id`: a 5x5 grid
/// over its UV domain (keeping points on the trimmed face), its guaranteed
/// interior point, and 5 stations (0, 1/4, 1/2, 3/4, 1) along every bounding edge.
fn face_samples(
    k: &Kernel,
    shell: &mut Body,
    id: FaceId,
) -> Result<Vec<(Point3, Vec3)>, BrepError> {
    let mat_sign = if crate::tess::material_use(shell, id)?.1 {
        1.
    } else {
        -1.
    };
    let domain = shell.face(id)?.uv_domain;
    let mut samples: Vec<(Point3, Vec3)> = Vec::new();
    let mut push_unique = |pt: Point3, n: Vec3| {
        if !samples.iter().any(|&(q, _)| (q - pt).length() <= 1e-9) {
            samples.push((pt, n));
        }
    };
    // 5x5 grid across the face's UV domain (only points lying on the trimmed face).
    let (u0, u1) = (domain.min().x, domain.max().x);
    let (v0, v1) = (domain.min().y, domain.max().y);
    for iu in 0..=4 {
        let u = u0 + (u1 - u0) * (iu as f64 / 4.0);
        for iv in 0..=4 {
            let v = v0 + (v1 - v0) * (iv as f64 / 4.0);
            let uv = Point2::new(u, v);
            let cls = face_classify_uv(k, shell, id, uv)?;
            if matches!(
                cls,
                PointClassType::Face | PointClassType::Edge | PointClassType::Vertex
            ) {
                if let Some((pt, n)) = face_point_normal(k, shell, id, uv, mat_sign)? {
                    push_unique(pt, n);
                }
            }
        }
    }
    // Guaranteed interior point plus 5 stations along every bounding edge.
    let mut boundary_pts = vec![face_internal_point(k, shell, id)?];
    for e in face::p4::edges(shell, id, None, false, None)? {
        let Some(curve) = edge::curve(shell, e)? else {
            continue;
        };
        let range = edge_parameter_range(shell, e)?;
        let (a, b) = (range.min(), range.max());
        for s in 0..=4 {
            let param = a + (b - a) * (s as f64 / 4.0);
            if let Ok(p) = curve.evaluate_point(k, param) {
                boundary_pts.push(p);
            }
        }
    }
    let Some(surface) = shell.face(id)?.surface.as_ref() else {
        return Ok(samples);
    };
    for p in boundary_pts {
        let proj = match surface_closest_point(k, surface, p) {
            Ok(proj) => proj,
            Err(e) if e.is_unported() => return Err(e.into()),
            Err(_) => continue,
        };
        let mut best: Option<(f64, Point3, Vec3)> = None;
        for uv in proj.uvs {
            if let Some((at, n)) = face_point_normal(k, shell, id, uv, mat_sign)? {
                let d = (at - p).length();
                if d <= DIST && best.is_none_or(|(bd, _, _)| d < bd) {
                    best = Some((d, at, n));
                }
            }
        }
        if let Some((_, at, n)) = best {
            push_unique(at, n);
        }
    }
    Ok(samples)
}

/// Measure directly whether every sample `(p, n_s)` on a shell face lies at
/// inward normal distance `wall` (`0` for outer skin, `t` for cavity skin) from
/// `source`'s face `parent` within `DIST` and with matching/reversed normal within `ANGLE`.
fn matches_parent_sampled(
    k: &Kernel,
    source: &Body,
    parent: FaceId,
    samples: &[(Point3, Vec3)],
    wall: f64,
) -> Result<bool, BrepError> {
    if samples.len() < 5 {
        return Ok(false);
    }
    let Some(parent_surface) = source.face(parent)?.surface.as_ref() else {
        return Ok(false);
    };
    let parent_sign = if crate::tess::material_use(source, parent)?.1 {
        1.
    } else {
        -1.
    };
    let inner = wall > 0.;
    for &(p, n_s) in samples {
        let proj = match surface_closest_point(k, parent_surface, p) {
            Ok(proj) => proj,
            Err(e) if e.is_unported() => return Err(e.into()),
            Err(_) => return Ok(false),
        };
        let mut ok = false;
        for uv in proj.uvs {
            let Some((q, n_p)) = face_point_normal(k, source, parent, uv, parent_sign)? else {
                continue;
            };
            if n_p.cross(n_s).length() <= ANGLE
                && (n_p.dot(n_s) < 0.) == inner
                && ((p - q).dot(n_p) + wall).abs() <= DIST
            {
                ok = true;
                break;
            }
        }
        if !ok {
            return Ok(false);
        }
    }
    Ok(true)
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
        // Fallback: measure the face itself against parent surfaces to DIST and ANGLE (N-523).
        let samples = face_samples(k, shell, id)?;
        for &(parent, _) in &parents {
            if matches_parent_sampled(k, source, parent, &samples, 0.)? {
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
        let mut matched_inner = false;
        for &(parent, _) in &parents {
            if !open.contains(&parent)
                && matches_parent_sampled(k, source, parent, &samples, t)?
            {
                matched_inner = true;
                break;
            }
        }
        if matched_inner {
            inner.insert(id);
            continue;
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

            // Good offset cavity of radius 8.0 passes matches_parent_sampled.
            let mut good_cyl = ops::shell(k, &cyl, t, &[])?;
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
            let samples = face_samples(k, &mut good_cyl, good_inner)?;
            assert!(samples.len() >= 20, "expected dense samples, got {}", samples.len());
            assert!(matches_parent_sampled(k, &cyl, cyl_side, &samples, t)?);

            // Wrong wall by 2e-6, 1e-5, 1e-3 mm on cylinder: all refused by sampled check.
            for &delta in &[2e-6, 1e-5, 1e-3] {
                assert!(!matches_parent_sampled(k, &cyl, cyl_side, &samples, t + delta)?);
                assert!(!matches_parent_sampled(k, &cyl, cyl_side, &samples, t - delta)?);
            }

            // Shifted cylinder cavity (by 2e-6 mm in X) and tilted cylinder cavity (by 5e-6 deg): refused.
            let mut shifted_cav = ops::make_cylinder(k, 8.0, 16.0)?;
            ops::place(k, &mut shifted_cav, [2e-6, 0.0, 0.0], [0.0; 3])?;
            let stock = ops::copy_body(k, &cyl, 1)?;
            let mut shifted = ops::boolean(k, ops::BoolMode::Difference, stock, shifted_cav)?;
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
            let sh_samples = face_samples(k, &mut shifted, sh_inner)?;
            assert!(!matches_parent_sampled(k, &cyl, cyl_side, &sh_samples, t)?);

            let mut tilted_cav = ops::make_cylinder(k, 8.0, 16.0)?;
            ops::place(k, &mut tilted_cav, [0.0; 3], [5e-6, 0.0, 0.0])?;
            let stock = ops::copy_body(k, &cyl, 2)?;
            let mut tilted = ops::boolean(k, ops::BoolMode::Difference, stock, tilted_cav)?;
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
            let ti_samples = face_samples(k, &mut tilted, ti_inner)?;
            assert!(!matches_parent_sampled(k, &cyl, cyl_side, &ti_samples, t)?);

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
            let mut good_cone = ops::shell(k, &cone, t, &[])?;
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
            let gc_samples = face_samples(k, &mut good_cone, gc_inner)?;
            assert!(matches_parent_sampled(k, &cone, cone_side, &gc_samples, t)?);
            assert!(!matches_parent_sampled(k, &cone, cone_side, &gc_samples, t + 2e-6)?);
            assert!(!matches_parent_sampled(k, &cone, cone_side, &gc_samples, t - 2e-6)?);

            // Cone cavity with slightly wrong top radius (right at bottom, wrong slope/top).
            let slope = -6.0_f64 / 20.0;
            let shift_r = t * slope.hypot(1.0);
            let r_bot_in = 12.0 + slope * t - shift_r;
            let r_top_in = 6.0 - slope * t - shift_r;
            let bad_cone_cav = ops::make_cone(k, r_bot_in, r_top_in + 1e-4, 20.0 - 2.0 * t)?;
            let stock = ops::copy_body(k, &cone, 3)?;
            let mut bad_cone = ops::boolean(k, ops::BoolMode::Difference, stock, bad_cone_cav)?;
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
            let bc_samples = face_samples(k, &mut bad_cone, bc_inner)?;
            assert!(!matches_parent_sampled(k, &cone, cone_side, &bc_samples, t)?);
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
}
