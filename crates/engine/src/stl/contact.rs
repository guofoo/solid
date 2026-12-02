//! Compare pairs of emitted facets against the same pair before STL rounding.
use super::*;

type Triangle = [P3; 3];

#[derive(Clone, Copy)]
struct Box3 {
    lo: [f32; 3],
    hi: [f32; 3],
}

impl Box3 {
    fn union(self, b: Self) -> Self {
        Self {
            lo: std::array::from_fn(|i| self.lo[i].min(b.lo[i])),
            hi: std::array::from_fn(|i| self.hi[i].max(b.hi[i])),
        }
    }

    fn overlaps(self, b: Self) -> bool {
        (0..3).all(|i| self.lo[i] <= b.hi[i] && b.lo[i] <= self.hi[i])
    }
}

struct Facet {
    body: usize,
    ids: [u32; 3],
    bounds: Box3,
}

struct Node {
    bounds: Box3,
    end: usize, // first node after this subtree
    facets: std::ops::Range<usize>,
}

// Traverse overlapping boxes without storing a potentially quadratic list of facet pairs.
fn partition(facets: &mut [Facet], start: usize, nodes: &mut Vec<Node>) {
    let bounds = facets.iter().map(|f| f.bounds).reduce(Box3::union).unwrap();
    let index = nodes.len();
    nodes.push(Node {
        bounds,
        end: index + 1,
        facets: start..start + facets.len(),
    });
    if facets.len() > 8 {
        let axis = (0..3)
            .max_by_key(|&i| (bounds.hi[i] - bounds.lo[i]).to_bits())
            .unwrap();
        let centre = |f: &Facet| f64::from(f.bounds.lo[axis]) + f64::from(f.bounds.hi[axis]);
        let mid = facets.len() / 2;
        facets.select_nth_unstable_by(mid, |a, b| centre(a).total_cmp(&centre(b)));
        let (left, right) = facets.split_at_mut(mid);
        partition(left, start, nodes);
        partition(right, start + mid, nodes);
        nodes[index].end = nodes.len();
    }
}

// Rounding can contract a short mesh edge. Its incident facets are still neighbours
// after omission of the zero-area facets, even with separate indices at a shading seam.
type Corner = (usize, [u64; 3]);

#[derive(Default)]
struct Contractions(HashMap<Corner, Corner>);

impl Contractions {
    fn root(&self, mut p: Corner) -> Corner {
        while let Some(&next) = self.0.get(&p) {
            p = next;
        }
        p
    }

    fn join(&mut self, a: Corner, b: Corner) {
        let (a, b) = (self.root(a), self.root(b));
        if a != b {
            self.0.insert(a.max(b), a.min(b));
        }
    }
}

fn corner(body: usize, local: P3) -> Corner {
    (body, local.map(|x| (x + 0.).to_bits()))
}

pub(super) fn new_intersection(surfaces: &[Surface], rounded: &[Vec<[f32; 3]>]) -> bool {
    let mut facets = Vec::new();
    let mut contracted = Contractions::default();
    for (body, s) in surfaces.iter().enumerate() {
        for &ids in &s.triangles {
            let p = ids.map(|i| rounded[body][i as usize]);
            let [a, b, c] = p.map(|v| v.map(f64::from));
            let emitted = normal(a, b, c);
            let [x, y, z] = ids.map(|i| s.local[i as usize]);
            if dot(emitted, normal(x, y, z)) <= 0. {
                // A collapsed or inverted sliver connects its two corner fans on
                // the original sheet. Only contract source edges within one output ULP.
                for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                    if (0..3).all(|k| p[i][k].min(p[j][k]).next_up() >= p[i][k].max(p[j][k])) {
                        let key = |k: usize| corner(body, s.local[ids[k] as usize]);
                        contracted.join(key(i), key(j));
                    }
                }
                if emitted == [0.; 3] {
                    continue;
                }
            }
            let bounds = p.map(|v| Box3 { lo: v, hi: v });
            facets.push(Facet {
                body,
                ids,
                bounds: bounds[0].union(bounds[1]).union(bounds[2]),
            });
        }
    }
    if facets.is_empty() {
        return false;
    }
    let mut nodes = Vec::new();
    partition(&mut facets, 0, &mut nodes);
    for (i, a) in facets.iter().enumerate() {
        let mut n = 0;
        while let Some(node) = nodes.get(n) {
            if node.facets.end <= i + 1 || !node.bounds.overlaps(a.bounds) {
                n = node.end;
                continue;
            }
            n += 1;
            if n != node.end {
                continue;
            }
            for b in &facets[node.facets.start.max(i + 1)..node.facets.end] {
                if a.bounds.overlaps(b.bounds)
                    && newly_touching(a, b, surfaces, rounded, &contracted)
                {
                    return true;
                }
            }
        }
    }
    false
}

fn newly_touching(
    a: &Facet,
    b: &Facet,
    surfaces: &[Surface],
    rounded: &[Vec<[f32; 3]>],
    contracted: &Contractions,
) -> bool {
    let local = |f: &Facet| f.ids.map(|i| surfaces[f.body].local[i as usize]);
    let (la, lb) = (local(a), local(b));
    if a.body == b.body && la.iter().any(|p| lb.contains(p)) {
        return false;
    }
    let (pa, pb) = (
        corners(&rounded[a.body], a.ids),
        corners(&rounded[b.body], b.ids),
    );
    if !intersects(pa.map(|p| sub(p, pa[0])), pb.map(|p| sub(p, pa[0])), 0.) {
        return false;
    }
    if !contracted.0.is_empty()
        && a.body == b.body
        && la.iter().any(|&p| {
            lb.iter()
                .any(|&q| contracted.root(corner(a.body, p)) == contracted.root(corner(b.body, q)))
        })
    {
        return false;
    }
    // Subtract the common origin before adding placement. Otherwise even f64
    // translation can hide a local gap in the reference.
    let offset = sub(surfaces[b.body].translation, surfaces[a.body].translation);
    let scale = |p: Triangle| p.into_iter().flatten().map(f64::abs).fold(0., f64::max);
    let tolerance = 4. * f64::EPSILON * (scale(la) + scale(lb));
    !intersects(
        la.map(|p| sub(p, la[0])),
        lb.map(|p| add(sub(p, la[0]), offset)),
        tolerance,
    )
}

// Separating axes of two triangles, including in-plane edge normals for coplanar faces.
fn intersects(a: Triangle, b: Triangle, tolerance: f64) -> bool {
    let edges = |p: Triangle| [sub(p[1], p[0]), sub(p[2], p[1]), sub(p[0], p[2])];
    let (ea, eb) = (edges(a), edges(b));
    let (na, nb) = (cross(ea[0], ea[1]), cross(eb[0], eb[1]));
    let separated = |axis| {
        let interval = |p: Triangle| {
            let x = p.map(|v| dot(v, axis));
            (x[0].min(x[1]).min(x[2]), x[0].max(x[1]).max(x[2]))
        };
        let (x, y) = (interval(a), interval(b));
        let error = tolerance * axis.into_iter().map(f64::abs).sum::<f64>();
        y.0 - x.1 > error || x.0 - y.1 > error
    };
    !separated(na)
        && !separated(nb)
        && !ea
            .iter()
            .any(|&e| separated(cross(na, e)) || eb.iter().any(|&f| separated(cross(e, f))))
        && !eb.iter().any(|&f| separated(cross(nb, f)))
}
