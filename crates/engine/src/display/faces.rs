//! Planar picks and smooth face regions on the double-precision source triangles.
use super::{cross, dot, sub, unit, V};
use crate::topology::{edge_key, weld_key, ROUND};
use crate::FaceInfo;
use makepad_csg_mesh::TriMesh;
use std::collections::{HashMap, HashSet};

const PLANE_DISTANCE_MM: f64 = 1e-5;
const MIN_NORMAL_DOT: f64 = 1.0 - 1e-10;
const FLAT_AREA_RATIO: f64 = 8.0;

pub(super) fn faces(
    points: &[V],
    triangles: &[[u32; 3]],
    sharp: &HashSet<[[i64; 3]; 2]>,
    origin: &[usize],
    source: &TriMesh,
) -> (Vec<u32>, Vec<FaceInfo>) {
    let on_round = |i: usize| source.tag(origin[i]) == ROUND;
    let neighbors = smooth_neighbors(points, triangles, sharp, on_round);
    let geometry: Vec<_> = triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| points[i as usize]);
            let n = cross(sub(b, a), sub(c, a));
            (unit(n), 0.5 * dot(n, n).sqrt())
        })
        .collect();
    let (patch_of, flat) = flat_patches(points, triangles, &neighbors, &geometry, on_round);
    let mut pending = Vec::new();
    let mut ids = vec![u32::MAX; triangles.len()];
    let mut info = Vec::new();
    for seed in 0..triangles.len() {
        if ids[seed] != u32::MAX {
            continue;
        }
        let id = info.len() as u32;
        let patch = patch_of[seed];
        let normal = if flat[patch] { geometry[seed].0 } else { None };
        let mut face = FaceInfo { area: 0., middle: points[triangles[seed][0] as usize], normal };
        let mut largest = 0.;
        ids[seed] = id;
        pending.push(seed);
        while let Some(i) = pending.pop() {
            let area = geometry[i].1;
            face.area += area;
            if area > largest {
                largest = area;
                if flat[patch] {
                    face.normal = geometry[i].0;
                }
                let [a, b, c] = triangles[i].map(|p| points[p as usize]);
                face.middle = std::array::from_fn(|j| a[j] + ((b[j] - a[j]) + (c[j] - a[j])) / 3.);
            }
            for &j in &neighbors[i] {
                let other = patch_of[j];
                if ids[j] == u32::MAX && (other == patch || (!flat[patch] && !flat[other])) {
                    ids[j] = id;
                    pending.push(j);
                }
            }
        }
        // The largest member has the best-conditioned geometric normal.
        // Snap numerical noise at an axis so a horizontal sketch keeps its grid direction.
        if let Some(n) = face.normal {
            if let Some(axis) = (0..3).find(|&a| (0..3).all(|k| k == a || n[k].abs() < 1e-12)) {
                face.normal = Some(std::array::from_fn(|k| if k == axis { n[k].signum() } else { 0. }));
            }
        }
        info.push(face);
    }
    (ids, info)
}

fn smooth_neighbors(
    points: &[V],
    triangles: &[[u32; 3]],
    sharp: &HashSet<[[i64; 3]; 2]>,
    on_round: impl Fn(usize) -> bool,
) -> Vec<Vec<usize>> {
    let keys: Vec<_> = points.iter().copied().map(weld_key).collect();
    let mut sides: HashMap<_, usize> = HashMap::new();
    let mut neighbors = vec![Vec::new(); triangles.len()];
    // Boolean intersections of round tools can leave triangles whose corners
    // weld to one point or line. Keep their geometry for export and attach each
    // to one adjacent round triangle. A sliver must never bridge two faces.
    let mut slivers = Vec::new();
    let mut round_at = HashMap::new();
    for (i, t) in triangles.iter().enumerate() {
        let corners = t.map(|v| keys[v as usize]);
        if on_round(i) && (corners[0] == corners[1] || corners[0] == corners[2] || corners[1] == corners[2]) {
            slivers.push((i, corners));
            for k in corners {
                round_at.insert(k, None);
            }
            continue;
        }
        for j in 0..3 {
            let key = edge_key([corners[j], corners[(j + 1) % 3]]);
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
    if !slivers.is_empty() {
        for (i, t) in triangles.iter().enumerate().filter(|(i, _)| on_round(*i) && !neighbors[*i].is_empty()) {
            for k in t.map(|v| keys[v as usize]) {
                if let Some(candidate) = round_at.get_mut(&k) {
                    candidate.get_or_insert(i);
                }
            }
        }
        for (i, corners) in slivers {
            if let Some(j) = corners.iter().find_map(|k| round_at[k]) {
                neighbors[i].push(j);
                neighbors[j].push(i);
            }
        }
    }
    neighbors
}

fn flat_patches(
    points: &[V],
    triangles: &[[u32; 3]],
    neighbors: &[Vec<usize>],
    geometry: &[(Option<V>, f64)],
    on_round: impl Fn(usize) -> bool,
) -> (Vec<usize>, Vec<bool>) {
    // Compare with one fixed plane per patch. Pairwise tests could walk all
    // the way around a gently curved surface.
    let mut patch_of = vec![usize::MAX; triangles.len()];
    let mut areas = Vec::new();
    let mut flat = Vec::new();
    let mut pending = Vec::new();
    for seed in 0..triangles.len() {
        if patch_of[seed] != usize::MAX {
            continue;
        }
        let patch = areas.len();
        let normal = geometry[seed].0;
        let anchor = points[triangles[seed][0] as usize];
        let mut ordinary_surface = false;
        let mut area = 0.;
        patch_of[seed] = patch;
        pending.push(seed);
        while let Some(i) = pending.pop() {
            area += geometry[i].1;
            ordinary_surface |= !on_round(i);
            for &j in &neighbors[i] {
                if patch_of[j] != usize::MAX {
                    continue;
                }
                let (Some(n), Some(other)) = (normal, geometry[j].0) else { continue };
                if dot(n, other) > MIN_NORMAL_DOT
                    && triangles[j].iter().all(|&p| dot(n, sub(points[p as usize], anchor)).abs() <= PLANE_DISTANCE_MM)
                {
                    patch_of[j] = patch;
                    pending.push(j);
                }
            }
        }
        areas.push(area);
        flat.push(ordinary_surface);
    }

    // Use area, not triangle count: retriangulating a patch during a boolean
    // must not make it look larger. Compare to every smooth neighbour.
    for (i, adjacent) in neighbors.iter().enumerate() {
        let a = patch_of[i];
        for &j in adjacent {
            let b = patch_of[j];
            if a != b && areas[a] < FLAT_AREA_RATIO * areas[b] {
                flat[a] = false;
            }
        }
    }

    (patch_of, flat)
}
