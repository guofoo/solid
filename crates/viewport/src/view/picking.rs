//! Body-local bounds for rays and for the six planes around an edge pick.
use super::*;
use std::ops::Range;

#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub min: V3,
    pub max: V3,
}

impl Bounds {
    pub fn points(points: impl IntoIterator<Item = V3>) -> Self {
        let mut bounds = Self {
            min: [f64::INFINITY; 3],
            max: [f64::NEG_INFINITY; 3],
        };
        for p in points {
            bounds = bounds.union(Self { min: p, max: p });
        }
        bounds
    }

    fn union(self, other: Self) -> Self {
        Self {
            min: std::array::from_fn(|i| self.min[i].min(other.min[i])),
            max: std::array::from_fn(|i| self.max[i].max(other.max[i])),
        }
    }

    pub fn ray(self, o: V3, d: V3, far: f64) -> bool {
        // Match the tolerance in the barycentric test for rays along a shared edge.
        let pad = 4e-12
            * self
                .min
                .into_iter()
                .chain(self.max)
                .map(f64::abs)
                .fold(1., f64::max);
        ray_box(o, d, self.min.map(|x| x - pad), self.max.map(|x| x + pad))
            .is_some_and(|near| near <= far)
    }
}

enum Children {
    Split(usize, usize),
    Leaf(Range<usize>),
}

struct Node {
    bounds: Bounds,
    children: Children,
}

struct Entry {
    bounds: Bounds,
    id: usize,
}

#[derive(Default)]
pub(super) struct Tree {
    nodes: Vec<Node>,
    ids: Vec<usize>,
}

impl Tree {
    pub fn build(bounds: impl Iterator<Item = Bounds>) -> Self {
        let mut entries: Vec<_> = bounds
            .enumerate()
            .map(|(id, bounds)| Entry { bounds, id })
            .collect();
        let mut tree = Self::default();
        if !entries.is_empty() {
            tree.branch(&mut entries, 0);
        }
        tree.ids = entries.into_iter().map(|entry| entry.id).collect();
        tree
    }

    fn branch(&mut self, entries: &mut [Entry], start: usize) -> usize {
        let bounds = entries
            .iter()
            .map(|entry| entry.bounds)
            .reduce(Bounds::union)
            .unwrap();
        let index = self.nodes.len();
        self.nodes.push(Node {
            bounds,
            children: Children::Leaf(start..start + entries.len()),
        });
        if entries.len() > 8 {
            let middle = entries.len() / 2;
            let extent = sub(bounds.max, bounds.min);
            let axis = (0..3)
                .max_by(|&i, &j| extent[i].total_cmp(&extent[j]))
                .unwrap();
            let center = |entry: &Entry| entry.bounds.min[axis] + entry.bounds.max[axis];
            entries.select_nth_unstable_by(middle, |a, b| center(a).total_cmp(&center(b)));
            let (left, right) = entries.split_at_mut(middle);
            let left = self.branch(left, start);
            let right = self.branch(right, start + middle);
            self.nodes[index].children = Children::Split(left, right);
        }
        index
    }

    pub fn query(&self, overlaps: impl Fn(Bounds) -> bool) -> Vec<usize> {
        let mut found = Vec::new();
        if !self.nodes.is_empty() {
            self.visit(0, &overlaps, &mut found);
        }
        // Keep the mesh's order for depth and distance ties.
        found.sort_unstable();
        found
    }

    fn visit(&self, index: usize, overlaps: &impl Fn(Bounds) -> bool, found: &mut Vec<usize>) {
        let node = &self.nodes[index];
        if !overlaps(node.bounds) {
            return;
        }
        match &node.children {
            Children::Split(a, b) => {
                self.visit(*a, overlaps, found);
                self.visit(*b, overlaps, found);
            }
            Children::Leaf(range) => found.extend(&self.ids[range.clone()]),
        }
    }
}

#[derive(Default)]
pub(super) struct Picking {
    pub triangles: Tree,
    pub edges: Tree,
    faces_by_id: Vec<(u32, usize)>,
    edges_by_id: Vec<(u32, usize)>,
}

impl Picking {
    pub fn new(mesh: &MeshData) -> Self {
        let memberships = |mapping: &[u32], len| {
            let mut groups: Vec<_> = mapping.iter().copied().take(len).zip(0..).collect();
            groups.sort_unstable();
            groups
        };
        Self {
            triangles: Tree::build(mesh.indices.chunks_exact(3).map(|tri| {
                Bounds::points(
                    tri.iter()
                        .map(|&i| mesh.positions[i as usize].map(f64::from)),
                )
            })),
            edges: Tree::build(
                mesh.edges
                    .iter()
                    .take(mesh.edge_of.len())
                    .map(|segment| Bounds::points(segment.map(|p| p.map(f64::from)))),
            ),
            faces_by_id: memberships(&mesh.face_of, mesh.indices.len() / 3),
            edges_by_id: memberships(&mesh.edge_of, mesh.edges.len()),
        }
    }

