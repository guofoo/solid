//! Kernel triangles in, display [`Mesh`] out: creased normals, sharp edges, bounds and mass properties.

mod faces;

use crate::{BuildError, EdgeInfo, Mesh};
use faces::faces;
use crate::topology::{edge_key, sharp_chains, weld_key};
use makepad_csg_mesh::mesh::TriMesh;
use std::collections::{HashMap, HashSet};

type V = [f64; 3];

/// Faces that meet at more than this many degrees form a crease: the shading breaks there and the
/// edge is drawn as an outline.
pub(crate) const CREASE_DEG: f64 = 30.0;

/// The display mesh of a closed, outward-facing triangle mesh.
pub(crate) fn display_mesh(source: &TriMesh) -> Result<Mesh, BuildError> {
    display_mesh_with_box(source, None)
}

pub(crate) fn display_mesh_with_box(source: &TriMesh, native_box: Option<&TriMesh>) -> Result<Mesh, BuildError> {
    display_vertices(source, native_box, false)
}

pub(crate) fn exact_vertices(source: &TriMesh) -> Result<Mesh, BuildError> {
    display_vertices(source, None, true)
}

fn display_vertices(source: &TriMesh, native_box: Option<&TriMesh>, exact: bool) -> Result<Mesh, BuildError> {
    // Vertices at the same place become one, so faces that touch are neighbours even when the
    // kernel gave each its own copy of a corner.
    let mut ids: HashMap<[u64; 3], u32> = HashMap::new();
    let mut points: Vec<V> = Vec::new();
    let mut welded = Vec::with_capacity(source.vertices.len());
    for p in &source.vertices {
        // Adding 0.0 turns -0.0 into 0.0, so the two compare as the same place.
        let p = [p.x + 0.0, p.y + 0.0, p.z + 0.0];
        if !p.iter().all(|c| c.is_finite()) {
            return Err(BuildError::new("A corner of the body has an invalid position."));
        }
        welded.push(*ids.entry(p.map(f64::to_bits)).or_insert_with(|| {
            points.push(p);
            points.len() as u32 - 1
        }));
    }

    // Triangles over the welded points, without those that collapsed to a line or a point.
    // `origin` is each one's place in `source`, for its exact normals.
    let mut triangles: Vec<[u32; 3]> = Vec::with_capacity(source.triangles.len());
    let mut origin: Vec<usize> = Vec::with_capacity(source.triangles.len());
    for (i, t) in source.triangles.iter().enumerate() {
        if t.iter().any(|&v| v as usize >= welded.len()) {
            return Err(BuildError::new("A face of the body is missing a corner."));
        }
        let t = t.map(|v| welded[v as usize]);
        if t[0] != t[1] && t[1] != t[2] && t[0] != t[2] {
            triangles.push(t);
            origin.push(i);
        }
    }
    if triangles.is_empty() {
        return Err(BuildError::new("the solid is empty"));
    }

    // Three normals per triangle: the kernel's own when it has them, else worked out here.
    let mut normals: Vec<V> = match exact_normals(source) {
        Some(exact) => origin.iter().flat_map(|&i| [exact[i * 3], exact[i * 3 + 1], exact[i * 3 + 2]]).collect(),
        None => smooth_normals(&points, &triangles),
    };

    for (i, corners) in origin.iter().zip(normals.chunks_exact_mut(3)) {
        if !exact && source.tag(*i) == crate::topology::PLANAR {
            let n = source.triangle_normal(*i);
            if n.is_finite() && n.length_sq() > 0.9 {
                corners.fill([n.x, n.y, n.z]);
            }
        }
    }

    // One display vertex per (point, normal): a point on a crease is split, one in a smooth
    // region is shared.
    let mut mesh = Mesh {
        exact,
        item_frames: Default::default(),
        approximation: Default::default(), named_root:None, sketch_frame:None, face_names: vec![], edge_names: vec![], sketch_face_fill: Default::default(), incomplete_reference_faces: Default::default(), sketch_error: None, sketch_edges: Default::default(), sketch_geometry: None, referenced_revolves: vec![], measure_trims: Default::default(), part_edges: vec![], straight_edges: vec![], straight_segments: vec![], round_edges: vec![], round_faces: vec![], captured: vec![], resolved: vec![], hole_command_input: None, repaired_hole_entry: None,
        exact_bounds: None,
        face_boundaries: Vec::new(),
        cylinder_frames: Vec::new(),
        extrusion_next_faces: Default::default(),
        hole_row: None, combination: None,
        tessellated_volume: None,
        source_positions: Vec::new(),
        positions: Vec::new(),
        normals: Vec::new(),
        indices: Vec::with_capacity(triangles.len() * 3),
        edges: Vec::new(),
        edge_info: Vec::new(),
        edge_of: Vec::new(),
        face_info: Vec::new(),
        face_of: Vec::new(),
        min: [f32::INFINITY; 3],
        max: [f32::NEG_INFINITY; 3],
        volume: 0.0,
        area: 0.0,
        centre: [0.0; 3],
        lost_display_facets: triangles.iter().any(|t| {
            let before = t.map(|i| points[i as usize]);
            let after = before.map(|p| p.map(|v| (v as f32) as f64));
            let area = |[a, b, c]: [V; 3]| cross(sub(b, a), sub(c, a));
            area(after) == [0.; 3] && area(before) != [0.; 3]
        }),
    };
    let mut vertices: HashMap<(u32, [u32; 3]), u32> = HashMap::new();
    let mut exact_min = [f64::INFINITY; 3];
    let mut exact_max = [f64::NEG_INFINITY; 3];
    for (&point, normal) in triangles.iter().flatten().zip(&normals) {
        let normal = normal.map(|c| c as f32 + 0.0);
        let index = *vertices.entry((point, normal.map(f32::to_bits))).or_insert_with(|| {
            let p = points[point as usize];
            for i in 0..3 {
                exact_min[i] = exact_min[i].min(p[i]);
                exact_max[i] = exact_max[i].max(p[i]);
            }
            mesh.source_positions.push(p);
            mesh.positions.push(p.map(|c| c as f32));
            mesh.normals.push(normal);
            mesh.positions.len() as u32 - 1
        });
        mesh.indices.push(index);
    }

    for p in &mesh.positions {
        for axis in 0..3 {
            mesh.min[axis] = mesh.min[axis].min(p[axis]);
            mesh.max[axis] = mesh.max[axis].max(p[axis]);
        }
    }
    if !mesh.min.iter().chain(&mesh.max).all(|c| c.is_finite()) {
        return Err(BuildError::new("the solid is too large to display. Scale it down and try again."));
    }

    mesh.lost_display_facets |= (0..3).any(|i| crate::stl::distorted(
        exact_max[i] - exact_min[i], f64::from(mesh.max[i]) - f64::from(mesh.min[i])));

    if exact {
        mesh.tessellated_volume = Some(mass_properties(&points, &triangles).0);
        mesh.face_of = origin.iter().map(|&i| source.tags[i]).collect();
        return Ok(mesh);
    }

    let mut sharp = HashSet::new();
    for chain in sharp_chains(source, native_box.is_some()) {
        let length = chain.length();
        let mut left = length * 0.5;
        let mut middle = None;
        let id = mesh.edge_info.len() as u32;
        for (a, b) in
            chain.points.iter().zip(chain.points.iter().cycle().skip(1)).take(chain.segment_normals.len())
        {
            let d = a.distance(*b);
            if middle.is_none() && left <= d {
                let p = a.lerp(*b, left / d);
                middle = Some([p.x, p.y, p.z]);
            }
            left -= d;
            let ends = [[a.x, a.y, a.z], [b.x, b.y, b.z]];
            sharp.insert(edge_key(ends.map(weld_key)));
            mesh.edges.push(ends.map(|p| p.map(|v| v as f32)));
            mesh.edge_of.push(id);
        }
        let middle = middle.ok_or_else(|| BuildError::new("A sharp edge has no measurable length."))?;
        mesh.edge_info.push(EdgeInfo { length, middle, closed: chain.closed });
    }
    (mesh.face_of, mesh.face_info) = faces(&points, &triangles, &sharp, &origin, source, native_box);
    (mesh.volume, mesh.area, mesh.centre) = mass_properties(&points, &triangles);
    Ok(mesh)
}

