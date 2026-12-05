//! Operations which need the source mesh to resolve a remembered pick.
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
    Err(BuildError::new("The face is no longer at the stored point. Pick it again."))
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

/// Every crossing of the line through `p` along `n` with the mesh, for `hole_copies::begins`.
pub(super) fn line_hits(mesh: &TriMesh, p: P3, n: P3) -> Vec<(f64, FacePick)> {
    crate::hole_copies::triangle_hits(mesh.triangles.iter().map(|tri| tri.map(|i| {
        let v = mesh.vertices[i as usize];
        [v.x, v.y, v.z]
    })), p, n)
}

/// Where the line through `p` along `-n` first enters the mesh coming from far out on the
/// `n` side: the outward-facing hit furthest along `n`.
pub(super) fn axis_start(mesh: &TriMesh, p: P3, n: P3) -> Result<FacePick, BuildError> {
    let n = unit(n).ok_or_else(|| BuildError::new("The hole axis needs a direction."))?;
    mesh.triangles.iter().filter_map(|tri| {
        let [a, b, c] = tri.map(|i| { let v = mesh.vertices[i as usize]; [v.x, v.y, v.z] });
        let face = cross(sub(b, a), sub(c, a));
        let denom = dot(face, n);
        if denom <= 0. { return None; }
        let t = dot(face, sub(a, p)) / denom;
        let hit: P3 = std::array::from_fn(|i| p[i] + t * n[i]);
        [(a, b), (b, c), (c, a)].iter().all(|&(x, y)| dot(cross(sub(y, x), sub(hit, x)), face) >= -1e-12 * dot(face, face))
            .then(|| Some((t, FacePick { point: hit, normal: unit(face)? }))).flatten()
    }).max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, hit)| hit)
        .ok_or_else(|| BuildError::new("The hole axis no longer meets the body."))
}

pub(super) fn root_clearance(mesh: &TriMesh, point: P3, outward: P3, size: f64) -> Result<(), BuildError> {
    let back = outward.map(|v| -v);
    let faces = mesh.triangles.iter().enumerate().filter(|(i, _)| {
        let n = mesh.triangle_normal(*i);
        let a = mesh.triangle_vertices(*i).0;
        let normal = [n.x, n.y, n.z];
        dot(normal, back) > 1e-7 && dot(normal, sub([a.x, a.y, a.z], point)) > 1e-8
    }).map(|(_, t)| ((), t.map(|i| {
        let p = mesh.vertices[i as usize]; [p.x,p.y,p.z]
    })));
    let (_, exit) = entry_on_faces(faces, point, back)
        .ok_or_else(|| BuildError::new("The support thickness could not be verified."))?;
    if dot(sub(exit.point, point), back) < 2. * size - 1e-8 {
        return Err(BuildError::new("The finish reaches through its support."));
    }
    Ok(())
}

impl crate::Solid {
    pub(crate) fn is_hole_row(&self) -> bool {
        let mut solid = self;
        while let Self::Tagged { solid: inner, .. } | Self::Placed { solid: inner, .. } = solid { solid = inner; }
        matches!(solid, Self::Holes { .. })
    }
}

// Compare the actual entry and unit drill direction produced for each cutter.
#[derive(Default)]
pub(crate) struct DrillLocations {
    first: Option<FacePick>,
    distinct: bool,
}

impl DrillLocations {
    pub fn record(&mut self, point: P3, normal: P3) {
        let first = self.first.get_or_insert(FacePick { point, normal });
        let scale = first.point.iter().chain(&point).map(|v| v.abs()).fold(1., f64::max);
        self.distinct |= (0..3).any(|k| (point[k]-first.point[k]).abs() > 64.*f64::EPSILON*scale
            || (normal[k]-first.normal[k]).abs() > 64.*f64::EPSILON);
    }

    pub fn row(self, entries: usize) -> crate::BuiltHoleRow {
        crate::BuiltHoleRow { entries, all_coincide: entries > 1 && !self.distinct }
    }
}

pub(crate) fn copy_misses(index: usize) -> BuildError {
    BuildError::new(format!(
        "Hole copy {} does not land on the part. Move the seed hole, change the mirror plane or the pattern, or delete the repeat.",
        index + 1
    ))
}

