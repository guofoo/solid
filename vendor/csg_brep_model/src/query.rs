//! Exact questions about a body.

use crate::guard::BrepError;
use crate::ops::Body;
use makepad_csg_brep::geom::attribute::{AttributeStore, ObjectKey};
use makepad_csg_brep::kernel::Kernel;
use makepad_csg_brep::mass::integrator::properties::{brep_area, brep_volume_centroid, brep_volume, PropertyAttributes};
use makepad_csg_brep::math::Point3;
use makepad_csg_brep::query::api_queries::{brep_bounding_box, brep_is_manifold_solid, edge_parameter_range};
use makepad_csg_brep::topology::{edge, EdgeId, FaceId};

/// General topology queries use relative accuracy.
pub(crate) const ACCURACY: f64 = 1e-6;
// Keep displayed third-decimal readings on the correct side of rounding boundaries.
const DISPLAY_ACCURACY: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    pub volume: f64,
    pub area: f64,
    pub centroid: [f64; 3],
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub faces: usize,
    pub edges: usize,
    pub solid: bool,
}

pub(crate) fn bounds(k: &Kernel, b: &mut Body) -> Result<([f64; 3], [f64; 3]), BrepError> {
    let _stage = crate::cost::stage("query.bounds");
    let bbox = brep_bounding_box(k, b, true)?;
    Ok((arr(bbox.min()), arr(bbox.max())))
}

pub(crate) fn centroid(k: &Kernel, b: &mut Body) -> Result<[f64; 3], BrepError> {
    Ok(volume_centre(k, b)?.1)
}

pub(crate) fn volume_centre(k: &Kernel, b: &mut Body) -> Result<(f64, [f64; 3]), BrepError> {
    let mut stage = crate::cost::stage("query.volume_centre");
    if let Some(s) = &mut stage { s.items(makepad_csg_brep::topology::brep::p1::faces(b, None).map_or(0, |f| f.len())); }
    let store = AttributeStore::default();
    let attrs = PropertyAttributes { store: &store, key_of: &|_| ObjectKey(0) };
    let (volume, centre) = brep_volume_centroid(k, b, DISPLAY_ACCURACY, &attrs)?;
    Ok((volume, arr(centre)))
}

/// Exact volume, area, centroid and bounds (mm³, mm², mm).
pub fn measure(k: &Kernel, b: &mut Body) -> Result<Measure, BrepError> {
    let (volume, area) = volume_area(k, b, ACCURACY)?;
    let (min, max) = bounds(k, b)?;
    Ok(Measure {
        volume,
        area,
        centroid: centroid(k, b)?,
        min,
        max,
        faces: makepad_csg_brep::topology::brep::p1::faces(b, None)?.len(),
        edges: makepad_csg_brep::topology::brep::p1::edges(b, None)?.len(),
        solid: brep_is_manifold_solid(b)?,
    })
}

/// Volume and area alone (mm³, mm²), integrated to `accuracy` ([`measure`]'s are to 1e-6),
/// without [`measure`]'s mass properties, bounds and counts.
pub fn volume_area(k: &Kernel, b: &mut Body, accuracy: f64) -> Result<(f64, f64), BrepError> {
    let _stage = crate::cost::stage("query.volume_area");
    Ok((volume(k, b, accuracy)?, brep_area(k, b, accuracy)?))
}

pub(crate) fn volume(k: &Kernel, b: &mut Body, accuracy: f64) -> Result<f64, BrepError> {
    let mut stage = crate::cost::stage("query.volume");
    if let Some(s) = &mut stage { s.items(makepad_csg_brep::topology::brep::p1::faces(b, None).map_or(0, |f| f.len())); }
    let store = AttributeStore::default();
    let attrs = PropertyAttributes { store: &store, key_of: &|_| ObjectKey(0) };
    Ok(brep_volume(k, b, accuracy, &attrs)?)
}

/// What an edge's curve is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeShape {
    Line,
    Circle,
    Curve,
}

