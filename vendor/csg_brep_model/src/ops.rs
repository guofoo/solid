//! Bodies: primitives, sweeps from sketches, booleans, blends, shells, placement.
//!
//! Frames match the solid graph: primitives are centred on the origin and stand along Y;
//! extrusions leave their sketch plane along its normal; a revolve turns about Y with
//! sketch u the radius and v the height.

mod shell_check;
mod weld;
pub use weld::ChamferWeld;
pub(crate) mod shell_round;
use crate::guard::{BrepError, DiagnosticKind};
use crate::profile::{sketch_curves, Frame};
use makepad_csg_brep::blend::fillet_executive::session::{FilletBody, FilletObject, FilletSession};
use makepad_csg_brep::error::EntityRef;
use makepad_csg_brep::blend::fillet_solver::p1::FilletSurfaceGeneratorType;
use makepad_csg_brep::boolean::api_brep::{boolean_difference, boolean_intersection, boolean_union};
use makepad_csg_brep::curve::curve::Curve;
use makepad_csg_brep::geom::attribute::ObjectKey;
use makepad_csg_brep::geom::axis2_placement::Axis2Placement;
use makepad_csg_brep::geom::object::ObjectRef;
use makepad_csg_brep::kernel::{Kernel, UpstreamFixes};
use makepad_csg_brep::math::{Point3, Vec3};
use makepad_csg_brep::nurbs::b_spline_curve::BSplineCurve;
use makepad_csg_brep::nurbs::crv_fit::p1::ParamMethod;
use makepad_csg_brep::offset::offset_executive::p2::{
    offset_brep_simple, put_planar_face_on_its_plane_simple, shell_brep_simple, OffsetOptions,
    ShellOptions,
};
use makepad_csg_brep::primitive::api_curves;
use makepad_csg_brep::primitive::api_primitives as prim;
use makepad_csg_brep::primitive::primitive_creation::SweepOptions;
use makepad_csg_brep::query::api_queries::{brep_bounding_box, brep_is_manifold_solid};
use makepad_csg_brep::sweep::api_brep::{create_curve_sweep, create_linear_sweep, create_rotational_sweep};
use makepad_csg_brep::sweep::api_surfaces::create_skin_primitive;
use makepad_csg_brep::topology::brep::{mirror, p2, p3, p5};
use makepad_csg_brep::topology::{Brep, EdgeId, FaceId, VertexId};
use makepad_csg_cad::Sketch;
use makepad_csg_graph::HoleKind;

/// An exact solid. Geometry lives in its arenas; a [`Kernel`] carries the tolerances.
pub type Body = Brep;

/// Which boolean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoolMode {
    Union,
    Difference,
    Intersection,
}

/// A kernel with every correction to its reference behaviour switched on: a clear
/// failure beats a body that is not a solid.
pub fn new_kernel() -> Kernel {
    let mut k = Kernel::default();
    k.fixes = UpstreamFixes::all();
    // Remakes a shell's inner edges as analytic curves, on a path that needs surface caches
    // bound to faces the simple shell does not bind: marched edges are within tolerance.
    k.fixes.shell_edges_on_analytics_exact = false;
    k
}

fn p3d(p: [f64; 3]) -> Point3 {
    Point3::new(p[0], p[1], p[2])
}

fn v3d(p: [f64; 3]) -> Vec3 {
    Vec3::new(p[0], p[1], p[2])
}

fn input(m: impl Into<String>) -> BrepError {
    BrepError::Input(m.into())
}

/// A copy that fillets and booleans as the original does (a plain `Clone` loses the
/// owners of its geometry).
pub fn copy_body(k: &mut Kernel, b: &Body, serial: u64) -> Result<Body, BrepError> {
    let named = |entity, domain: u64| {
        let r = p3::topology_ref(0, entity);
        ObjectRef { type_code: r.type_code, key: ObjectKey(domain + r.type_code as u64 * 1_000_000 + (r.key.0 & 0xffff_ffff)) }
    };
    let target_key = |entity| named(entity, serial * 100_000_000);
    let mut state = p2::ArenaNotifyState::new(&Brep::new());
    let mut env = state.env(None);
    env.key_of = &target_key;
    Ok(p3::api_brep_copy(k, &mut env, Some(b), &|entity| named(entity, 0))?)
}

/// Moves a body: rotation in degrees about X, then Y, then Z, then a translation.
pub fn place(k: &mut Kernel, b: &mut Body, at: [f64; 3], rotate: [f64; 3]) -> Result<(), BrepError> {
    let (sx, cx) = rotate[0].to_radians().sin_cos();
    let (sy, cy) = rotate[1].to_radians().sin_cos();
    let (sz, cz) = rotate[2].to_radians().sin_cos();
    // Columns of Rz Ry Rx.
    let x = [cz * cy, sz * cy, -sy];
    let y = [cz * sy * sx - sz * cx, sz * sy * sx + cz * cx, cy * sx];
    let placement = Axis2Placement::new(p3d(at), v3d(x), v3d(y));
    p5::transform(k, b, &placement, None, false)?;
    Ok(())
}

/// Moves a body by a frame: X to `x`, Y to `y`, Z to their cross product (`x`, `y` unit and
/// square), then to `at`.
pub fn place_frame(k: &mut Kernel, b: &mut Body, at: [f64; 3], x: [f64; 3], y: [f64; 3]) -> Result<(), BrepError> {
    p5::transform(k, b, &Axis2Placement::new(p3d(at), v3d(x), v3d(y)), None, false)?;
    Ok(())
}

/// Scales a body about the origin by (x, y, z), the same size on every axis (any of them may be
/// negative); a scale that is not the same on every axis is refused.
pub fn scale(k: &mut Kernel, b: &mut Body, factor: [f64; 3]) -> Result<(), BrepError> {
    // A scale of one size on every axis, any of them negative, keeps every face exact (a turn or
    // a mirror, `p5::transform`). Another makes every face a B-spline and fits its trims anew:
    // a circle of radius 10 extruded 10 and scaled (1, 2, 1) held 6,283.1841 mm3 for 6,283.1853.
    let size = factor[0].abs();
    if factor.iter().any(|x| (x.abs() - size).abs() > 1e-12 * size) {
        return Err(input(format!("a scale of {factor:?} is not the same on every axis, which the exact kernel does not measure true")));
    }
    p5::transform(k, b, &Axis2Placement::IDENTITY, Some(v3d(factor)), true)?;
    Ok(())
}

/// Mirrors a body in the plane through `center` with this normal.
pub fn mirrored(k: &mut Kernel, b: &mut Body, center: [f64; 3], normal: [f64; 3]) -> Result<(), BrepError> {
    let n = normal;
    let helper = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let x = [helper[1] * n[2] - helper[2] * n[1], helper[2] * n[0] - helper[0] * n[2], helper[0] * n[1] - helper[1] * n[0]];
    let y = [n[1] * x[2] - n[2] * x[1], n[2] * x[0] - n[0] * x[2], n[0] * x[1] - n[1] * x[0]];
    let plane = Axis2Placement::new(p3d(center), v3d(x), v3d(y));
    mirror::mirror(k, b, &plane)?;
    Ok(())
}

/// A box centred on the origin.
pub fn make_box(k: &mut Kernel, size: [f64; 3]) -> Result<Body, BrepError> {
    if size.iter().any(|s| *s <= 0.0) {
        return Err(input("a box needs a positive size"));
    }
    Ok(prim::create_box(k, p3d([-size[0] * 0.5, -size[1] * 0.5, -size[2] * 0.5]), size[0], size[1], size[2])?)
}

pub fn make_sphere(k: &mut Kernel, radius: f64) -> Result<Body, BrepError> {
    if radius <= 0.0 {
        return Err(input("a sphere needs a positive radius"));
    }
    Ok(prim::create_sphere(k, p3d([0.0; 3]), radius)?)
}

/// Along Y, centred.
pub fn make_cylinder(k: &mut Kernel, radius: f64, height: f64) -> Result<Body, BrepError> {
    if radius <= 0.0 || height <= 0.0 {
        return Err(input("a cylinder needs a positive radius and height"));
    }
    // The kernel's stands on the origin along +Z; X -> X, Z -> Y.
    let mut b = prim::create_cylinder(k, p3d([0.0, 0.0, -height * 0.5]), radius, height)?;
    place(k, &mut b, [0.0; 3], [-90.0, 0.0, 0.0])?;
    Ok(b)
}

/// Along Y, centred; `top` is the radius at +Y.
pub fn make_cone(k: &mut Kernel, radius: f64, top: f64, height: f64) -> Result<Body, BrepError> {
    if radius < 0.0 || top < 0.0 || (radius == 0.0 && top == 0.0) || height <= 0.0 {
        return Err(input("a cone needs a positive height and a positive radius at one end"));
    }
    let mut b = prim::create_cone(k, p3d([0.0, 0.0, -height * 0.5]), radius, top, height)?;
    place(k, &mut b, [0.0; 3], [-90.0, 0.0, 0.0])?;
    Ok(b)
}

/// In the XZ plane.
pub fn make_torus(k: &mut Kernel, radius: f64, tube: f64) -> Result<Body, BrepError> {
    if tube <= 0.0 || radius <= tube {
        return Err(input("a torus needs radius > tube > 0"));
    }
    let mut b = prim::create_torus(k, p3d([0.0; 3]), radius, tube)?;
    place(k, &mut b, [0.0; 3], [-90.0, 0.0, 0.0])?;
    Ok(b)
}

fn refs(curves: &[Curve]) -> Vec<Option<&Curve>> {
    curves.iter().map(Some).collect()
}

fn flat(chains: Vec<Vec<Curve>>) -> Vec<Curve> {
    chains.into_iter().flatten().collect()
}

/// Extrudes a sketch placed on `frame` along `dir` (unit) by `height`.
pub fn extrude(k: &mut Kernel, sketch: &Sketch, frame: &Frame, dir: [f64; 3], height: f64) -> Result<Body, BrepError> {
    if height <= 0.0 {
        return Err(input("an extrude needs a positive height"));
    }
    let curves = flat(sketch_curves(k, sketch, frame)?);
    Ok(create_linear_sweep(k, &refs(&curves), v3d(dir), height, true)?)
}