/// The normal of a corner that has no direction at all.
const UP: V = [0.0, 1.0, 0.0];

/// The kernel's own corner normals (three per source triangle), when it gave usable ones.
fn exact_normals(source: &TriMesh) -> Option<Vec<V>> {
    source.exact_normals()?.iter().map(|n| {
        let n = [n.x, n.y, n.z];
        let length = dot(n, n).sqrt();
        // Close to unit length: anything else is not a normal the kernel meant.
        if length > 0.9 && length < 1.1 { unit(n) } else { None }
    }).collect()
}

/// Smooth normals with a crease angle, three per triangle: a corner's normal is the average of the
/// faces round its point that turn less than [`CREASE_DEG`] away from the corner's own face, each
/// weighted by the angle it fills there (so how a flat face is cut into triangles does not matter).
fn smooth_normals(points: &[V], triangles: &[[u32; 3]]) -> Vec<V> {
    let faces: Vec<(Option<V>, [f64; 3])> = triangles.iter().map(|t| face(points[t[0] as usize], points[t[1] as usize], points[t[2] as usize])).collect();
    // For each point, the (triangle, corner) pairs that meet there: `around[first[p]..first[p + 1]]`.
    let mut first = vec![0usize; points.len() + 1];
    for &p in triangles.iter().flatten() {
        first[p as usize + 1] += 1;
    }
    for p in 0..points.len() {
        first[p + 1] += first[p];
    }
    let mut next = first.clone();
    let mut around = vec![(0usize, 0usize); triangles.len() * 3];
    for (ti, t) in triangles.iter().enumerate() {
        for (corner, &p) in t.iter().enumerate() {
            around[next[p as usize]] = (ti, corner);
            next[p as usize] += 1;
        }
    }
    let limit = CREASE_DEG.to_radians().cos();
    let mut normals = Vec::with_capacity(triangles.len() * 3);
    for (ti, t) in triangles.iter().enumerate() {
        let own = faces[ti].0;
        for &p in t {
            let mut sum = [0.0; 3];
            for &(other, corner) in &around[first[p as usize]..first[p as usize + 1]] {
                let (Some(normal), angles) = faces[other] else { continue };
                // The same test as the outlines' (`feature_edges`): at the crease angle exactly, a crease.
                // A triangle without area has no direction of its own: it takes its neighbours'.
                if own.map_or(true, |own| dot(own, normal) > limit) {
                    let weight = angles[corner];
                    sum = [sum[0] + normal[0] * weight, sum[1] + normal[1] * weight, sum[2] + normal[2] * weight];
                }
            }
            normals.push(unit(sum).or(own).unwrap_or(UP));
        }
    }
    normals
}

