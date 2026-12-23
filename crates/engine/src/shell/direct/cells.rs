//! Rectilinear stock with re-entrant corners. Between a boundary plane
//! and its two translates the answer to the wall test is constant.
use super::super::EPS;
use super::{dvec3, on_cap, paired, Pick, TriMesh, Vec3d};

type Cell = [usize; 3];
type Grid = [Vec<f64>; 3];

fn axis(p: Vec3d) -> [f64; 3] {
    [p.x, p.y, p.z]
}

// For one point in each cell count crossings to +X. A point on a
// triangulation diagonal must count that plane just once, and must count it
// wherever the stock stands: the middle of a corner cell of a square side lies
// on that side's diagonal, and away from the origin the doubles put it a hair
// outside both triangles, which lost a strip of wall (round 4 of
// `shellwalls1`: an L 12345.678 mm out lost 456 mm² of its 0.057 mm wall). A
// point is inside to the rounding of the coordinates at the stock's place, far
// less than any cell's half width there.
fn occupied(stock: &TriMesh, [x, y, z]: [f64; 3]) -> bool {
    let reach = [x, y, z].iter().fold(0f64, |a, c| a.max(c.abs()));
    let slack = 16. * f64::EPSILON * reach;
    let mut crossings = Vec::<f64>::new();
    for j in 0..stock.triangle_count() {
        let (a, b, c) = stock.triangle_vertices(j);
        if a.x <= x || (b.x - a.x).abs() > EPS || (c.x - a.x).abs() > EPS {
            continue;
        }
        let signed = |a: Vec3d, b: Vec3d| {
            let edge = (b.y - a.y).hypot(b.z - a.z);
            ((b.y - a.y) * (z - a.z) - (b.z - a.z) * (y - a.y), slack * edge)
        };
        let sides = [signed(a, b), signed(b, c), signed(c, a)];
        if (sides.iter().all(|&(s, e)| s >= -e) || sides.iter().all(|&(s, e)| s <= e))
            && !crossings.iter().any(|&q| (q - a.x).abs() < EPS)
        {
            crossings.push(a.x)
        }
    }
    crossings.len() % 2 == 1
}

fn planes(stock: &TriMesh, t: f64) -> Option<Grid> {
    let bb = stock.bounding_box();
    let mut grid: Grid = Default::default();
    for i in 0..stock.triangle_count() {
        let n = axis(stock.triangle_normal(i));
        let j = n.iter().position(|p| p.abs() > 1. - 1e-12)?;
        let (a, b, c) = stock.triangle_vertices(i);
        let x = axis(a)[j];
        if (axis(b)[j] - x).abs() > EPS || (axis(c)[j] - x).abs() > EPS {
            return None;
        }
        for u in [x, x - t, x + t] {
            if u >= axis(bb.min)[j] && u <= axis(bb.max)[j] {
                grid[j].push(u)
            }
        }
    }
    for p in &mut grid {
        p.sort_by(f64::total_cmp);
        p.dedup_by(|x, y| (*x - *y).abs() < EPS);
        if !(2..=36).contains(&p.len()) {
            return None;
        }
    }
    Some(grid)
}

// Skipping an outer plane is safe only if the picked island is all
// there is on that plane. Leave split caps to the connected face walk.
pub(super) fn openings(stock: &TriMesh, open: &[Pick]) -> Option<[[bool; 2]; 3]> {
    let bb = stock.bounding_box();
    let mut omit = [[false; 2]; 3];
    for &(seed, pick) in open {
        let j = pick.normal.iter().position(|p| p.abs() > 1. - 1e-12)?;
        let side = usize::from(pick.normal[j] > 0.);
        let bound = axis([bb.min, bb.max][side])[j];
        if omit[j][side] || (pick.point[j] - bound).abs() > EPS {
            return None;
        }
        let mut islands: std::collections::HashSet<_> = (0..stock.triangle_count())
            .filter(|&i| on_cap(stock, i, pick, EPS))
            .collect();
        let mut by_edge = std::collections::HashMap::new();
        let mut adjacent = std::collections::HashMap::<_, Vec<_>>::new();
        for &i in &islands {
            let v = stock.triangles[i]
                .map(|k| crate::topology::weld_key(axis(stock.vertices[k as usize])));
            for k in 0..3 {
                let edge = crate::topology::edge_key([v[k], v[(k + 1) % 3]]);
                if let Some(j) = by_edge.insert(edge, i) {
                    adjacent.entry(i).or_default().push(j);
                    adjacent.entry(j).or_default().push(i);
                }
            }
        }
        let mut pending = vec![seed];
        while let Some(i) = pending.pop() {
            if islands.remove(&i) {
                pending.extend(adjacent.remove(&i).unwrap_or_default())
            }
        }
        if !islands.is_empty() {
            return None;
        }
        omit[j][side] = true;
    }
    Some(omit)
}

