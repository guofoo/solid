//! Offset the planes meeting at each corner of a nonconvex polyhedron.
//! Once redundant bevel planes have been discarded, a cutter with the
//! same incidence as the remaining faces needs no layer booleans.
//! If the inset can change that incidence (e.g. a disappearing wall), leave
//! it to erosion only on convex or orthogonal stock.
use super::{closed, TriMesh, EPS};
use makepad_csg_cad::region;
use makepad_csg_math::Vec3d;
use std::collections::{BTreeMap, BTreeSet, HashSet};

struct Face {
    normal: Vec3d,
    point: Vec3d,
    shift: f64,
    // Directed edges. A diagonal within the face cancels its opposite.
    edges: BTreeSet<(usize, usize)>,
}

impl Face {
    fn height(&self, v: Vec3d) -> f64 {
        (v - self.point).dot(self.normal)
    }
}

// Intersect the three translated planes relative to their common vertex.
// An opening remains on its plane while its boundary follows the walls.
fn corner(p: Vec3d, [a, b, c]: [&Face; 3], inset: bool) -> Option<Vec3d> {
    let (u, v, w) = (a.normal, b.normal, c.normal);
    let det = u.dot(v.cross(w));
    if det.abs() < 1e-9 {
        return None;
    }
    let delta = |f: &Face| f.height(p) + if inset { f.shift } else { 0. };
    Some(p - (v.cross(w) * delta(a) + w.cross(u) * delta(b) + u.cross(v) * delta(c)) / det)
}

fn planes(
    stock: &TriMesh,
    t: f64,
    opened: &HashSet<usize>,
    stop: &dyn Fn() -> bool,
) -> Option<(Vec<Face>, Vec<Vec3d>)> {
    let mut faces: Vec<Face> = vec![];
    let mut vertices = vec![];
    let mut ids = BTreeMap::new();
    // Use a large triangle for each plane's normal, including when a
    // Boolean subdivided one side of the step into narrow triangles.
    let mut ranked: Vec<_> = (0..stock.triangle_count()).collect();
    ranked.sort_by(|&a, &b| stock.triangle_area(b).total_cmp(&stock.triangle_area(a)));
    for i in ranked {
        if stop() {
            return None;
        }
        let tri = stock.triangles[i].map(|k| stock.vertices[k as usize]);
        let normal = stock.triangle_normal(i);
        let shift = if opened.contains(&i) { 0. } else { t };
        if !normal.is_finite() || normal.length_sq() < 0.9 {
            return None;
        }
        let face = match faces.iter_mut().find(|f| {
            f.shift == shift
                && f.normal.dot(normal) > 0.
                && tri.iter().all(|&p| f.height(p).abs() < EPS)
        }) {
            Some(f) => f,
            None => {
                faces.push(Face {
                    normal,
                    point: tri[0],
                    shift,
                    edges: BTreeSet::new(),
                });
                faces.last_mut()?
            }
        };
        let [a, b, c] = tri.map(|p| {
            let key = [p.x, p.y, p.z].map(|x| (x + 0.).to_bits());
            *ids.entry(key).or_insert_with(|| {
                vertices.push(p);
                vertices.len() - 1
            })
        });
        for (a, b) in [(a, b), (b, c), (c, a)] {
            if !face.edges.remove(&(b, a)) && !face.edges.insert((a, b)) {
                return None;
            }
        }
    }
    Some((faces, vertices))
}

