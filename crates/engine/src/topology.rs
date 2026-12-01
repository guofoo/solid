//! Retain the operation that made a triangle through mesh booleans and placements.
//! Zero is an ordinary surface. A cavity tag records its sampling scale in mm.
use crate::{display::CREASE_DEG, BuildError, P3};
use makepad_csg_cad::{feature_edges, EdgeChain};
use makepad_csg_graph::{Graph, NodeId, Op};
use makepad_csg_mesh::{bvh::Bvh, TriMesh};
use std::collections::HashMap;

pub(super) const ROUND: u32 = u32::MAX;
/// A cavity face offset from a known plane, including shallow dihedrals.
pub(super) const PLANAR: u32 = u32::MAX - 1;

/// A rounded-box primitive has six flat patches tangent to a single smooth
/// surface. Rigid placement preserves the triangle order and this topology.
pub(super) fn rounded_box_node(graph: &Graph, mut id: NodeId) -> Option<NodeId> {
    loop {
        match &graph.node(id).op {
            Op::Box { radius, .. } if *radius > 0. => return Some(id),
            Op::Transform { source, .. } => id = *source,
            _ => return None,
        }
    }
}

fn cavity_cell(tag: u32) -> f64 {
    if tag == ROUND || tag == PLANAR {
        0.
    } else {
        f32::from_bits(tag) as f64
    }
}

// Makepad uses this weld in feature_edges. Keep original doubles for the geometry.
pub(super) fn weld_key(p: P3) -> [i64; 3] {
    p.map(|x| (x / 1e-5).round() as i64)
}
pub(super) fn edge_key(mut ends: [[i64; 3]; 2]) -> [[i64; 3]; 2] {
    ends.sort_unstable();
    ends
}

pub(super) fn tag_shell(
    source: &TriMesh,
    mut shell: TriMesh,
    thickness: f64,
    stop: &dyn Fn() -> bool,
) -> Result<TriMesh, BuildError> {
    // Op::Shell projects the nearest source tag onto *every* output triangle.
    // Recover the actual exterior by distance on the source, in the same frame.
    let bvh = Bvh::build(source);
    let cell = (thickness / 3.).clamp(0.1, 2.);
    let cavity = (cell as f32).to_bits();
    let mut tags = Vec::with_capacity(shell.triangles.len());
    for i in 0..shell.triangles.len() {
        if i % 256 == 0 && stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        let (a, b, c) = shell.triangle_vertices(i);
        let middle = a + ((b - a) + (c - a)) / 3.;
        let tag = match bvh.closest(middle) {
            Some((d, _, tri)) if d <= 1e-5 => source.tag(tri as usize),
            _ => cavity,
        };
        tags.push(tag);
    }
    shell.tags = tags;
    Ok(shell)
}

/// Display and finishing operations must resolve picks against this same list.
pub(super) fn sharp_chains(mesh: &TriMesh, rounded_box: bool) -> Vec<EdgeChain> {
    if rounded_box {
        return Vec::new();
    }
    let chains = feature_edges(mesh, CREASE_DEG);
    let max_cell = mesh.tags.iter().map(|&t| cavity_cell(t)).fold(0., f64::max);
    if max_cell == 0. {
        return chains;
    }

    // Only short chains need incidence checks. A single exterior or machined
    // triangle protects an entire chain, including the lip of an opening.
    let mut candidates = HashMap::new();
    let mut min_keep = vec![0.; chains.len()];
    for (i, c) in chains.iter().enumerate() {
        if c.length() >= 3. * max_cell {
            continue;
        }
        min_keep[i] = 3. * max_cell;
        for (a, b) in c.points.iter().zip(c.points.iter().cycle().skip(1)).take(c.segment_normals.len()) {
            candidates.insert(edge_key([[a.x, a.y, a.z], [b.x, b.y, b.z]].map(weld_key)), i);
        }
    }
    if candidates.is_empty() {
        return chains;
    }
    let vertices: Vec<_> = mesh.vertices.iter().map(|p| weld_key([p.x, p.y, p.z])).collect();
    for (i, t) in mesh.triangles.iter().enumerate() {
        let keys = t.map(|v| vertices[v as usize]);
        for j in 0..3 {
            if let Some(&id) = candidates.get(&edge_key([keys[j], keys[(j + 1) % 3]])) {
                min_keep[id] = min_keep[id].min(3. * cavity_cell(mesh.tag(i)));
            }
        }
    }
    chains.into_iter().zip(min_keep).filter_map(|(c, min)| (c.length() >= min).then_some(c)).collect()
}
