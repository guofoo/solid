//! N-412. The facets of a bevel can be perfectly flat and in the wrong place.
//! Measure the change while we still have both meshes, before later booleans
//! erase its boundary. This lives on the evaluation, never in the document.
use crate::P3;
use makepad_csg_mesh::{volume::mesh_volume, TriMesh};
use std::collections::BTreeMap;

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
