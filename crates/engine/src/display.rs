//! Kernel triangles in, display [`Mesh`] out: creased normals, sharp edges, bounds and volume.

use crate::{BuildError, EdgeInfo, FaceInfo, Mesh};
use makepad_csg_cad::edges::feature_edges;
use makepad_csg_mesh::mesh::TriMesh;
use std::collections::{HashMap, HashSet};

type V = [f64; 3];

/// Faces that meet at more than this many degrees form a crease: the shading breaks there and the
/// edge is drawn as an outline.
pub(crate) const CREASE_DEG: f64 = 30.0;

/// The display mesh of a closed, outward-facing triangle mesh.
pub(crate) fn display_mesh(source: &TriMesh) -> Result<Mesh, BuildError> {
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
    let normals: Vec<V> = match exact_normals(source) {
        Some(exact) => origin.iter().flat_map(|&i| [exact[i * 3], exact[i * 3 + 1], exact[i * 3 + 2]]).collect(),
        None => smooth_normals(&points, &triangles),
    };

    // One display vertex per (point, normal): a point on a crease is split, one in a smooth
    // region is shared.
    let mut mesh = Mesh {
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
    };
    let mut vertices: HashMap<(u32, [u32; 3]), u32> = HashMap::new();
    for (&point, normal) in triangles.iter().flatten().zip(&normals) {
        let normal = normal.map(|c| c as f32 + 0.0);
        let index = *vertices.entry((point, normal.map(f32::to_bits))).or_insert_with(|| {
            mesh.positions.push(points[point as usize].map(|c| c as f32));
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
        return Err(BuildError::new("the solid is too large to display"));
    }

    let mut sharp = HashSet::new();
    for chain in feature_edges(source, CREASE_DEG) {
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
    (mesh.face_of, mesh.face_info) = faces(&points, &triangles, &sharp);
    mesh.volume = volume(&points, &triangles);
    Ok(mesh)
}

// Match feature_edges' 0.00001 mm weld for adjacency. Keep the original
// doubles for measurements and the existing display vertices for shading.
fn weld_key(p: V) -> [i64; 3] {
    p.map(|x| (x / 1e-5).round() as i64)
}
fn edge_key(mut ends: [[i64; 3]; 2]) -> [[i64; 3]; 2] {
    ends.sort_unstable();
    ends
}

fn faces(points: &[V], triangles: &[[u32; 3]], sharp: &HashSet<[[i64; 3]; 2]>) -> (Vec<u32>, Vec<FaceInfo>) {
    let keys: Vec<_> = points.iter().copied().map(weld_key).collect();
    let mut sides: HashMap<_, usize> = HashMap::new();
    let mut neighbors = vec![Vec::new(); triangles.len()];
    for (i, t) in triangles.iter().enumerate() {
        for j in 0..3 {
            let key = edge_key([keys[t[j] as usize], keys[t[(j + 1) % 3] as usize]]);
            if key[0] == key[1] || sharp.contains(&key) {
                continue;
            }
            if let Some(&other) = sides.get(&key) {
                neighbors[i].push(other);
                neighbors[other].push(i);
            } else {
                sides.insert(key, i);
            }
        }
    }
    let mut ids = vec![u32::MAX; triangles.len()];
    let mut info = Vec::new();
    let mut pending = Vec::new();
    for seed in 0..triangles.len() {
        if ids[seed] != u32::MAX {
            continue;
        }
        let id = info.len() as u32;
        let mut face = FaceInfo { area: 0., middle: [0.; 3], normal: None };
        let mut largest = 0.;
        let mut planar = true;
        ids[seed] = id;
        pending.push(seed);
        while let Some(i) = pending.pop() {
            let [a, b, c] = triangles[i].map(|p| points[p as usize]);
            let n = cross(sub(b, a), sub(c, a));
            let area = 0.5 * dot(n, n).sqrt();
            face.area += area;
            if area > largest {
                largest = area;
                face.middle = std::array::from_fn(|j| a[j] + ((b[j] - a[j]) + (c[j] - a[j])) / 3.);
            }
            if let Some(n) = unit(n) {
                if let Some(first) = face.normal {
                    planar &= dot(n, first) > 1. - 1e-10;
                } else {
                    face.normal = Some(n);
                }
            }
            for &other in &neighbors[i] {
                if ids[other] == u32::MAX {
                    ids[other] = id;
                    pending.push(other);
                }
            }
        }
        if !planar {
            face.normal = None;
        }
        info.push(face);
    }
    (ids, info)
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

/// The volume inside closed, outward-facing triangles, summed about their middle so that a body
/// far from the origin loses no precision.
fn volume(points: &[V], triangles: &[[u32; 3]]) -> f64 {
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
    let at = |p: u32| sub(points[p as usize], middle);
    triangles.iter().map(|t| dot(at(t[0]), cross(at(t[1]), at(t[2])))).sum::<f64>() / 6.0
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
