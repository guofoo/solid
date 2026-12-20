//! A signed volume depends on the origin on an open surface. Check the
//! oriented boundary of the Shell before trusting that integral.
use super::TriMesh;
use std::collections::{HashMap, HashSet};

// Vertex indices in the original mesh and the incident triangle.
type Edge = (usize, usize, usize);

pub(crate) fn closed(mesh: &TriMesh) -> bool {
    if mesh.triangles.is_empty() {
        return false;
    }
    // Boolean triangles can have separate indices at the same point.
    // Preserve every distinct position here, however short the edge.
    let mut ids = HashMap::new();
    let exact: Vec<_> = mesh
        .vertices
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let key = [p.x, p.y, p.z].map(|x| if x == 0. { 0 } else { x.to_bits() });
            *ids.entry(key).or_insert(i)
        })
        .collect();
    // Closure is asked of the triangles the display keeps (N-473): a triangle whose
    // corners meet at one position is dropped there (`display::display_vertices`), as here.
    let mut kept = Vec::with_capacity(mesh.triangles.len());
    let mut edges = Vec::with_capacity(mesh.triangles.len() * 3);
    for (i, t) in mesh.triangles.iter().enumerate() {
        let [a, b, c] = t.map(|v| exact[v as usize]);
        if a == b || b == c || c == a {
            continue;
        }
        kept.push([a, b, c]);
        edges.extend([(a, b, i), (b, c, i), (c, a, i)]);
    }
    if kept.is_empty() {
        return false;
    }
    let mut sheets = Sheets {
        parent: (0..mesh.triangles.len()).collect(),
        contacts: vec![],
    };
    let mut boundary = sheets.pair(edges);
    if !boundary.is_empty() {
        // Half the old grid pitch at unit scale, as a fraction of the
        // longest side. Only the unmatched uses go near a tolerance.
        let bounds = mesh.bounding_box();
        let d = bounds.max - bounds.min;
        let reach = 5e-9 * d.x.max(d.y).max(d.z);
        if !weld(mesh, &kept, &mut boundary, reach) {
            return false;
        }
        let left = sheets.pair(boundary);
        if !left.is_empty() && !sheets.pair(split_seams(mesh, left, reach)).is_empty() {
            return false;
        }
    }
    sheets.contacts_close()
}

struct Sheets {
    parent: Vec<usize>,
    contacts: Vec<Edge>,
}

impl Sheets {
    fn root(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            self.parent[i] = self.parent[self.parent[i]];
            i = self.parent[i];
        }
        i
    }

    // Ordinary pairs join triangles. A line shared by two touching
    // posts has multiple pairs: keep them apart until we know the sheets.
    fn pair(&mut self, mut edges: Vec<Edge>) -> Vec<Edge> {
        let key = |&(a, b, _): &Edge| (a.min(b), a.max(b));
        edges.sort_unstable_by_key(key);
        let mut left = vec![];
        for group in edges.chunk_by(|a, b| key(a) == key(b)) {
            let forward = group.iter().filter(|&&(a, b, _)| a < b).count();
            if forward == 0 || forward == group.len() {
                left.extend_from_slice(group);
            } else if group.len() == 2 {
                let u = self.root(group[0].2);
                self.parent[u] = self.root(group[1].2);
            } else {
                self.contacts.extend_from_slice(group);
            }
        }
        left
    }

    fn contacts_close(mut self) -> bool {
        let mut uses = HashSet::new();
        for (a, b, i) in std::mem::take(&mut self.contacts) {
            if !uses.insert((a, b, self.root(i))) {
                return false;
            }
        }
        uses.iter()
            .all(|&(a, b, sheet)| uses.contains(&(b, a, sheet)))
    }
}

