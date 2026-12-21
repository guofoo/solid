//! Flat stock. Rebuild a convex shell from the two sets of supporting
//! planes, or a rectilinear one from the cells between wall coordinates.
//! An unsupported construction leaves the original route available.
use super::{FacePick, TriMesh};
use makepad_csg_math::{dvec3, Vec3d};

mod cells;
mod convex;

type Pick = (usize, FacePick);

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

/// What the rounding of the built corners at their place can move the volume (mm3) and the
/// area (mm2) by. A corner is held to the nearest double of its coordinates, so it can stand
/// off its planes by a few units in the last place of the largest coordinate. Far from the
/// origin that is larger than the facets' rounding the display allows for: 1e6 sizes away
/// 0.05 mm walls were written up to twelve steps from the hand figure (round 3 of `shellwalls1`).
/// Moving every corner by `d` moves the volume by at most `d` times the area and the area by
/// at most `d` times the triangles' perimeters.
pub(super) fn placement(body: &TriMesh) -> [f64; 2] {
    let d = rounding(body);
    let (mut area, mut edges) = (0., 0.);
    for i in 0..body.triangle_count() {
        let (a, b, c) = body.triangle_vertices(i);
        area += body.triangle_area(i);
        edges += a.distance(b) + b.distance(c) + c.distance(a);
    }
    [d * area, d * edges]
}

// How far a corner can stand off its planes for the doubles at its place (mm).
fn rounding(body: &TriMesh) -> f64 {
    let bounds = body.bounding_box();
    let reach = [bounds.min, bounds.max]
        .iter()
        .flat_map(|p| [p.x, p.y, p.z])
        .fold(0., |a: f64, c| a.max(c.abs()));
    4. * f64::EPSILON * (reach + bounds.size().length())
}

/// Whether a wall of `t` stands where it is asked to, to a hundredth of itself, at the
/// stock's place: the route builds nothing it cannot place (round 3 of `shellwalls1`).
pub(super) fn resolved(stock: &TriMesh, t: f64) -> bool {
    t > 1e2 * rounding(stock)
}

pub(super) fn single_caps(stock: &TriMesh, open: &[Pick]) -> bool {
    cells::openings(stock, open).is_some()
}
