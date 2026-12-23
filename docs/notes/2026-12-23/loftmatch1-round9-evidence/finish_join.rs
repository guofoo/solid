//! Operations which need the source mesh to resolve a remembered pick.
mod rails;

use crate::{
    display::{cross, dot, sub, unit},
    mesh_engine::push,
    placement_from_matrix, BuildError, FacePick, P3,
};
use makepad_csg_cad as cad;
use makepad_csg_graph::{BoolMode, Graph, NodeId, Op, Open};
use makepad_csg_mesh::TriMesh;
use std::sync::Arc;

// Older point-only holes followed a small change in stock thickness along their drill axis.
// The historical 8-to-12 mm symmetric plate edit moves either surface by two millimetres.
pub(super) const DRILL_AXIAL_TOLERANCE: f64 = 2.0;
// A legacy blind bore can start inside thickened stock. Its former floor must be
// in the same continuous material up to the new entry, at most 10 mm away.
pub(super) const DRILL_INSIDE_TOLERANCE: f64 = 10.0;

pub(super) fn normal(pick: FacePick) -> Result<P3, BuildError> {
    if !pick.point.iter().all(|x| x.is_finite()) {
        return Err(BuildError::new("The face pick needs three finite coordinates."));
    }
    unit(pick.normal).ok_or_else(|| {
        BuildError::new(format!("The face needs a finite, nonzero normal (given {:?}).", pick.normal))
    })
}

// The nearest outward-facing hit along the drill axis. A zero-area facet has zero denominator.
fn entry_on_faces<I: Copy>(faces: impl Iterator<Item = (I, [P3; 3])>, p: P3, n: P3) -> Option<(I, FacePick)> {
    entry_in(faces,p,n,f64::NEG_INFINITY..=f64::INFINITY)
}

fn entry_in<I:Copy>(faces:impl Iterator<Item=(I,[P3;3])>,p:P3,n:P3,interval:std::ops::RangeInclusive<f64>) -> Option<(I,FacePick)> {
    faces.filter_map(|(id, [a, b, c])| {
        let face = cross(sub(b, a), sub(c, a));
        let denom = dot(face, n);
        if denom <= 0. { return None; }
        let t = dot(face, sub(a, p)) / denom;
        if !interval.contains(&t) { return None; }
        let hit = std::array::from_fn(|i| p[i] + t * n[i]);
        [(a, b), (b, c), (c, a)].iter().all(|&(x, y)| {
            dot(cross(sub(y, x), sub(hit, x)), face) >= -1e-12 * dot(face, face)
        }).then_some((t.abs(), id, hit, face))
    }).min_by(|a, b| a.0.total_cmp(&b.0))
        .and_then(|(_, id, point, face)| Some((id, FacePick { point, normal: unit(face)? })))
}

fn remembered_entry<I: Copy, T: Iterator<Item=(I,[P3;3])>>(faces:impl Fn()->T,p:P3,n:P3) -> Result<(I,FacePick),BuildError> {
    let hit = entry_on_faces(faces(),p,n)
        .ok_or_else(||BuildError::new("The hole axis no longer meets the body."))?;
    let gap = dot(sub(hit.1.point,p),n);
    if gap.abs() <= DRILL_AXIAL_TOLERANCE || (gap > 0. && gap <= DRILL_INSIDE_TOLERANCE
        && entry_in(faces(),p,n.map(|v|-v),-gap..=0.).is_none()) {
        return Ok(hit);
    }
    Err(BuildError::stale_pick("The face is no longer at the stored point. Pick it again."))
}

impl crate::Mesh {
    /// The connected face and surface entry reached by this remembered drill axis.
    pub fn hole_entry(&self, at: FacePick) -> Option<(u32, FacePick)> {
        remembered_entry(||self.face_triangles(), at.point, normal(at).ok()?).ok()
    }
}

pub(super) fn hole_start(mesh: &TriMesh, p: P3, n: P3) -> Result<FacePick, BuildError> {
    let faces = || mesh.triangles.iter().map(|tri| ((), tri.map(|i| {
        let v = mesh.vertices[i as usize];
        [v.x, v.y, v.z]
    })));
    remembered_entry(faces,p,n).map(|(_,hit)|hit)
}

impl crate::Solid {
    pub(crate) fn is_hole_row(&self) -> bool {
        let mut solid = self;
        while let Self::Tagged { solid: inner, .. } | Self::Placed { solid: inner, .. } = solid { solid = inner; }
        matches!(solid, Self::Holes { .. })
    }
}