/// The prisms of a pull of flat faces `faces` of `b` by `by` (into the body below 0): each
/// face's outline (every loop, so a face with holes keeps them) swept along its outward normal,
/// with that normal and a point on the face.
pub fn pull_prisms(k: &mut Kernel, b: &mut Body, faces: &[FaceId], by: f64) -> Result<Vec<(Body, [f64; 3], [f64; 3])>, BrepError> {
    use makepad_csg_brep::nurbs::b_spline_curve_n_lib::TrimMode;
    use makepad_csg_brep::topology::{edge, face};
    if by == 0.0 || !by.is_finite() {
        return Err(input("a pull needs a distance other than 0"));
    }
    let mut out = Vec::with_capacity(faces.len());
    for &f in faces {
        let (kind, normal) = crate::tess::face_kind(k, b, f)?;
        let n = normal.ok_or_else(|| input(format!("only a flat face pulls: this face is a {kind}")))?;
        let mut curves = Vec::new();
        for e in face::p4::edges(b, f, None, false, None)? {
            let curve = edge::curve(b, e)?.ok_or_else(|| BrepError::Kernel("a face's edge has no curve".into()))?;
            let mut copy = curve.copy(k)?;
            let mut interval = edge::interval(b, e)?;
            // (the kernel's own status of a trim to the edge is ignored, as its sweeps do)
            if let Err(e) = copy.trim(k, &mut interval, TrimMode::Silent) {
                if e.is_unported() {
                    return Err(e.into());
                }
            }
            curves.push(copy);
        }
        let on = makepad_csg_brep::query::api_queries::face_internal_point(k, b, f)?;
        let prism = create_linear_sweep(k, &refs(&curves), v3d(n), by, true)?;
        out.push((prism, n, [on.x, on.y, on.z]));
    }
    Ok(out)
}

/// Pulls flat faces `faces` of `b` along their outward normals by `by` (into the body below 0):
/// each face's prism joined on, or cut away. A result that is not a closed solid is refused.
pub fn pull(k: &mut Kernel, mut b: Body, faces: &[FaceId], by: f64) -> Result<Body, BrepError> {
    let prisms = pull_prisms(k, &mut b, faces, by)?;
    let mode = if by > 0.0 { BoolMode::Union } else { BoolMode::Difference };
    let mut out = b;
    for (prism, ..) in prisms {
        out = boolean(k, mode, out, prism)?;
    }
    Ok(out)
}

pub(super) fn drill_direction(dir: [f64; 3]) -> Result<Vec3, BrepError> {
    let v = v3d(dir);
    if !dir.iter().all(|c| c.is_finite()) || v.max_dimension() == 0.0 {
        return Err(input("a hole needs a finite, nonzero direction into the material"));
    }
    Ok((v / v.max_dimension()).unitize()?)
}

/// One cutter in the local drill frame (+Z into the material, Z = 0 at the surface).
fn drill_tool(k: &mut Kernel, kind: HoleKind, diameter: f64, depth: f64) -> Result<Body, BrepError> {
    if !diameter.is_finite() || diameter <= 0.0 || !depth.is_finite() || depth <= 0.0 {
        return Err(input("a hole needs a finite positive diameter and depth"));
    }
    let radius = diameter * 0.5;
    let above = Point3::new(0.0, 0.0, -1.0);
    let mouth = match kind {
        HoleKind::Simple => None,
        HoleKind::Counterbore { bore_diameter, bore_depth } => {
            if !bore_diameter.is_finite() || bore_diameter <= diameter || !(bore_depth > 0.0 && bore_depth < depth) {
                return Err(input("a counterbore needs a finite bore_diameter > diameter and 0 < bore_depth < depth"));
            }
            Some(prim::create_cylinder(k, above, bore_diameter * 0.5, bore_depth + 1.0)?)
        }
        HoleKind::Countersink { sink_diameter, angle } => {
            if !sink_diameter.is_finite() || sink_diameter <= diameter || !(angle > 30.0 && angle < 150.0) {
                return Err(input("a countersink needs a finite sink_diameter > diameter and an angle between 30 and 150 degrees"));
            }
            let wide = sink_diameter * 0.5;
            let sink_depth = (wide - radius) / (angle.to_radians() * 0.5).tan();
            if sink_depth >= depth {
                return Err(input("the countersink is deeper than the hole"));
            }
            let cone = prim::create_cone(k, Point3::ZERO, wide, radius, sink_depth)?;
            let collar = prim::create_cylinder(k, above, wide, 1.0)?;
            Some(boolean(k, BoolMode::Union, cone, collar)?)
        }
        HoleKind::Tapped { .. } => return Err(input("a tapped hole on an exact part is not made yet: drill the tap size as a simple hole, or use m.hole on a field part")),
    };
    let shaft = prim::create_cylinder(k, above, radius, depth + 1.0)?;
    match mouth {
        Some(mouth) => boolean(k, BoolMode::Union, shaft, mouth),
        None => Ok(shaft),
    }
}

/// Build the tool once, then place one copy at each drill point. Naming uses the simple tool
/// for every kind because only the narrow shaft and its blind far cap supply names.
pub(super) fn hole_cutters(k: &mut Kernel, b: &Body, kind: HoleKind, diameter: f64, depth: Option<f64>, at: &[[f64; 3]], dir: [f64; 3]) -> Result<Vec<Body>, BrepError> {
    let (last, rest) = at.split_last().ok_or_else(|| input("a hole needs at least one point in 'at'"))?;
    if !at.iter().flatten().all(|x| x.is_finite()) {
        return Err(input("a hole needs finite coordinates in 'at'"));
    }
    let [_, x, y] = drill_direction(dir)?.make_unit_ortho_vectors(None)?;
    let depth = match depth {
        Some(d) => d,
        None => {
            let bounds = brep_bounding_box(k, b, true)?;
            bounds.max().distance(bounds.min()) + 2.0
        }
    };
    let mut tool = drill_tool(k, kind, diameter, depth)?;
    let mut cutters = Vec::with_capacity(at.len());
    for (i, point) in rest.iter().enumerate() {
        // Domains 1 and 2 belong to the result and its input during name carry.
        let mut copy = copy_body(k, &tool, 3 + i as u64)?;
        place_frame(k, &mut copy, *point, x.to_array(), y.to_array())?;
        cutters.push(copy);
    }
    place_frame(k, &mut tool, *last, x.to_array(), y.to_array())?;
    cutters.push(tool);
    Ok(cutters)
}

/// Drill all points with a single difference against the union of their cutters.
pub fn hole(k: &mut Kernel, b: Body, kind: HoleKind, diameter: f64, depth: Option<f64>, at: &[[f64; 3]], dir: [f64; 3]) -> Result<Body, BrepError> {
    let mut cutters = hole_cutters(k, &b, kind, diameter, depth, at, dir)?.into_iter();
    let first = cutters.next().ok_or_else(|| input("a hole needs at least one point in 'at'"))?;
    let tool = cutters.try_fold(first, |a, b| boolean(k, BoolMode::Union, a, b))?;
    boolean(k, BoolMode::Difference, b, tool)
}

