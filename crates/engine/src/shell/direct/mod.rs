//! Flat stock. Rebuild a convex shell from the two sets of supporting
//! planes, or a rectilinear one from the cells between wall coordinates.
//! An unsupported construction leaves the original route available.
use super::{FacePick, TriMesh};
use makepad_csg_math::{dvec3, Vec3d};

mod cells;
mod convex;

pub(super) const PLANE_TOLERANCE: f64 = 2e-6;

type Pick = (usize, FacePick);

pub(super) fn build(
    stock: &TriMesh,
    t: f64,
    open: &[Pick],
    stop: &dyn Fn() -> bool,
) -> Result<Option<TriMesh>, crate::BuildError> {
    // None means unsupported. Once a builder has found air but proved it
    // unreachable, erosion must not turn that answer into a sealed success.
    let mut covered = false;
    let body = convex::build(stock, t, open, &mut covered, stop);
    let body = if covered || body.is_some() {
        body
    } else {
        cells::build(stock, t, open, &mut covered, stop)
    };
    if covered {
        // The inset can lose a cap before triangulation finishes.
        // Neither an interrupted nor a failed pairing proves coverage.
        if stop() {
            return Err(crate::BuildError::cancelled());
        }
        if !body.as_ref().is_some_and(super::closed) {
            return Err(crate::BuildError::new(super::NOT_CLOSED));
        }
        return Err(super::aperture::covered());
    }
    Ok(body)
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
    convex::build(stock, t, open, &mut false, stop)
}

// Use the same distance for placement, fallback planes and opening clearance.
pub(super) fn rounding(stock: &TriMesh) -> f64 {
    let bounds = stock.bounding_box();
    let reach = [bounds.min, bounds.max]
        .iter()
        .flat_map(|p| [p.x, p.y, p.z])
        .fold(0., |a: f64, c| a.max(c.abs()));
    crate::finish_spread::rounding(reach, bounds.size().length())
}

/// The flat builder must place a wall to a hundredth of its thickness.
pub(super) fn resolved(rounding: f64, t: f64) -> bool {
    t > 1e2 * rounding
}

pub(super) fn single_caps(stock: &TriMesh, open: &[Pick]) -> bool {
    cells::openings(stock, open).is_some()
}