pub(crate) fn copy_misses(entry: &crate::EntryName) -> BuildError {
    BuildError::new(format!(
        "{} does not land on the part. Move the seed hole, change the mirror plane or the pattern, or delete the repeat.",
        entry.subject()
    ))
}

pub(super) fn outer_face(mesh: &TriMesh, p: P3, n: P3) -> Result<(usize, FacePick), BuildError> {
    let h = dot(p, n);
    let hi = mesh.vertices.iter().map(|v| dot([v.x, v.y, v.z], n)).fold(f64::NEG_INFINITY, f64::max);
    // The hit came from display coordinates. Its uncertainty is local to this
    // supporting plane, independent of how far the body extends behind it.
    let eps = (2. * f64::from(f32::EPSILON) * (0..3).map(|i| (p[i] * n[i]).abs()).sum::<f64>()).max(1e-9);
    if (hi - h).abs() > eps {
        return Err(BuildError::new(format!("Only the outermost face can be opened. The picked plane is at {h:.3} mm and the outermost is at {hi:.3} mm along its normal.")));
    }
    let face = mesh.triangles.iter().enumerate().find_map(|(i, t)| {
        let corners = t.map(|i| {
            let v = mesh.vertices[i as usize];
            [v.x, v.y, v.z]
        });
        if corners.iter().any(|v| (dot(*v, n) - hi).abs() > eps) {
            return None;
        }
        let [a, b, c] = corners;
        let normal = unit(cross(sub(b, a), sub(c, a)))?;
        if dot(normal, n) < 1. - 1e-8 {
            return None;
        }
        [(a, b), (b, c), (c, a)]
            .iter()
            .all(|&(a, b)| {
                let d = sub(b, a);
                let offset = sub(p, a);
                let side = dot(cross(d, offset), n);
                side >= -8. * f64::EPSILON * dot(d, d)
            })
            .then(|| (i, FacePick { point: std::array::from_fn(|k| a[k] + ((b[k] - a[k]) + (c[k] - a[k])) / 3.), normal }))
    });
    // The f32 display hit may be just off the plane. Use the actual triangle's
    // supporting plane for the cut after the outermost and containment checks.
    face.ok_or_else(|| BuildError::new("There is no flat outer face at the picked point. Pick a flat outer face to open."))
}

/// A body taken somewhere else by a step of a construction (N-650, round 5 of `shellwalls1`):
/// the node of the body before the step, the matrix (3 rows of 4) that takes it there, and
/// whether that turns it ([`crate::finish_spread::FinishSpread::moved`]).
pub(super) type Moved = (NodeId, [[f64; 4]; 3], bool);

/// A Shell open at one flat face: turned so that the face looks up, shelled and turned back. Each
/// turn is listed in `moves`, the body it takes and where.
pub(super) fn open_shell(g: &mut Graph, source: NodeId, t: f64, n: P3, moves: &mut Vec<Moved>) -> Result<NodeId, BuildError> {
    if n[1].abs() == 1. && n[0] == 0. && n[2] == 0. {
        return push(
            g,
            Op::Shell { source, thickness: t, open: if n[1] > 0. { Open::Top } else { Open::Bottom }, cell: None },
        );
    }
    // The rows project onto the new basis. Row Y is the picked normal.
    let guide = if n[2].abs() < 0.9 { [0., 0., 1.] } else { [0., 1., 0.] };
    let x = unit(cross(n, guide)).expect("guide is not parallel to the normal");
    let basis = [x, n, cross(x, n)];
    let forward = basis.map(|[x, y, z]| [x, y, z, 0.]);
    let inverse = std::array::from_fn(|i| [basis[0][i], basis[1][i], basis[2][i], 0.]);
    let turn = |source, rotate| Op::Transform { source, rotate, at: [0.; 3], scale: [1.; 3] };
    let (there, back) = (placement_from_matrix(forward).1, placement_from_matrix(inverse).1);
    let aligned = push(g, turn(source, there))?;
    let shell = push(g, Op::Shell { source: aligned, thickness: t, open: Open::Top, cell: None })?;
    moves.push((source, crate::placement_matrix([0.; 3], there), true));
    moves.push((shell, crate::placement_matrix([0.; 3], back), true));
    push(g, turn(shell, back))
}