/// Revolves a sketch (u the radius, v the height, in the XY plane) about Y by `angle` degrees.
pub fn revolve(k: &mut Kernel, sketch: &Sketch, angle: f64) -> Result<Body, BrepError> {
    let frame = Frame { origin: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
    let curves = flat(sketch_curves(k, sketch, &frame)?);
    Ok(create_rotational_sweep(k, &refs(&curves), p3d([0.0; 3]), v3d([0.0, 1.0, 0.0]), angle, true)?)
}

/// Sweeps a sketch along a smooth path through `path` (at least 2 points), `scale[i]` times its
/// size at `path[i]` (empty: its own size all the way). The path is centripetal: cubic through
/// four or more points, a parabola through three, a line through two.
pub fn sweep(k: &mut Kernel, sketch: &Sketch, path: &[[f64; 3]], scale: &[f64]) -> Result<Body, BrepError> {
    if path.len() < 2 {
        return Err(input("a sweep's path needs two points"));
    }
    if !scale.is_empty() && scale.len() != path.len() {
        return Err(input(format!("a sweep's scale has one size per path point: {} for {} points", scale.len(), path.len())));
    }
    if scale.iter().any(|s| !(s.is_finite() && *s > 0.0)) {
        return Err(input("a sweep's scales must be above zero"));
    }
    let points: Vec<Point3> = path.iter().map(|p| p3d(*p)).collect();
    // Centripetal parameters: by the square root of each step, so a short step never loops.
    let mut params = vec![0.0];
    for w in points.windows(2) {
        let step = w[0].distance(w[1]);
        if !(step > 1e-9) {
            return Err(input("two of a sweep's path points are in the same place"));
        }
        params.push(params[params.len() - 1] + step.sqrt());
    }
    let total = params[params.len() - 1];
    params.iter_mut().for_each(|t| *t /= total);
    let path_curve = Curve::from(through(&points, &params)?);
    // The kernel sizes the section by how far a rail runs from a reference curve, relative to
    // the rail's start: here the scales as heights over a line, at the path's parameters.
    let rail = match scale.first() {
        Some(first) if scale.iter().any(|s| s != first) => {
            let heights: Vec<Point3> = scale.iter().map(|s| Point3::new(0.0, *s, 0.0)).collect();
            let reference = Curve::from(api_curves::create_line_segment(Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0))?);
            Some((reference, Curve::from(through(&heights, &params)?)))
        }
        _ => None,
    };
    let sketch = scale.first().map_or_else(|| sketch.clone(), |s| sketch.scaled(*s));
    let frame = Frame { origin: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
    let curves = flat(sketch_curves(k, &sketch, &frame)?);
    let options = SweepOptions {
        cap_ends: true,
        move_profile_center_to_path: true,
        orient_profile_perpendicular_to_path: true,
        ..SweepOptions::default()
    };
    let (reference, rail) = match &rail {
        Some((reference, rail)) => (Some(reference), Some(rail)),
        None => (None, None),
    };
    Ok(create_curve_sweep(k, &refs(&curves), Some(&path_curve), reference, rail, Some(&options))?.brep)
}

/// The smooth curve through `points` at `params`: cubic from four points, else of one degree
/// less than the points.
fn through(points: &[Point3], params: &[f64]) -> Result<BSplineCurve, BrepError> {
    if points.len() == 2 {
        return Ok(BSplineCurve::create_line_segment(3, points[0], points[1])?);
    }
    Ok(BSplineCurve::interpolate_points(points, Some(params), 3.min(points.len() - 1), None, None, false, ParamMethod::Centripetal)?)
}

/// Test-only switch for holding a Loft's planar side walls on their original bilinear B-spline
/// surfaces instead of promoting them onto exact planes (`shellexact1`, N-446).
static PROMOTE_LOFT_PLANES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

#[doc(hidden)]
pub fn set_promote_loft_planes(on: bool) -> bool {
    PROMOTE_LOFT_PLANES.swap(on, std::sync::atomic::Ordering::SeqCst)
}

/// A solid through sketches each at its own frame, of `degree` along the loft.
pub fn loft(k: &mut Kernel, sections: &[(Sketch, Frame)], degree: usize) -> Result<Body, BrepError> {
    if sections.len() < 2 {
        return Err(input("a loft needs two sections"));
    }
    let mut counts = Vec::with_capacity(sections.len());
    let mut all = Vec::new();
    for (i, (s, f)) in sections.iter().enumerate() {
        let curves = flat(sketch_curves(k, s, f).map_err(|e| input(format!("section {i}: {e}")))?);
        counts.push(curves.len());
        all.extend(curves);
    }
    if counts.iter().any(|c| *c != counts[0]) {
        return Err(input(format!("a loft's sections need the same number of curves; they have {counts:?}")));
    }
    let brep = create_skin_primitive(k, &counts, &refs(&all), degree, true)?.brep;
    if PROMOTE_LOFT_PLANES.load(std::sync::atomic::Ordering::SeqCst) {
        if let Ok(mut promoted) = copy_body(k, &brep, 1) {
            if let Ok(faces) = makepad_csg_brep::topology::brep::p1::faces(&promoted, None) {
                if faces
                    .into_iter()
                    .all(|f| put_planar_face_on_its_plane_simple(k, &mut promoted, f, false).is_ok())
                {
                    return Ok(promoted);
                }
            }
        }
    }
    Ok(brep)
}

/// A boolean. Both inputs are taken.
pub fn boolean(k: &mut Kernel, mode: BoolMode, mut a: Body, mut b: Body) -> Result<Body, BrepError> {
    let ca = BodyCheck::read(k, &mut a)?;
    let cb = BodyCheck::read(k, &mut b)?;
    checked_boolean(k, mode, a, ca, b, cb).map(|(body, _)| body)
}

/// Measurements of the actual immutable B-rep that the boolean guard verified.
#[derive(Clone, Copy)]
pub(crate) struct BodyCheck {
    pub bounds: ([f64; 3], [f64; 3]),
    pub volume: f64,
}

impl BodyCheck {
    pub fn read(k: &Kernel, body: &mut Body) -> Result<Self, BrepError> {
        let _stage = crate::cost::stage("boolean.input_check");
        Ok(Self { bounds: crate::query::bounds(k, body)?, volume: crate::query::volume(k, body, 1e-9)? })
    }
}

pub(crate) fn checked_boolean(
    k: &mut Kernel, mode: BoolMode, a: Body, ca: BodyCheck, b: Body, cb: BodyCheck,
) -> Result<(Body, BodyCheck), BrepError> {
    let ((amin, amax), (bmin, bmax)) = (ca.bounds, cb.bounds);
    let (va, vb) = (ca.volume, cb.volume);
    let kernel = crate::cost::stage("boolean.kernel");
    let mut out = match mode {
        BoolMode::Union => boolean_union(k, a, b)?,
        BoolMode::Difference => boolean_difference(k, a, b)?,
        BoolMode::Intersection => boolean_intersection(k, a, b)?,
    };
    drop(kernel);
    let _check = crate::cost::stage("boolean.check");
    check_solid(&out, "boolean")?;
    let (min, max) = crate::query::bounds(k, &mut out)?;
    let tolerance = k.tolerances.xsect_tol_3d;
    for i in 0..3 {
        let (lo, hi) = match mode {
            BoolMode::Union => (amin[i].min(bmin[i]), amax[i].max(bmax[i])),
            BoolMode::Difference => (amin[i], amax[i]),
            BoolMode::Intersection => (amin[i].max(bmin[i]), amax[i].min(bmax[i])),
        };
        if !(lo - tolerance <= min[i] && max[i] <= hi + tolerance) {
            return Err(input("the boolean bounds are inconsistent with its inputs"));
        }
    }
    let v = crate::query::volume(k, &mut out, 1e-9)?;
    let (lo, hi) = match mode {
        BoolMode::Union => (va.max(vb), va + vb),
        BoolMode::Difference => (0., va),
        BoolMode::Intersection => (0., va.min(vb)),
    };
    // Allow ten integration tolerances, relative to the bound being tested.
    if !(va > 0. && vb > 0. && v > 0. && v >= lo * (1.-1e-8) && v <= hi * (1.+1e-8)) {
        return Err(input("the boolean volume is inconsistent with its inputs"));
    }
    Ok((out, BodyCheck { bounds: (min, max), volume: v }))
}

/// A result must be a closed solid: the kernel can report success on a broken body.
pub fn check_solid(b: &Body, op: &str) -> Result<(), BrepError> {
    if makepad_csg_brep::topology::brep::p1::faces(b, None)?.is_empty() {
        return Err(BrepError::Kernel(format!("{op}: the result is empty")));
    }
    if !brep_is_manifold_solid(b)? {
        return Err(BrepError::Kernel(format!("{op}: the result is not a closed solid")));
    }
    Ok(())
}

fn blend(k: &mut Kernel, b: &mut Body, edges: &[EdgeId], radii: &[f64], size: f64, generator: FilletSurfaceGeneratorType, bevel: bool) -> Result<(), BrepError> {
    if edges.is_empty() {
        return Err(input("no edges selected"));
    }
    {
        let mut session = FilletSession::new(k, b)?;
        session.prepare_per_edge_constant_radius(k, edges, radii, &vec![generator; edges.len()], 1, 1.0)?;
        let done = if bevel {
            session.create_corners(k, None).and_then(|()| {
                for corner in session.fillet_corners()? {
                    session.set_corner_bevel(corner, true)?;
                }
                session.do_filleting(k, None)
            })
        } else {
            session.do_fillet(k)
        };
        if let Err(e) = done {
            let failure = blend_failure(e, &session.executive().error, size, bevel);
            let vertex = match session.executive().error.vertex {
                Some(FilletObject::Topology(FilletBody::Target, EntityRef::Vertex(v))) => Some(v),
                _ => None,
            };
            drop(session);
            return Err(match failure {
                BlendFailure::Corner(what, note) => corner_failure(k, b, edges, vertex, size, what, &note),
                BlendFailure::Other(e) => e,
            });
        }
    }
    p5::stitch_and_orient(k, b, &p5::StitchAndOrientOptions::default())?;
    b.refresh_cached_topology();
    Ok(())
}

/// A failed fillet or chamfer, in the words of the executive's error record when it has one
/// (the kernel's own status alone is a bare "upstream status 1001"); a corner that could not
/// be closed is said by [`corner_failure`], which needs the body.
enum BlendFailure {
    /// The executive could not make or close the corner at a vertex: "fillet" or "chamfer",
    /// and the executive's comment.
    Corner(&'static str, String),
    Other(BrepError),
}

fn blend_failure<O>(e: makepad_csg_brep::SolidError, info: &makepad_csg_brep::blend::fillet_executive::p3::ErrorInfo<O>, size: f64, bevel: bool) -> BlendFailure {
    use makepad_csg_brep::blend::fillet_geom::p1::FilletErrorType as T;
    if e.is_unported() {
        return BlendFailure::Other(e.into());
    }
    let what = if bevel { "chamfer" } else { "fillet" };
    let why = match info.code {
        c if c == T::NoRoom as i32 => format!("the {size} mm {what} does not fit: a face it runs onto is narrower than that (a smaller size, or more material beside the edge)"),
        c if c == T::BadMerge as i32 || c == T::BadTrim as i32 || c == T::BadInt as i32 => format!("the {size} mm {what} runs into a neighbouring face it cannot trim against (often too large for the material beside the edge: try a smaller size)"),
        c if c == T::VertexProblem as i32 || c == T::CornerUnsupported as i32 => return BlendFailure::Corner(what, info.comment.trim().to_string()),
        c if c == T::EdgeProblem as i32 => format!("the {size} mm {what} cannot be built along a selected edge"),
        _ => return BlendFailure::Other(e.into()),
    };
    let note = info.comment.trim();
    BlendFailure::Other(if info.code == T::NoRoom as i32 || note.is_empty() || note == "<no comment>" {
        BrepError::Kernel(why)
    } else {
        BrepError::Kernel(format!("{why} ({note})"))
    })
}

/// The narrowest face beside the picked edges, when it is narrower than `size`
/// ([`crate::query::face_width_beside`], on the exact curves, to well within 1e-9; narrower by
/// more than 1e-6, so that a face as wide as the size is never said to be too narrow).
fn narrowest_face_beside(k: &Kernel, b: &Body, edges: &[EdgeId], size: f64) -> Option<f64> {
    crate::query::face_width_beside(k, b, edges).ok().flatten().filter(|&d| d < size - 1e-6)
}

/// A corner the executive could not make or close, in words true of what was picked (kernel2):
/// that the size does not fit, when a face beside the picked edges is narrower than it; else
/// where the corner is (its vertex, when the executive names one), and whether two or more
/// of the picked edges meet there, or a picked edge ends there, or runs on there into an edge
/// that was not picked and could be (tangent to it, and as concave or convex: a tangent chain
/// picked in part).
fn corner_failure(k: &Kernel, b: &mut Body, edges: &[EdgeId], vertex: Option<VertexId>, size: f64, what: &str, note: &str) -> BrepError {
    let place = vertex.and_then(|v| {
        let point = b.vertex(v).ok()?.point;
        let at = makepad_csg_brep::topology::vertex::edges(b, v, None).ok()?;
        let picked: Vec<EdgeId> = at.iter().copied().filter(|e| edges.contains(e)).collect();
        let mut runs_on = false;
        for &p in &picked {
            let Ok((p_convex, _)) = crate::tess::edge_is_convex(k, b, p) else { continue };
            for &q in at.iter().filter(|e| !edges.contains(e)) {
                let tangent = makepad_csg_brep::blend::fillet_corner::p1::test_g1_continuity(k, b, Some(v), Some(p), Some(q), 1.0).is_ok_and(|(g1, _)| g1);
                runs_on |= tangent && crate::tess::edge_is_convex(k, b, q).is_ok_and(|(convex, smooth)| convex == p_convex && !smooth);
            }
        }
        // to the micrometre, without a "-0.000"
        let mm = |x: f64| (x * 1000.).round() / 1000. + 0.;
        Some((format!("({:.3}, {:.3}, {:.3})", mm(point.x), mm(point.y), mm(point.z)), picked.len(), runs_on))
    });
    let narrow = narrowest_face_beside(k, b, edges, size);
    let why = match place {
        _ if narrow.is_some() => {
            // the exact body's figure, to the nanometre (no "-0" and no trailing zeros)
            let wide = (narrow.unwrap_or(0.) * 1e6).round() / 1e6 + 0.;
            format!("the {size} mm {what} does not fit: a face beside the selected edges is {wide} mm wide, narrower than that (a smaller size, or more material beside the edge)")
        }
        Some((at, _, true)) => format!("the {size} mm {what} cannot end at {at}, where the selected edge runs on smoothly into an edge that is not selected (select that edge too)"),
        Some((at, n, false)) if n >= 2 => format!("the {size} mm {what} cannot close the corner at {at}, where {n} of the selected edges meet"),
        Some((at, _, false)) => format!("the {size} mm {what} cannot end at {at}, where the selected edge ends"),
        None if edges.len() == 1 => format!("the {size} mm {what} cannot end the selected edge"),
        None => format!("the {size} mm {what} cannot close a corner where the selected edges meet"),
    };
    BrepError::Kernel(if note.is_empty() || note == "<no comment>" { why } else { format!("{why} ({note})") })
}

/// Largest dihedral-angle spread (radians, `0.001` degrees) accepted as constant along an
/// edge for an exact Chamfer (N-445: constant-angle edges measure `<= 1.56e-13°`, while
/// varying-angle edges measure `>= 23.165°` in the test cases and `0.2°` even at `0.1°` tilt).
const CHAMFER_ANGLE_SPREAD_TOL: f64 = 1e-3 * std::f64::consts::PI / 180.0;

const CHAMFER_VARYING_REFUSAL: &str =
    "an exact chamfer needs an edge whose angle stays the same along its length";

/// Largest rail-distance error `|d - size|` or midpoint face gap (mm) accepted on an
/// exact Chamfer (N-477: across 775 right-by-hand edges the largest error is `4.74e-12` mm,
/// while the smallest wrong edge is `3.70e-5` mm and curved-across-bevel cuts are
/// `>= 1.95e-1` mm).
const CHAMFER_RAIL_TOL: f64 = 1e-6;

const CHAMFER_CURVED_FACE_REFUSAL: &str =
    "an exact chamfer needs both faces to stay straight across the bevel";

const CHAMFER_RAIL_SIZE_REFUSAL: &str =
    "an exact chamfer could not keep the requested size along both faces";

pub(crate) const CHAMFER_UNTARGETED_REFUSAL: &str =
    "an exact chamfer needs an edge between two measurable faces";

/// Running accumulator for the early-refusal dihedral-angle check (decision N-477 (b)).
/// Stops as soon as convexity flips or the spread exceeds `CHAMFER_ANGLE_SPREAD_TOL`.
#[derive(Default)]
struct ChamferAngleAcc {
    lo: Option<f64>,
    hi: Option<f64>,
    first_convex: Option<bool>,
}

impl ChamferAngleAcc {
    fn push(&mut self, angle: f64, convex: Option<bool>) -> Result<(), BrepError> {
        let lo = self.lo.map_or(angle, |v| v.min(angle));
        let hi = self.hi.map_or(angle, |v| v.max(angle));
        self.lo = Some(lo);
        self.hi = Some(hi);
        if let Some(c) = convex {
            if let Some(prev) = self.first_convex {
                if prev != c {
                    return Err(BrepError::Kernel(CHAMFER_VARYING_REFUSAL.into()));
                }
            } else {
                self.first_convex = Some(c);
            }
        }
        if hi - lo > CHAMFER_ANGLE_SPREAD_TOL {
            return Err(BrepError::Kernel(CHAMFER_VARYING_REFUSAL.into()));
        }
        Ok(())
    }

    fn finish(self, size: f64) -> f64 {
        use std::f64::consts::{FRAC_PI_2, PI};
        let (Some(lo), Some(hi)) = (self.lo, self.hi) else {
            return size;
        };
        let angle = 0.5 * (lo + hi);
        if angle <= 1e-6 || angle >= PI - 1e-6 || (angle - FRAC_PI_2).abs() < 1e-12 {
            size
        } else {
            size * (0.5 * angle).tan()
        }
    }
}

/// Compute the rolling-ball radius `size * tan(a / 2)` for one edge from its sampled
/// `(effective_angle_rad, is_convex)` pairs (N-412, N-445, N-465, N-477). Refuses when the
/// angle varies by more than `CHAMFER_ANGLE_SPREAD_TOL` or when convexity flips along the edge.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn chamfer_radius_from_samples(samples: &[(f64, Option<bool>)], size: f64) -> Result<f64, BrepError> {
    let mut acc = ChamferAngleAcc::default();
    for &(angle, convex) in samples {
        acc.push(angle, convex)?;
    }
    Ok(acc.finish(size))
}

/// Per-edge rolling-ball radii `size * tan(a / 2)` so each chamfer rail aims at `size`
/// along its adjacent face (N-412, N-445, N-477 (b)), plus pre-blend edge/face snapshots for
/// post-blend rail verification. Stops early on the first differing angle.
fn chamfer_prepare(
    k: &Kernel,
    b: &mut Body,
    edges: &[EdgeId],
    size: f64,
) -> Result<(Vec<f64>, Vec<crate::tess::ChamferTarget>), BrepError> {
    let mut radii = Vec::with_capacity(edges.len());
    let mut targets = Vec::with_capacity(edges.len());
    for &e in edges {
        let mut acc = ChamferAngleAcc::default();
        let Some(t) = crate::tess::inspect_chamfer_edge(k, b, e, |a, c| acc.push(a, c))? else {
            return Err(BrepError::Kernel(CHAMFER_UNTARGETED_REFUSAL.into()));
        };
        radii.push(acc.finish(size));
        targets.push(t);
    }
    Ok((radii, targets))
}

/// Rounds these edges.
pub fn fillet(k: &mut Kernel, b: &mut Body, edges: &[EdgeId], radius: f64) -> Result<(), BrepError> {
    if radius <= 0.0 {
        return Err(input("a fillet needs a positive radius"));
    }
    blend(k, b, edges, &vec![radius; edges.len()], radius, FilletSurfaceGeneratorType::Circular, false)?;
    check_solid(b, "fillet")
}

/// Bevels these edges by `size` along each adjacent face (N-412, N-445, N-477, N-511).
pub fn chamfer(k: &mut Kernel, b: &mut Body, edges: &[EdgeId], size: f64) -> Result<(), BrepError> {
    chamfer_measured(k, b, edges, size).map(|_| ())
}

/// Bevels these edges and returns the count of targets whose built rails could not be
/// fully measured (decision N-511 (d3): unmeasured targets do not refuse; only positive
/// evidence of a measured rail off Size or a curved face across the bevel refuses).
pub fn chamfer_measured(k: &mut Kernel, b: &mut Body, edges: &[EdgeId], size: f64) -> Result<usize, BrepError> {
    chamfer_with_weld(k, b, edges, size).map(|(unmeasured, _)| unmeasured)
}

pub(crate) fn chamfer_with_weld(k: &mut Kernel, b: &mut Body, edges: &[EdgeId], size: f64) -> Result<(usize, ChamferWeld), BrepError> {
    if size <= 0.0 {
        return Err(input("a chamfer needs a positive size"));
    }
    if edges.is_empty() {
        return Err(input("no edges selected"));
    }
    // Inspect and verify on private clones of `b` so lazy in-place edits made by kernel
    // queries (`get_or_create_uv_trim_curve`, `face_internal_point`: UV trim curves, gap
    // caches, tolerance growth) never perturb `blend` or subsequent volume integration of
    // unrelated faces on `b` (decisions N-522, N-529).
    let (radii, snap, mut pre) = {
        let mut pre = b.clone();
        let (radii, targets) = chamfer_prepare(k, &mut pre, edges, size)?;
        let snap = crate::tess::snapshot_chamfer_faces(k, &mut pre, targets)?;
        (radii, snap, pre)
    };
    blend(k, b, edges, &radii, size, FilletSurfaceGeneratorType::Linear, true)?;
    check_solid(b, "chamfer")?;
    verify_chamfer_rails(k, &mut b.clone(), &snap, size, &mut pre, edges)
}

/// The angles inside the part along the edges of a Chamfer built by [`chamfer_as_before`],
/// radians: the least and the most of the samples [`crate::tess::inspect_chamfer_edge`]
/// takes on each edge (its two ends among them), as [`chamfer_prepare`] reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChamferAngles {
    pub least: f64,
    pub most: f64,
}

