//! Distances on the geometry shown in the view. An axis is unbounded, an edge
//! ends at its vertices, and a face is bounded by its trim.
mod planar_pair;
pub(crate) mod trim;
use crate::display::{cross, dot, sub, unit};
use crate::{FacePick, P3};
use makepad_csg_brep_model::query::on_triangle;

type Pair = [P3; 2];

/// The sine of the largest angle at which two lines are still parallel.
const PARALLEL_SIN: f64 = 1e-8;

fn at(origin: P3, direction: P3, t: f64) -> P3 {
    std::array::from_fn(|i| origin[i] + t * direction[i])
}

fn norm2(a: P3) -> f64 {
    dot(a, a)
}

#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub at: P3,
    pub along: P3,
    extent: Option<f64>,
}

impl Line {
    pub fn edge(a: P3, b: P3) -> Self {
        let delta = sub(b, a);
        Self {
            at: a,
            along: unit(delta).unwrap_or_default(),
            extent: Some(norm2(delta).sqrt()),
        }
    }
    pub fn axis(at: P3, along: P3) -> Self {
        Self {
            at,
            along: unit(along).unwrap_or_default(),
            extent: None,
        }
    }
    pub fn with_anchor_near(self, point: P3) -> Self {
        debug_assert!(self.extent.is_none());
        Self {
            at: self.nearest(point),
            ..self
        }
    }
    fn place(self, t: f64) -> P3 {
        at(
            self.at,
            self.along,
            self.extent.map_or(t, |end| t.clamp(0., end)),
        )
    }
    pub fn nearest(self, point: P3) -> P3 {
        self.place(dot(sub(point, self.at), self.along))
    }
    fn closest(self, other: Self) -> Pair {
        let n = cross(self.along, other.along);
        let n2 = norm2(n);
        let delta = sub(other.at, self.at);
        // Below an angle of 1e-8 rad (0.000001 mm over 100 mm, the kernel's
        // tolerance) two lines are parallel: their spacing is taken at the
        // picks. Solving them as skew divides by the residual of a placement
        // or a circle fit and puts the closest points, and the guide, millions
        // of kilometres away, where two axes tilted in their common plane
        // cross and read 0. v0.20 held this tolerance; v0.30.1 compared with 0.
        let t = if n2 > PARALLEL_SIN * PARALLEL_SIN {
            dot(cross(delta, other.along), n) / n2
        } else {
            0.
        };
        let y = other.nearest(self.place(t));
        let mut best = Best::new([self.nearest(y), y]);
        for (line, opposite, reverse) in [(self, other, false), (other, self, true)] {
            if let Some(end) = line.extent {
                for t in [0., end] {
                    let p = line.place(t);
                    let q = opposite.nearest(p);
                    best.consider(if reverse { [q, p] } else { [p, q] });
                }
            }
        }
        best.points
    }

    fn to_triangle(self, tri: [P3; 3]) -> Pair {
        let [a, b, c] = tri;
        let normal = cross(sub(b, a), sub(c, a));
        let slope = dot(normal, self.along);
        let p = if slope == 0. {
            self.at
        } else {
            self.place(dot(normal, sub(a, self.at)) / slope)
        };
        let mut best = Best::new([p, on_triangle(p, a, b, c)]);
        // If the line misses the interior, the minimum is on the boundary
        // of the triangle or at an endpoint of the segment.
        for [a, b] in sides(tri) {
            best.consider(self.closest(Self::edge(a, b)));
        }
        if let Some(end) = self.extent {
            for p in [self.at, self.place(end)] {
                best.consider([p, on_triangle(p, a, b, c)]);
            }
        }
        best.points
    }
}

fn sides([a, b, c]: [P3; 3]) -> [Pair; 3] {
    [[a, b], [b, c], [c, a]]
}

