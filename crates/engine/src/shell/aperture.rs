//! A cavity somewhere in the body does not prove that a particular face opens.
//! Find air on the picked island, in a region that was material before the cut.
use super::{direct, BuildError, FacePick, TriMesh, EPS};
use makepad_csg_math::{dvec3, Vec3d};
use makepad_csg_mesh::bvh::{closest_on_tri, Bvh};
use std::collections::{HashMap, HashSet};

pub(super) fn covered() -> BuildError {
    crate::FeatureRefusal::ShellCovered.into()
}

// A supporting plane can have disjoint islands. Only cross whole shared edges,
// including across vertex seams. The count tells the cutter if this is a split cap.
pub(super) fn island(
    mesh: &TriMesh,
    seed: usize,
    pick: FacePick,
    eps: f64,
) -> (HashSet<usize>, usize) {
    let [x, y, z] = pick.normal;
    let n = dvec3(x, y, z);
    let mut neighbors = vec![Vec::new(); mesh.triangle_count()];
    let mut edges = HashMap::new();
    let mut count = 0;
    for (i, tri) in mesh.triangles.iter().enumerate() {
        if !direct::on_cap(mesh, i, pick, eps) || mesh.triangle_normal(i).dot(n) < 1. - 1e-8 {
            continue;
        }
        count += 1;
        let corners = tri.map(|k| {
            let v = mesh.vertices[k as usize];
            [v.x, v.y, v.z].map(|c| (c + 0.).to_bits())
        });
        for k in 0..3 {
            let mut edge = [corners[k], corners[(k + 1) % 3]];
            edge.sort_unstable();
            if edge[0] != edge[1] {
                if let Some(j) = edges.insert(edge, i) {
                    neighbors[i].push(j);
                    neighbors[j].push(i);
                }
            }
        }
    }
    let mut patch = HashSet::new();
    let mut pending = vec![seed];
    while let Some(i) = pending.pop() {
        if patch.insert(i) {
            pending.extend_from_slice(&neighbors[i]);
        }
    }
    (patch, count)
}

type Triangle = [[f64; 2]; 3];