/// A triangle's unit normal and its angle at each corner, whatever its size.
fn face(a: V, b: V, c: V) -> (Option<V>, [f64; 3]) {
    let (Some(ab), Some(bc), Some(ca)) = (unit(sub(b, a)), unit(sub(c, b)), unit(sub(a, c))) else {
        return (None, [0.0; 3]);
    };
    let angle = |u: V, v: V| (-dot(u, v)).clamp(-1.0, 1.0).acos();
    (unit(cross(ab, bc)), [angle(ca, ab), angle(ab, bc), angle(bc, ca)])
}

/// Volume, surface area and centre of mass of the closed, outward-facing triangles.
/// Sum about their bounds' middle to avoid cancellation far from the origin.
fn mass_properties(points: &[V], triangles: &[[u32; 3]]) -> (f64, f64, V) {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for t in triangles {
        for &p in t {
            for axis in 0..3 {
                min[axis] = min[axis].min(points[p as usize][axis]);
                max[axis] = max[axis].max(points[p as usize][axis]);
            }
        }
    }
    let middle = [0.5 * (min[0] + max[0]), 0.5 * (min[1] + max[1]), 0.5 * (min[2] + max[2])];
    let mut twice_area = 0.0;
    let mut six_volume = 0.0;
    let mut moment = [0.0; 3];
    for t in triangles {
        let [a, b, c] = t.map(|p| sub(points[p as usize], middle));
        let normal = cross(sub(b, a), sub(c, a));
        twice_area += normal[0].hypot(normal[1]).hypot(normal[2]);

        // The tetrahedron with vertices 0, a, b and c has signed volume dot(a, normal) / 6
        // and centroid (a + b + c) / 4. Keep the common factors outside the sums.
        let weight = dot(a, normal);
        six_volume += weight;
        for axis in 0..3 {
            moment[axis] += weight * (a[axis] + b[axis] + c[axis]);
        }
    }
    let volume = six_volume / 6.0;
    let centre = if volume == 0.0 {
        middle
    } else {
        std::array::from_fn(|axis| middle[axis] + moment[axis] / (4.0 * six_volume))
    };
    (volume, twice_area / 2.0, centre)
}