fn segments(c: &cad::EdgeChain) -> impl Iterator<Item = (P3, P3)> + '_ {
    c.points
        .iter()
        .zip(c.points.iter().cycle().skip(1))
        .take(c.segment_normals.len())
        .map(|(a, b)| ([a.x, a.y, a.z], [b.x, b.y, b.z]))
}
fn distance(c: &cad::EdgeChain, p: P3) -> f64 {
    segments(c)
        .map(|(a, b)| {
            let ab = sub(b, a);
            let ap = sub(p, a);
            let k = (dot(ap, ab) / dot(ab, ab)).clamp(0., 1.);
            let d = sub(ap, ab.map(|x| x * k));
            dot(d, d)
        })
        .fold(f64::INFINITY, f64::min)
}

// Intersect coplanar lines, then restrict the hit to the forward ray and finite segment.
fn ray_hits_segment(origin: P3, ray: P3, a: P3, b: P3) -> Option<f64> {
    let segment = sub(b, a);
    let offset = sub(a, origin);
    let normal = cross(ray, segment);
    let denom = dot(normal, normal);
    if denom < 1e-20 || dot(offset, normal).abs() > 1e-6 * denom.sqrt() {
        return None;
    }
    let along_segment = dot(cross(offset, ray), normal) / denom;
    let along_ray = dot(cross(offset, segment), normal) / denom;
    ((0.0..=1.0).contains(&along_segment) && along_ray > 1e-8).then_some(along_ray)
}

// Distance across the adjoining face to the next sharp boundary. Both rays
// start inside a segment so that incident edges at its ends do not interfere.
fn fit(
    chains: &[cad::EdgeChain],
    chosen: &[bool],
    i: usize,
    size: f64,
    round: bool,
    stop: &dyn Fn() -> bool,
) -> Result<(), BuildError> {
    let c = &chains[i];
    let setback = if round { size * (0.5 * c.bend_deg.to_radians()).tan() } else { size };
    for ((start, end), &(n1, n2)) in segments(c).zip(&c.segment_normals) {
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        let Some(e) = unit(sub(end, start)) else { continue };
        let mid = std::array::from_fn(|k| (start[k] + end[k]) * 0.5);
        for ray in [cross([n1.x, n1.y, n1.z], e), cross(e, [n2.x, n2.y, n2.z])] {
            if let cad::EdgeShape::Circle { center, radius, .. } = &c.shape {
                let inward = sub([center.x, center.y, center.z], mid);
                // The fitted circle and the computed setback can round in opposite directions.
                if dot(inward, ray) > 0.99 * radius && setback >= radius * (1. - 1e-9) {
                    return Err(crate::finish_refusal::refusal(round, size, None, None));
                }
            }
            for (j, other) in chains.iter().enumerate().filter(|(j, _)| *j != i) {
                for (a, b) in segments(other) {
                    let Some(h) = ray_hits_segment(mid, ray, a, b) else { continue };
                    let limit = if chosen[j] { h / 2. } else { h };
                    if setback >= limit - 1e-9 {
                        return Err(crate::finish_refusal::refusal(round, size, None, None));
                    }
                }
            }
        }
    }
    Ok(())
}

// Recognize the six supporting planes on the built body, so placed boxes and
// rectangular extrusions get the same tangent spherical corner as a primitive.
fn rounded_box(g: &mut Graph, mesh: &TriMesh, chain: &cad::EdgeChain, r: f64) -> Result<Option<(NodeId, Vec<Moved>)>, BuildError> {
    let x = chain.n1;
    let y = chain.n2;
    if x.dot(y).abs() > 1e-10 {
        return Ok(None);
    }
    let axes = [x, y, x.cross(y).normalize()];
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for &idx in mesh.triangles.iter().flatten() {
        let p = mesh.vertices[idx as usize];
        for k in 0..3 {
            let h = p.dot(axes[k]);
            lo[k] = lo[k].min(h);
            hi[k] = hi[k].max(h);
        }
    }
    for i in 0..mesh.triangles.len() {
        let n = mesh.triangle_normal(i);
        let p = mesh.triangle_vertices(i).0;
        if !(0..3).any(|k| {
            let c = n.dot(axes[k]);
            c.abs() > 1. - 1e-12 && (p.dot(axes[k]) - if c > 0. { hi[k] } else { lo[k] }).abs() < 1e-7
        }) {
            return Ok(None);
        }
    }
    let size = std::array::from_fn(|k| hi[k] - lo[k]);
    let narrowest = size.into_iter().fold(f64::INFINITY, f64::min);
    if 2. * r >= narrowest - 1e-9 {
        return Err(crate::finish_refusal::refusal(true, r, None, None));
    }
    let at = (axes[0] * (hi[0] + lo[0]) + axes[1] * (hi[1] + lo[1]) + axes[2] * (hi[2] + lo[2])) * 0.5;
    let frame = [[x.x, y.x, axes[2].x, at.x], [x.y, y.y, axes[2].y, at.y], [x.z, y.z, axes[2].z, at.z]];
    // Prefer the identity frame for axis-aligned boxes. Rotation by 90 degrees
    // would introduce roundoff in faces that originally lay exactly on an axis.
    let (size, at, rotate) = if axes.iter().all(|v| [v.x, v.y, v.z].iter().any(|c| c.abs() == 1.)) {
        let bb = mesh.bounding_box();
        let extent = bb.max - bb.min;
        let center = bb.min + extent * 0.5;
        ([extent.x, extent.y, extent.z], [center.x, center.y, center.z], [0.; 3])
    } else {
        let (at, rotate) = placement_from_matrix(frame);
        (size, at, rotate)
    };
    let body = push(g, Op::Box { size, radius: r })?;
    if at == [0.; 3] && rotate == [0.; 3] {
        return Ok(Some((body, Vec::new())));
    }
    // Built about the origin and put where the stock stands: its corners are worked out again there.
    let moved = vec![(body, crate::placement_matrix(at, rotate), rotate != [0.; 3])];
    Ok(Some((push(g, Op::Transform { source: body, at, rotate, scale: [1.; 3] })?, moved)))
}