/// An edge with what selectors and tools ask of it.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeInfo {
    pub id: EdgeId,
    pub shape: EdgeShape,
    pub length: f64,
    pub start: [f64; 3],
    pub end: [f64; 3],
    pub mid: [f64; 3],
    /// Samples along it, ends included.
    pub points: Vec<[f64; 3]>,
    /// The solid's interior angle across it is under 180 degrees.
    pub convex: bool,
    /// Its two faces meet tangent: no visible edge.
    pub smooth: bool,
    /// The radius when `shape` is a circle arc.
    pub radius: Option<f64>,
}

fn arr(p: Point3) -> [f64; 3] {
    [p.x, p.y, p.z]
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The circle through three points in space: centre and radius.
fn circle3(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Option<([f64; 3], f64)> {
    let sub = |x: [f64; 3], y: [f64; 3]| [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
    let cross = |x: [f64; 3], y: [f64; 3]| [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
    let dot = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    let (u, v) = (sub(b, a), sub(c, a));
    let w = cross(u, v);
    let ww = dot(w, w);
    if ww < 1e-18 {
        return None;
    }
    let (uu, vv) = (dot(u, u), dot(v, v));
    let t = cross(w, u);
    let s = cross(v, w);
    let o = [0, 1, 2].map(|i| a[i] + (s[i] * uu + t[i] * vv) / (2.0 * ww));
    Some((o, dist(o, a)))
}

/// Edge `id` at `n` + 1 even steps of its curve's parameter, ends included; None for an edge
/// without a curve.
pub fn sampled(k: &Kernel, b: &Body, id: EdgeId, n: usize) -> Result<Option<Vec<[f64; 3]>>, BrepError> {
    let range = edge_parameter_range(b, id)?;
    let Some(curve) = edge::curve(b, id)? else { return Ok(None) };
    let (lo, hi) = (range.min(), range.max());
    let mut points = Vec::with_capacity(n + 1);
    for i in 0..=n {
        points.push(arr(curve.evaluate_point(k, lo + (hi - lo) * i as f64 / n as f64)?));
    }
    Ok(Some(points))
}

/// The least distance between edges `a` and `b` of the body, on their exact curves: from the
/// nearest of 65 x 65 samples (and the next seven pairs), minimised in both parameters by
/// turns, each a golden section over the samples' cells either side, until a turn gains under
/// 1e-13 mm (to well within 1e-9). None for an edge without a curve.
pub fn least_distance(k: &Kernel, b: &Body, a: EdgeId, c: EdgeId) -> Result<Option<f64>, BrepError> {
    const N: usize = 64;
    let (Some(ca), Some(cc)) = (edge::curve(b, a)?, edge::curve(b, c)?) else { return Ok(None) };
    let (ra, rc) = (edge_parameter_range(b, a)?, edge_parameter_range(b, c)?);
    let (ia, ic) = ((ra.min(), ra.max()), (rc.min(), rc.max()));
    let at = |i: (f64, f64), j: usize| i.0 + (i.1 - i.0) * j as f64 / N as f64;
    let pa = (0..=N).map(|j| ca.evaluate_point(k, at(ia, j))).collect::<Result<Vec<_>, _>>()?;
    let pc = (0..=N).map(|j| cc.evaluate_point(k, at(ic, j))).collect::<Result<Vec<_>, _>>()?;
    let mut pairs: Vec<(f64, usize, usize)> = Vec::with_capacity((N + 1) * (N + 1));
    for (i, x) in pa.iter().enumerate() {
        for (j, y) in pc.iter().enumerate() {
            pairs.push((x.distance(*y), i, j));
        }
    }
    pairs.sort_by(|p, q| p.0.total_cmp(&q.0));
    let dist = |s: f64, t: f64| -> Result<f64, BrepError> { Ok(ca.evaluate_point(k, s)?.distance(cc.evaluate_point(k, t)?)) };
    // the least of f over [lo, hi], by golden section to the parameter's rounding
    let golden = |lo: f64, hi: f64, f: &dyn Fn(f64) -> Result<f64, BrepError>| -> Result<f64, BrepError> {
        let (mut a, mut b) = (lo, hi);
        for _ in 0..200 {
            if b - a <= 1e-15 * (1.0 + a.abs().max(b.abs())) {
                break;
            }
            let (m1, m2) = (a + (b - a) * 0.381_966_011_250_105_1, b - (b - a) * 0.381_966_011_250_105_1);
            if f(m1)? <= f(m2)? {
                b = m2;
            } else {
                a = m1;
            }
        }
        Ok(0.5 * (a + b))
    };
    let mut least = f64::MAX;
    for &(_, i, j) in pairs.iter().take(8) {
        let (lo_a, hi_a) = (at(ia, i.saturating_sub(1)), at(ia, (i + 1).min(N)));
        let (lo_c, hi_c) = (at(ic, j.saturating_sub(1)), at(ic, (j + 1).min(N)));
        let (mut s, mut t) = (at(ia, i), at(ic, j));
        let mut d = dist(s, t)?;
        for _ in 0..500 {
            s = golden(lo_a, hi_a, &|x| dist(x, t))?;
            t = golden(lo_c, hi_c, &|y| dist(s, y))?;
            let next = dist(s, t)?;
            let gain = d - next;
            d = d.min(next);
            if gain < 1e-13 {
                break;
            }
        }
        least = least.min(d);
    }
    Ok(Some(least))
}

/// How wide the narrowest face beside `edges` is: the least distance, across a face of one of
/// them, from it to an edge of that face that touches none of them ([`least_distance`], on the
/// exact curves). A step 3 mm high beside an edge: 3. None when no face has such an edge.
pub fn face_width_beside(k: &Kernel, b: &Body, edges: &[EdgeId]) -> Result<Option<f64>, BrepError> {
    width_on(k, b, edges, None)
}

/// The same measurement restricted to a side consumed by a chamfer.
pub(crate) fn width_on(k: &Kernel, b: &Body, edges: &[EdgeId], side: Option<(EdgeId, FaceId)>) -> Result<Option<f64>, BrepError> {
    let ends = |e: EdgeId| -> Result<Vec<makepad_csg_brep::topology::VertexId>, BrepError> {
        Ok(edge::vertices(b, e, None)?.into_iter().flatten().collect())
    };
    let mut picked_ends = Vec::new();
    for &e in edges {
        picked_ends.extend(ends(e)?);
    }
    let all: Vec<EdgeId> = b.edges().ids().collect();
    let mut narrowest: Option<f64> = None;
    for &p in edges {
        for face in edge::faces(b, p, None)? {
            if side.is_some_and(|pair| pair != (p, face)) { continue; }
            for &q in &all {
                if edges.contains(&q) || ends(q)?.iter().any(|v| picked_ends.contains(v)) || !edge::faces(b, q, None)?.contains(&face) {
                    continue;
                }
                if let Some(d) = least_distance(k, b, p, q)? {
                    narrowest = Some(narrowest.map_or(d, |n: f64| n.min(d)));
                }
            }
        }
    }
    Ok(narrowest)
}

/// The largest distance (mm) between face `f`'s surface evaluated along edge `e`'s UV trim
/// curve(s) on `f` and edge `e`'s 3D curve, sampled across every knot span of each trim.
/// Returns `None` when no trim curve on `(e, f)` can be evaluated (the caller then falls back
/// to its assumed fit tolerance).
pub(crate) fn trim_gap(k: &Kernel, b: &Body, e: EdgeId, f: FaceId) -> Option<f64> {
    use makepad_csg_brep::math::Point2;
    use makepad_csg_brep::topology::edgeuse::p1 as eu1;

    let c3 = edge::curve(b, e).ok()??;
    let ivl3 = edge::interval(b, e).ok()?;
    let surf = b.face(f).ok()?.surface.as_ref()?;
    let (lo3, hi3) = (ivl3.min(), ivl3.max());
    if !(lo3.is_finite() && hi3.is_finite() && hi3 > lo3) {
        return None;
    }

    let p0 = c3.evaluate_point(k, lo3).ok()?;
    let p1 = c3.evaluate_point(k, hi3).ok()?;
    let ab = p1 - p0;
    let len2 = ab.dot(ab);
    let straight = len2 > 1e-24
        && (1..8).all(|i| {
            let t = lo3 + (hi3 - lo3) * i as f64 / 8.0;
            c3.evaluate_point(k, t).is_ok_and(|q| {
                let s = ((q - p0).dot(ab) / len2).clamp(0.0, 1.0);
                q.distance(p0 + ab * s) < 1e-12
            })
        });

    const N: usize = 64;
    let samples_3d: Vec<Point3> = if straight {
        Vec::new()
    } else {
        (0..=N)
            .map(|i| c3.evaluate_point(k, lo3 + (hi3 - lo3) * i as f64 / N as f64))
            .collect::<Result<Vec<_>, _>>()
            .ok()?
    };

    let golden = |ps: Point3, mut a: f64, mut c: f64| -> Option<f64> {
        for _ in 0..80 {
            if c - a <= 1e-14 * (1.0 + a.abs().max(c.abs())) {
                break;
            }
            let m1 = a + (c - a) * 0.381_966_011_250_105_1;
            let m2 = c - (c - a) * 0.381_966_011_250_105_1;
            let d1 = ps.distance(c3.evaluate_point(k, m1).ok()?);
            let d2 = ps.distance(c3.evaluate_point(k, m2).ok()?);
            if d1 <= d2 {
                c = m2;
            } else {
                a = m1;
            }
        }
        Some(ps.distance(c3.evaluate_point(k, 0.5 * (a + c)).ok()?))
    };

    let dist_to_c3 = |ps: Point3| -> Option<f64> {
        if straight {
            let s = ((ps - p0).dot(ab) / len2).clamp(0.0, 1.0);
            return Some(ps.distance(p0 + ab * s));
        }
        let (best_i, _) = samples_3d
            .iter()
            .enumerate()
            .map(|(i, q)| (i, ps.distance(*q)))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let at = |j: usize| lo3 + (hi3 - lo3) * j as f64 / N as f64;
        // On a closed (or nearly closed) edge, sample 0 and sample N coincide or lie close, so
        // picking either end must refine both [0, 1] and [N-1, N] rather than only one side.
        let mut best = golden(ps, at(best_i.saturating_sub(1)), at((best_i + 1).min(N)))?;
        if best_i == 0 {
            best = best.min(golden(ps, at(N - 1), at(N))?);
        } else if best_i == N {
            best = best.min(golden(ps, at(0), at(1))?);
        }
        Some(best.min(ps.distance(p0)).min(ps.distance(p1)))
    };

    let mut max_gap: Option<f64> = None;
    for &eu in &b.edge(e).ok()?.edgeuses {
        let Ok(Some(fu)) = eu1::faceuse(b, eu) else { continue };
        if b.faceuse(fu).ok()?.face != Some(f) {
            continue;
        }
        let Some(uvc) = b.edgeuse(eu).ok()?.uv_trim_curve.as_ref() else { continue };
        let uivl = uvc.natural_interval();
        let knots = uvc
            .knots(k, Some(&uivl))
            .map(|(ks, _)| ks)
            .ok()
            .filter(|ks| ks.len() >= 2)
            .unwrap_or_else(|| vec![uivl.min(), uivl.max()]);
        for pair in knots.windows(2) {
            let (a, b_end) = (pair[0], pair[1]);
            if !(b_end > a) {
                continue;
            }
            for frac in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let tu = a + (b_end - a) * frac;
                let uv = uvc.evaluate_point(k, tu).ok()?;
                let ps = surf.evaluate_point(k, Point2::new(uv.x, uv.y)).ok()?;
                let d = dist_to_c3(ps)?;
                if !d.is_finite() {
                    return None;
                }
                max_gap = Some(max_gap.map_or(d, |g| g.max(d)));
            }
        }
    }
    max_gap
}

/// Segments an edge's outline takes ([`sampled`]) when it is not a line.
pub const OUTLINE: usize = 96;

/// Every edge of the body, sampled.
pub fn edges(k: &Kernel, b: &mut Body) -> Result<Vec<EdgeInfo>, BrepError> {
    const SAMPLES: usize = 8;
    let ids = makepad_csg_brep::topology::brep::p1::edges(b, None)?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let Some(points) = sampled(k, b, id, SAMPLES)? else { continue };
        let length = makepad_csg_brep::mass::integrator::properties::edge_length(k, b, id, ACCURACY)?;
        if length < 1e-9 {
            continue;
        }
        let span = dist(points[0], points[SAMPLES]);
        let straight = points.iter().all(|p| {
            let t = (0..3).map(|i| (p[i] - points[0][i]) * (points[SAMPLES][i] - points[0][i])).sum::<f64>() / span.max(1e-12).powi(2);
            let q = [0, 1, 2].map(|i| points[0][i] + (points[SAMPLES][i] - points[0][i]) * t);
            dist(*p, q) < 1e-6
        }) && span > 1e-9;
        let (shape, radius) = if straight {
            (EdgeShape::Line, None)
        } else {
            match circle3(points[0], points[SAMPLES / 3], points[2 * SAMPLES / 3]) {
                Some((o, r)) if points.iter().all(|p| (dist(*p, o) - r).abs() < 1e-5 * r.max(1.0)) => (EdgeShape::Circle, Some(r)),
                _ => (EdgeShape::Curve, None),
            }
        };
        let (convex, smooth) = crate::tess::edge_is_convex(k, b, id)?;
        out.push(EdgeInfo { id, shape, length, start: points[0], end: points[SAMPLES], mid: points[SAMPLES / 2], points, convex, smooth, radius });
    }
    Ok(out)
}

/// A face with what tools ask of it.
#[derive(Clone, Debug, PartialEq)]
pub struct FaceInfo {
    pub id: FaceId,
    pub kind: &'static str,
    pub area: f64,
    pub centroid: [f64; 3],
    /// The outward normal when the face is flat.
    pub normal: Option<[f64; 3]>,
}

/// Every face of the body.
pub fn faces(k: &Kernel, b: &mut Body) -> Result<Vec<FaceInfo>, BrepError> {
    let ids = makepad_csg_brep::topology::brep::p1::faces(b, None)?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let (area, centroid) = makepad_csg_brep::mass::integrator::properties::face_centroid(k, b, id, DISPLAY_ACCURACY)?;
        let (kind, normal) = crate::tess::face_kind(k, b, id)?;
        out.push(FaceInfo { id, kind, area, centroid: arr(centroid), normal });
    }
    Ok(out)
}

/// The triangle of `mesh` nearest `p` (`tri_face`: each triangle's face): that face, and how
/// far `p` is from it. O(triangles), most rejected by their box.
pub fn nearest_face(mesh: &makepad_csg_graph::TriMesh, tri_face: &[u32], p: [f64; 3]) -> Option<(u32, f64)> {
    nearest_where(mesh, tri_face, p, |_| true)
}

/// [`nearest_face`] among the triangles of the faces `keep` takes.
pub fn nearest_where(mesh: &makepad_csg_graph::TriMesh, tri_face: &[u32], p: [f64; 3], keep: impl Fn(u32) -> bool) -> Option<(u32, f64)> {
    let v = |i: u32| {
        let q = mesh.vertices[i as usize];
        [q.x, q.y, q.z]
    };
    let mut best: Option<(u32, f64)> = None;
    let mut reach = f64::MAX;
    for (t, tri) in mesh.triangles.iter().enumerate() {
        let Some(&face) = tri_face.get(t) else { continue };
        if !keep(face) {
            continue;
        }
        let (a, b, c) = (v(tri[0]), v(tri[1]), v(tri[2]));
        if (0..3).any(|i| p[i] < a[i].min(b[i]).min(c[i]) - reach || p[i] > a[i].max(b[i]).max(c[i]) + reach) {
            continue;
        }
        let d = dist(p, on_triangle(p, a, b, c));
        if d < reach {
            reach = d;
            best = Some((face, d));
        }
    }
    best
}

/// The point of segment `ab` nearest `p`.
pub fn on_segment(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len2 = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
    let u = if len2 > 0.0 { (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1] + (p[2] - a[2]) * ab[2]) / len2).clamp(0.0, 1.0) } else { 0.0 };
    [0, 1, 2].map(|i| a[i] + ab[i] * u)
}