/// Bevels these edges as this kernel did before the exact Chamfer kept Size along each face
/// (decision N-640): one rolling ball of radius `size` for every edge, which sets each rail
/// back `size / tan(a / 2)` from the edge, `a` the angle inside the part, so the bevel is at
/// Size only where the faces meet at a right angle. Nothing is refused for an angle that
/// varies along an edge and nothing is measured on the built body: this is the build
/// [`chamfer_measured`] stands in front of, asked for by name where it refuses. Returns the
/// angles along the edges, sampled before the bevel, so that a caller can say how far the
/// bevel stands from Size. It builds only when every edge was read whole: an edge without
/// two faces to measure, or one whose samples end early at a zero-length normal, refuses the
/// Chamfer before the bevel, in the words of [`CHAMFER_UNTARGETED_REFUSAL`] (the caller
/// cannot say how far from Size a bevel is along an edge it has not read; decision N-640).
pub fn chamfer_as_before(k: &mut Kernel, b: &mut Body, edges: &[EdgeId], size: f64) -> Result<ChamferAngles, BrepError> {
    if size <= 0.0 {
        return Err(input("a chamfer needs a positive size"));
    }
    if edges.is_empty() {
        return Err(input("no edges selected"));
    }
    // On a private clone, as `chamfer_measured` does: the inspection's lazy trim curves never
    // reach the body that is bevelled (decisions N-522, N-529).
    let (mut least, mut most) = (f64::INFINITY, f64::NEG_INFINITY);
    {
        let mut pre = b.clone();
        for &e in edges {
            let target = crate::tess::inspect_chamfer_edge(k, &mut pre, e, |angle, _| {
                least = least.min(angle);
                most = most.max(angle);
                Ok(())
            })?;
            if !target.is_some_and(|t| t.read_whole) {
                return Err(BrepError::Kernel(CHAMFER_UNTARGETED_REFUSAL.into()));
            }
        }
    }
    if !(least.is_finite() && most.is_finite()) {
        return Err(BrepError::Kernel(CHAMFER_UNTARGETED_REFUSAL.into()));
    }
    // `main`'s `chamfer`: the same radius on every edge, the bevel's generator, no rails measured.
    blend(k, b, edges, &vec![size; edges.len()], size, FilletSurfaceGeneratorType::Linear, true)?;
    check_solid(b, "chamfer")?;
    Ok(ChamferAngles { least, most })
}

/// Evaluate measured rail stats against `size` and `CHAMFER_RAIL_TOL` (decisions N-477 (a),
/// N-511 (d3)). Refuses only on positive measured evidence (a measured rail off Size or a
/// midpoint gap exceeding tolerance). Returns the count of targets not fully measured.
pub(crate) fn evaluate_chamfer_rail_stats(
    stats: &[crate::tess::TargetRailStats],
    size: f64,
) -> Result<usize, BrepError> {
    let mut size_mismatch = false;
    let mut unmeasured_targets = 0usize;
    for st in stats {
        if !st.is_fully_measured() {
            unmeasured_targets += 1;
        }
        for rail in [&st.rail1, &st.rail2] {
            let Some(r) = &rail.stats else { continue };
            if r.max_mid_gap.is_finite() && r.max_mid_gap > CHAMFER_RAIL_TOL {
                return Err(BrepError::Kernel(CHAMFER_CURVED_FACE_REFUSAL.into()));
            }
            if r.min_d.is_finite() && r.max_d.is_finite() {
                let err = (r.min_d - size).abs().max((r.max_d - size).abs());
                if err > CHAMFER_RAIL_TOL {
                    size_mismatch = true;
                }
            }
        }
    }
    if size_mismatch {
        return Err(BrepError::Kernel(CHAMFER_RAIL_SIZE_REFUSAL.into()));
    }
    Ok(unmeasured_targets)
}