pub(super) fn build(
    stock: &TriMesh,
    t: f64,
    open: &[Pick],
    covered: &mut bool,
    stop: &dyn Fn() -> bool,
) -> Option<TriMesh> {
    let grid = planes(stock, t)?;
    let omit = openings(stock, open)?;
    let dim = [0, 1, 2].map(|i| grid[i].len() - 1);
    let index = |[x, y, z]: Cell| (x * dim[1] + y) * dim[2] + z;
    let mut solid = vec![false; dim.iter().product()];
    let mut material = solid.clone();
    let cells = || {
        (0..dim[0]).flat_map(|x| (0..dim[1]).flat_map(move |y| (0..dim[2]).map(move |z| [x, y, z])))
    };
    let middle = |a: Cell| [0, 1, 2].map(|i| (grid[i][a[i]] + grid[i][a[i] + 1]) / 2.);
    for a in cells() {
        if stop() {
            return None;
        }
        solid[index(a)] = occupied(stock, middle(a));
    }
    // For a mitre the whole cube of radius t must fit in the stock.
    // Only the picked caps allow the cube to extend past a bound.
    let mut reached = [[false; 2]; 3];
    let mut air = false;
    for a in cells() {
        if !solid[index(a)] {
            continue;
        }
        if stop() {
            return None;
        }
        let p = middle(a);
        let mut wall = false;
        let overlaps = [0, 1, 2].map(|i| {
            let u = p[i];
            if (!omit[i][0] && u - t < grid[i][0]) || (!omit[i][1] && u + t > grid[i][dim[i]]) {
                wall = true
            }
            let start = grid[i].partition_point(|&v| v <= u - t).saturating_sub(1);
            let end = grid[i].partition_point(|&v| v < u + t).min(dim[i]);
            start..end
        });
        wall |= overlaps[0].clone().any(|x| {
            overlaps[1]
                .clone()
                .any(|y| overlaps[2].clone().any(|z| !solid[index([x, y, z])]))
        });
        material[index(a)] = wall;
        if !wall {
            air = true;
            for i in 0..3 {
                reached[i][0] |= a[i] == 0;
                reached[i][1] |= a[i] + 1 == dim[i];
            }
        }
    }
    if !air {
        return None;
    }
    // Even a cavity that missed a pick needs a closed boundary as evidence.
    *covered = omit != reached;
    let mut out = TriMesh::new();
    for a in cells() {
        if !material[index(a)] {
            continue;
        }
        for i in 0..3 {
            for side in 0..2 {
                let mut b = a;
                if side == 0 && a[i] > 0 || side == 1 && a[i] + 1 < dim[i] {
                    b[i] = a[i] + 2 * side - 1;
                    if material[index(b)] {
                        continue;
                    }
                }
                let [w, u, v, q] = [[0, 0], [1, 0], [1, 1], [0, 1]].map(|[m, n]| {
                    let mut b = a;
                    b[i] += side;
                    b[(i + 1) % 3] += m;
                    b[(i + 2) % 3] += n;
                    out.add_vertex(dvec3(grid[0][b[0]], grid[1][b[1]], grid[2][b[2]]))
                });
                if side == 1 {
                    out.add_triangle(w, u, v);
                    out.add_triangle(w, v, q)
                } else {
                    out.add_triangle(w, v, u);
                    out.add_triangle(w, q, v)
                }
            }
        }
    }
    paired(&out).then_some(out)
}
