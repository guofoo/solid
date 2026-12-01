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
        Solid::Placed { solid, .. } | Solid::Chamfer { solid, .. } | Solid::Shell { solid, .. } => known_planar(solid),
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
        let mut inside = Vec::new();
        for r in &regions {
            let Some(s) = r.offset(-t) else { return Ok(None) };
            if s.holes.len() != r.holes.len() || !valid_inset(r, &s, t, stop)? {
                return Ok(None);
            }
            inside.push(s);
        }
        if inside.is_empty() {
            return Ok(None);
        }
        let opening = open.map(|p| dot(p.normal, n)).unwrap_or(0.);
        let bottom = lo - mid + if opening < 0. { -t } else { t };
        let top = hi - mid + if opening > 0. { t } else { -t };
        if hi - lo <= 2. * t {
            return Err(BuildError::new(format!("The {t} mm walls fill the {:.3} mm body.", hi - lo)));
        }
        let mut tool = makepad_csg_cad::extrude(&inside, top - bottom, 0., false)
            .map_err(|_| BuildError::new(format!("The {t} mm cavity outline could not be filled.")))?;
        tool.clear_normals();
        for v in &mut tool.vertices {
            *v = frame.point([v.x, v.y]) + frame.n * (bottom + v.z);
        }
        return Ok(Some(tool));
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

pub(super) fn exact_shell(
    graph: &mut Graph,
    evaluator: &mut Evaluator,
    source: NodeId,
    solid: &Solid,
    mesh: &TriMesh,
    t: f64,
    open: Option<FacePick>,
    stop: &dyn Fn() -> bool,
) -> Result<Option<NodeId>, BuildError> {
    let bb = mesh.bounding_box();
    let ext = bb.max - bb.min;
    let smallest = ext.x.min(ext.y).min(ext.z);
    if 2. * t >= smallest {
        return Err(BuildError::new(format!(
            "A {t} mm wall fills the body. Its narrowest dimension is {smallest:.3} mm."
        )));
    }
    let planar = known_planar(solid);
    let (inner, planar) = if let Some(tool) = prism(mesh, open, t, stop)? {
        (push(graph, Op::Mesh { mesh: Arc::new(tool) })?, planar)
    } else if planar || display_mesh(mesh)?.face_info.iter().all(|f| f.normal.is_some()) {
        (wall_layers(graph, evaluator, source, mesh, t, open, stop)?, true)
    } else {
        return Ok(None);
    };
    let inner = if planar { push(graph, Op::Tag { source: inner, tag: crate::topology::PLANAR })? } else { inner };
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
    open: Option<FacePick>,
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
        let n = mesh.triangle_normal(i);
        if open.is_some_and(|p| {
            dot(p.normal, [n.x, n.y, n.z]) > 1. - 1e-10 && dot(p.normal, sub(p.point, [a.x, a.y, a.z])).abs() <= EPS
        }) {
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
