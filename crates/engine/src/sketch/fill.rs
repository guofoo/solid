//! Reuse the edited region's triangle indices while its boundaries move.
//! Only the window keeps these indices. Every new pose supplies its own vertices.
use super::{cad, P2};
use std::collections::HashMap;

#[derive(Default)]
pub struct SketchFillCache(Vec<Option<Connectivity>>);

struct Connectivity {
    loops: Vec<usize>,
    faces: Vec<[u32; 3]>,
}

fn ccw(a: P2, b: P2, c: P2) -> bool {
    let left = (b[0] - a[0]) * (c[1] - a[1]);
    let right = (b[1] - a[1]) * (c[0] - a[0]);
    left - right > 1e-14_f64.max((left.abs() + right.abs()) * 8. * f64::EPSILON)
}

// A single turn about an interior point certifies a simple boundary. A concave
// loop whose mean lies outside its kernel can always use the usual triangulator.
fn single_turn(points: &[P2], outer: bool) -> bool {
    let sum = points
        .iter()
        .fold([0.; 2], |[x, y], p| [x + p[0], y + p[1]]);
    let center = sum.map(|x| x / points.len() as f64);
    let mut turns = 0;
    for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
        if !(if outer {
            ccw(center, a, b)
        } else {
            ccw(center, b, a)
        }) {
            return false;
        }
        turns += usize::from(a[1] <= center[1] && b[1] > center[1]);
    }
    turns == 1
}

impl Connectivity {
    // The sum of the oriented triangle boundaries must be exactly the outer
    // loop and the hole loops. This is checked once for the kernel's indices.
    fn new(region: &cad::Region, faces: &[[u32; 3]]) -> Option<Self> {
        if faces.is_empty() {
            return None;
        }
        let mut edges = HashMap::<(u32, u32), i32>::new();
        let mut add = |a: u32, b: u32| {
            let direction = if a < b { 1 } else { -1 };
            *edges.entry((a.min(b), a.max(b))).or_default() += direction;
        };
        for &[a, b, c] in faces {
            add(a, b);
            add(b, c);
            add(c, a);
        }
        let mut base = 0;
        let loops: Vec<_> = region.loops().map(Vec::len).collect();
        for &len in &loops {
            for i in 0..len {
                add((base + (i + 1) % len) as u32, (base + i) as u32);
            }
            base += len;
        }
        edges.values().all(|&n| n == 0).then(|| Self {
            loops,
            faces: faces.to_vec(),
        })
    }

    fn fits(&self, region: &cad::Region, points: &[P2]) -> bool {
        // At each interior position the sum of the positive triangles' winding
        // numbers equals the boundary winding. With simple oriented loops this
        // is exactly one inside the material and zero in each hole and outside.
        self.loops.iter().copied().eq(region.loops().map(Vec::len))
            && region
                .loops()
                .enumerate()
                .all(|(i, l)| single_turn(l, i == 0))
            && self
                .faces
                .iter()
                .all(|&[a, b, c]| ccw(points[a as usize], points[b as usize], points[c as usize]))
    }
}

impl SketchFillCache {
    pub(super) fn resize(&mut self, regions: usize) {
        self.0.resize_with(regions, || None);
    }

    pub(super) fn triangulate(
        &mut self,
        i: usize,
        region: &cad::Region,
    ) -> (Vec<P2>, Vec<[u32; 3]>) {
        let entry = &mut self.0[i];
        if let Some(old) = entry {
            let points: Vec<_> = region.loops().flatten().copied().collect();
            if old.fits(region, &points) {
                return (points, old.faces.clone());
            }
        }
        let (points, faces) = region.triangulate();
        // A convex outline without holes already takes the kernel's linear fan path.
        *entry = if region.holes.is_empty() && cad::region::is_strictly_convex(&region.outer) {
            None
        } else {
            Connectivity::new(region, &faces)
        };
        (points, faces)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Counterclockwise boundary, clockwise hole.
    fn plate(x: f64) -> cad::Region {
        cad::Region {
            outer: vec![[-10., -8.], [10., -8.], [10., 8.], [-10., 8.]],
            holes: vec![vec![
                [x - 2., -1.],
                [x - 2., 1.],
                [x + 2., 1.],
                [x + 2., -1.],
            ]],
        }
    }

    #[test]
    fn translating_a_hole_preserves_fill_and_never_covers_the_bore() {
        let mut c = SketchFillCache::default();
        c.resize(1);
        let (_, original) = c.triangulate(0, &plate(0.));
        let moved = plate(0.25);
        let points: Vec<_> = moved.loops().flatten().copied().collect();
        assert!(c.0[0].as_ref().unwrap().fits(&moved, &points));
        let (p, t) = c.triangulate(0, &moved);
        assert_eq!(original, t);
        assert_eq!(points, p);
        let mut area = 0.;
        for [a, b, c] in t {
            let [a, b, c] = [a, b, c].map(|v| p[v as usize]);
            assert!(moved.contains(std::array::from_fn(|i| (a[i] + b[i] + c[i]) / 3.)));
            area += ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2.;
        }
        assert_eq!(area, moved.area());
    }

    #[test]
    fn crossing_outside_a_plate_or_changing_loop_sizes_forces_new_triangles() {
        let plate = plate(0.);
        let (_, faces) = plate.triangulate();
        let cache = Connectivity::new(&plate, &faces).unwrap();
        let fits =
            |r: &cad::Region| cache.fits(r, &r.loops().flatten().copied().collect::<Vec<_>>());
        let mut changed = plate.clone();
        for p in &mut changed.holes[0] {
            p[0] += 15.;
        }
        assert!(!fits(&changed));
        changed = plate.clone();
        changed.holes[0].remove(0);
        assert!(!fits(&changed));
        changed = plate.clone();
        changed.holes[0].reverse();
        assert!(!fits(&changed));
        assert!(Connectivity::new(&plate, &faces[1..]).is_none());
    }

    #[test]
    fn repeated_turns_and_collinear_or_crossed_boundaries_are_ineligible() {
        let circle: Vec<_> = (0..5)
            .map(|i| {
                let a = std::f64::consts::TAU * f64::from(i) / 5.;
                [a.cos(), a.sin()]
            })
            .collect();
        assert!(single_turn(&circle, true));
        assert!(!single_turn(
            &[circle[0], circle[2], circle[4], circle[1], circle[3]],
            true
        ));
        assert!(!single_turn(&[[0., 0.], [1., 0.], [2., 0.]], true));
        assert!(!single_turn(
            &[[0., 0.], [1., 1.], [0., 1.], [1., 0.]],
            true
        ));
    }
}