// Search neighbouring cells as well: a cell boundary must not decide
// whether two ends meet. Never discard an unmatched edge that collapses.
fn weld(mesh: &TriMesh, kept: &[[usize; 3]], edges: &mut [Edge], reach: f64) -> bool {
    // Two ends of a real, paired edge might both be on the boundary
    // of a different seam. They must remain distinct there too.
    let mut distinct = HashSet::new();
    for &[a, b, c] in kept {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            if mesh.vertices[u].distance(mesh.vertices[v]) <= reach {
                distinct.insert((u.min(v), u.max(v)));
            }
        }
    }
    let origin = mesh.bounding_box().min;
    let mut cells = HashMap::<[i64; 3], Vec<usize>>::new();
    // Every close neighbour must belong to the same group, and every
    // member of that group must be a neighbour. A-B-C with A too far
    // from C therefore fails in any order. Pick representatives by
    // position so that splitting a remaining T is independent of ids.
    let mut ends: Vec<_> = edges.iter().flat_map(|&(a, b, _)| [a, b]).collect();
    ends.sort_unstable_by(|&a, &b| {
        let (p, q) = (mesh.vertices[a], mesh.vertices[b]);
        p.x.total_cmp(&q.x)
            .then(p.y.total_cmp(&q.y))
            .then(p.z.total_cmp(&q.z))
    });
    ends.dedup();
    let mut group = HashMap::new();
    let mut sizes = HashMap::<usize, usize>::new();
    for i in ends {
        let p = mesh.vertices[i];
        let v = p - origin;
        let [x, y, z] = [v.x, v.y, v.z].map(|c| (c / reach).floor() as i64);
        let mut root = i;
        let mut near = 0;
        for a in x - 1..=x + 1 {
            for b in y - 1..=y + 1 {
                for c in z - 1..=z + 1 {
                    if let Some(bucket) = cells.get(&[a, b, c]) {
                        for &j in bucket {
                            if p.distance(mesh.vertices[j]) <= reach
                                && !distinct.contains(&(i.min(j), i.max(j)))
                            {
                                if near != 0 && root != group[&j] {
                                    return false;
                                }
                                root = group[&j];
                                near += 1;
                            }
                        }
                    }
                }
            }
        }
        let size = sizes.entry(root).or_default();
        if near != *size {
            return false;
        }
        *size += 1;
        group.insert(i, root);
        cells.entry([x, y, z]).or_default().push(i);
    }
    for (a, b, _) in edges {
        *a = group[a];
        *b = group[b];
        if a == b {
            return false;
        }
    }
    true
}

// The graph may return a Boolean wall or a sampled cavity. Neither
// interface promises matching subdivisions at a seam. At a T, compare
// the long edge as consecutive directed intervals. Each interval still
// needs its own opposite. This does not alter the displayed triangles.
fn split_seams(mesh: &TriMesh, edges: Vec<Edge>, reach: f64) -> Vec<Edge> {
    let mut ends = HashSet::new();
    for &(a, b, _) in &edges {
        ends.extend([a, b]);
    }
    // Index the boundary by each axis so a long rim with many short
    // edges does not scan every other vertex for each interval.
    let coord = |i: usize, k: usize| {
        let p = mesh.vertices[i];
        [p.x, p.y, p.z][k]
    };
    let sorted = [0, 1, 2].map(|k| {
        let mut ids: Vec<_> = ends.iter().copied().collect();
        ids.sort_unstable_by(|&i, &j| coord(i, k).total_cmp(&coord(j, k)));
        ids
    });
    let mut pieces = vec![];
    for (a, b, face) in edges {
        let start = mesh.vertices[a];
        let delta = mesh.vertices[b] - start;
        let mut cuts = vec![];
        let axis = (0..3)
            .max_by(|&i, &j| {
                let span = |k| (coord(a, k) - coord(b, k)).abs();
                span(i).total_cmp(&span(j))
            })
            .unwrap();
        let (u, v) = (coord(a, axis), coord(b, axis));
        let ids = &sorted[axis];
        let lo = ids.partition_point(|&i| coord(i, axis) < u.min(v) - reach);
        let hi = ids.partition_point(|&i| coord(i, axis) <= u.max(v) + reach);
        for &i in &ids[lo..hi] {
            if i == a || i == b {
                continue;
            }
            let v = mesh.vertices[i] - start;
            let t = v.dot(delta) / delta.dot(delta);
            if t > 0. && t < 1. && v.distance(delta * t) <= reach {
                cuts.push((t, i));
            }
        }
        cuts.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        // Two distinct vertices at the same parameter cannot both
        // subdivide this interval into pieces of positive length.
        if cuts.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            pieces.push((a, b, face));
            continue;
        }
        let mut prev = a;
        for (_, i) in cuts {
            pieces.push((prev, i, face));
            prev = i;
        }
        pieces.push((prev, b, face));
    }
    pieces
}