/// Confirm on the built body that every measured rail of every chamfered edge stands at
/// `size` from the pre-chamfer edge and that both faces stay straight across the bevel
/// (decisions N-477 (a), N-511 (d)). Returns the count of targets not fully measured.
fn verify_chamfer_rails(
    k: &Kernel,
    b: &mut Body,
    snap: &crate::tess::ChamferSnapshot,
    size: f64,
    stock: &mut Body,
    edges: &[EdgeId],
) -> Result<(usize, ChamferWeld), BrepError> {
    let (stats, surviving) = crate::tess::measure_chamfer_rails(k, b, snap, size, CHAMFER_RAIL_TOL)?;
    let count = evaluate_chamfer_rail_stats(&stats, size)?;
    let weld = weld::measure(k, stock, b, edges, size, snap, &surviving)?;
    Ok((count, weld))
}

/// How a Shell's offset meets the moved faces at the stock's re-entrant edges (decision N-702).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShellRoute {
    /// Every face flat and a re-entrant edge that is not smooth: the moved planes meet in a
    /// sharp corner (the mitred offset, `extend_convex_edges`), and nothing else is asked.
    Mitred,
    /// A curved face somewhere, and every re-entrant edge that is not smooth lies between two
    /// flat faces: the mitred offset first, and the rolling offset, as [`ShellRoute::Rolling`]
    /// asks it, where the mitred one is refused or its body fails a check.
    MitredFirst,
    /// No re-entrant edge that is not smooth, or one beside a curved face (a boss's root, two
    /// cylinders that meet): the rolling offset, whose corner is a cylinder of the wall's radius.
    Rolling,
}