// A convex bevel can disappear before any other change of topology.
// If its normal is a positive combination of the two adjoining support
// normals, the intersection of their shifted half-spaces puts an upper
// bound on the height along the bevel normal. Drop the bevel only when
// that bound proves it redundant, never on the strength of its width.
fn redundant(
    faces: &[Face],
    incident: &[Vec<usize>],
    supports: &[bool],
    stop: &dyn Fn() -> bool,
) -> Option<Vec<Option<[usize; 2]>>> {
    let mut removed = vec![None; faces.len()];
    for (i, f) in faces.iter().enumerate() {
        if stop() {
            return None;
        }
        if !supports[i] || f.shift == 0. {
            continue;
        }
        let mut neighbours = BTreeSet::new();
        for &(a, b) in &f.edges {
            for &j in &incident[a] {
                if j != i && supports[j] && incident[b].contains(&j) {
                    neighbours.insert(j);
                }
            }
        }
        'pairs: for &j in &neighbours {
            for &k in neighbours.range(..j) {
                let (a, b) = (&faces[j], &faces[k]);
                let (u, v) = (a.normal, b.normal);
                let cross = u.cross(v);
                let d = cross.length_sq();
                if d < 1e-12 {
                    continue;
                }
                let x = f.normal.cross(v).dot(cross) / d;
                let y = u.cross(f.normal).dot(cross) / d;
                if x <= 0. || y <= 0. || (f.normal - u * x - v * y).length() > 1e-12 {
                    continue;
                }
                let limit = x * (-a.height(f.point) - a.shift) + y * (-b.height(f.point) - b.shift);
                if limit <= -f.shift {
                    removed[i] = Some([j, k]);
                    break 'pairs;
                }
            }
        }
    }
    Some(removed)
}

pub(super) enum Offset {
    Cavity(TriMesh),
    Erode,
}

// A global offset polyhedron gives the right half-spaces on convex
// stock. On orthogonal stock it is a box and preserves re-entrant
// corners too. Otherwise a distant slope can clip a local mitre.
fn orthogonal(faces: &[Face]) -> bool {
    let mut axes = Vec::with_capacity(3);
    for face in faces {
        let n = face.normal;
        if axes.iter().any(|&u| n.cross(u).length_sq() <= 1e-24) {
            continue;
        }
        if axes.iter().any(|&u| n.dot(u).abs() > 1e-12) {
            return false;
        }
        axes.push(n);
    }
    true
}

pub(super) fn cutter(
    stock: &TriMesh,
    t: f64,
    opened: &HashSet<usize>,
    stop: &dyn Fn() -> bool,
) -> Option<Offset> {
    let (faces, vertices) = planes(stock, t, opened, stop)?;
    let mut supports = Vec::with_capacity(faces.len());
    for f in &faces {
        if stop() {
            return None;
        }
        supports.push(vertices.iter().all(|&p| f.height(p) <= EPS));
    }
    if supports.iter().all(|&s| s) {
        return Some(Offset::Erode);
    }
    let square = orthogonal(&faces);
    build(faces, &vertices, &supports, stop)
        .map(Offset::Cavity)
        .or_else(|| square.then_some(Offset::Erode))
}