    fn group(&self, part: Part) -> &[(u32, usize)] {
        let (by_id, id) = match part {
            Part::Face(id) => (&self.faces_by_id, id),
            Part::Edge(id) => (&self.edges_by_id, id),
        };
        let start = by_id.partition_point(|&(key, _)| key < id);
        let end = by_id[start..].partition_point(|&(key, _)| key == id) + start;
        &by_id[start..end]
    }

    pub fn members(&self, part: Part) -> impl Iterator<Item = usize> + '_ {
        self.group(part).iter().map(|&(_, i)| i)
    }

    pub fn member_count(&self, part: Part) -> usize {
        self.group(part).len()
    }
}

#[cfg(test)]
pub(super) mod counts {
    use std::cell::Cell;

    thread_local! {
        pub static TRIANGLES: Cell<usize> = const { Cell::new(0) };
        pub static EDGES: Cell<usize> = const { Cell::new(0) };
        pub static PREPARATIONS: Cell<usize> = const { Cell::new(0) };
        pub static OVERLAY_MEMBERS: Cell<usize> = const { Cell::new(0) };
    }
}

#[derive(Clone, Copy)]
pub(super) struct SurfaceHit<'a> {
    pub(super) body: &'a SceneBody,
    /// Original mesh triangle, or None for the section cap.
    pub(super) triangle: Option<usize>,
    pub(super) distance: f64,
}

impl State {
    /// The nearest body a ray hits, and where.
    pub(super) fn pick(&self, o: V3, d: V3) -> Option<(u64, V3)> {
        self.surface(o, d).map(|hit| (hit.body.id, add(o, scale(d, hit.distance))))
    }

    pub(super) fn surface(&self, o: V3, d: V3) -> Option<SurfaceHit<'_>> {
        let mut best = None;
        self.visit_surfaces(o,d,false,|hit| {
            let distance = hit.distance;
            best = Some(hit);
            distance
        });
        best
    }

    /// The visitor returns the farthest depth still of interest. A normal click
    /// narrows it at each nearer surface; Select Other keeps the whole ray.
    pub(super) fn visit_surfaces<'a>(&'a self, o: V3, d: V3, both_sides: bool, mut visit: impl FnMut(SurfaceHit<'a>) -> f64) {
        let mut far = f64::INFINITY;
        let forward_component = dot(d, self.camera.basis().2);
        for shown in &self.shown {
            let m = &shown.body.matrix;
            let mesh = &shown.body.mesh;
            let (lo, ld) = (to_local_point(m, o), to_local_dir(m, d));
            let (min, max) = (mesh.min.map(f64::from), mesh.max.map(f64::from));
            let Some(enter) = ray_box(lo, ld, min, max) else {
                continue;
            };
            if enter > far {
                continue;
            }
            let section = self.sections.get(&shown.body.id);
            let candidates = shown.render.picking.triangles.query(|bounds| bounds.ray(lo, ld, far));
            #[cfg(test)]
            picking::counts::TRIANGLES.set(picking::counts::TRIANGLES.get() + candidates.len());
            for i in candidates {
                let tri = &mesh.indices[3 * i..3 * i + 3];
                let p = |i: u32| mesh.positions[i as usize].map(f64::from);
                let [a, b, c] = [tri[0], tri[1], tri[2]].map(p);
                let Some(t) = ray_triangle_sided(lo, ld, a, b, c, both_sides) else { continue };
                if self.camera.draws_depth(t * forward_component)
                    && t < far
                    && section.is_none_or(|s| s.plane.keeps_hit([a, b, c], add(lo, scale(ld, t))))
                {
                    far = visit(SurfaceHit { body: &shown.body, triangle: Some(i), distance: t });
                }
            }
            if let Some(section) = section {
                let candidates = section.picking.query(|bounds| bounds.ray(lo, ld, far));
                #[cfg(test)]
                picking::counts::TRIANGLES.set(picking::counts::TRIANGLES.get() + candidates.len());
                for i in candidates {
                    let [a, b, c] = section.triangles[i];
                    if let Some(t) = ray_triangle_sided(lo, ld, a, b, c, both_sides) {
                        if self.camera.draws_depth(t * forward_component) && t < far {
                            far = visit(SurfaceHit { body: &shown.body, triangle: None, distance: t });
                        }
                    }
                }
            }
        }
    }
}