// Intersect the triangulation with a line between successive vertex levels.
// Merge adjacent intervals so a triangulation seam cannot pass for a hole.
fn sections(tris: &[Triangle], y: f64, eps: f64) -> Vec<[f64; 2]> {
    let mut pieces = Vec::new();
    for tri in tris {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for i in 0..3 {
            let [a, b] = tri[i];
            let [c, d] = tri[(i + 1) % 3];
            if (b > y) != (d > y) {
                let x = a + (c - a) * ((y - b) / (d - b));
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
        if hi > lo {
            pieces.push([lo, hi]);
        }
    }
    pieces.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<[f64; 2]> = Vec::new();
    for [lo, hi] in pieces {
        if let Some(last) = out.last_mut() {
            if lo <= last[1] + eps {
                last[1] = last[1].max(hi);
                continue;
            }
        }
        out.push([lo, hi]);
    }
    out
}

pub(crate) fn check(
    stock: &TriMesh,
    result: &TriMesh,
    open: &[(usize, FacePick)],
    stop: &dyn Fn() -> bool,
) -> Result<(), BuildError> {
    if open.is_empty() {
        return Ok(());
    }
    let eps = EPS
        .max(direct::rounding(stock))
        .max(direct::rounding(result));
    let after = Bvh::build(result);
    'pick: for &(seed, pick) in open {
        let (patch, _) = island(stock, seed, pick, eps);
        let [x, y, z] = pick.point;
        let at = dvec3(x, y, z);
        let [x, y, z] = pick.normal;
        let n = dvec3(x, y, z);
        let guide = if z.abs() < 0.9 {
            dvec3(0., 0., 1.)
        } else {
            dvec3(0., 1., 0.)
        };
        let u = guide.cross(n).normalize();
        let v = n.cross(u);
        let project = |m: &TriMesh, i: usize| {
            m.triangles[i].map(|j| {
                let p = m.vertices[j as usize] - at;
                [p.dot(u), p.dot(v)]
            })
        };
        let face: Vec<_> = patch.iter().map(|&i| project(stock, i)).collect();
        let reach = result
            .vertices
            .iter()
            .map(|&p| (p - at).dot(n))
            .fold(0., f64::max);
        let clear = |p| {
            // At a point inside the patch, keep a disc of positive radius
            // clear of every other stock face (including bore and island
            // boundaries). A ball missing the entire result, reaching past
            // its support plane, joins outside air to newly removed stock.
            // No parity ray from a point almost on a triangulation seam.
            after
                .closest(p)
                .is_some_and(|(d, _, _)| d > reach + 4. * eps)
                && (0..stock.triangle_count()).all(|i| {
                    if patch.contains(&i) {
                        return true;
                    }
                    let (a, b, c) = stock.triangle_vertices(i);
                    closest_on_tri(p, a, b, c).distance(p) > 4. * eps
                })
        };
        let cap: Vec<_> = (0..result.triangle_count())
            .filter(|&i| direct::on_cap(result, i, pick, eps))
            .map(|i| project(result, i))
            .collect();
        let mut levels: Vec<_> = face.iter().chain(&cap).flatten().map(|p| p[1]).collect();
        levels.sort_unstable_by(f64::total_cmp);
        levels.dedup();
        // Widest strips first. Include even narrow strips: a bevel can leave a slit.
        let mut strips: Vec<_> = levels.windows(2).collect();
        strips.sort_unstable_by(|a, b| (b[1] - b[0]).total_cmp(&(a[1] - a[0])));
        for strip in strips {
            if stop() {
                return Err(BuildError::cancelled());
            }
            let y = (strip[0] + strip[1]) * 0.5;
            let rim = sections(&cap, y, eps);
            for [mut left, right] in sections(&face, y, eps) {
                for &[lo, hi] in rim.iter().chain(&[[right, right]]) {
                    let end = right.min(lo);
                    if end - left > 2. * eps {
                        let p: Vec3d = at + u * ((left + end) * 0.5) + v * y;
                        if clear(p) {
                            continue 'pick;
                        }
                    }
                    left = left.max(hi);
                    if left >= right {
                        break;
                    }
                }
            }
        }
        return Err(covered());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ends(m: &TriMesh, x: f64) -> [(usize, FacePick); 2] {
        [1., -1.]
            .map(|z| crate::finish::outer_face(m, [x + 0.45, 0.01, 0.5 * z], [0., 0., z]).unwrap())
    }

    #[test]
    fn neither_an_existing_bore_nor_another_opening_counts() {
        let cube = makepad_csg_mesh::make_unit_cube();
        let picks = ends(&cube, 0.);
        for n in [1, 2] {
            let cut = direct::build(&cube, 0.1, &picks[..n], &|| false)
                .unwrap()
                .unwrap();
            check(&cube, &cut, &picks[..n], &|| false).unwrap();
            let caps = ends(&cut, 0.);
            assert!(check(&cut, &cut, &caps, &|| false).is_err());
            if n == 1 {
                assert!(check(&cube, &cut, &picks, &|| false).is_err());
            }
        }
    }

    #[test]
    fn only_the_picked_island_can_supply_the_aperture() {
        let mut cube = makepad_csg_mesh::make_unit_cube();
        let picks = ends(&cube, 0.);
        let mut result = direct::build(&cube, 0.1, &picks, &|| false)
            .unwrap()
            .unwrap();
        let mut next = cube.clone();
        for p in &mut next.vertices {
            p.x += 2.;
        }
        cube.merge(&next);
        result.merge(&next);
        check(&cube, &result, &picks, &|| false).unwrap();
        assert!(check(&cube, &result, &ends(&cube, 2.), &|| false).is_err());
    }
}