/// Whether every face of `b` is flat (a face without a surface is not).
fn all_faces_flat(k: &Kernel, b: &Body) -> Result<bool, BrepError> {
    for id in makepad_csg_brep::topology::brep::p1::faces(b, None)? {
        let Some(surface) = b.face(id)?.surface.as_ref() else { return Ok(false) };
        if !surface.is_planar(k, 1e-9)?.is_planar {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The route of a Shell of `b` (`source`, its copy for the Shell), from a scan of its faces and
/// edges. An inside corner between two flat faces is sharp whatever other faces the part has
/// (N-702); a corner with a curved face beside it stays rolled, and so does every corner of a
/// part that has one such (the mitre is asked of the whole offset, not of an edge).
///
/// Flat stock is read on `source` as it always was. Stock with a curved face is read on a
/// private clone of `b`, so that the trim curves the edge scan makes reach neither `b` nor
/// `source` (whose volume the Shell measures), as before the scan read its edges.
fn shell_route(k: &Kernel, b: &Body, source: &mut Body) -> Result<ShellRoute, BrepError> {
    use makepad_csg_brep::topology::brep::p1::{edges, faces};
    if all_faces_flat(k, source)? {
        for id in edges(source, None)? {
            let (convex, smooth) = crate::tess::edge_is_convex(k, source, id)?;
            if !convex && !smooth {
                return Ok(ShellRoute::Mitred);
            }
        }
        return Ok(ShellRoute::Rolling);
    }
    let mut scan = b.clone();
    let mut flat = std::collections::HashSet::new();
    for id in faces(&scan, None)? {
        if let Some(surface) = scan.face(id)?.surface.as_ref() {
            if surface.is_planar(k, 1e-9)?.is_planar {
                flat.insert(id);
            }
        }
    }
    let b = &mut scan;
    let (mut reentrant, mut beside_curved) = (false, false);
    for id in edges(b, None)? {
        let (convex, smooth) = crate::tess::edge_is_convex(k, b, id)?;
        if convex || smooth {
            continue;
        }
        reentrant = true;
        let sides = crate::names::edge_faces(b, id)?;
        if sides.len() != 2 || !sides.iter().all(|f| flat.contains(f)) {
            beside_curved = true;
        }
    }
    Ok(match (reentrant, beside_curved) {
        (true, false) => ShellRoute::MitredFirst,
        _ => ShellRoute::Rolling,
    })
}

/// A kernel in the state `k` is in (its tolerances, fixes, random draws, marks, latch and the
/// context's size estimate and Boolean flag), with an identity domain and callbacks of its own
/// (the facade sets no callbacks), for an attempt whose leftovers must not reach `k`: nothing
/// the attempt does on it is seen by `k` unless the caller takes it in place of `k`.
fn twin_kernel(k: &Kernel) -> Kernel {
    let mut twin = k.renewed(0);
    twin.rng = k.rng.clone();
    twin.fillet_point_step.set(k.fillet_point_step.get());
    twin.upstream_ub_passed = k.upstream_ub_passed.clone();
    twin.context.set_doing_boolean(k.context.doing_boolean());
    twin.context.set_this_model_size_estimate(k.context.stored_model_size_estimate());
    twin.context.set_this_large_small_size_ratio(k.context.stored_large_small_size_ratio());
    twin
}

/// Hollows a body, walls `thickness` inward, leaving these faces open (none: a closed cavity).
/// A wall the part has no room for is refused, with where: the kernel trims inner faces that ran
/// past each other into a closed solid of the wrong shape ([`crossed`]), and never builds one
/// thicker than that. Nor does a shell that kept the part solid inside get out ([`shell_wrong`]):
/// it is refused too, in the same words, and so is one the checks cannot read.
///
/// Each output face must also certify its offset, rim or rolling support, and each
/// picked cap must connect to the cavity. Additional checks use exact mass and
/// [`crossed`]'s tessellation and nearest-face searches.
///
/// At the stock's re-entrant edges the moved faces meet as [`shell_route`] says. On a stock with
/// a curved face whose re-entrant edges all lie between flat faces, the mitred offset is asked
/// first, on a [`twin_kernel`] and a copy of its own, and its body is the answer when it passes
/// every check below; otherwise it is dropped with its kernel, and the rolling offset is asked
/// on `k` as if it had not been tried, so that its answer (a body or a refusal, in its words) is
/// the one the rolling route alone gives.
pub fn shell(k: &mut Kernel, b: &Body, thickness: f64, open: &[FaceId]) -> Result<Body, BrepError> {
    if thickness <= 0.0 {
        return Err(input("a shell needs a positive thickness"));
    }
    let mut source = copy_body(k, b, 1)?;
    let route = shell_route(k, b, &mut source)?;
    if route == ShellRoute::MitredFirst {
        let mut twin = twin_kernel(k);
        let mitred = copy_body(&mut twin, b, 1).and_then(|mut copy| shell_offset(&mut twin, b, &mut copy, thickness, open, true));
        if let Ok(out) = mitred {
            *k = twin;
            return Ok(out);
        }
    }
    shell_offset(k, b, &mut source, thickness, open, route == ShellRoute::Mitred)
}

/// [`shell`] by one offset: mitred (`mitre`) or rolling at the re-entrant edges, with every
/// check. `source` is `b`'s copy, for its volume.
fn shell_offset(k: &mut Kernel, b: &Body, source: &mut Body, thickness: f64, open: &[FaceId], mitre: bool) -> Result<Body, BrepError> {
    let options = ShellOptions {
        offset: OffsetOptions { distance: -thickness, extend_convex_edges: mitre, merge_results: true },
        ..ShellOptions::default()
    };
    let cone = if open.is_empty() { shell_check::closed_cone(k, b, thickness)? } else { None };
    let mut out = match cone.map_or_else(|| shell_brep_simple(k, b, options, open), Ok) {
        Ok(out) => out,
        Err(e) if e.is_unported() => return Err(e.into()),
        Err(e) => {
            // a wall past half the part's thinnest extent is too thick wherever it is; any other
            // failure is the offset's own
            let bb = brep_bounding_box(k, b, true)?;
            let (lo, hi) = (bb.min(), bb.max());
            let thinnest = (hi.x - lo.x).min(hi.y - lo.y).min(hi.z - lo.z);
            if 2.0 * thickness >= thinnest {
                return Err(input(format!("a wall of {} is thicker than the part allows: it is {} across at its thinnest", mm(thickness), mm(thinnest))));
            }
            return Err(shell_refused(k, b, open, thickness, ShellWrong::Failed(e.to_string()))?);
        }
    };
    check_solid(&out, "shell")?;
    let source_volume = shell_round::volume(k, source)?;
    let retained = shell_round::volume(k, &mut out)?;
    // Measuring two copies of an unchanged solid can differ by a few ulps.
    // Such a difference is no evidence that the offset removed a cavity.
    if !(retained > 0. && source_volume - retained > source_volume * 1e-10) {
        return Err(input("the shell must leave a cavity and some material; reduce its thickness"));
    }
    let wrong = match shell_wrong(k, b, open, &mut out, thickness) {
        Ok(None) => {
            if let Some(reason) = shell_check::verify(k, &mut b.clone(), open, &mut out, thickness)? {
                return Err(BrepError::Classified {kind: DiagnosticKind::ShellDetail(reason.clone()), message: reason});
            }
            return Ok(out);
        }
        Ok(Some(wrong)) => wrong,
        // a shell the checks cannot read (a face the merge left without area) is no shell either
        Err(BrepError::Kernel(e)) => ShellWrong::Unreadable(e),
        Err(e) => return Err(e),
    };
    Err(shell_refused(k, b, open, thickness, wrong)?)
}

/// How far over a round's radius a wall is "just over" it. The round's inward offset collapses,
/// and the offsets of the faces beside it meet just inside their own edges, leaving slivers as
/// wide as the wall is over the round; the merge can keep those for the walls, fail, or cross.
/// Measured on rounded housings 60-140 mm with 1 and 4 mm top rounds: walls 0.05-0.3 mm over
/// the round fail at some size each, walls 0.5 mm over and walls equal to it build at all.
const JUST_OVER_ROUND: f64 = 0.5;

/// The accuracy of [`shell_wrong`]'s volume and area.
const SHELL_CHECK_ACCURACY: f64 = 1e-3;

/// What is wrong with a shell the kernel built, or that it failed.
enum ShellWrong {
    /// The kernel failed: its words.
    Failed(String),
    /// The built shell could not be measured: the kernel's words.
    Unreadable(String),
    /// More volume than its wall can hold: the part stayed solid inside.
    Solid,
    /// Inner faces nearer than the wall to the part's at this point, by this face of the part.
    Crossed([f64; 3], Option<FaceId>),
}

/// What is wrong with `out`, `b` shelled `t` inward with `open` left open; `None`: nothing.
///
/// A shell's volume is the integral, over the wall, of the area of the surfaces between its
/// outer and inner faces: about the wall times the mean of their areas, so about half the wall
/// times its whole area (open rims included), for flat, convex and concave walls alike (at most
/// that mean where the area changes evenly, as it does on planes, cylinders and spheres). One
/// over the wall times its whole area kept the part solid inside: the merge kept slivers of its
/// inner walls in place of the walls (a housing 80-120 mm across shelled 1.2 mm on a 1 mm top
/// round came out 10 times too heavy, its open face uncut).
///
/// The bound has a factor of two to spare, so the volume and area are integrated coarsely
/// ([`SHELL_CHECK_ACCURACY`]).
fn shell_wrong(k: &mut Kernel, b: &Body, open: &[FaceId], out: &mut Body, t: f64) -> Result<Option<ShellWrong>, BrepError> {
    let (volume, area) = crate::query::volume_area(k, out, SHELL_CHECK_ACCURACY)?;
    if volume > t * area {
        return Ok(Some(ShellWrong::Solid));
    }
    Ok(crossing(k, b, open, out, t)?.map(|(at, face)| ShellWrong::Crossed(at, face)))
}

/// The refusal of `b` shelled `t` inward, in words a person can act on. A round the wall is just
/// over ([`JUST_OVER_ROUND`]) is the reason when the shell failed, stayed solid or crossed at it;
/// a round thinner still is named when the shell failed or stayed solid; otherwise the crossing,
/// or the kernel's own words.
fn shell_refused(k: &Kernel, b: &Body, open: &[FaceId], t: f64, wrong: ShellWrong) -> Result<BrepError, BrepError> {
    let just_over = |r: f64| t >= r - 1e-6 && t < r + JUST_OVER_ROUND;
    let just_over_words = |r: f64, at: [f64; 3]| {
        format!("a wall of {} is just over the {} round at {}: a shell cannot be built that close to a round's radius; a wall of {} or less, or {} or more, can", mm(t), mm(r), point(at), mm(r), mm(r + JUST_OVER_ROUND))
    };
    // the rounds a wall would hollow (an open face's own rounding is no wall): the one the wall
    // is just over, else the tightest
    let (mut over, mut tightest): (Option<(f64, [f64; 3])>, Option<(f64, [f64; 3])>) = (None, None);
    for f in makepad_csg_brep::topology::brep::p1::faces(b, None)? {
        if open.contains(&f) {
            continue;
        }
        if let Some((r, at)) = crate::tess::convex_radius(k, b, f)? {
            if just_over(r) && over.is_none_or(|(near, _)| r > near) {
                over = Some((r, at));
            }
            if tightest.is_none_or(|(least, _)| r < least) {
                tightest = Some((r, at));
            }
        }
    }
    let detail = |words: String| (DiagnosticKind::ShellDetail(words.clone()), words);
    let (kind, message) = match wrong {
        ShellWrong::Crossed(at, face) => match face.map(|f| crate::tess::convex_radius(k, b, f)).transpose()?.flatten() {
            Some((r, _)) if just_over(r) => detail(just_over_words(r, at)),
            _ => detail(format!("a wall of {} is thicker than the part allows at {}: its inside faces would cross there", mm(t), point(at))),
        },
        wrong => match (over, tightest) {
            (Some((r, at)), _) => detail(just_over_words(r, at)),
            (None, Some((r, at))) if r <= t + 1e-6 => detail(format!("a wall of {} is thicker than the {} round at {} allows: its inside would turn inside out there", mm(t), mm(r), point(at))),
            _ => match wrong {
                ShellWrong::Failed(e) => (DiagnosticKind::ShellOffset(mm(t)),
                    format!("a wall of {} could not be made in this part (the kernel's inward offset failed: {e})", mm(t))),
                ShellWrong::Unreadable(e) => (DiagnosticKind::Shell,
                    format!("a wall of {} could not be made in this part (the kernel's shell could not be measured: {e})", mm(t))),
                _ => detail(format!("a wall of {} could not be made in this part: the kernel's shell stayed solid inside", mm(t))),
            },
        },
    };
    Ok(BrepError::Classified { kind, message })
}

/// The body offset by `distance` (negative shrinks). An offset whose faces would run past each
/// other is refused, with where ([`crossed`]).
pub fn offset(k: &mut Kernel, b: &mut Body, distance: f64) -> Result<Body, BrepError> {
    let options = OffsetOptions { distance, extend_convex_edges: false, merge_results: true };
    let mut out = offset_brep_simple(k, b, options)?;
    check_solid(&out, "offset")?;
    if let Some(at) = crossed(k, b, &[], &mut out, distance.abs())? {
        return Err(input(format!("an offset of {} is more than the part allows at {}: its faces would cross there", mm(distance), point(at))));
    }
    Ok(out)
}

/// Millimetres in words: `15.6 mm`.
fn mm(v: f64) -> String {
    let s = format!("{v:.3}");
    format!("{} mm", s.trim_end_matches('0').trim_end_matches('.'))
}

/// A point in words: `[4.4 7.8 5.6]`.
fn point(p: [f64; 3]) -> String {
    format!("[{:.1} {:.1} {:.1}]", p[0] + 0.0, p[1] + 0.0, p[2] + 0.0)
}

/// Where `out`, made from `b` by moving its faces `t` (a shell's walls, an offset), comes nearer
/// than `t` to `b`'s faces: faces moved past each other there (a wall thicker than the part, an
/// inward offset deeper than it), and the kernel trimmed them into a closed solid of another shape,
/// one that passes [`check_solid`]. `None`: every moved face stays `t` from `b`.
///
/// Sampled at `out`'s vertices and a point inside each of its faces, against `b`'s triangles
/// within a chord of a tenth of `t`, give or take two chords. A sample on `b`'s surface is a face
/// that did not move (an outer face, a shell's rim on an open face); `open` faces are no walls,
/// so nothing is measured from them.
///
/// One thinning is the shape's own, not a crossing: where a wall runs tangent onto a flat open
/// face (a round at the rim), the outside curls into the rim and the wall tapers to it. A sample
/// whose nearest wall point is on that rim, straight under it (against the open face's normal),
/// is that taper and passes. Anything else nearer than `t`, the rim's neighbourhood included,
/// is a crossing.
///
/// Cost: one tessellation of `b`, and two nearest-triangle searches per sample (O(triangles)
/// each, most rejected by their box); with open faces, the rim's edges sampled once and one
/// distance to them per sample nearer than `t`.
pub fn crossed(k: &mut Kernel, b: &Body, open: &[FaceId], out: &mut Body, t: f64) -> Result<Option<[f64; 3]>, BrepError> {
    Ok(crossing(k, b, open, out, t)?.map(|(at, _)| at))
}

/// [`crossed`], with the face of `b` nearest the crossing (none if the mesh named no face of it).
fn crossing(k: &mut Kernel, b: &Body, open: &[FaceId], out: &mut Body, t: f64) -> Result<Option<([f64; 3], Option<FaceId>)>, BrepError> {
    use makepad_csg_brep::query::api_queries::{face_internal_point, vertex_get_point};
    use makepad_csg_brep::topology::brep::p1;
    let chord = (t / 10.0).clamp(0.01, 0.2);
    let slack = 2.0 * chord + 1e-6;
    let mut copy = b.clone();
    let mesh = crate::tess::tessellate(k, &mut copy, &crate::tess::TessOptions { chord, ..crate::tess::TessOptions::default() })?;
    let open: Vec<u32> = open.iter().map(|f| f.index() as u32).collect();
    let mut samples = Vec::new();
    for v in p1::vertices(out, None)? {
        let p = vertex_get_point(out, v)?;
        samples.push([p.x, p.y, p.z]);
    }
    for f in p1::faces(out, None)? {
        let p = face_internal_point(k, out, f)?;
        samples.push([p.x, p.y, p.z]);
    }
    // the rims: each flat open face's edges with a wall, as segments, with its outward normal
    let mut rims: Vec<([f64; 3], [f64; 3], [f64; 3])> = Vec::new();
    if !open.is_empty() {
        let mut copy = b.clone();
        let flat: Vec<(u32, [f64; 3])> = crate::query::faces(k, &mut copy)?.into_iter().filter_map(|f| Some((f.id.index() as u32, f.normal?))).filter(|(f, _)| open.contains(f)).collect();
        for e in p1::edges(b, None)? {
            let faces: Vec<u32> = crate::names::edge_faces(b, e)?.into_iter().map(|f| f.index() as u32).collect();
            let Some(&(_, n)) = flat.iter().find(|(f, _)| faces.contains(f)) else { continue };
            if faces.iter().all(|f| open.contains(f)) {
                continue;
            }
            let Some(points) = crate::query::sampled(k, b, e, 64)? else { continue };
            rims.extend(points.windows(2).map(|w| (w[0], w[1], n)));
        }
    }
    let taper = |p: [f64; 3], wall: f64| {
        rims.iter().any(|&(a, c, n)| {
            let r = crate::query::on_segment(p, a, c);
            let v = [p[0] - r[0], p[1] - r[1], p[2] - r[2]];
            let d = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            (d - wall).abs() <= slack && d > 0.0 && -(v[0] * n[0] + v[1] * n[1] + v[2] * n[2]) / d >= 0.95
        })
    };
    for p in samples {
        let Some((face, d)) = crate::query::nearest_face(&mesh.mesh, &mesh.tri_face, p) else { continue };
        if d <= slack {
            continue;
        }
        let (by, wall) = if open.contains(&face) {
            crate::query::nearest_where(&mesh.mesh, &mesh.tri_face, p, |f| !open.contains(&f)).map_or((None, f64::INFINITY), |(f, d)| (Some(f), d))
        } else {
            (Some(face), d)
        };
        if wall < t - slack && !taper(p, wall) {
            let by = match by {
                Some(by) => p1::faces(b, None)?.into_iter().find(|f| f.index() as u32 == by),
                None => None,
            };
            return Ok(Some((p, by)));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod chamfer_verdict_tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn mixed_convexity_with_identical_angle_is_refused() {
        let samples = [(FRAC_PI_2, Some(true)), (FRAC_PI_2, Some(false))];
        let err = chamfer_radius_from_samples(&samples, 2.0)
            .expect_err("flipping from convex to concave must be refused even at equal bevel angle");
        assert!(err.to_string().contains(CHAMFER_VARYING_REFUSAL), "err = {err}");

        // With identical convexity at the same angle, it is accepted at exact Size.
        let ok = chamfer_radius_from_samples(&[(FRAC_PI_2, Some(true)), (FRAC_PI_2, Some(true))], 2.0)
            .expect("constant convex right angle");
        assert_eq!(ok, 2.0);
    }

    #[test]
    fn constant_non_right_angles_scale_by_tan_half_and_spread_above_tol_is_refused() {
        let a60 = 60.0_f64.to_radians();
        let r60 = chamfer_radius_from_samples(&[(a60, Some(true)), (a60, Some(true))], 2.0).unwrap();
        assert!((r60 - 2.0 / 3.0_f64.sqrt()).abs() < 1e-12);

        let a120 = 120.0_f64.to_radians();
        let r120 = chamfer_radius_from_samples(&[(a120, Some(false)), (a120, Some(false))], 2.0).unwrap();
        assert!((r120 - 2.0 * 3.0_f64.sqrt()).abs() < 1e-12);

        let err = chamfer_radius_from_samples(
            &[(FRAC_PI_2, Some(true)), (FRAC_PI_2 + 2.0 * CHAMFER_ANGLE_SPREAD_TOL, Some(true))],
            2.0,
        )
        .expect_err("spread above tolerance must be refused");
        assert!(err.to_string().contains(CHAMFER_VARYING_REFUSAL), "err = {err}");
    }

    /// `chamfer_as_before` builds only on edges read whole (decision N-640): beside an edge
    /// read whole (90 degrees), an edge whose samples end at the first, at a face whose normal
    /// vanishes there, refuses the Chamfer before the bevel, in plain words.
    #[test]
    fn a_chamfer_as_before_refuses_an_edge_read_in_part() {
        use makepad_csg_brep::nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData};
        use makepad_csg_brep::surface::surface::Surface;
        use makepad_csg_brep::topology::brep;

        let mut k = new_kernel();
        let mut b = make_box(&mut k, [20.0, 20.0, 20.0]).unwrap();
        let edges = brep::p1::edges(&b, None).unwrap();
        let e = edges[0];
        // The degenerate face of `zero_normal_sample_keeps_target_and_unmeasured_face_is_refused`.
        let mut warmup = ChamferAngleAcc::default();
        assert!(crate::tess::inspect_chamfer_edge(&k, &mut b, e, |a, c| warmup.push(a, c)).unwrap().is_some());
        let f = crate::names::edge_faces(&b, e).unwrap()[0];
        let uv = b.face(f).unwrap().uv_domain;
        let p0 = b.face(f).unwrap().surface.as_ref().unwrap().evaluate_point(&k, uv.mid()).unwrap();
        let p1 = Point3::new(p0.x + 10.0, p0.y, p0.z);
        let p2 = Point3::new(p0.x + 20.0, p0.y, p0.z);
        let ctrl = [p0, p1, p1, p2];
        let degen = BSplineSurface::create_canonical(&CanonicalSurfaceData {
            u_degree: 1,
            v_degree: 1,
            control_points: &ctrl,
            form: Default::default(),
            u_multiplicities: &[2, 2],
            v_multiplicities: &[2, 2],
            u_knots: &[-1e4, 1e4],
            v_knots: &[-1e4, 1e4],
            knot_type: Default::default(),
            weights: None,
            uv_domain: None,
        })
        .unwrap();
        // An edge of neither face beside `e`, read whole.
        let beside = crate::names::edge_faces(&b, e).unwrap();
        let other = edges
            .iter()
            .copied()
            .find(|&o| o != e && crate::names::edge_faces(&b, o).unwrap().iter().all(|g| !beside.contains(g)))
            .expect("an edge away from the first");
        b.face_mut(f).unwrap().surface = Some(Surface::from(degen));
        let err = chamfer_as_before(&mut k, &mut b, &[other, e], 2.0).expect_err("an edge read in part is refused");
        assert!(err.to_string().contains(CHAMFER_UNTARGETED_REFUSAL), "{err}");
    }

    #[test]
    fn zero_normal_sample_keeps_target_and_unmeasured_face_is_refused() {
        // Decision N-497 / N-501 (item 1): a face whose normal vanishes at one sample along
        // the edge ends the early angle check without dropping the target, while a target
        // whose face cannot be snapshotted is refused in plain words.
        use makepad_csg_brep::nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData};
        use makepad_csg_brep::surface::surface::Surface;
        use makepad_csg_brep::topology::brep;

        let mut k = new_kernel();
        let mut b = make_box(&mut k, [20.0, 20.0, 20.0]).unwrap();
        let e = brep::p1::edges(&b, None).unwrap()[0];
        // Materialize the edge's UV trim curves on the clean box first, then replace one
        // adjacent face's surface with a collapsed B-spline covering the UV domain so
        // `du = dv = 0` (`l1 = 0 <= 1e-30`) at the first sample.
        let mut warmup = ChamferAngleAcc::default();
        assert!(crate::tess::inspect_chamfer_edge(&k, &mut b, e, |a, c| warmup.push(a, c))
            .unwrap()
            .is_some());
        let f = crate::names::edge_faces(&b, e).unwrap()[0];
        let uv = b.face(f).unwrap().uv_domain;
        let p0 = b
            .face(f)
            .unwrap()
            .surface
            .as_ref()
            .unwrap()
            .evaluate_point(&k, uv.mid())
            .unwrap();
        let p1 = Point3::new(p0.x + 10.0, p0.y, p0.z);
        let p2 = Point3::new(p0.x + 20.0, p0.y, p0.z);
        // Nonzero parallel partial derivatives (`du || dv`) so evaluation succeeds while
        // `du.cross(dv) = 0` (`l1 = 0 <= 1e-30`).
        let ctrl = [p0, p1, p1, p2];
        let degen = BSplineSurface::create_canonical(&CanonicalSurfaceData {
            u_degree: 1,
            v_degree: 1,
            control_points: &ctrl,
            form: Default::default(),
            u_multiplicities: &[2, 2],
            v_multiplicities: &[2, 2],
            u_knots: &[-1e4, 1e4],
            v_knots: &[-1e4, 1e4],
            knot_type: Default::default(),
            weights: None,
            uv_domain: None,
        })
        .unwrap();
        b.face_mut(f).unwrap().surface = Some(Surface::from(degen));
        let mut acc = ChamferAngleAcc::default();
        let mut sample_calls = 0usize;
        let target = crate::tess::inspect_chamfer_edge(&k, &mut b, e, |a, c| {
            sample_calls += 1;
            acc.push(a, c)
        })
        .expect("inspect should not error on degenerate normal");
        assert_eq!(sample_calls, 0, "zero-length normal at sample 0 must stop the early check");
        assert!(
            target.is_some(),
            "zero-length normal at a sample must end early check only and keep the target"
        );
        // ... and says that it ended early (decision N-640).
        assert!(!target.as_ref().unwrap().read_whole, "a target read in part must say so");
        // Clear surface on face `f` after inspection: `snapshot_chamfer_faces` must refuse
        // rather than silently dropping the target.
        b.face_mut(f).unwrap().surface = None;
        let err = crate::tess::snapshot_chamfer_faces(&k, &mut b, vec![target.unwrap()])
            .err()
            .expect("missing snapshotted face must be refused");
        assert!(
            err.to_string().contains(CHAMFER_UNTARGETED_REFUSAL),
            "snapshot refusal err = {err}"
        );
    }

    #[test]
    fn rail_measure_never_merges_nan_and_unmeasured_does_not_refuse() {
        // Decision N-511 (d3): a NaN is "not measured" and is never silently merged into a
        // clean measurement; missing/unmeasured rails do not refuse and increment the returned
        // unmeasured count; positive measured evidence off Size or curved still refuses.
        use crate::tess::{merge_rail_measure, RailMeasure, RailStats, TargetRailStats};

        let clean = RailMeasure {
            stats: Some(RailStats { min_d: 2.0, max_d: 2.0, max_mid_gap: 0.0 }),
            has_unmeasured: false,
        };
        let nan_piece = RailMeasure {
            stats: Some(RailStats { min_d: f64::NAN, max_d: f64::NAN, max_mid_gap: f64::NAN }),
            has_unmeasured: false,
        };
        let merged_ab = merge_rail_measure(clean.clone(), nan_piece.clone());
        assert!(merged_ab.has_unmeasured, "merging (2,2,0) with NaN must mark unmeasured");
        assert!(!merged_ab.is_fully_measured());
        let merged_ba = merge_rail_measure(nan_piece, clean.clone());
        assert!(merged_ba.has_unmeasured, "merging NaN with (2,2,0) must mark unmeasured");

        // Missing rail on target 1: does not refuse, reports 1 unmeasured target.
        let unm = evaluate_chamfer_rail_stats(
            &[
                TargetRailStats { rail1: clean.clone(), rail2: clean.clone() },
                TargetRailStats { rail1: clean.clone(), rail2: RailMeasure::default() },
            ],
            2.0,
        )
        .expect("missing rail must not refuse");
        assert_eq!(unm, 1);

        // Partial rail (NaN merged with clean 2.0): does not refuse, reports 1 unmeasured target.
        let unm_partial = evaluate_chamfer_rail_stats(
            &[TargetRailStats { rail1: merged_ab, rail2: clean.clone() }],
            2.0,
        )
        .expect("partial unmeasured rail with good samples must not refuse");
        assert_eq!(unm_partial, 1);

        // Partial rail WITH a bad measured sample: positive evidence MUST still refuse.
        let bad_partial = merge_rail_measure(
            RailMeasure {
                stats: Some(RailStats { min_d: 2.1, max_d: 2.1, max_mid_gap: 0.0 }),
                has_unmeasured: false,
            },
            RailMeasure { stats: None, has_unmeasured: true },
        );
        let err_size = evaluate_chamfer_rail_stats(
            &[TargetRailStats { rail1: bad_partial, rail2: clean.clone() }],
            2.0,
        )
        .expect_err("measured rail off Size must refuse even alongside unmeasured piece");
        assert!(err_size.to_string().contains(CHAMFER_RAIL_SIZE_REFUSAL), "err = {err_size}");

        let bad_curve = RailMeasure {
            stats: Some(RailStats { min_d: 2.0, max_d: 2.0, max_mid_gap: 0.01 }),
            has_unmeasured: true,
        };
        let err_curve = evaluate_chamfer_rail_stats(
            &[TargetRailStats { rail1: bad_curve, rail2: clean }],
            2.0,
        )
        .expect_err("measured midpoint off face must refuse even alongside unmeasured piece");
        assert!(err_curve.to_string().contains(CHAMFER_CURVED_FACE_REFUSAL), "err = {err_curve}");
    }

    #[test]
    fn overhang_on_unknown_carrier_counts_unmeasured_without_refusing() {
        // Decision N-511 (d3): a rail sample overhanging past the end of a curve whose carrier
        // the measure does not know (e.g. a B-spline) must be recorded as unmeasured rather
        // than falsely refusing with `d_bounded = hypot(size, overhang) > size`.
        use crate::tess::{measure_sample_point, ChamferOldFace, ChamferTarget, RailMeasure, TargetRailStats};
        use makepad_csg_brep::curve::curve::Curve;
        use makepad_csg_brep::geom::extent1d::Extent1d;
        use makepad_csg_brep::geom::extent2d::Extent2d;
        use makepad_csg_brep::nurbs::b_spline_curve::{BSplineCurve, CanonicalData};
        use makepad_csg_brep::surface::plane::Plane as BrepPlane;
        use makepad_csg_brep::surface::surface::Surface;
        use makepad_csg_brep::topology::FaceId;

        let k = new_kernel();
        let pts = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(3.3333333333333335, 0.0, 0.0),
            Point3::new(6.666666666666667, 0.0, 0.0),
            Point3::new(10.0, 0.0, 0.0),
        ];
        let bsp = BSplineCurve::create_canonical(&CanonicalData {
            dim: 3,
            degree: 3,
            control_points: &pts,
            form: Default::default(),
            knot_multiplicities: &[4, 4],
            knots: &[0.0, 1.0],
            knot_type: Default::default(),
            weights: None,
            trim: None,
        })
        .unwrap();
        let curve = Curve::from(bsp);
        let target = ChamferTarget {
            curve,
            interval: Extent1d::from_min_max(0.0, 1.0),
            knots: Vec::new(),
            v_start: None,
            v_end: None,
            p_start: pts[0],
            p_end: pts[3],
            tan_start: Some(Vec3::new(1.0, 0.0, 0.0)),
            tan_end: Some(Vec3::new(1.0, 0.0, 0.0)),
            f1_id: FaceId::from_index(0),
            f2_id: FaceId::from_index(1),
            f1_idx: 0,
            f2_idx: 1,
            read_whole: true,
        };
        let plane = BrepPlane::from_normal(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let old_face = ChamferOldFace {
            surface: Surface::from(plane),
            uv_domain: Extent2d::from_bounds(-100.0, -100.0, 100.0, 100.0),
            outward: true,
            plane: Some((Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0))),
            p_int: Point3::new(5.0, 5.0, 0.0),
            bbox_min: [0.0, 0.0, 0.0],
            bbox_max: [10.0, 10.0, 0.0],
        };

        // 1) Overhang past x=10 on the B-spline carrier: marked unmeasured, does not refuse.
        let mut out = RailMeasure::default();
        let (mut prev_t, mut prev_uv) = (None, None);
        measure_sample_point(
            &k,
            Point3::new(12.0, 2.0, 0.0),
            &target,
            &old_face,
            2.0,
            CHAMFER_RAIL_TOL,
            &mut prev_t,
            &mut prev_uv,
            &mut out,
        )
        .unwrap();
        assert!(out.has_unmeasured, "overhang on unknown carrier must mark unmeasured");
        assert!(out.stats.is_none(), "overhang distance must not be treated as a rail error");
        let unm = evaluate_chamfer_rail_stats(
            &[TargetRailStats { rail1: out, rail2: RailMeasure::default() }],
            2.0,
        )
        .expect("unknown-carrier overhang must not refuse");
        assert_eq!(unm, 1);

        // 2) Non-overhanging endpoint (x=10, y=2, z=0) still measures exactly 2.0.
        let mut out_end = RailMeasure::default();
        let (mut prev_t2, mut prev_uv2) = (None, None);
        measure_sample_point(
            &k,
            Point3::new(10.0, 2.0, 0.0),
            &target,
            &old_face,
            2.0,
            CHAMFER_RAIL_TOL,
            &mut prev_t2,
            &mut prev_uv2,
            &mut out_end,
        )
        .unwrap();
        assert!(out_end.is_fully_measured(), "perpendicular end sample must be measured");
        assert!((out_end.stats.as_ref().unwrap().max_d - 2.0).abs() < 1e-9);
    }
}

/// The Shell's route (decision N-702) and its two attempts.
#[cfg(test)]
mod shell_route_tests {
    use super::*;
    use makepad_csg_cad::{Seg, Shape};

    const NECK: [[f64; 2]; 12] = [[0., 0.], [20., 0.], [20., 9.], [30., 9.], [30., 0.], [50., 0.], [50., 20.], [30., 20.], [30., 11.], [20., 11.], [20., 20.], [0., 20.]];
    const L: [[f64; 2]; 6] = [[0., 0.], [20., 0.], [20., 20.], [40., 20.], [40., 40.], [0., 40.]];

    fn prism(k: &mut Kernel, outline: &[[f64; 2]], z: f64, height: f64) -> Body {
        let shape = Shape::Path { start: outline[0], segs: outline[1..].iter().copied().map(Seg::Line).collect() };
        let frame = Frame { origin: [0., 0., z], u: [1., 0., 0.], v: [0., 1., 0.] };
        extrude(k, &Sketch::new(vec![shape]), &frame, [0., 0., 1.], height).unwrap()
    }

    /// The outline extruded 10, with a Hole of 2 through it at `hole`, and its top face.
    fn stock(k: &mut Kernel, outline: &[[f64; 2]], hole_at: Option<[f64; 2]>) -> (Body, FaceId) {
        let mut b = prism(k, outline, 0., 10.);
        if let Some([x, y]) = hole_at {
            b = hole(k, b, HoleKind::Simple, 2., None, &[[x, y, 10.]], [0., 0., -1.]).unwrap();
        }
        let top = crate::query::faces(k, &mut b).unwrap().into_iter()
            .find(|f| f.normal.is_some_and(|n| n[2] > 0.999999) && (f.centroid[2] - 10.).abs() < 1e-6)
            .unwrap().id;
        (b, top)
    }

    fn route(outline: &[[f64; 2]], hole_at: Option<[f64; 2]>) -> ShellRoute {
        let mut k = new_kernel();
        let (b, _) = stock(&mut k, outline, hole_at);
        let mut source = copy_body(&mut k, &b, 1).unwrap();
        shell_route(&k, &b, &mut source).unwrap()
    }

    fn on_a_big_stack(f: impl FnOnce() + Send + 'static) {
        std::thread::Builder::new().stack_size(crate::stack_size()).spawn(f).unwrap().join().unwrap();
    }

    /// Flat stock with an inside corner is mitred alone, as before; a Hole anywhere makes it
    /// mitred first; a curved face beside the inside corner (a round post standing on a plate)
    /// or no inside corner at all (a plate with a Hole) keeps the rolling offset.
    #[test]
    fn the_scan_names_each_route() {
        on_a_big_stack(|| {
            assert_eq!(route(&L, None), ShellRoute::Mitred);
            assert_eq!(route(&NECK, None), ShellRoute::Mitred);
            assert_eq!(route(&L, Some([10., 10.])), ShellRoute::MitredFirst);
            assert_eq!(route(&NECK, Some([7., 7.])), ShellRoute::MitredFirst);
            assert_eq!(route(&[[0., 0.], [20., 0.], [20., 20.], [0., 20.]], Some([10., 10.])), ShellRoute::Rolling);
            let mut k = new_kernel();
            let plate = prism(&mut k, &[[0., 0.], [20., 0.], [20., 20.], [0., 20.]], 0., 10.);
            let frame = Frame { origin: [0., 0., 9.], u: [1., 0., 0.], v: [0., 1., 0.] };
            let post = extrude(&mut k, &Sketch::new(vec![Shape::Circle { center: [10., 10.], r: 5.05 }]), &frame, [0., 0., 1.], 9.).unwrap();
            let both = boolean(&mut k, BoolMode::Union, plate, post).unwrap();
            let mut source = copy_body(&mut k, &both, 1).unwrap();
            assert_eq!(shell_route(&k, &both, &mut source).unwrap(), ShellRoute::Rolling);
        });
    }

    /// Where the mitred offset is refused (the drilled neck: a wall of 2 closes the neck), the
    /// Shell's answer is the rolling offset's on a kernel that never tried the mitre: the same
    /// volume to the last bit, the same faces, and the kernel's random draws where they would
    /// be. So is a refusal (the same neck at a wall of 4.9, top and bottom open), word for word.
    #[test]
    fn a_refused_mitre_leaves_nothing_for_the_rolling_offset() {
        on_a_big_stack(|| {
            for (t, both_open) in [(2., false), (4.9, true)] {
                let (mut a, mut b) = (new_kernel(), new_kernel());
                let (stock_a, top_a) = stock(&mut a, &NECK, Some([7., 7.]));
                let (stock_b, top_b) = stock(&mut b, &NECK, Some([7., 7.]));
                let open = |s: &Body, k: &mut Kernel, top: FaceId| {
                    let mut faces = vec![top];
                    if both_open {
                        let mut s = s.clone();
                        faces.push(crate::query::faces(k, &mut s).unwrap().into_iter()
                            .find(|f| f.normal.is_some_and(|n| n[2] < -0.999999)).unwrap().id);
                    }
                    faces
                };
                let (open_a, open_b) = (open(&stock_a, &mut a, top_a), open(&stock_b, &mut b, top_b));
                // the mitred offset alone is refused or fails a check
                let mut twin = twin_kernel(&a);
                let mut copy = copy_body(&mut twin, &stock_a, 1).unwrap();
                assert!(shell_offset(&mut twin, &stock_a, &mut copy, t, &open_a, true).is_err(), "t {t}");
                drop(twin);
                let answer = shell(&mut a, &stock_a, t, &open_a);
                // `main`'s path: the same copy and scan, and the rolling offset at once
                let mut source = copy_body(&mut b, &stock_b, 1).unwrap();
                assert_eq!(shell_route(&b, &stock_b, &mut source).unwrap(), ShellRoute::MitredFirst);
                let rolled = shell_offset(&mut b, &stock_b, &mut source, t, &open_b, false);
                match (answer, rolled) {
                    (Ok(mut x), Ok(mut y)) => {
                        let (vx, vy) = (shell_round::volume(&mut a, &mut x).unwrap(), shell_round::volume(&mut b, &mut y).unwrap());
                        assert_eq!(vx.to_bits(), vy.to_bits(), "t {t}: {vx} and {vy}");
                        assert_eq!(makepad_csg_brep::topology::brep::p1::faces(&x, None).unwrap().len(), makepad_csg_brep::topology::brep::p1::faces(&y, None).unwrap().len());
                    }
                    (Err(x), Err(y)) => assert_eq!(x.to_string(), y.to_string(), "t {t}"),
                    (x, y) => panic!("t {t}: the Shell gave {:?}, the rolling offset {:?}", x.map(|_| ()), y.map(|_| ())),
                }
                assert_eq!(a.rng, b.rng, "t {t}: the kernel's draws");
            }
        });
    }

    /// Where the mitred offset passes, its body is the answer: the L with a far Hole, a 2 mm
    /// wall open at the top, is sharp at the corner (5026.779 mm³ by hand; rolled, 5019.911).
    #[test]
    fn a_mitre_that_passes_is_the_answer() {
        on_a_big_stack(|| {
            let mut k = new_kernel();
            let (b, top) = stock(&mut k, &L, Some([10., 10.]));
            let mut out = shell(&mut k, &b, 2., &[top]).unwrap();
            let v = shell_round::volume(&mut k, &mut out).unwrap();
            let sharp = 10. * (1200. - std::f64::consts::PI) - 8. * (1200. - 320. + 16. - 9. * std::f64::consts::PI);
            assert!((v - sharp).abs() < 5e-4, "{v}, the sharp figure {sharp}");
        });
    }
}