pub(crate) fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// `v` at unit length; none for a zero or non-finite vector. Scaled first, so that neither a very
/// small nor a very large vector is lost to rounding.
pub(crate) fn unit(v: V) -> Option<V> {
    let largest = v[0].abs().max(v[1].abs()).max(v[2].abs());
    if !(largest > 0.0 && v.iter().all(|c| c.is_finite())) {
        return None;
    }
    let v = [v[0] / largest, v[1] / largest, v[2] / largest];
    let length = dot(v, v).sqrt();
    Some([v[0] / length, v[1] / length, v[2] / length])
}

impl Mesh {
    /// Triangles in evaluation precision and their connected face ids, in draw order.
    pub fn face_triangles(&self) -> impl Iterator<Item = (u32, [crate::P3; 3])> + '_ {
        self.face_of.iter().zip(self.indices.chunks_exact(3)).map(|(&face, indices)| {
            (face, [0, 1, 2].map(|i| self.source_positions[indices[i] as usize]))
        })
    }

    /// Resolve a local pick when the display tessellation of the same body changes.
    pub fn face_at(&self, point: crate::P3, normal: crate::P3) -> Option<u32> {
        self.indices.chunks_exact(3).zip(&self.face_of).map(|(tri, &face)| {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| self.source_positions[i as usize]);
            let nearest = makepad_csg_brep_model::query::on_triangle(point, a, b, c);
            let d = sub(nearest, point);
            let alignment = self.face_info[face as usize].normal.map_or(0., |n| dot(n, normal));
            (dot(d, d), alignment, face)
        }).min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| b.1.total_cmp(&a.1)))
            .filter(|(distance2, _, _)| self.within_rebind_tolerance(*distance2))
            .map(|(_, _, face)| face)
    }

    pub fn edge_at(&self, point: crate::P3) -> Option<u32> {
        let (distance2, edge) = self.edges.iter().zip(&self.edge_of).map(|(ends, &id)| {
            let [a, b] = ends.map(|p| p.map(f64::from));
            let nearest = makepad_csg_brep_model::query::on_segment(point, a, b);
            let d = sub(nearest, point);
            (dot(d, d), id)
        }).min_by(|a, b| a.0.total_cmp(&b.0))?;
        self.within_rebind_tolerance(distance2).then_some(edge)
    }

    pub(crate) fn within_rebind_tolerance(&self, distance2: f64) -> bool {
        // The preview samples circles at five degrees. Allow its chord error and the
        // trim tessellation's 0.05 mm chord when matching a point across that swap.
        let span = (0..3).map(|i| f64::from(self.max[i]) - f64::from(self.min[i])).fold(0., f64::max);
        distance2 <= pick_tolerance(span).powi(2)
    }
}

pub(crate) fn pick_tolerance(span: f64) -> f64 {
    0.05 + span * (1. - 2.5_f64.to_radians().cos())
}

pub(crate) fn mesh_pick_tolerance(mesh: &TriMesh) -> f64 {
    let bounds = mesh.bounding_box();
    let extent = bounds.max - bounds.min;
    pick_tolerance(extent.x.max(extent.y).max(extent.z))
}