fn build(
    faces: Vec<Face>,
    vertices: &[Vec3d],
    supports: &[bool],
    stop: &dyn Fn() -> bool,
) -> Option<TriMesh> {
    let mut incident = vec![vec![]; vertices.len()];
    for (j, face) in faces.iter().enumerate() {
        for &(a, _) in &face.edges {
            incident[a].push(j);
        }
    }

    let mut out = TriMesh::new();
    let mut moved = vec![None; vertices.len()];
    let removed = redundant(&faces, &incident, supports, stop)?;
    let mut corners = BTreeMap::new();
    let mut original = vec![];
    for (i, &p) in vertices.iter().enumerate() {
        if stop() {
            return None;
        }
        // Interior vertices and subdivisions of straight edges are
        // triangulation details. Only true corners define the offset.
        if incident[i].len() < 3 {
            continue;
        }
        // The two ends of a vanished bevel edge now share the
        // intersection of the same three planes.
        let mut planes = BTreeSet::new();
        for &j in &incident[i] {
            if let Some(pair) = removed[j] {
                planes.extend(pair)
            } else {
                planes.insert(j);
            }
        }
        let key: [usize; 3] = planes.into_iter().collect::<Vec<_>>().try_into().ok()?;
        let sides = key.map(|j| &faces[j]);
        let p = if incident[i].iter().any(|&j| removed[j].is_some()) {
            corner(p, sides, false)?
        } else {
            p
        };
        if let Some(&index) = corners.get(&key) {
            if p.distance(original[index as usize]) > EPS {
                return None;
            }
            moved[i] = Some(index);
            continue;
        }
        let q = corner(p, sides, true)?;
        let index = out.add_vertex(q);
        moved[i] = Some(index);
        corners.insert(key, index);
        original.push(p);
    }

    let mut edges = vec![];
    for (j, face) in faces.into_iter().enumerate() {
        if stop() {
            return None;
        }
        if removed[j].is_some() {
            if out.vertices.iter().any(|&q| face.height(q) + face.shift > EPS) {
                return None;
            }
            continue;
        }
        let loops = rings(face.edges, &moved, &mut edges)?;
        // Now every boundary corner has a trajectory. A crossing of the
        // infinite plane matters only inside this face at the same time.
        for (&p, &q) in original.iter().zip(&out.vertices) {
            let a = (p - face.point).dot(face.normal);
            let b = (q - face.point).dot(face.normal) + face.shift;
            let time = if a.abs() <= EPS {
                if b.abs() <= EPS {
                    continue;
                }
                0.
            } else if b * a.signum() <= EPS {
                (a / (a - b)).clamp(0., 1.)
            } else {
                continue;
            };
            let at = |i: u32| {
                let i = i as usize;
                original[i] + (out.vertices[i] - original[i]) * time
            };
            if touches(&loops, face.normal, p + (q - p) * time, at) {
                return None;
            }
        }
        fill(&mut out, face.normal, loops)?;
    }
    if !closed(&out) {
        return None;
    }
    check_edges(&edges, &original, &out.vertices, stop)?;
    Some(out)
}

// Cast a ray in the moving plane. Parity counts all rings together,
// including holes and separate patches. Grazing the boundary is contact.
fn touches(
    loops: &[Vec<u32>],
    normal: Vec3d,
    point: Vec3d,
    at: impl Fn(u32) -> Vec3d,
) -> bool {
    let axis = if normal.x.abs() < 0.8 {
        Vec3d::new(1., 0., 0.)
    } else {
        Vec3d::new(0., 1., 0.)
    };
    let u = normal.cross(axis).normalize();
    let v = normal.cross(u);
    let mut inside = false;
    for ring in loops {
        for (&i, &j) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            let a = at(i) - point;
            let b = at(j) - point;
            let edge = b - a;
            let d = edge.length_sq();
            if d <= EPS * EPS {
                // A collapsed edge also invalidates the incidence.
                return true;
            }
            let nearest = a + edge * (-a.dot(edge) / d).clamp(0., 1.);
            if nearest.length_sq() <= EPS * EPS {
                return true;
            }
            let (y, z) = (a.dot(v), b.dot(v));
            if (y > 0.) != (z > 0.) && a.dot(u) + edge.dot(u) * y / (y - z) > 0. {
                inside = !inside;
            }
        }
    }
    inside
}

fn rings(
    boundary: BTreeSet<(usize, usize)>,
    moved: &[Option<u32>],
    edges: &mut Vec<(usize, usize)>,
) -> Option<Vec<Vec<u32>>> {
    let mut next = BTreeMap::new();
    for (a, b) in boundary {
        if next.insert(a, b).is_some() {
            return None;
        }
    }
    let mut loops = vec![];
    while let Some(&start) = next.keys().next() {
        let mut at = start;
        let mut ring = vec![];
        loop {
            if let Some(k) = moved[at] {
                ring.push(k)
            }
            at = next.remove(&at)?;
            if at == start {
                break;
            }
        }
        ring.dedup();
        if ring.first() == ring.last() {
            ring.pop();
        }
        if ring.len() < 3 {
            return None;
        }
        for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            if a < b {
                edges.push((a as usize, b as usize));
            }
        }
        loops.push(ring);
    }
    Some(loops)
}

