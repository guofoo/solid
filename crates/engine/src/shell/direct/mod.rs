//! Flat stock. Rebuild a convex shell from the two sets of supporting
//! planes, or a rectilinear one from the cells between wall coordinates.
//! An unsupported construction leaves the original route available.
use super::{known_planar, FacePick, Solid, TriMesh};
use makepad_csg_math::{dvec3, Vec3d};

mod cells;
mod convex;

type Pick = (usize, FacePick);

pub(super) fn supported(stock: &Solid) -> bool {
    known_planar(stock)
        || matches!(stock, Solid::DraftedExtrude { profile, .. }
        if profile.outlines.iter().all(super::straight))
}

pub(super) fn build(
    stock: &TriMesh,
    t: f64,
    open: &[Pick],
    stop: &dyn Fn() -> bool,
) -> Option<TriMesh> {
    convex::build(stock, t, open, false, stop).or_else(|| cells::build(stock, t, open, stop))
}

pub(super) fn on_cap(m: &TriMesh, i: usize, pick: FacePick, eps: f64) -> bool {
    let [x, y, z] = pick.point;
    let p = dvec3(x, y, z);
    let [x, y, z] = pick.normal;
    let n = dvec3(x, y, z);
    let (a, b, c) = m.triangle_vertices(i);
    [a, b, c].iter().all(|&q| (q - p).dot(n).abs() < eps)
}

// New surfaces must pair without any seam repair. This also rules out
// collapsing two facets into one, or joining two solids along an edge.
fn paired(mesh: &TriMesh) -> bool {
    let mut edges = std::collections::HashSet::new();
    for tri in &mesh.triangles {
        let pts = tri.map(|i| {
            let p = mesh.vertices[i as usize];
            [p.x + 0., p.y + 0., p.z + 0.].map(f64::to_bits)
        });
        for j in 0..3 {
            let (a, b) = (pts[j], pts[(j + 1) % 3]);
            if a == b || !edges.insert((a, b)) {
                return false;
            }
        }
    }
    !edges.is_empty() && edges.iter().all(|&(a, b)| edges.contains(&(b, a)))
}

pub(super) fn reference(
    stock: &TriMesh,
    t: f64,
    open: &[Pick],
    stop: &dyn Fn() -> bool,
) -> Option<TriMesh> {
    convex::build(stock, t, open, true, stop)
}

pub(super) fn single_caps(stock: &TriMesh, open: &[Pick]) -> bool {
    cells::openings(stock, open).is_some()
}
