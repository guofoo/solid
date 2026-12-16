//! Mesh shells with planar offsets and mitred inside corners.
use crate::display::{display_mesh, dot, sub};
use crate::mesh_engine::push;
use crate::{BuildError, FacePick, Outline, Segment, Solid};
use makepad_csg_cad::{
    measure::{section_plane, PlaneFrame},
    Region,
};
use makepad_csg_graph::{BoolMode, Evaluator, Graph, NodeId, Op};
use makepad_csg_mesh::TriMesh;
use std::sync::Arc;

const EPS: f64 = 1e-8; // millimetres, in a frame centred on the source

// Even very shallow dihedrals on a straight-sided sketch are real planes.
fn known_planar(solid: &Solid) -> bool {
    match solid {
        Solid::Box { .. } => true,
        Solid::Extrude { profile, .. } => profile.outlines.iter().all(|o| match o {
            Outline::Rect { .. } => true,
            Outline::Path { segments, .. } => segments.iter().all(|s| matches!(s, Segment::Line { .. })),
            Outline::Circle { .. } => false,
        }),
        Solid::Tagged { solid, .. } | Solid::Pattern { solid, .. } | Solid::Placed { solid, .. } | Solid::Chamfer { solid, .. } | Solid::Shell { solid, .. } => known_planar(solid),
        Solid::Boolean { a, tools, .. } => known_planar(a) && tools.iter().all(known_planar),
        _ => false,
    }
}

// Every side of a prism runs parallel to its axis, and all cap triangles
// lie on one of its two ends. This works on the evaluated boolean, including
// through-holes and placements, without guessing from the feature history.
fn prism(
    mesh: &TriMesh,
    open: Option<FacePick>,
    t: f64,
    stop: &dyn Fn() -> bool,
) -> Result<Option<TriMesh>, BuildError> {
    let bb = mesh.bounding_box();
    let center = bb.min + (bb.max - bb.min) * 0.5;
    let Some(first) =
        (0..mesh.triangles.len()).map(|i| mesh.triangle_normal(i)).find(|v| v.is_finite() && v.length_sq() > 0.9)
    else {
        return Ok(None);
    };
    // Either of two nonparallel triangle normals is a cap normal, or both
    // are side normals and their cross product runs along the extrusion.
    let mut axes = vec![first];
    if let Some(other) = (0..mesh.triangles.len())
        .map(|i| mesh.triangle_normal(i))
        .find(|v| v.is_finite() && v.length_sq() > 0.9 && v.dot(first).abs() < 1. - 1e-10)
    {
        axes.extend([other, first.cross(other).normalize()]);
    }
    for axis in axes {
        let n = [axis.x, axis.y, axis.z];
        if open.is_some_and(|p| dot(p.normal, n).abs() < 1. - 1e-10) {
            continue;
        }
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        let (lo, hi) = mesh
            .triangles
            .iter()
            .flatten()
            .map(|&v| (mesh.vertices[v as usize] - center).dot(axis))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(h), hi.max(h)));
        if !(0..mesh.triangles.len()).all(|j| {
            let projection = axis.dot(mesh.triangle_normal(j));
            if projection.abs() < 1e-9 {
                return true;
            }
            let (a, b, d) = mesh.triangle_vertices(j);
            let cap = if projection > 0. { hi } else { lo };
            projection.abs() > 1. - 1e-10 && [a, b, d].iter().all(|&v| ((v - center).dot(axis) - cap).abs() < EPS)
        }) {
            continue;
        }
        let mid = (lo + hi) * 0.5;
        let Some(frame) = PlaneFrame::new(center + axis * mid, axis) else {
            continue;
        };
        let regions = section_plane(mesh, &frame);
        let area: f64 = regions.iter().map(Region::area).sum();
        let volume = (0..mesh.triangles.len())
            .map(|i| {
                let (a, b, c) = mesh.triangle_vertices(i);
                (a - center).dot((b - center).cross(c - center))
            })
            .sum::<f64>()
            / 6.;
        if (area * (hi - lo) - volume).abs() > 1e-7 * volume.abs().max(1.) {
            continue;
        }
        let mut cavity = TriMesh::new();
        let picked = open.map(|p| {
            let delta = sub(p.point, [frame.at.x, frame.at.y, frame.at.z]);
            [dot(delta, [frame.u.x, frame.u.y, frame.u.z]), dot(delta, [frame.v.x, frame.v.y, frame.v.z])]
        });
        for r in &regions {
            let Some(s) = r.offset(-t) else { return Ok(None) };
            if s.holes.len() != r.holes.len() || !valid_inset(r, &s, t, stop)? {
                return Ok(None);
            }
            let opening = open.filter(|_| picked.is_some_and(|uv| r.contains(uv))).map_or(0., |p| dot(p.normal, n));
            let bottom = lo - mid + if opening < 0. { -t } else { t };
            let top = hi - mid + if opening > 0. { t } else { -t };
            let floors = if opening == 0. { 2. } else { 1. };
            if hi - lo <= floors * t {
                return Err(BuildError::new(format!("The {t} mm walls fill the {:.3} mm body.", hi - lo)));
            }
            let mut tool = makepad_csg_cad::extrude(&[s], top - bottom, 0., false)
                .map_err(|_| BuildError::new(format!("The {t} mm cavity outline could not be filled.")))?;
            tool.clear_normals();
            for v in &mut tool.vertices {
                *v = frame.point([v.x, v.y]) + frame.n * (bottom + v.z);
            }
            cavity.merge(&tool);
        }
        return Ok(Some(cavity));
    }
    Ok(None)
}