// Boolean meshes can retain unused cutter vertices. Only triangle corners
// contribute to the body's bounds.
fn surface_bounds(mesh: &TriMesh) -> (P3, P3) {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for &index in mesh.triangles.iter().flatten() {
        let v = mesh.vertices[index as usize];
        for (axis, value) in [v.x, v.y, v.z].into_iter().enumerate() {
            lo[axis] = lo[axis].min(value);
            hi[axis] = hi[axis].max(value);
        }
    }
    (lo, hi)
}

pub(super) struct BlendStep {
    pub(super) mode: BoolMode,
    pub(super) stock: NodeId,
    pub(super) tools: Vec<NodeId>,
    pub(super) result: NodeId,
}

pub(super) struct Blend {
    rails: Vec<rails::End>,
    pub(super) node: NodeId,
    pub(super) uncertain: bool,
    pub(super) steps: Vec<BlendStep>,
    pub(super) chains: Vec<cad::EdgeChain>,
    /// Every body a step of the blend took somewhere else, and where (N-650, round 5).
    pub(super) moves: Vec<Moved>,
}

impl Blend {
    pub(super) fn extended(&self) -> bool { self.rails.iter().any(|end| end.advance > 1e-7) }
}

pub(super) fn mesh_finish_error(message: String) -> BuildError {
    BuildError {
        kind: crate::BuildErrorKind::MeshFinish,
        ..BuildError::new(message)
    }
}

