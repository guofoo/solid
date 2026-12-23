//! N-412. The facets of a bevel can be perfectly flat and in the wrong place.
//! Measure the change while we still have both meshes, before later booleans
//! erase its boundary. This lives on the evaluation, never in the document.
use crate::P3;
use makepad_csg_mesh::{volume::mesh_volume, TriMesh};
use std::collections::BTreeMap;

/// How far a corner can stand from where a construction asks it to be for the doubles at its
/// place (mm): computed `reach` mm from the origin, each coordinate rounds by up to half a unit
/// in its last place, at most `reach` times half the double's own rounding, so the corner moves
/// by at most the square root of three times that; and what the construction works out about
/// the body's own middle (a solve, a sum) is held to four doubles' rounding of the body's
/// `size` (round 4 of `shellwalls1`, N-650).
pub(crate) fn rounding_at(reach: f64, size: f64) -> f64 {
    3_f64.sqrt() / 2. * f64::EPSILON * reach + 4. * f64::EPSILON * size
}

/// Distance (mm) for rounding at the largest absolute coordinate (N-657).
/// The Shell refusal includes the stock diagonal as `span` for construction
/// across the stock. Exact volume passes zero. The integral uses coordinates
/// at this reach even for a sketch drawn there without a move. On 4,567 exact
/// builds the least factor was 1.83 spacings at reach. With this factor of
/// four times epsilon the worst miss used 30.01% of its allowance (3.3× margin).
pub(crate) fn rounding(reach: f64, span: f64) -> f64 {
    4. * f64::EPSILON * (reach + span)
}

/// A body's area (mm2) and the perimeters of its triangles together (mm).
pub(crate) fn area_and_edges(body: &TriMesh) -> [f64; 2] {
    let (mut area, mut edges) = (0., 0.);
    for i in 0..body.triangle_count() {
        let (a, b, c) = body.triangle_vertices(i);
        area += body.triangle_area(i);
        edges += a.distance(b) + b.distance(c) + c.distance(a);
    }
    [area, edges]
}

/// The largest coordinate of a box (mm), and its diagonal.
pub(crate) fn reach_and_size(lo: [f64; 3], hi: [f64; 3]) -> (f64, f64) {
    let reach = lo.iter().chain(&hi).fold(0., |r: f64, c| r.max(c.abs()));
    (reach, (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt())
}

/// The rounding at the place a body stands ([`rounding_at`]), from its box.
pub(crate) fn standing(lo: [f64; 3], hi: [f64; 3]) -> f64 {
    let (reach, size) = reach_and_size(lo, hi);
    rounding_at(reach, size)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FinishSpread {
    pub volume: f64,
    pub area: f64,
    pub span: P3,
}

impl FinishSpread {
    pub fn key(self) -> [u64; 5] {
        let [x, y, z] = self.span;
        [self.volume, self.area, x, y, z].map(f64::to_bits)
    }

    /// Every corner of a body of `area` and triangle perimeters `edges` worked out again, each
    /// up to `d` mm from where it is asked: the volume moves by at most `d` times the area, the
    /// area by `d` times the perimeters, and each width by twice `d`.
    pub fn rounded(&mut self, d: f64, [area, edges]: [f64; 2]) {
        self.volume += d * area;
        self.area += d * edges;
        for span in &mut self.span {
            *span += 2. * d;
        }
    }

    pub fn add(&mut self, other: Self) {
        self.volume += other.volume;
        self.area += other.area;
        for (span, more) in self.span.iter_mut().zip(other.span) {
            *span += more;
        }
    }

    /// Copies of `body` put where each matrix (3 rows of 4) takes it, and whether that turns
    /// it (N-650). Each copy's corners round to the doubles where it lands, and to those where
    /// the body stood before: whatever put it there worked them out once more, and only the
    /// place it ends at is counted otherwise ([`crate::Mesh`]'s own). A turn rounds each of the
    /// three products and two sums of a coordinate, and the turn's own entries, by at most
    /// half a unit in the last place of what they are: six roundings of the body's farthest
    /// coordinate along the corner's move, at most. A copy that is not moved is not counted.
    pub fn moved(&mut self, body: &TriMesh, moves: impl IntoIterator<Item = ([[f64; 4]; 3], bool)>) {
        if body.triangle_count() == 0 {
            return;
        }
        let bounds = body.bounding_box();
        let (lo, hi) = ([bounds.min.x, bounds.min.y, bounds.min.z], [bounds.max.x, bounds.max.y, bounds.max.z]);
        let (before, size) = reach_and_size(lo, hi);
        let mut sizes = None;
        for (m, turned) in moves {
            if m == [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]] {
                continue;
            }
            // An affine map is largest on a box at one of its corners.
            let after = (0..8).map(|corner| {
                let p: [f64; 3] = std::array::from_fn(|k| if corner >> k & 1 == 0 { lo[k] } else { hi[k] });
                (0..3).map(|i| (m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3]).abs()).fold(0., f64::max)
            }).fold(0., f64::max);
            let turn = if turned { 6. * f64::EPSILON * before } else { 0. };
            let d = rounding_at(before + after, size) + turn;
            self.rounded(d, *sizes.get_or_insert_with(|| area_and_edges(body)));
        }
    }

    // Add just this branch's copies. The stock and any preceding tools
    // already in the accumulator are outside the repeat.
    pub fn repeat(&mut self, before: Self, count: u32) {
        self.volume += (self.volume - before.volume) * f64::from(count - 1);
        self.area += (self.area - before.area) * f64::from(count - 1);
    }

    // Rotate only this operand. A linear copy has the same two supporting
    // planes relative to its seed, irrespective of the number of copies.
    pub fn turn(&mut self, before: Self, rotation: P3, keep: bool) {
        if rotation == [0.; 3] || self.span == before.span {
            return;
        }
        let rows = crate::placement_matrix([0.; 3], rotation);
        self.span = std::array::from_fn(|k| {
            let moved = (0..3)
                .map(|j| rows[k][j].abs() * (self.span[j] - before.span[j]))
                .sum::<f64>();
            let span = before.span[k] + moved;
            if keep {
                span.max(self.span[k])
            } else {
                span
            }
        });
    }

    pub fn blend(&mut self, stock: &TriMesh, result: &TriMesh, change: P3) {
        self.volume += (mesh_volume(stock).abs() - mesh_volume(result).abs()).abs();
        let a = stock.bounding_box();
        for (span, loss) in self.span.iter_mut().zip(change) {
            *span += loss;
        }
        // A cut can split and retriangulate a stock triangle. Compare oriented
        // supporting planes, not triangle identities or the net area change:
        // the two strips replaced by a bevel and the new face largely cancel.
        let mut planes = BTreeMap::new();
        for (mesh, sign) in [(stock, 1.), (result, -1.)] {
            for i in 0..mesh.triangles.len() {
                let (p, q, r) = mesh.triangle_vertices(i);
                let cross = (q - p).cross(r - p);
                let twice = cross.length();
                if twice == 0. {
                    continue;
                }
                let n = cross / twice;
                let plane = [n.x, n.y, n.z, n.dot(p - a.min)].map(|x| (x * 1e8).round() as i64);
                *planes.entry(plane).or_insert(0.) += sign * twice / 2.;
            }
        }
        let lost: f64 = planes.values().map(|v| v.max(0.)).sum();
        let gained: f64 = planes.values().map(|v| (-v).max(0.)).sum();
        self.area += lost.max(gained);
    }
}