struct Best {
    points: Pair,
    squared: f64,
}
impl Best {
    fn new(points: Pair) -> Self {
        Self {
            points,
            squared: norm2(sub(points[0], points[1])),
        }
    }
    fn consider(&mut self, points: Pair) {
        let candidate = Self::new(points);
        if candidate.squared < self.squared {
            *self = candidate;
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum Piece {
    Point(P3),
    Line(Line),
    Triangle([P3; 3]),
}

impl Piece {
    fn closest(self, other: Self) -> Pair {
        use self::Line as LineGeometry;
        use Piece::*;
        match (self, other) {
            (Point(a), Point(b)) => [a, b],
            (Point(p), Line(l)) => [p, l.nearest(p)],
            (Point(p), Triangle([a, b, c])) => [p, on_triangle(p, a, b, c)],
            (Line(a), Line(b)) => a.closest(b),
            (Line(l), Triangle(t)) => l.to_triangle(t),
            (Triangle(a), Triangle(b)) => {
                let mut best = Best::new([a[0], b[0]]);
                for (x, y, reverse) in [(a, b, false), (b, a, true)] {
                    for [p, q] in sides(x) {
                        let [u, v] = LineGeometry::edge(p, q).to_triangle(y);
                        best.consider(if reverse { [v, u] } else { [u, v] });
                        if best.squared == 0. {
                            return best.points;
                        }
                    }
                }
                best.points
            }
            _ => {
                let [q, p] = other.closest(self);
                [p, q]
            }
        }
    }

    fn vertices(self) -> [P3; 3] {
        match self {
            Self::Point(p) => [p; 3],
            Self::Line(l) => [l.at, l.place(l.extent.unwrap_or(0.)), l.at],
            Self::Triangle(t) => t,
        }
    }

    fn plane_distance(self, plane: FacePick) -> f64 {
        if let Self::Line(l) = self {
            if l.extent.is_none() && dot(l.along, plane.normal).abs() > 1e-14 {
                return 0.;
            }
        }
        let d = self
            .vertices()
            .map(|p| dot(sub(p, plane.point), plane.normal));
        let min = d.into_iter().fold(f64::INFINITY, f64::min);
        let max = d.into_iter().fold(f64::NEG_INFINITY, f64::max);
        min.max(-max).max(0.)
    }
}

#[derive(Debug)]
enum Node {
    Leaf(Vec<Piece>),
    Fork(Box<[Tree; 2]>),
}

#[derive(Debug)]
struct Tree {
    lo: P3,
    hi: P3,
    node: Node,
}

impl Tree {
    fn build(mut pieces: Vec<Piece>) -> Self {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in pieces.iter().flat_map(|p| p.vertices()) {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        let node = if pieces.len() <= 8 {
            Node::Leaf(pieces)
        } else {
            let span = sub(hi, lo);
            let axis = (0..3).max_by(|&i, &j| span[i].total_cmp(&span[j])).unwrap();
            let middle = pieces.len() / 2;
            let center = |p: &Piece| p.vertices().iter().map(|v| v[axis]).sum::<f64>();
            pieces.select_nth_unstable_by(middle, |a, b| center(a).total_cmp(&center(b)));
            let right = pieces.split_off(middle);
            Node::Fork(Box::new([Self::build(pieces), Self::build(right)]))
        };
        Self { lo, hi, node }
    }

    fn first(&self) -> Piece {
        match &self.node {
            Node::Leaf(items) => items[0],
            Node::Fork(children) => children[0].first(),
        }
    }

    fn visit(&self, f: &mut impl FnMut(Piece)) {
        match &self.node {
            Node::Leaf(items) => items.iter().copied().for_each(f),
            Node::Fork(children) => children.iter().for_each(|c| c.visit(f)),
        }
    }

    fn closest(&self, other: &Self, best: &mut Best, reverse: bool) {
        let gap: P3 = std::array::from_fn(|i| {
            (self.lo[i] - other.hi[i])
                .max(other.lo[i] - self.hi[i])
                .max(0.)
        });
        if norm2(gap) >= best.squared {
            return;
        }
        match (&self.node, &other.node) {
            (Node::Fork(children), _) => {
                for c in children.iter() {
                    other.closest(c, best, !reverse);
                }
            }
            (_, Node::Fork(_)) => other.closest(self, best, !reverse),
            (Node::Leaf(a), Node::Leaf(b)) => {
                for p in a {
                    for q in b {
                        let [u, v] = p.closest(*q);
                        best.consider(if reverse { [v, u] } else { [u, v] });
                    }
                }
            }
        }
    }
}

#[derive(Debug)]
enum Parts {
    One(Piece),
    Many(Tree),
}

#[derive(Debug)]
pub struct MeasureShape {
    parts: Parts,
    faceted: bool,
    region: Option<trim::Region>,
}

#[derive(Debug)]
pub struct MeasuredGap {
    pub points: [P3; 2],
    pub approximate: bool,
}

impl MeasureShape {
    pub fn point(p: P3) -> Self {
        Self {
            parts: Parts::One(Piece::Point(p)),
            faceted: false,
            region: None,
        }
    }
    pub fn line(l: Line) -> Self {
        Self {
            parts: Parts::One(Piece::Line(l)),
            faceted: false,
            region: None,
        }
    }

    fn bounded(pieces: Vec<Piece>) -> Option<Self> {
        (!pieces.is_empty()).then(|| Self {
            parts: Parts::Many(Tree::build(pieces)),
            faceted: false,
            region: None,
        })
    }
    pub fn face(mesh: &crate::Mesh, face: u32, place: impl Fn(P3) -> P3) -> Option<Self> {
        let mut shape = Self::bounded(
            mesh.face_triangles()
                .filter(|(id, _)| *id == face)
                .map(|(_, t)| Piece::Triangle(t.map(&place)))
                .collect(),
        )?;
        let trim = mesh.measure_trims.get(&face);
        shape.faceted = !mesh.exact
            || mesh.face_info.get(face as usize)?.normal.is_none()
            || trim.is_some_and(|t| t.region.as_ref().is_none_or(trim::Region::curved));
        shape.region = trim.and_then(|t| t.region.as_ref()).and_then(|r| r.placed(place));
        Some(shape)
    }
    pub fn edge(mesh: &crate::Mesh, edge: u32, place: impl Fn(P3) -> P3) -> Option<Self> {
        let mut shape = Self::bounded(
            mesh.edges
                .iter()
                .zip(&mesh.edge_of)
                .filter(|(_, id)| **id == edge)
                .map(|(s, _)| {
                    let [a, b] = s.map(|p| place(p.map(f64::from)));
                    Piece::Line(Line::edge(a, b))
                })
                .collect(),
        )?;
        shape.faceted = true;
        Some(shape)
    }

    pub fn measure(&self, other: &Self) -> MeasuredGap {
        if let (Some(a), Some(b)) = (&self.region, &other.region) {
            if a.curved() || b.curved() {
                return a.measure_region(b);
            }
        }
        for (face, query, reverse) in [(self, other, false), (other, self, true)] {
            if let (Some(region), Parts::One(piece)) = (&face.region, &query.parts) {
                if let Some([a, b]) = region.to_piece(*piece) {
                    return MeasuredGap {
                        points: if reverse { [b, a] } else { [a, b] },
                        approximate: false,
                    };
                }
            }
        }
        MeasuredGap {
            points: self.closest_facets(other),
            approximate: self.faceted || other.faceted,
        }
    }
    fn closest_facets(&self, other: &Self) -> Pair {
        match (&self.parts, &other.parts) {
            (Parts::One(a), Parts::One(b)) => a.closest(*b),
            (Parts::One(a), Parts::Many(b)) => {
                let mut best = Best::new(a.closest(b.first()));
                b.visit(&mut |p| best.consider(a.closest(p)));
                best.points
            }
            (Parts::Many(_), Parts::One(_)) => {
                let [q, p] = other.closest_facets(self);
                [p, q]
            }
            (Parts::Many(a), Parts::Many(b)) => {
                let mut best = Best::new(a.first().closest(b.first()));
                a.closest(b, &mut best, false);
                best.points
            }
        }
    }
    pub fn distance_to_plane(&self, plane: FacePick) -> (f64, bool) {
        if let Some(region) = &self.region {
            return (region.plane_distance(plane), false);
        }
        let mm = match &self.parts {
            Parts::One(p) => p.plane_distance(plane),
            Parts::Many(tree) => {
                let mut min = f64::INFINITY;
                tree.visit(&mut |p| min = min.min(p.plane_distance(plane)));
                min
            }
        };
        (mm, self.faceted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finite_edges_end_but_axes_extend_beyond_their_picks() {
        let a = Line::edge([0.; 3], [4., 0., 0.]);
        let b = Line::edge([5., -2., 3.], [5., 2., 3.]);
        assert_eq!(a.closest(b), [[4., 0., 0.], [5., 0., 3.]]);
        let x = Line::axis([0.; 3], [1., 0., 0.]);
        assert_eq!(x.closest(b), [[5., 0., 0.], [5., 0., 3.]]);
        let parallel = Line::axis([7., 2., 0.], [-1., 0., 0.]);
        let [p, q] = x.closest(parallel);
        assert_eq!(norm2(sub(p, q)), 4.);
    }

    #[test]
    fn parallel_rim_axes_keep_the_guide_on_the_part_but_a_real_tilt_remains_skew() {
        let first = Line::axis([47.5, 9., 0.], [0., 1., 0.]);
        let z = -47.5 * 3_f64.sqrt() / 2.;
        for sign in [1., -1.] {
            let second = Line::axis([23.75, 12., z], [1e-16, sign, 2e-16]);
            let [p, q] = first.closest(second);
            assert!((norm2(sub(p, q)).sqrt() - 47.5).abs() < 1e-10, "{p:?} to {q:?}");
            assert!((9.-p[1]).abs() < 1e-10 && (9.-q[1]).abs() < 1e-10);
        }

        // A tilt far below what a part can hold, in the plane of both axes:
        // as infinite lines they would cross 47.5e12 mm away and read 0.
        for tilt in [1e-14, 1e-12, 1e-10, 1e-9] {
            let second = Line::axis([0., 12., 0.], [tilt, 1., 0.]);
            for [p, q] in [first.closest(second), second.closest(first)] {
                assert!((norm2(sub(p, q)).sqrt() - 47.5).abs() < 1e-6, "tilt {tilt}: {p:?} to {q:?}");
                assert!([p, q].iter().all(|x| (8.999..=12.001).contains(&x[1])), "tilt {tilt}: {p:?} to {q:?}");
            }
        }

        // Genuinely skew axes have a unique normal even at a small angle.
        let tilted = Line::axis([48.5, 9., 3.], [1e-6, 1., 0.]);
        let [p, q] = first.closest(tilted);
        assert!((norm2(sub(p, q)).sqrt() - 3.).abs() < 1e-9);
        assert!((p[1] - (9. - 1e6)).abs() < 1e-3);
    }

    #[test]
    fn an_axis_over_a_trimmed_opening_measures_to_its_boundary() {
        // Frame a square opening with four rectangular strips, in the XZ plane.
        let mut pieces = Vec::new();
        for [x, z, u, v] in [
            [-5., -5., -2., 5.],
            [2., -5., 5., 5.],
            [-2., 2., 2., 5.],
            [-2., -5., 2., -2.],
        ] {
            let [a, b, c, d] = [[x, 0., z], [u, 0., z], [u, 0., v], [x, 0., v]];
            pieces.extend([Piece::Triangle([a, b, c]), Piece::Triangle([a, c, d])]);
        }
        let face = MeasureShape::bounded(pieces).unwrap();
        let axis = MeasureShape::line(Line::axis([0., 8., 0.], [0., -1., 0.]));
        let [p, q] = axis.measure(&face).points;
        assert_eq!(p, [0.; 3]);
        assert_eq!(q[1], 0.);
        assert_eq!(norm2(sub(p, q)), 4.);
        let [u, v] = face.measure(&axis).points;
        assert_eq!([u, v], [q, p]);
    }

    #[test]
    fn intersecting_and_disjoint_triangles_report_points_on_both_patches() {
        let flat = Piece::Triangle([[0.; 3], [4., 0., 0.], [0., 4., 0.]]);
        let crossing = Piece::Triangle([[1., 1., -2.], [2., 1., 2.], [1., 3., 1.]]);
        for (a, b) in [(flat, crossing), (crossing, flat)] {
            let [p, q] = a.closest(b);
            assert!(norm2(sub(p, q)) < 1e-20);
        }
        let separate = Piece::Triangle([[5., 0., 0.], [6., 0., 0.], [6., 1., 0.]]);
        assert_eq!(flat.closest(separate), [[4., 0., 0.], [5., 0., 0.]]);
    }
}