fn check_edges(
    edges: &[(usize, usize)],
    original: &[Vec3d],
    moved: &[Vec3d],
    stop: &dyn Fn() -> bool,
) -> Option<()> {
    // A first contact can also occur between two skew edges without
    // any endpoint crossing a plane. Their directions stay fixed.
    for (i, &(a, b)) in edges.iter().enumerate() {
        if stop() {
            return None;
        }
        let u = (original[b] - original[a]).normalize();
        for &(c, d) in &edges[..i] {
            if [c, d].contains(&a) || [c, d].contains(&b) {
                continue;
            }
            let v = (original[d] - original[c]).normalize();
            let axis = u.cross(v);
            if axis.length_sq() < 1e-18 {
                continue;
            }
            let before = (original[c] - original[a]).dot(axis);
            let after = (moved[c] - moved[a]).dot(axis);
            if before * after >= 0. && after.abs() > EPS * axis.length() {
                continue;
            }
            // Persistent coplanarity is covered by the vertex tests.
            if before.abs() <= EPS * axis.length() && after.abs() <= EPS * axis.length() {
                continue;
            }
            // Check the finite segments at the instant of coplanarity.
            let f = (before / (before - after)).clamp(0., 1.);
            let at = |i: usize| original[i] + (moved[i] - original[i]) * f;
            let apart = |a: usize, b: usize, c: usize, n: Vec3d| {
                let x = (at(a) - at(c)).dot(n);
                let y = (at(b) - at(c)).dot(n);
                x * y > 0.
            };
            if !apart(a, b, c, v.cross(axis)) && !apart(c, d, a, u.cross(axis)) {
                return None;
            }
        }
    }
    Some(())
}

// Project each face with the winding of the outside. Keep the same
// vertex indices on adjoining faces when triangulating around holes.
fn fill(out: &mut TriMesh, n: Vec3d, rings: Vec<Vec<u32>>) -> Option<()> {
    let p = out.vertices[*rings.first()?.first()? as usize];
    let u = (out.vertices[rings[0][1] as usize] - p).normalize();
    let v = n.cross(u);
    let mut ids = BTreeMap::new();
    let mut loops = Vec::new();
    for ring in rings {
        let mut points = Vec::new();
        for k in ring {
            let d = out.vertices[k as usize] - p;
            let xy = [u.dot(d), v.dot(d)];
            if ids.insert(xy.map(f64::to_bits), k).is_some() {
                return None;
            }
            points.push(xy);
        }
        loops.push(points);
    }
    let mut count = 0;
    for region in region::regions_from_loops(loops) {
        let (points, triangles) = region.triangulate();
        count += points.len();
        if triangles.len() + 2 != points.len() + 2 * region.holes.len() {
            return None;
        }
        for tri in triangles {
            let [a, b, c] = tri.map(|i| ids.get(&points[i as usize].map(f64::to_bits)).copied());
            let (a, b, c) = (a?, b?, c?);
            out.add_triangle(a, b, c);
        }
    }
    (count == ids.len()).then_some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_counts_patches_holes_and_their_edges() {
        let loops = vec![vec![0, 1, 2, 3], vec![4, 5, 6, 7], vec![8, 9, 10, 11]];
        let at = |i: u32| {
            let (left, right) = [(0., 6.), (2., 4.), (8., 10.)][i as usize / 4];
            let x = if matches!(i % 4, 1 | 2) { right } else { left };
            let y = if i % 4 < 2 { left } else { right };
            Vec3d::new(x, y, 0.)
        };
        let n = Vec3d::new(0., 0., 1.);
        let on = |x, y| touches(&loops, n, Vec3d::new(x, y, 0.), at);
        assert!(on(1., 1.) && on(9., 9.));
        assert!(!on(3., 3.) && !on(7., 7.));
        assert!(on(2., 3.) && on(4., 4.) && on(6., 5.));
    }
}