fn point_triangle_dist2(p: P3, a: P3, b: P3, c: P3) -> f64 {
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0. && d2 <= 0. {
        return dot(ap, ap);
    }
    let bp = sub(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0. && d4 <= d3 {
        return dot(bp, bp);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0. && d1 >= 0. && d3 <= 0. {
        let v = d1 / (d1 - d3);
        let d = sub(p, [a[0] + v * ab[0], a[1] + v * ab[1], a[2] + v * ab[2]]);
        return dot(d, d);
    }
    let cp = sub(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0. && d5 <= d6 {
        return dot(cp, cp);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0. && d2 >= 0. && d6 <= 0. {
        let w = d2 / (d2 - d6);
        let d = sub(p, [a[0] + w * ac[0], a[1] + w * ac[1], a[2] + w * ac[2]]);
        return dot(d, d);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0. && (d4 - d3) >= 0. && (d5 - d6) >= 0. {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        let d = sub(
            p,
            [b[0] + w * (c[0] - b[0]), b[1] + w * (c[1] - b[1]), b[2] + w * (c[2] - b[2])],
        );
        return dot(d, d);
    }
    let denom = 1. / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    let q = [a[0] + ab[0] * v + ac[0] * w, a[1] + ab[1] * v + ac[1] * w, a[2] + ab[2] * v + ac[2] * w];
    let d = sub(p, q);
    dot(d, d)
}

fn mesh_distance_below(mesh: &TriMesh, p: P3, limit: f64) -> bool {
    let limit2 = limit * limit;
    for t in &mesh.triangles {
        let [a, b, c] = t.map(|i| {
            let v = mesh.vertices[i as usize];
            [v.x, v.y, v.z]
        });
        let mut outside = false;
        for k in 0..3 {
            let lo = a[k].min(b[k]).min(c[k]);
            let hi = a[k].max(b[k]).max(c[k]);
            if p[k] < lo - limit || p[k] > hi + limit {
                outside = true;
                break;
            }
        }
        if outside {
            continue;
        }
        if point_triangle_dist2(p, a, b, c) < limit2 {
            return true;
        }
    }
    false
}

fn chain_still_on_mesh(mesh: &TriMesh, c: &cad::EdgeChain, size: f64, round: bool) -> bool {
    let mut segs = Vec::with_capacity(c.segment_normals.len());
    let mut total = 0.;
    for ((a, b), &(n1, n2)) in segments(c).zip(&c.segment_normals) {
        let d = sub(b, a);
        let len = dot(d, d).sqrt();
        if len <= 1e-12 {
            continue;
        }
        let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.5 * (a[2] + b[2])];
        let s_mid = total + 0.5 * len;
        total += len;
        segs.push((mid, s_mid, n1, n2));
    }
    if segs.is_empty() {
        return false;
    }
    let setback = if round { size * (0.5 * c.bend_deg.to_radians()).tan() } else { size };
    let interior: Vec<_> = if c.closed {
        segs.iter().collect()
    } else {
        let margin = (0.5 * setback).min(0.25 * total);
        let kept: Vec<_> = segs
            .iter()
            .filter(|(_, s, _, _)| *s >= margin && *s <= total - margin)
            .collect();
        if kept.is_empty() {
            let target = 0.5 * total;
            let best = segs
                .iter()
                .min_by(|a, b| (a.1 - target).abs().total_cmp(&(b.1 - target).abs()))
                .unwrap();
            vec![best]
        } else {
            kept
        }
    };
    let n = interior.len();
    let sample_count = n.min(16);
    for k in 0..sample_count {
        let idx = if sample_count == 1 {
            0
        } else {
            k * (n - 1) / (sample_count - 1)
        };
        let &(mid, _, n1, n2) = interior[idx];
        let local_bend = n1.dot(n2).clamp(-1., 1.).acos();
        let bend = if local_bend > 1e-4 { local_bend } else { c.bend_deg.to_radians() };
        let half = 0.5 * bend;
        let expected = if round {
            size * (1. / half.cos().max(1e-6) - 1.)
        } else {
            size * half.sin()
        };
        // Refuse only on a measure (N-511, N-585, N-602): keep the threshold strictly
        // under the expected setback at every size and above the triangle noise floor.
        // Scale the floor by the body's own span so translating the part does not change
        // the answer (Law A1 (c)), with a 2e-15 * coord floor (~14x measured 1-ULP
        // coordinate rounding) for bodies placed far past 5000x their span.
        let bb = mesh.bounding_box();
        let span = (bb.max.x - bb.min.x)
            .max(bb.max.y - bb.min.y)
            .max(bb.max.z - bb.min.z)
            .max(1.);
        let coord = mid[0].abs().max(mid[1].abs()).max(mid[2].abs()).max(1.);
        let noise = (1e-11 * span).max(2e-15 * coord);
        let thresh = (0.05 * expected).min(1e-2);
        if thresh <= noise {
            continue;
        }
        if mesh_distance_below(mesh, mid, thresh) {
            return true;
        }
    }
    false
}

/// Signed volume of `mesh` about `origin`, together with the sum of absolute tetrahedron
/// terms (`abs_sum / 6`) that bounds its floating-point cancellation noise (Law A1 (c), N-602).
pub(super) fn volume_about(mesh: &TriMesh, origin: makepad_csg_math::Vec3d) -> (f64, f64) {
    let mut sum = 0.0;
    let mut abs_sum = 0.0;
    for t in &mesh.triangles {
        let [a, b, c] = t.map(|i| mesh.vertices[i as usize] - origin);
        let term = a.dot((b - a).cross(c - a));
        sum += term;
        abs_sum += term.abs();
    }
    (sum / 6.0, abs_sum / 6.0)
}

/// Center of `mesh`'s axis-aligned bounding box, used as a shared local origin for all
/// operands of a finish step.
pub(super) fn bbox_mid(mesh: &TriMesh) -> makepad_csg_math::Vec3d {
    let bb = mesh.bounding_box();
    (bb.min + bb.max) * 0.5
}

/// Check (A): a triangle finish is shown only if the result is a closed manifold body
/// with the new rails reaching their trims and no unchanged selected chain.
pub(super) fn check_blend_body(
    result: &TriMesh,
    blend: &Blend,
    size: f64,
    round: bool,
) -> Result<(), BuildError> {
    let tool = if round { "fillet" } else { "chamfer" };
    if !crate::shell::closed(result) {
        return Err(mesh_finish_error(format!(
            "The {size} mm {tool} could not be closed as a solid body."
        )));
    }
    if !blend.rails.iter().all(|rail| rail.complete(result, size)) {
        return Err(crate::finish_refusal::refusal(round, size, None, None));
    }
    for c in &blend.chains {
        if chain_still_on_mesh(result, c, size, round) {
            return Err(mesh_finish_error(format!(
                "The {size} mm {tool} did not change one of the selected edges."
            )));
        }
    }
    Ok(())
}

pub(super) fn check_blend_bounds(source: &TriMesh, result: &TriMesh, size: f64, round: bool) -> Result<P3, BuildError> {
    let (lo, hi) = surface_bounds(source);
    let (new_lo, new_hi) = surface_bounds(result);
    for axis in 0..3 {
        let tolerance = 1e-8 * (hi[axis] - lo[axis]).max(1.);
        if new_lo[axis] < lo[axis] - tolerance || new_hi[axis] > hi[axis] + tolerance {
            return Err(crate::finish_refusal::refusal(round, size, None, None));
        }
    }
    Ok(std::array::from_fn(|i| (lo[i]-new_lo[i]).abs() + (hi[i]-new_hi[i]).abs()))
}

/// The picks of a finish on a body that holds a Loft, each carried where it lay on a side edge
/// of the Loft as it was joined before N-467 and lies on no sharp edge of `mesh` now
/// (`loft_before`, law J (c)). A pick that lies on an edge is kept as it is, and so is every pick
/// of a body without a Loft.
pub(super) fn carried_picks(g: &Graph, source: NodeId, mesh: &TriMesh, body: &crate::Solid, picks: &[P3], stop: &dyn Fn() -> bool) -> Vec<P3> {
    if picks.is_empty() || !crate::loft_before::holds_loft(body) {
        return picks.to_vec();
    }
    let chains = crate::topology::sharp_chains(mesh, crate::topology::rounded_box_node(g, source).is_some());
    let tolerance = crate::display::mesh_pick_tolerance(mesh);
    let on_edge = |p: P3| chains.iter().any(|c| distance(c, p) <= tolerance.powi(2));
    picks.iter().map(|&p| {
        if on_edge(p) { return p; }
        crate::loft_before::carried(body, p, stop).filter(|&q| on_edge(q)).unwrap_or(p)
    }).collect()
}

/// The second result says whether the finish needs a shape allowance
/// beyond its facets. A native round box is sampled directly. Parallel
/// fillets on a plain box run between square ends, with constant section
/// r²(1-π/4). Neither has a setback, tangent-run or end ambiguity.
pub(super) fn blend(
    g: &mut Graph,
    source: NodeId,
    mesh: &TriMesh,
    picks: &[P3],
    size: f64,
    round: bool,
    stop: &dyn Fn() -> bool,
    joined_round: bool,
) -> Result<Blend, BuildError> {
    let what = if round { "fillet" } else { "chamfer" };
    let bb = mesh.bounding_box();
    let diagonal = (bb.max - bb.min).length();
    if size > diagonal {
        return Err(crate::finish_refusal::refusal(round, size, None, None));
    }
    let chains = crate::topology::sharp_chains(mesh, crate::topology::rounded_box_node(g, source).is_some());
    let chains = if picks.is_empty() { chains } else { chains.into_iter().flat_map(rails::polygon).collect() };
    if chains.is_empty() {
        return Err(BuildError::new(format!("There are no sharp edges for a {size} mm {what}.")));
    }
    let mut chosen = vec![picks.is_empty(); chains.len()];
    let tolerance = crate::display::mesh_pick_tolerance(mesh);
    for p in picks {
        let (i, distance2) = chains
            .iter()
            .enumerate()
            .map(|(i, c)| (i, distance(c, *p)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        if distance2 > tolerance.powi(2) {
            return Err(BuildError::stale_pick("The edge is no longer at the stored point. Pick it again."));
        }
        chosen[i] = true;
    }
    let count = chosen.iter().filter(|x| **x).count();
    if count > cad::edges::MAX_EDGES {
        if picks.is_empty() {
            let verb = if round { "round" } else { "bevel" };
            return Err(BuildError::new(format!(
                "This body has {count} sharp edges. Pick the ones to {verb}, at most {} at a time", cad::edges::MAX_EDGES
            )));
        }
        return Err(BuildError::new(format!(
            "Picked {count} edges. At most {} edges can be finished together.",
            cad::edges::MAX_EDGES
        )));
    }
    let mut rails = Vec::new();
    if round && count == 12 && chains.len() == 12 {
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        if let Some((body, moves)) = rounded_box(g, mesh, &chains[0], size)? {
            return Ok(Blend { rails, node: body, uncertain: false, steps: Vec::new(), chains, moves });
        }
    }
    let tol = crate::sketch::tolerance();
    let mut cuts = Vec::new();
    let mut fills = Vec::new();
    let mut chosen_chains = Vec::new();
    let mut cut = BoolMode::Difference;
    for (i, c) in chains.iter().enumerate().filter(|(i, _)| chosen[*i]) {
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        fit(&chains, &chosen, i, size, round, stop)?;
        let op = if round { cad::EdgeOp::Fillet(size) } else { cad::EdgeOp::Chamfer(size) };
        let joined = joined_round && count == 1 && !c.closed && !c.concave && matches!(c.shape, cad::EdgeShape::Curve);
        let mut tool = if let Some((tool, ends)) = joined.then(|| rails::connected(mesh, c, size, stop)).flatten() {
            cut = BoolMode::Intersection;
            rails.extend(ends);
            Ok(tool)
        } else if matches!(c.shape, cad::EdgeShape::Line { .. }) {
            // Two selected tools meeting at a corner trim each other there.
            let joined = |p| chains.iter().enumerate().any(|(k, other)| {
                k != i && chosen[k] && other.points.iter().any(|q| q.distance(p) < 1e-7)
            });
            straight_tool(mesh, c, op, &tol, &mut rails, joined)
        } else {
            cad::edge_tool(c, op, &tol).map(|(m, _)| m)
        }
        .map_err(|_| crate::finish_refusal::refusal(round, size, None, None))?;
        if round {
            // A round can leave isolated planar facets after the tools intersect.
            tool.tags = vec![crate::topology::ROUND; tool.triangles.len()];
        }
        let node = push(g, Op::Mesh { mesh: Arc::new(tool) })?;
        if c.concave {
            fills.push(node);
        } else {
            cuts.push(node);
        }
        chosen_chains.push(c.clone());
    }
    let mut body = source;
    let mut steps = Vec::new();
    let mut moves = Vec::new();
    // Mirror `mesh_engine::boolean_in_stock_frame`: the mesh Boolean welds in the
    // coordinates it receives, so evaluate a finish whose stock sits away from the
    // origin in the stock's own frame (no-op when the stock already spans 0).
    let nearest = |lo: f64, hi: f64| lo.max(0.) + hi.min(0.);
    let shift = [
        nearest(bb.min.x, bb.max.x),
        nearest(bb.min.y, bb.max.y),
        nearest(bb.min.z, bb.max.z),
    ];
    let translate = |g: &mut Graph, src, at| {
        push(g, Op::Transform { source: src, at, rotate: [0.; 3], scale: [1.; 3] })
    };
    for (mode, tools) in [(cut, cuts), (BoolMode::Union, fills)] {
        if let Some((&a, rest)) = tools.split_first() {
            let next = if shift == [0.; 3] {
                let tool = if rest.is_empty() {
                    a
                } else {
                    push(g, Op::Boolean { mode: BoolMode::Union, a, b: rest.to_vec() })?
                };
                push(g, Op::Boolean { mode, a: body, b: vec![tool] })?
            } else {
                let neg = shift.map(|v| -v);
                // The stock and every tool taken to the stock's frame, and the result taken back.
                let (there, back) = (crate::placement_matrix(neg, [0.; 3]), crate::placement_matrix(shift, [0.; 3]));
                moves.extend(std::iter::once(body).chain(tools.iter().copied()).map(|n| (n, there, false)));
                let local_body = translate(g, body, neg)?;
                let local_a = translate(g, a, neg)?;
                let local_tool = if rest.is_empty() {
                    local_a
                } else {
                    let local_rest: Vec<_> =
                        rest.iter().map(|&t| translate(g, t, neg)).collect::<Result<_, _>>()?;
                    push(g, Op::Boolean { mode: BoolMode::Union, a: local_a, b: local_rest })?
                };
                let local_next = push(g, Op::Boolean { mode, a: local_body, b: vec![local_tool] })?;
                moves.push((local_next, back, false));
                translate(g, local_next, shift)?
            };
            steps.push(BlendStep { mode, stock: body, tools, result: next });
            body = next;
        }
    }
    let parallel_box = round && matches!(g.node(source).op, Op::Box { radius: 0., .. }) && {
        let mut axes = chains.iter().zip(&chosen).filter(|(_, yes)| **yes).map(|(c, _)| c.n1.cross(c.n2));
        axes.next().is_some_and(|axis| axes.all(|other| axis.dot(other).abs() > 1. - 1e-10))
    };
    Ok(Blend { rails, node: body, uncertain: !parallel_box, steps, chains: chosen_chains, moves })
}

// The platform deliberately enlarges its arc to intersect the faces at an
// angle. On a straight edge we can extrude the tangent circular section
// directly. The faces of the stock determine where the cut ends.
fn straight_tool(
    mesh: &TriMesh, c: &cad::EdgeChain, op: cad::EdgeOp, tol: &cad::Tolerance,
    rails: &mut Vec<rails::End>, joined: impl Fn(makepad_csg_math::Vec3d) -> bool,
) -> Result<TriMesh, String> {
    let a = c.points[0];
    let b = *c.points.last().unwrap();
    let axis = (b - a).normalize();
    let u = c.n1.cross(axis).normalize();
    let v = axis.cross(u);
    let f2 = axis.cross(c.n2).normalize();
    let theta = u.dot(f2).clamp(-1., 1.).acos();
    if !(0.01..std::f64::consts::PI - 0.01).contains(&theta) {
        return Err("folded".into());
    }
    let (size, mut points) = match op {
        cad::EdgeOp::Chamfer(d) => (d, vec![u * d, f2 * d]),
        cad::EdgeOp::Fillet(r) => {
            let center = (u + f2).normalize() * (r / (theta / 2.).sin());
            let first = u * (r / (theta / 2.).tan()) - center;
            let last = f2 * (r / (theta / 2.).tan()) - center;
            let sweep = first.cross(last).dot(axis).atan2(first.dot(last));
            let steps = tol.segments(r, sweep).max(4);
            let mut arc = Vec::new();
            for k in 0..=steps {
                let (s, co) = (sweep * k as f64 / steps as f64).sin_cos();
                arc.push(center + first * co + axis.cross(first) * s);
            }
            (r, arc)
        }
    };
    let mut reach = [0.; 2];
    // A twisted loft has no constant pair of rails to trace: its pieces turn along the run, or
    // the piece beside it leaves its plane (`rails::flat_beside`).
    let constant = c.segment_normals.iter().all(|(n, m)| n.dot(c.n1) > 1. - 1e-10 && m.dot(c.n2) > 1. - 1e-10)
        && rails::flat_beside(mesh, c);
    if !c.concave && constant {
        for (i, end, out) in [(0, a, -axis), (1, b, axis)] {
            if !joined(end) {
                reach[i] = rails::trace(mesh, end, out, &points, rails).ok_or("unverified end")?;
            }
        }
    }
    let side = if c.concave { -1. } else { 1. };
    let lift = size * side;
    points.extend([*points.last().unwrap() + c.n2 * lift, (c.n1 + c.n2) * lift, points[0] + c.n1 * lift]);
    let outline = points.iter().map(|p| [p.dot(u), p.dot(v)]).collect();
    let region = cad::Region { outer: cad::region::oriented(outline, true), holes: vec![] };
    // A boss can end inside the stock. Overrunning even a subtractive tool
    // cuts a shallow ledge in its support and splits the real picking topology.
    let mut before = if c.concave { 0. } else { 0.02 };
    let mut after = before;
    if !c.concave {
        for &i in mesh.triangles.iter().flatten() {
            let p = mesh.vertices[i as usize];
            if (p - a).dot(axis) < -1e-9 { before = 0.; }
            if (p - b).dot(axis) > 1e-9 { after = 0.; }
            if before == 0. && after == 0. { break; }
        }
    }
    if reach[0] > 1e-7 { before = reach[0]; }
    if reach[1] > 1e-7 { after = reach[1]; }
    let mut tool = cad::extrude(&[region], a.distance(b) + (before + after), 0., false)?;
    tool.clear_normals();
    for p in &mut tool.vertices {
        *p = a + u * p.x + v * p.y + axis * (p.z - before);
    }
    Ok(tool)
}