fn valid_inset(source: &Region, inner: &Region, t: f64, stop: &dyn Fn() -> bool) -> Result<bool, BuildError> {
    // Verify that the platform's mitres really are t from both side planes.
    // A reversed segment or two boundaries crossing is a change of topology.
    let mut edges = Vec::new();
    for (ring_id, (ring, shifted)) in source.loops().zip(inner.loops()).enumerate() {
        for i in 0..ring.len() {
            let j = (i + 1) % ring.len();
            let (a, b, c, d) = (ring[i], ring[j], shifted[i], shifted[j]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy);
            if (dx * (d[0] - c[0]) + dy * (d[1] - c[1])) <= 0.
                || [c, d].iter().any(|v| ((dx * (v[1] - a[1]) - dy * (v[0] - a[0])) / len - t).abs() > EPS)
            {
                return Ok(false);
            }
            edges.push((c, d, ring_id, i, ring.len()));
        }
    }
    for (i, hole) in inner.holes.iter().enumerate() {
        let contains = makepad_csg_cad::region::contains;
        if !contains(&inner.outer, hole[0])
            || inner.holes.iter().enumerate().any(|(j, h)| i != j && contains(h, hole[0]))
        {
            return Ok(false);
        }
    }
    let orient = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    for (i, &(a, b, ring, idx, count)) in edges.iter().enumerate() {
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        for &(c, d, other, j, _) in &edges[i + 1..] {
            if ring == other && ((idx + 1) % count == j || (j + 1) % count == idx) {
                continue;
            }
            if (0..2).any(|k| a[k].max(b[k]) < c[k].min(d[k]) - EPS || c[k].max(d[k]) < a[k].min(b[k]) - EPS) {
                continue;
            }
            if orient(a, b, c) * orient(a, b, d) <= 0. && orient(c, d, a) * orient(c, d, b) <= 0. {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// A cavity needs room between its opposing support planes. An opening can
/// remove at most one wall on its side of each span.
pub(crate) fn check_spans(
    mesh: &TriMesh, t: f64, normals: impl Iterator<Item = [f64; 3]> + Clone,
) -> Result<(), BuildError> {
    let bb = mesh.bounding_box();
    let extent = bb.max - bb.min;
    for (axis, span) in [extent.x, extent.y, extent.z].into_iter().enumerate() {
        let walls = [1., -1.].iter().filter(|&&sign| {
            !normals.clone().any(|n| sign * n[axis] > 1e-10)
        }).count();
        if t * walls as f64 >= span {
            return Err(BuildError::new(format!("A {t} mm wall fills the body along a {span:.3} mm span.")));
        }
    }
    Ok(())
}

pub(super) fn exact_shell(
    graph: &mut Graph,
    evaluator: &mut Evaluator,
    source: NodeId,
    solid: &Solid,
    mesh: &TriMesh,
    t: f64,
    open: &[(usize, FacePick)],
    stop: &dyn Fn() -> bool,
) -> Result<Option<NodeId>, BuildError> {
    check_spans(mesh, t, open.iter().map(|(_, pick)| pick.normal))?;
    let planar = known_planar(solid);
    let prism_tool = match open {
        [] => prism(mesh, None, t, stop)?,
        [(_, pick)] => prism(mesh, Some(*pick), t, stop)?,
        _ => None,
    };
    let (inner, planar) = if let Some(tool) = prism_tool {
        (push(graph, Op::Mesh { mesh: Arc::new(tool) })?, planar)
    } else {
        let mut opened = std::collections::HashSet::new();
        let mut split_cap = false;
        for &(seed, pick) in open {
            if opened.contains(&seed) { return Err(BuildError::new("The same shell opening was picked twice.")); }
            let previous = opened.len();
            // Coincident supporting planes can have disjoint islands. Flood only over
            // shared triangle edges on that plane, including across vertex seams.
            use crate::topology::{edge_key, weld_key};
            let mut neighbors = vec![Vec::new(); mesh.triangles.len()];
            let mut edges = std::collections::HashMap::new();
            let mut coplanar = 0;
            for (i, tri) in mesh.triangles.iter().enumerate() {
                let n = mesh.triangle_normal(i);
                let a = mesh.vertices[tri[0] as usize];
                if dot(pick.normal, [n.x, n.y, n.z]) < 1. - 1e-10
                    || dot(pick.normal, sub(pick.point, [a.x, a.y, a.z])).abs() > EPS { continue; }
                coplanar += 1;
                let corners = tri.map(|k| {
                    let v = mesh.vertices[k as usize];
                    weld_key([v.x, v.y, v.z])
                });
                for k in 0..3 {
                    let key = edge_key([corners[k], corners[(k + 1) % 3]]);
                    if key[0] != key[1] {
                        if let Some(j) = edges.insert(key, i) {
                            neighbors[i].push(j);
                            neighbors[j].push(i);
                        }
                    }
                }
            }
            let mut pending = vec![seed];
            while let Some(i) = pending.pop() {
                if opened.insert(i) { pending.extend_from_slice(&neighbors[i]); }
            }
            split_cap |= opened.len() - previous != coplanar;
        }
        if planar || display_mesh(mesh)?.face_info.iter().all(|f| f.normal.is_some()) {
            (wall_layers(graph, evaluator, source, mesh, t, &opened, stop)?, true)
        } else if split_cap {
            return Err(BuildError::new("The picked flat region cannot be opened on its own on this body."));
        } else {
            return Ok(None);
        }
    };
    // A curved body's cavity is the prism of its facets moved in by the wall: tagged with the
    // wall, so that the volume measures it against them (`display::cavity_walls`).
    let tag = if planar { crate::topology::PLANAR } else { crate::topology::offset_wall_tag(t) };
    let inner = push(graph, Op::Tag { source: inner, tag })?;
    push(graph, Op::Boolean { mode: BoolMode::Difference, a: source, b: vec![inner] }).map(Some)
}

// Erode the source by a convex polyhedron tangent to each face normal at t.
// Its sweep over a boundary triangle is the hull of its three translated
// copies. Subtracting these sweeps leaves the cavity, including where narrow
// branches vanish or a growing hole splits it into separate chambers.
fn wall_layers(
    graph: &mut Graph,
    evaluator: &mut Evaluator,
    source: NodeId,
    mesh: &TriMesh,
    t: f64,
    opened: &std::collections::HashSet<usize>,
    stop: &dyn Fn() -> bool,
) -> Result<NodeId, BuildError> {
    // Polar dual: each face of the hull of the unit normals gives one
    // intersection of the tangent planes. Its outward normal divided by its
    // distance from the origin is that corner of the unit offset polyhedron.
    let mut normals = Vec::new();
    for i in 0..mesh.triangles.len() {
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        let v = mesh.triangle_normal(i);
        let n = [v.x, v.y, v.z];
        if v.is_finite() && v.length_sq() > 0.9 && !normals.iter().any(|&a| dot(a, n) > 1. - 1e-12) {
            normals.extend([n, n.map(|x| -x)]);
        }
    }
    let dual = push(graph, Op::Hull { points: normals })?;
    let hull = evaluator.mesh(graph, dual, Some(stop)).map_err(|e| shell_error(e, t))?;
    let mut offsets = Vec::new();
    for i in 0..hull.triangles.len() {
        let n = hull.triangle_normal(i);
        let d = hull.triangle_vertices(i).0.dot(n);
        if !(d > 0.) {
            return Err(BuildError::new(format!("The face planes cannot enclose a {t} mm cavity.")));
        }
        let corner = n * (t / d);
        if !offsets.iter().any(|p| corner.distance(*p) < EPS) {
            offsets.push(corner);
        }
    }
    let mut tools = Vec::new();
    for i in 0..mesh.triangles.len() {
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        let (a, b, c) = mesh.triangle_vertices(i);
        if opened.contains(&i) {
            continue;
        }
        let mut points = Vec::new();
        for v in [a, b, c] {
            for &o in &offsets {
                let p = v + o;
                points.push([p.x, p.y, p.z]);
            }
        }
        tools.push(push(graph, Op::Hull { points })?);
    }
    push(graph, Op::Boolean { mode: BoolMode::Difference, a: source, b: tools })
}

pub(super) fn shell_error(e: makepad_csg_graph::Failure, t: f64) -> BuildError {
    if e.message == "cancelled" {
        return BuildError::new("Build cancelled.");
    }
    BuildError::new(format!("The body could not be hollowed with {t} mm walls. Try a thinner wall."))
}

// For convex primitives the inward half-spaces bound the cavity. Test them
// before offsetting: a kernel can trim crossed offset planes into a solid again.
pub(crate) fn check_cavity(mut source: &Solid, thickness: f64, open: &[FacePick]) -> Result<(), BuildError> {
    let mut normals = open.iter().copied().map(crate::finish::normal).collect::<Result<Vec<_>, _>>()?;
    loop {
        match source {
            Solid::Tagged { solid, .. } => source = solid,
            Solid::Placed { solid, rotation, .. } => {
                let m = crate::placement_matrix([0.; 3], *rotation);
                for n in &mut normals { *n = std::array::from_fn(|i| (0..3).map(|j| m[j][i]*n[j]).sum()); }
                source = solid;
            }
            _ => break,
        }
    }
    let cap = |axis: usize, sign: f64| normals.iter().any(|n| sign*n[axis] > 1.-1e-8);
    let closed = match *source {
        Solid::Box { size } => (0..3).any(|i| {
            let walls = [1., -1.].iter().filter(|&&s| !cap(i, s)).count() as f64;
            size[i] <= thickness * walls
        }),
        Solid::Extrude { plane, height, .. } => {
            let axis = crate::plane_axes(plane).2;
            let walls = [1., -1.].iter().filter(|&&s| {
                !normals.iter().any(|&n| s * dot(axis, n) > 1e-10)
            }).count();
            height.abs() <= thickness * walls as f64
        }
        Solid::Cylinder { radius, top_radius, height } => {
            let bottom = if cap(1, -1.) { 0. } else { thickness };
            let top = height - if cap(1, 1.) { 0. } else { thickness };
            let slope = (top_radius-radius)/height;
            let widest = radius + (slope*bottom).max(slope*top);
            top <= bottom || widest <= thickness * slope.hypot(1.)
        }
        _ => false,
    };
    if closed { Err(BuildError::new("The wall is too thick to leave a cavity. Reduce its thickness.")) } else { Ok(()) }
}

// A positive integral depends on the origin on an open surface. Weld
// coincident seams in the local frame at the planar offset tolerance.
// Every edge must have one use each way on its own connected sheet.
fn closed(shell: &TriMesh) -> bool {
    use std::collections::{HashMap, HashSet};
    let origin = shell.bounding_box().min;
    let mut ids = HashMap::new();
    let welded: Vec<_> = shell.vertices.iter().map(|&p| {
        let v = p - origin;
        let key = [v.x, v.y, v.z].map(|x| (x / EPS).round() as i64);
        let next = ids.len();
        *ids.entry(key).or_insert(next)
    }).collect();
    let mut edges = HashMap::with_capacity(shell.triangles.len() * 3);
    let mut contacts = HashSet::new();
    let mut extra = Vec::new();
    for (i, tri) in shell.triangles.iter().enumerate() {
        let [a, b, c] = tri.map(|i| welded[i as usize]);
        for (u, v) in [(a,b), (b,c), (c,a)] {
            if u == v { return false; }
            if let Some(previous) = edges.insert((u,v), i) {
                contacts.insert((u.min(v), u.max(v)));
                extra.push((u,v,previous));
            }
        }
    }
    if edges.is_empty() || edges.keys().any(|&(a,b)| !edges.contains_key(&(b,a))) { return false; }
    if contacts.is_empty() { return true; }

    // Two posts touching along a line have two distinct topological
    // edges there. Connect triangles across ordinary edges only. A
    // duplicate use within either sheet is still non-manifold.
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let mut parent: Vec<_> = (0..shell.triangles.len()).collect();
    for (&(a,b), &i) in &edges {
        if a < b && !contacts.contains(&(a,b)) {
            let u = root(&mut parent, i);
            let v = root(&mut parent, edges[&(b,a)]);
            parent[u] = v;
        }
    }
    for (a,b) in contacts {
        extra.extend([(a,b,edges[&(a,b)]), (b,a,edges[&(b,a)])]);
    }
    let mut uses = HashSet::new();
    extra.into_iter().all(|(a,b,i)| uses.insert((a,b,root(&mut parent,i))))
        && uses.iter().all(|&(a,b,sheet)| uses.contains(&(b,a,sheet)))
}

/// Compare in a local frame so translating a thin shell does not change the result.
pub(super) fn check_volume(source: &TriMesh, shell: &TriMesh) -> Result<(), BuildError> {
    if !closed(shell) {
        return Err(BuildError::new("The shell walls do not close. Change the thickness or choose another opening."));
    }
    let origin = source.bounding_box().min;
    let volume = |mesh: &TriMesh| mesh.triangles.iter().map(|t| {
        let [a, b, c] = t.map(|i| mesh.vertices[i as usize] - origin);
        a.dot((b-a).cross(c-a))
    }).sum::<f64>() / 6.;
    let material = volume(shell);
    if material > 0. && material < volume(source) { return Ok(()); }
    Err(BuildError::new("The shell must leave a cavity and some material. Reduce its thickness."))
}

#[cfg(test)]
mod seams;