pub(super) fn drill_entry(surface_at: &mut impl FnMut(P3, P3) -> Result<FacePick, BuildError>, at: FacePick, shift: Option<f64>, index: usize, radius: f64) -> Result<(P3, P3, f64), BuildError> {
    let n = normal(at)?;
    let entry = std::array::from_fn(|i| at.point[i] + shift.unwrap_or(0.) * n[i]);
    // A repeated hole cannot be picked again: say which copy misses and what can be done.
    let surface = surface_at(entry, n).map_err(|e| {
        if shift.is_some() && matches!(e.kind, crate::BuildErrorKind::General) { copy_misses(index) } else { e }
    })?;
    let start = surface.point;
    if shift.is_some() {
        let gap = dot(sub(start, entry), n).abs();
        let magnitude = entry.iter().map(|v| v.abs()).fold(1., f64::max);
        if gap > 1e-8 + 32. * f64::EPSILON * magnitude {
            return Err(copy_misses(index));
        }
    }
    // Across a radius, the uphill lip rises r*tan(inclination) along the bore axis.
    let tangent = cross(surface.normal, n);
    let clearance = radius * dot(tangent, tangent).sqrt() / dot(surface.normal, n);
    Ok((start, n, clearance))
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

pub(super) fn open_shell(g: &mut Graph, source: NodeId, t: f64, n: P3) -> Result<NodeId, BuildError> {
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
    let aligned = push(g, turn(source, placement_from_matrix(forward).1))?;
    let shell = push(g, Op::Shell { source: aligned, thickness: t, open: Open::Top, cell: None })?;
    push(g, turn(shell, placement_from_matrix(inverse).1))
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
                    let what = if round { "fillet" } else { "chamfer" };
                    return Err(BuildError::new(format!(
                        "A {size} mm {what} reaches across the centre of this {radius:.3} mm radius rim."
                    )));
                }
            }
            for (j, other) in chains.iter().enumerate().filter(|(j, _)| *j != i) {
                for (a, b) in segments(other) {
                    let Some(h) = ray_hits_segment(mid, ray, a, b) else { continue };
                    let limit = if chosen[j] { h / 2. } else { h };
                    if setback >= limit - 1e-9 {
                        let what = if round { "fillet" } else { "chamfer" };
                        // Adjacent chords end at the same vertex. Their separation at this
                        // sample is not the usable width of either supporting face.
                        if [a, b].iter().any(|p| *p == start || *p == end) {
                            return Err(BuildError {
                                kind: crate::BuildErrorKind::MeshFinishEnd,
                                ..BuildError::new(format!("The triangle model could not verify the {size} mm {what} where the edges meet."))
                            });
                        }
                        return Err(BuildError::new(format!("A {size} mm {what} does not fit. The distance to the next edge across the face is {h:.3} mm.")));
                    }
                }
            }
        }
    }
    Ok(())
}

// Recognize the six supporting planes on the built body, so placed boxes and
// rectangular extrusions get the same tangent spherical corner as a primitive.
fn rounded_box(g: &mut Graph, mesh: &TriMesh, chain: &cad::EdgeChain, r: f64) -> Result<Option<NodeId>, BuildError> {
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
        return Err(BuildError::new(format!("A {r} mm fillet does not fit across the box's {narrowest:.3} mm face.")));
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
        return Ok(Some(body));
    }
    push(g, Op::Transform { source: body, at, rotate, scale: [1.; 3] }).map(Some)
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

pub(super) fn check_blend_bounds(source: &TriMesh, result: &TriMesh, size: f64, round: bool) -> Result<(), BuildError> {
    let (lo, hi) = surface_bounds(source);
    let (new_lo, new_hi) = surface_bounds(result);
    for axis in 0..3 {
        let tolerance = 1e-8 * (hi[axis] - lo[axis]).max(1.);
        if new_lo[axis] < lo[axis] - tolerance || new_hi[axis] > hi[axis] + tolerance {
            let what = if round { "fillet" } else { "chamfer" };
            return Err(BuildError::new(format!("A {size} mm {what} does not fit here")));
        }
    }
    Ok(())
}

pub(super) fn blend(
    g: &mut Graph,
    source: NodeId,
    mesh: &TriMesh,
    picks: &[P3],
    size: f64,
    round: bool,
    stop: &dyn Fn() -> bool,
) -> Result<NodeId, BuildError> {
    let what = if round { "fillet" } else { "chamfer" };
    let bb = mesh.bounding_box();
    let diagonal = (bb.max - bb.min).length();
    if size > diagonal {
        return Err(BuildError::new(format!("A {size} mm {what} exceeds the body's {diagonal:.3} mm diagonal.")));
    }
    let chains = crate::topology::sharp_chains(mesh, crate::topology::rounded_box_node(g, source).is_some());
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
            return Err(BuildError::new("The edge is no longer at the stored point. Pick it again."));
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
    if round && count == 12 && chains.len() == 12 {
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        if let Some(body) = rounded_box(g, mesh, &chains[0], size)? {
            return Ok(body);
        }
    }
    let tol = crate::sketch::tolerance();
    let mut cuts = Vec::new();
    let mut fills = Vec::new();
    for (i, c) in chains.iter().enumerate().filter(|(i, _)| chosen[*i]) {
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        fit(&chains, &chosen, i, size, round, stop)?;
        let op = if round { cad::EdgeOp::Fillet(size) } else { cad::EdgeOp::Chamfer(size) };
        let mut tool = if matches!(c.shape, cad::EdgeShape::Line { .. }) {
            straight_tool(mesh, c, op, &tol)
        } else {
            cad::edge_tool(c, op, &tol).map(|(m, _)| m)
        }
        .map_err(|_| {
            BuildError::new(format!(
                "A {size} mm {what} could not follow the picked {:.3} mm edge. Try a smaller size.",
                c.length()
            ))
        })?;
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
    }
    let mut body = source;
    for (mode, tools) in [(BoolMode::Difference, cuts), (BoolMode::Union, fills)] {
        if let Some((&a, rest)) = tools.split_first() {
            let tool = if rest.is_empty() {
                a
            } else {
                push(g, Op::Boolean { mode: BoolMode::Union, a, b: rest.to_vec() })?
            };
            body = push(g, Op::Boolean { mode, a: body, b: vec![tool] })?;
        }
    }
    Ok(body)
}

// The platform deliberately enlarges its arc to intersect the faces at an
// angle. On a straight edge we can extrude the tangent circular section
// directly, passing an end only when its plane bounds the entire stock.
fn straight_tool(mesh: &TriMesh, c: &cad::EdgeChain, op: cad::EdgeOp, tol: &cad::Tolerance) -> Result<TriMesh, String> {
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
    let mut tool = cad::extrude(&[region], a.distance(b) + (before + after), 0., false)?;
    tool.clear_normals();
    for p in &mut tool.vertices {
        *p = a + u * p.x + v * p.y + axis * (p.z - before);
    }
    Ok(tool)
}