/// The point of triangle `abc` nearest `p` (by its Voronoi regions).
pub fn on_triangle(p: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> [f64; 3] {
    let sub = |x: [f64; 3], y: [f64; 3]| [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
    let dot = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    let at = |u: f64, w: f64| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * u + (c[i] - a[i]) * w);
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return at(d1 / (d1 - d3), 0.0);
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return at(0.0, d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return [0, 1, 2].map(|i| b[i] + (c[i] - b[i]) * w);
    }
    let denom = 1.0 / (va + vb + vc);
    at(vb * denom, vc * denom)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::{self, new_kernel};
    use makepad_csg_brep::geom::{attribute::ObjectKey, object::ObjectRef};
    use makepad_csg_brep::math::Point2;
    use makepad_csg_brep::nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData};
    use makepad_csg_brep::surface::surface::{Surface, SurfaceKind};
    use makepad_csg_brep::topology::{brep::{p1 as brep1, p2 as brep2}, edgeuse::p1 as eu1};

    #[test]
    fn closed_rim_trim_gap_matches_dense_distance_at_both_ends() {
        let mut k = new_kernel();
        // Drill a perpendicular blind hole (producing an exact closed circular rim), then
        // hold the flat +X wall as a degree-1x1 bilinear B-spline surface with regenerated
        // UV trims (same closed-rim geometry as an imported flat-spline STEP body with Hole).
        let stock = ops::make_box(&mut k, [40.0, 80.0, 40.0]).unwrap();
        let mut body = ops::hole(&mut k, stock, makepad_csg_graph::HoleKind::Simple, 4.0, Some(5.0), &[[20.0, 0.0, 0.0]], [-1.0, 0.0, 0.0]).unwrap();
        let plus_x = brep1::faces(&body, None)
            .unwrap()
            .into_iter()
            .find(|&f| crate::tess::face_kind(&k, &mut body, f).ok().and_then(|(_, n)| n).is_some_and(|n| n[0] > 0.99))
            .expect("+X face");
        let spline = BSplineSurface::create_canonical(&CanonicalSurfaceData {
            u_degree: 1,
            v_degree: 1,
            control_points: &[
                Point3::new(20.0, -41.0, -21.0),
                Point3::new(20.0, -41.0, 21.0),
                Point3::new(20.0, 41.0, -21.0),
                Point3::new(20.0, 41.0, 21.0),
            ],
            weights: None,
            u_knots: &[0.0, 1.0],
            v_knots: &[0.0, 1.0],
            u_multiplicities: &[2, 2],
            v_multiplicities: &[2, 2],
            form: Default::default(),
            knot_type: Default::default(),
            uv_domain: None,
        })
        .unwrap();
        {
            let mut state = brep2::ArenaNotifyState::new(&body);
            let mut env = state.env(None);
            let _ = brep2::replace_surface(
                &k,
                &mut body,
                &mut env,
                plus_x,
                Surface::from(spline),
                ObjectRef { type_code: 0, key: ObjectKey(0) },
                brep2::OldSurface::Delete,
                true,
            )
            .unwrap();
        }
        let _ = volume_area(&k, &mut body, 1e-9).unwrap();

        // Locate the closed circular rim edge on the non-plane flat +X face.
        let mut checked = 0usize;
        let faces = brep1::faces(&body, None).unwrap();
        let edges = brep1::edges(&body, None).unwrap();
        for f in faces {
            let is_plane = body.face(f).unwrap().surface.as_ref().is_some_and(|s| matches!(s.kind(), SurfaceKind::Plane(_)));
            if is_plane { continue; }
            let (_, normal) = crate::tess::face_kind(&k, &mut body, f).unwrap();
            if normal.is_none() { continue; }
            for &e in &edges {
                if !crate::names::edge_faces(&body, e).unwrap().contains(&f) { continue; }
                let c3 = edge::curve(&body, e).unwrap().unwrap();
                let ivl3 = edge::interval(&body, e).unwrap();
                let (lo3, hi3) = (ivl3.min(), ivl3.max());
                let p0 = c3.evaluate_point(&k, lo3).unwrap();
                let p1 = c3.evaluate_point(&k, hi3).unwrap();
                if p0.distance(p1) >= 1e-7 { continue; }

                // Independent dense ground truth: 1,025 points per trim span against 1,025
                // samples of c3, refining both ends when the nearest sample lies at an end.
                const M: usize = 1024;
                let c3_pts: Vec<Point3> = (0..=M)
                    .map(|i| c3.evaluate_point(&k, lo3 + (hi3 - lo3) * i as f64 / M as f64).unwrap())
                    .collect();
                let golden = |ps: Point3, mut a: f64, mut c: f64| -> f64 {
                    for _ in 0..90 {
                        if c - a <= 1e-15 * (1.0 + a.abs().max(c.abs())) { break; }
                        let m1 = a + (c - a) * 0.381_966_011_250_105_1;
                        let m2 = c - (c - a) * 0.381_966_011_250_105_1;
                        if ps.distance(c3.evaluate_point(&k, m1).unwrap()) <= ps.distance(c3.evaluate_point(&k, m2).unwrap()) {
                            c = m2;
                        } else {
                            a = m1;
                        }
                    }
                    ps.distance(c3.evaluate_point(&k, 0.5 * (a + c)).unwrap())
                };
                let surf = body.face(f).unwrap().surface.as_ref().unwrap();
                let mut dense = 0.0_f64;
                let mut dense_at_trim_samples = 0.0_f64;
                for &eu in &body.edge(e).unwrap().edgeuses {
                    let Ok(Some(fu)) = eu1::faceuse(&body, eu) else { continue };
                    if body.faceuse(fu).unwrap().face != Some(f) { continue; }
                    let Some(uvc) = body.edgeuse(eu).unwrap().uv_trim_curve.as_ref() else { continue };
                    let uivl = uvc.natural_interval();
                    let knots = uvc.knots(&k, Some(&uivl)).map(|(ks, _)| ks).unwrap_or_else(|_| vec![uivl.min(), uivl.max()]);
                    for pair in knots.windows(2) {
                        let (a, b_end) = (pair[0], pair[1]);
                        if !(b_end > a) { continue; }
                        for i in 0..=1024 {
                            let tu = a + (b_end - a) * i as f64 / 1024.0;
                            let uv = uvc.evaluate_point(&k, tu).unwrap();
                            let ps = surf.evaluate_point(&k, Point2::new(uv.x, uv.y)).unwrap();
                            let at = |j: usize| lo3 + (hi3 - lo3) * j as f64 / M as f64;
                            let (best_i, _) = c3_pts.iter().enumerate().map(|(j, q)| (j, ps.distance(*q))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
                            let mut d = golden(ps, at(best_i.saturating_sub(1)), at((best_i + 1).min(M)));
                            if best_i <= 1 || best_i + 1 >= M {
                                d = d.min(golden(ps, at(0), at(2))).min(golden(ps, at(M - 2), at(M)));
                            }
                            let dd = d.min(ps.distance(p0)).min(ps.distance(p1));
                            dense = dense.max(dd);
                            if i % 256 == 0 {
                                dense_at_trim_samples = dense_at_trim_samples.max(dd);
                            }
                        }
                    }
                }

                let got = trim_gap(&k, &body, e, f).expect("closed rim trim_gap");
                assert!(
                    dense < 1e-4,
                    "expected a tight closed rim (got dense {dense:.6e})"
                );
                assert!(
                    (got - dense_at_trim_samples).abs() <= 1e-12,
                    "closed rim trim_gap {got:.6e} vs dense at trim samples {dense_at_trim_samples:.6e} (diff {:+.3e})",
                    got - dense_at_trim_samples
                );
                assert!(
                    got >= dense - 1e-12 && got <= dense + 1e-9,
                    "closed rim trim_gap {got:.6e} vs 1025-pt dense {dense:.6e} (diff {:+.3e})",
                    got - dense
                );
                checked += 1;
            }
        }
        assert_eq!(checked, 1, "expected exactly one closed hole rim on the flat spline +X wall");
    }
}
