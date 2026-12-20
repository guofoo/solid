//! Plane-local sketch geometry in millimetres.
use crate::{BuildError, P3};
use makepad_csg_cad::{self as cad, sketch::shape_loop};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

mod fill;
pub(crate) mod footprint;
pub use fill::SketchFillCache;

pub type P2 = [f64; 2];
pub fn check_coordinate(p: P2) -> Result<(), String> {
    check_changed_coordinate(p, None)
}

fn check_changed_coordinate(p: P2, previous: Option<P2>) -> Result<(), String> {
    if (0..2).all(|i| p[i].is_finite() && (p[i].abs() <= 100_000_000. || previous.is_some_and(|old| old[i] == p[i]))) {
        Ok(())
    } else {
        Err("Sketch coordinates must be finite and within ±100000000 mm.".into())
    }
}
const INVALID_SKETCH_NUMBER: &str = "Sketch points and dimensions must be valid numbers.";

/// Origin-based sketch frame. Its axes are given by [`plane_axes`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plane {
    /// u = +X, v = +Y, normal = +Z.
    Xy,
    /// u = +X, v = −Z, normal = +Y.
    Xz,
    /// Right plane seen from +X: u = −Z, v = +Y, normal = +X.
    Yz,
}

impl Plane {
    pub(crate) fn kernel(self) -> makepad_csg_graph::Plane {
        use makepad_csg_graph::Plane as Kernel;
        match self {
            Self::Xy => Kernel::Xy,
            Self::Xz => Kernel::Xz,
            Self::Yz => Kernel::Yz,
        }
    }

    /// Makepad sees YZ from −X. A half-turn about Y changes that to the Right view.
    /// Use exact signs so points on the sketch plane stay on it at any distance.
    pub(crate) fn kernel_frame_scale(self) -> P3 {
        match self {
            Self::Yz => [-1., 1., -1.],
            Self::Xy | Self::Xz => [1.; 3],
        }
    }
}

/// Unit (u, v, normal) vectors in world coordinates.
pub fn plane_axes(plane: Plane) -> (P3, P3, P3) {
    let (u, v, n) = makepad_csg_graph::eval::plane_frame(plane.kernel());
    let [x, y, z] = plane.kernel_frame_scale();
    let world = |p: P3| [p[0] * x, p[1] * y, p[2] * z];
    (world([u.x, u.y, u.z]), world([v.x, v.y, v.z]), world([n.x, n.y, n.z]))
}

/// One closed outline in the plane's (u, v) coordinates.
#[derive(Clone, Debug, PartialEq)]
pub enum Outline {
    Rect {
        center: P2,
        size: P2,
    },
    Circle {
        center: P2,
        radius: f64,
    },
    /// The last point connects back to the start by a straight line.
    Path {
        start: P2,
        segments: Vec<Segment>,
    },
}
#[derive(Clone, Debug, PartialEq)]
pub enum Segment {
    Line { to: P2 },
    Arc { through: P2, to: P2 },
}

impl Profile {
    /// The same outlines with every v coordinate negated, in the same order and direction.
    pub(crate) fn mirrored_in_v(&self) -> Profile {
        let m = |p: P2| [p[0], -p[1]];
        Profile {
            outlines: self.outlines.iter().map(|o| match o {
                Outline::Rect { center, size } => Outline::Rect { center: m(*center), size: *size },
                Outline::Circle { center, radius } => Outline::Circle { center: m(*center), radius: *radius },
                Outline::Path { start, segments } => Outline::Path {
                    start: m(*start),
                    segments: segments.iter().map(|s| match s {
                        Segment::Line { to } => Segment::Line { to: m(*to) },
                        Segment::Arc { through, to } => Segment::Arc { through: m(*through), to: m(*to) },
                    }).collect(),
                },
            }).collect(),
        }
    }
}

impl Segment {
    fn end(&self) -> P2 {
        match self {
            Self::Line { to } | Self::Arc { to, .. } => *to,
        }
    }
}

/// Nested outlines alternate between material and holes.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Profile {
    pub outlines: Vec<Outline>,
}

pub(crate) fn tolerance() -> cad::Tolerance {
    cad::Tolerance { min_segments: 72, ..Default::default() }
}

// The circle through three points, with a signed sweep from start to end.
// Work relative to the start to avoid squaring absolute sketch coordinates.
struct Arc {
    endpoints: [P2; 2],
    center: P2,
    radius: f64,
    start: f64,
    sweep: f64,
}

impl Arc {
    fn circle(center: P2, radius: f64) -> Self {
        Self { endpoints: [[center[0] + radius, center[1]]; 2], center, radius, start: 0., sweep: TAU }
    }

    fn through(a: P2, b: P2, c: P2) -> Option<Self> {
        let [bx, by] = [b[0] - a[0], b[1] - a[1]];
        let [cx, cy] = [c[0] - a[0], c[1] - a[1]];
        let d = 2. * (bx * cy - by * cx);
        if d.abs() < 1e-12 {
            return None;
        }
        let b2 = bx * bx + by * by;
        let c2 = cx * cx + cy * cy;
        let x = (cy * b2 - by * c2) / d;
        let y = (bx * c2 - cx * b2) / d;
        let start = (-y).atan2(-x);
        let end = (cy - y).atan2(cx - x);
        let sign = d.signum();
        let sweep = sign * ((end - start) * sign).rem_euclid(TAU);
        Some(Self { endpoints: [a, c], center: [a[0] + x, a[1] + y], radius: x.hypot(y), start, sweep })
    }

    fn contains_angle(&self, angle: f64) -> bool {
        ((angle - self.start) * self.sweep.signum()).rem_euclid(TAU) <= self.sweep.abs()
    }

    fn at(&self, angle: f64) -> P2 {
        [self.center[0] + self.radius * angle.cos(), self.center[1] + self.radius * angle.sin()]
    }
}

impl Outline {
    fn finite(&self) -> bool {
        let point = |p: &P2| p.iter().all(|v| v.is_finite());
        match self {
            Self::Circle { center, radius } => point(center) && radius.is_finite(),
            Self::Rect { center, size } => point(center) && point(size),
            Self::Path { start, segments } => {
                point(start)
                    && segments.iter().all(|s| match s {
                        Segment::Line { to } => point(to),
                        Segment::Arc { through, to } => point(to) && point(through),
                    })
            }
        }
    }

    fn has_three_corners(start: P2, segments: &[Segment]) -> bool {
        let mut others = segments.iter().map(Segment::end).filter(|p| *p != start);
        others.next().is_some_and(|second| others.any(|p| p != second))
    }

    pub(crate) fn shape(&self) -> Result<cad::Shape, BuildError> {
        if !self.finite() {
            return Err(BuildError::new(INVALID_SKETCH_NUMBER));
        }
        match self {
            Self::Rect { center, size } => {
                if size.iter().any(|&s| s <= 0.) {
                    return Err(BuildError::new("A rectangle needs a width and height greater than zero."));
                }
                Ok(cad::Shape::Rect { center: *center, size: *size, corner: 0., chamfer: 0. })
            }
            Self::Circle { center, radius } => {
                if *radius <= 0. {
                    return Err(BuildError::new("The circle is too small to draw"));
                }
                Ok(cad::Shape::Circle { center: *center, r: *radius })
            }
            Self::Path { start, segments } => {
                let curved = segments.iter().any(|s| matches!(s, Segment::Arc { .. }));
                if !curved && !Self::has_three_corners(*start, segments) {
                    return Err(BuildError::new("A path needs at least three different corners"));
                }
                let segs = segments
                    .iter()
                    .map(|s| match s {
                        Segment::Line { to } => cad::Seg::Line(*to),
                        Segment::Arc { through, to } => cad::Seg::ArcThrough { through: *through, to: *to },
                    })
                    .collect();
                Ok(cad::Shape::Path { start: *start, segs })
            }
        }
    }

    fn contour(&self, allow_retrace: bool, stop: &dyn Fn() -> bool) -> Result<(cad::Shape, cad::Loop), BuildError> {
        let shape = self.shape()?;
        let points = shape_loop(&shape, &tolerance()).map_err(|reason| {
            if reason.ends_with("the arc's points are in a line") {
                BuildError::new("Three points in a straight line cannot form an arc.")
            } else {
                BuildError::new(reason)
            }
        })?;
        let area = cad::region::area(&points);
        if !area.is_finite() || area <= 1e-12 {
            return Err(BuildError::new("The outline encloses no usable area"));
        }
        if !allow_retrace && self.retraces(stop)? {
            return Err(BuildError::new("Two sides of the outline overlap."));
        }
        Ok((shape, points))
    }

    fn retraces(&self, stop: &dyn Fn() -> bool) -> Result<bool, BuildError> {
        if !matches!(self, Self::Path { .. }) { return Ok(false); }
        let edges = boundary(self);
        for (i, a) in edges.iter().enumerate() {
            for chunk in edges[..i].chunks(256) {
                crate::mesh_engine::check_cancelled(stop)?;
                if chunk.iter().any(|b| a.retraces(b)) { return Ok(true); }
            }
        }
        Ok(false)
    }

    /// Whether this outline can be committed as one closed sketch contour.
    pub fn validate(&self) -> Result<(), BuildError> {
        self.validate_contours(false)
    }

    /// A previously saved retraced path can be opened for repair.
    pub fn validate_stored(&self) -> Result<(), BuildError> {
        self.validate_contours(true)
    }

    fn validate_contours(&self, allow_retrace: bool) -> Result<(), BuildError> {
        if let Some(lobes) = self.lobes(&|| false)? {
            for lobe in lobes { lobe.contour(allow_retrace, &|| false)?; }
            return Ok(());
        }
        self.contour(allow_retrace, &|| false).map(|_| ())
    }

    /// Only newly entered coordinates are range-limited. A legacy outline may
    /// be reindexed or edited in one coordinate while retaining a distant one.
    pub fn check_input_coordinates(&self, previous: Option<&Outline>) -> Result<(), String> {
        fn coordinates(outline: &Outline) -> Vec<P2> {
            match outline {
                Outline::Rect { center, .. } | Outline::Circle { center, .. } => vec![*center],
                Outline::Path { start, segments } => {
                    let mut points = vec![*start];
                    for segment in segments {
                        if let Segment::Arc { through, .. } = segment { points.push(*through); }
                        points.push(segment.end());
                    }
                    points
                }
            }
        }
        let old = previous.map(coordinates).unwrap_or_default();
        for (i, p) in coordinates(self).into_iter().enumerate() {
            if check_changed_coordinate(p, old.get(i).copied()).is_err() && !old.contains(&p) {
                return check_coordinate(p);
            }
        }
        Ok(())
    }

    /// Plane-local minimum and maximum, including extrema between an arc's defining points.
    pub fn bounds(&self) -> [P2; 2] {
        match self {
            Self::Rect { center, size } => {
                [std::array::from_fn(|i| center[i] - size[i] / 2.), std::array::from_fn(|i| center[i] + size[i] / 2.)]
            }
            Self::Circle { center, radius } => [center.map(|x| x - radius), center.map(|x| x + radius)],
            Self::Path { start, segments } => {
                let mut low = *start;
                let mut high = *start;
                let mut include = |p: P2| {
                    for i in 0..2 {
                        low[i] = low[i].min(p[i]);
                        high[i] = high[i].max(p[i]);
                    }
                };
                let mut from = *start;
                for seg in segments {
                    if let Segment::Arc { through, to } = seg {
                        include(*through);
                        if let Some(arc) = Arc::through(from, *through, *to) {
                            for angle in [0., FRAC_PI_2, PI, -FRAC_PI_2] {
                                if arc.contains_angle(angle) {
                                    include(arc.at(angle));
                                }
                            }
                        }
                    }
                    from = seg.end();
                    include(from);
                }
                [low, high]
            }
        }
    }

    // Signed shoelace sum for the chords, plus the circular segment between each arc and its chord.
    fn signed_area(&self) -> f64 {
        match self {
            Self::Rect { size, .. } => size[0] * size[1],
            Self::Circle { radius, .. } => PI * radius * radius,
            Self::Path { start, segments } => {
                let mut from = *start;
                let mut twice_area = 0.;
                for seg in segments {
                    let to = seg.end();
                    twice_area += (from[0] - start[0]) * (to[1] - start[1]) - (from[1] - start[1]) * (to[0] - start[0]);
                    if let Segment::Arc { through, .. } = seg {
                        if let Some(arc) = Arc::through(from, *through, to) {
                            twice_area += arc.radius.powi(2) * (arc.sweep - arc.sweep.sin());
                        }
                    }
                    from = to;
                }
                twice_area / 2.
            }
        }
    }
}

// Intersect the sketch curves themselves. A shallow crossing can fit entirely
// between two vertices of a circle's display polygon.
enum Boundary {
    Line(P2, P2),
    Round(Arc),
}

fn boundary(outline: &Outline) -> Vec<Boundary> {
    match outline {
        Outline::Rect { .. } => {
            let [[l, b], [r, t]] = outline.bounds();
            let corners = [[l, b], [r, b], [r, t], [l, t]];
            (0..4).map(|i| Boundary::Line(corners[i], corners[(i + 1) % 4])).collect()
        }
        Outline::Circle { center, radius } => vec![Boundary::Round(Arc::circle(*center, *radius))],
        Outline::Path { start, segments } => {
            let mut edges = Vec::new();
            let mut from = *start;
            for s in segments {
                let to = s.end();
                match s {
                    Segment::Arc { through, .. } => {
                        if let Some(arc) = Arc::through(from, *through, to) { edges.push(Boundary::Round(arc)); }
                    }
                    Segment::Line { .. } if from != to => edges.push(Boundary::Line(from, to)),
                    _ => {}
                }
                from = to;
            }
            if from != *start { edges.push(Boundary::Line(from, *start)); }
            edges
        }
    }
}

impl Outline {
    /// Compare two non-circular boundaries in the first sketch's coordinates.
    /// A closed drawing can start at any vertex and go either way. An arc's
    /// halfway point distinguishes the two sweeps without relying on where
    /// the user happened to click its through point.
    pub(crate) fn same_trace(
        &self,
        other: &Outline,
        map: impl Fn(P2) -> P2,
        close: impl Fn(f64, f64) -> bool,
    ) -> bool {
        let a = boundary(self);
        let b = boundary(other);
        let n = a.len();
        if n == 0 || n != b.len() {
            return false;
        }
        let ends = |edge: &Boundary| match edge {
            Boundary::Line(p, q) => [*p, *q],
            Boundary::Round(arc) => arc.endpoints,
        };
        let same = |p: P2, q: P2| {
            let q = map(q);
            close(p[0], q[0]) && close(p[1], q[1])
        };
        let middle = |arc: &Arc| arc.at(arc.start + arc.sweep / 2.);
        let start = ends(&a[0])[0];
        let Some(k) = b.iter().position(|e| same(start, ends(e)[0])) else {
            return false;
        };
        [false, true].into_iter().any(|backwards| {
            a.iter().enumerate().all(|(i, left)| {
                let right = &b[if backwards {
                    (k + n - i - 1) % n
                } else {
                    (k + i) % n
                }];
                same(ends(left)[0], ends(right)[usize::from(backwards)])
                    && match (left, right) {
                        (Boundary::Line(..), Boundary::Line(..)) => true,
                        (Boundary::Round(x), Boundary::Round(y)) => same(middle(x), middle(y)),
                        _ => false,
                    }
            })
        })
    }
}

// A station has a construction point for the tangent directions and a
// section centre for the mesh. At a drawn corner the two coincide.
pub(crate) struct SweepStation {
    pub crossing: P2,
    pub centre: P2,
    pub miter_scale: f64,
}

impl SweepStation {
    fn at(point: P2) -> Self {
        Self { crossing: point, centre: point, miter_scale: 1. }
    }
}

impl crate::SweepPath {
    pub(crate) fn stations(
        &self,
        stop: &dyn Fn() -> bool,
        legs: &mut Vec<crate::sweep::TangentLegs>,
    ) -> Result<Vec<SweepStation>, BuildError> {
        let mut points = vec![SweepStation::at(self.start)];
        let mut drawn = Vec::new();
        let mut from = self.start;
        for (i, segment) in self.segments.iter().enumerate() {
            crate::mesh_engine::check_cancelled(stop)?;
            let to = segment.end();
            let edge = match *segment {
                Segment::Line { .. } => Boundary::Line(from, to),
                Segment::Arc { through, .. } => {
                    let arc = Arc::through(from, through, to).ok_or_else(|| BuildError::new("The path arc needs three points that are not in a straight line."))?;
                    let count = tolerance().segments(arc.radius, arc.sweep);
                    let step = arc.sweep / count as f64;
                    let scale = (step / 2.).cos();
                    legs.push(crate::sweep::TangentLegs::new(arc.radius, step, count));
                    let radius = arc.radius / scale;
                    for j in 0..count {
                        let angle = arc.start + (j as f64 + 0.5) * step;
                        let crossing = [arc.center[0] + radius * angle.cos(), arc.center[1] + radius * angle.sin()];
                        // ii-a (N-540). The facet correction assumes vertices on the drawn
                        // wall. The tangent crossing is at R / cos(step/2), so scale both
                        // its radius and the miter by that cosine to place the whole section.
                        // Except at each end: keep the first and last legs tangent. This
                        // keeps a line/arc join straight and an end exactly square to the
                        // wall. Even a small tilt can leave a strip beside a rim finish.
                        points.push(if j == 0 || j + 1 == count {
                            SweepStation::at(crossing)
                        } else {
                            let centre = std::array::from_fn(|k| arc.center[k] + scale * (crossing[k] - arc.center[k]));
                            SweepStation { crossing, centre, miter_scale: scale }
                        });
                    }
                    Boundary::Round(arc)
                }
            };
            // Test the drawn curves as well as the resulting faceted body.
            for (j, other) in drawn.iter().take(i.saturating_sub(1)).enumerate() {
                if j % 256 == 0 { crate::mesh_engine::check_cancelled(stop)?; }
                if !(self.closed && j == 0 && i + 1 == self.segments.len()) && edge.meets(other) {
                    return Err(BuildError::new("The sweep path crosses itself."));
                }
            }
            drawn.push(edge);
            points.push(SweepStation::at(to));
            from = to;
        }
        if self.closed {
            if from != self.start { return Err(BuildError::new("The closed path must return to its start.")); }
            points.pop();
        }
        Ok(points)
    }
}

impl Boundary {
    // Adjacent edges may share endpoints. Reject a positive length in common.
    fn retraces(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Line(a, b), Self::Line(c, d)) => {
                let (x, y) = (b[0] - a[0], b[1] - a[1]);
                let side = |p: &P2| x * (p[1] - a[1]) - y * (p[0] - a[0]);
                let i = usize::from(y.abs() > x.abs());
                side(c) == 0. && side(d) == 0. &&
                    a[i].min(b[i]).max(c[i].min(d[i])) < a[i].max(b[i]).min(c[i].max(d[i]))
            }
            (Self::Round(a), Self::Round(b)) if a.center == b.center && a.radius == b.radius => {
                let start = |arc: &Arc| (arc.start + arc.sweep.min(0.)).rem_euclid(TAU);
                let delta = (start(b) - start(a)).rem_euclid(TAU);
                delta < a.sweep.abs() || TAU - delta < b.sweep.abs()
            }
            _ => false,
        }
    }

    fn meets(&self, other: &Self) -> bool {
        let on_arc = |arc: &Arc, p: P2| arc.contains_angle((p[1] - arc.center[1]).atan2(p[0] - arc.center[0]));
        match (self, other) {
            (&Self::Line(a, b), &Self::Line(c, d)) => {
                let side = |a: P2, b: P2, p: P2| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
                let straddles = |a: f64, b: f64| a == 0. || b == 0. || a.is_sign_negative() != b.is_sign_negative();
                (0..2).all(|i| a[i].min(b[i]) <= c[i].max(d[i]) && c[i].min(d[i]) <= a[i].max(b[i]))
                    && straddles(side(a, b, c), side(a, b, d)) && straddles(side(c, d, a), side(c, d, b))
            }
            (Self::Line(a, b), Self::Round(arc)) | (Self::Round(arc), Self::Line(a, b)) => {
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let len = dx.hypot(dy);
                let (x, y) = (arc.center[0] - a[0], arc.center[1] - a[1]);
                let along = (x * dx + y * dy) / len;
                let dist = ((x * dy - y * dx) / len).abs();
                if dist > arc.radius { return false; }
                let half = ((arc.radius - dist) * (arc.radius + dist)).sqrt();
                [along - half, along + half].iter().any(|&t|
                    (0. ..=len).contains(&t) && on_arc(arc, [a[0] + dx * (t / len), a[1] + dy * (t / len)]))
            }
            (Self::Round(a), Self::Round(b)) => {
                let (dx, dy) = (b.center[0] - a.center[0], b.center[1] - a.center[1]);
                let dist = dx.hypot(dy);
                if dist == 0. {
                    return a.radius == b.radius && (a.contains_angle(b.start) || a.contains_angle(b.start + b.sweep)
                        || b.contains_angle(a.start) || b.contains_angle(a.start + a.sweep));
                }
                if dist > a.radius + b.radius || dist < (a.radius - b.radius).abs() { return false; }
                let along = 0.5 * (dist + (a.radius - b.radius) * (a.radius + b.radius) / dist);
                let half = ((a.radius - along) * (a.radius + along)).max(0.).sqrt();
                [-half, half].iter().any(|h| {
                    let p = [a.center[0] + (along * dx - h * dy) / dist, a.center[1] + (along * dy + h * dx) / dist];
                    on_arc(a, p) && on_arc(b, p)
                })
            }
        }
    }
}

impl Profile {
    /// Extent of every closed outline in the sketch plane, including arc extrema.
    pub fn outline_bounds(&self) -> Option<[P2; 2]> {
        self.outlines.iter().map(Outline::bounds).reduce(|[lo, hi], [a, b]| {
            [std::array::from_fn(|i| lo[i].min(a[i])), std::array::from_fn(|i| hi[i].max(b[i]))]
        })
    }

    pub(crate) fn resolved_at(&self, minimum: f64) -> bool {
        self.outlines.iter().all(|outline| boundary(outline).iter().all(|edge| match edge {
            Boundary::Line(a, b) => (b[0]-a[0]).hypot(b[1]-a[1]) >= minimum,
            Boundary::Round(arc) => arc.radius >= minimum && arc.radius*arc.sweep.abs() >= minimum,
        }))
    }

    /// Describe the boundary contact that prevents these closed outlines from building.
    pub fn overlap_reason(&self) -> Option<&'static str> {
        if crate::exact::enabled() && self.edge_hole().is_some() { return None; }
        let Ok(simple) = self.simple_outlines(&|| false) else { return Some("The outline crosses itself"); };
        if let Some(issue) = simple.contact_issue(&|| false).expect("no cancellation") {
            Some(issue.label())
        } else if self.outlines.iter().any(|o| o.retraces(&|| false).expect("no cancellation")) {
            Some("Two sides of the outline overlap")
        } else {
            None
        }
    }

    pub(crate) fn check_outline_overlap(&self, stop: &dyn Fn() -> bool) -> Result<(), BuildError> {
        if let Some(issue) = self.simple_outlines(stop)?.contact_issue(stop)? {
            return Err(issue.error());
        }
        Ok(())
    }

    pub(crate) fn sketch(&self) -> Result<cad::Sketch, BuildError> {
        self.sketch_cancellable(&|| false)
    }

    pub(crate) fn sketch_cancellable(&self, stop: &dyn Fn() -> bool) -> Result<cad::Sketch, BuildError> {
        if self.outlines.is_empty() {
            return Err(BuildError::new("The sketch is empty"));
        }
        // The region classifier silently drops zero-area loops beside a valid loop.
        // Validate each contour before handing the whole sketch to the graph.
        let simple = self.simple_outlines(stop)?;
        let (issue, anchors) = simple.mesh_contacts(stop)?;
        if let Some(issue) = issue { return Err(issue.error()); }
        let mut shapes = Vec::with_capacity(simple.outlines.len());
        for (outline, anchors) in simple.outlines.iter().zip(&anchors) {
            crate::mesh_engine::check_cancelled(stop)?;
            shapes.push(outline.anchored_contour(anchors, false, stop)?.0);
        }
        Ok(cad::Sketch::new(shapes))
    }
}

/// Material immediately below and above this profile. The matrix maps body mesh
/// coordinates to sketch (u, v, signed height), including both placements.
pub fn material_sides(mesh: &crate::Mesh, to_plane: [[f64; 4]; 3], profile: &Profile) -> Option<[bool; 2]> {
    let triangles = |regions: &[cad::Region]| -> Vec<[P2; 3]> {
        regions.iter().flat_map(|r| {
            let (points, indices) = r.triangulate();
            indices.into_iter().map(move |tri| tri.map(|i| points[i as usize]))
        }).collect()
    };
    let profile = match notch::notch(profile) {
        Some(notch) => notch.triangles,
        None => triangles(&profile.sketch().ok()?.regions(&tolerance()).ok()?),
    };
    let mut local = makepad_csg_mesh::TriMesh::new();
    let mut step: f64 = 1e-4;
    // Project the f32 uncertainty of each body coordinate onto the plane normal.
    // A picked plane can be displaced by the same rounding as the tested vertex.
    let error = 2. * f64::from(f32::EPSILON) * (0..3).map(|i| {
        to_plane[2][i].abs() * f64::from(mesh.min[i].abs().max(mesh.max[i].abs()))
    }).sum::<f64>();
    local.vertices.resize(mesh.positions.len(), Default::default());
    for (point, p) in local.vertices.iter_mut().zip(&mesh.positions) {
        let coord = |row: [f64; 4]| row[3] + (0..3).map(|i| row[i] * f64::from(p[i])).sum::<f64>();
        [point.x, point.y, point.z] = to_plane.map(coord);
        // A picked face originates in the f32 display mesh.
        if point.z.abs() <= error.max(1e-10) { point.z = 0.; }
        else { step = step.min(point.z.abs() / 2.); }
    }
    local.triangles.extend(mesh.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]));
    Some([-step, step].map(|z| {
        let section = cad::measure::section(&local, 2, z);
        triangles(&section).iter().any(|s| profile.iter().any(|p| triangles_overlap(s, p)))
    }))
}

// Two convex triangles overlap in area if their projections overlap strictly
// on all six edge normals. Touching along a line alone contains no material.
fn triangles_overlap(a: &[P2; 3], b: &[P2; 3]) -> bool {
    [a, b].iter().all(|t| (0..3).all(|i| {
        let p = t[i];
        let q = t[(i + 1) % 3];
        let interval = |tri: &[P2; 3]| tri.iter().map(|v|
            (q[0] - p[0]) * (v[1] - p[1]) - (q[1] - p[1]) * (v[0] - p[0])
        ).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(h), hi.max(h)));
        let (al, ah) = interval(a);
        let (bl, bh) = interval(b);
        al < bh && bl < ah
    }))
}

/// Line pairs and counter-clockwise fill triangles in the origin-based sketch plane.
#[derive(Debug, Default)]
pub struct SketchMesh {
    pub lines: Vec<[[f32; 3]; 2]>,
    pub fill_positions: Vec<[f32; 3]>,
    pub fill_indices: Vec<u32>,
    /// Area in mm², integrating circular edges before tessellation and subtracting holes.
    pub area: f64,
}

/// Tessellate outlines for drawing. Unfinished paths retain their drawable segments.
/// Only non-finite input is an error.
pub fn sketch_mesh(profile: &Profile, plane: Plane) -> Result<SketchMesh, BuildError> {
    mesh_profile(profile, plane, None)
}

impl SketchFillCache {
    pub fn mesh(&mut self, profile: &Profile, plane: Plane) -> Result<SketchMesh, BuildError> {
        mesh_profile(profile, plane, Some(self))
    }
}

fn mesh_profile(profile: &Profile, plane: Plane, mut cache: Option<&mut SketchFillCache>) -> Result<SketchMesh, BuildError> {
    let _timer = crate::sketch_trace::span("mesh");
    let (u, v, _) = plane_axes(plane);
    let world = |p: P2| std::array::from_fn(|i| (u[i] * p[0] + v[i] * p[1]) as f32);
    let mut mesh = SketchMesh::default();
    // The draw buffers use f32. Keep every segment whose two endpoints fit.
    let drawable = |p: &P2| p.iter().all(|&x| (x as f32).is_finite());
    let mut line = |a: P2, b: P2| {
        if drawable(&a) && drawable(&b) {
            mesh.lines.push([world(a), world(b)]);
        }
    };
    let mut contours = Vec::new();
    let simple = profile.simple_outlines(&|| false);
    let mut retraced = simple.is_err();
    let simple = simple.unwrap_or(std::borrow::Cow::Borrowed(profile));
    let (issue, anchors) = simple.mesh_contacts(&|| false)?;
    for (outline, anchors) in simple.outlines.iter().zip(&anchors) {
        if !outline.finite() {
            return Err(BuildError::new(INVALID_SKETCH_NUMBER));
        }
        match outline.anchored_contour(anchors, true, &|| false) {
            Ok((_, points)) => {
                retraced |= outline.retraces(&|| false)?;
                for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
                    line(a, b);
                }
                if points.iter().all(drawable) {
                    contours.push((points, outline.signed_area().abs()));
                }
            }
            Err(_) => {
                for [a, b] in unfinished_lines(outline) {
                    line(a, b);
                }
            }
        }
    }
    if !retraced && crate::exact::enabled() {
        if let Some(notch) = notch::notch(profile) {
            mesh.area = notch.area;
            mesh.fill_positions = notch.triangles.into_iter().flatten().map(world).collect();
            mesh.fill_indices = (0..mesh.fill_positions.len() as u32).collect();
            return Ok(mesh);
        }
    }
    if retraced || issue.is_some() {
        return Ok(mesh); // Keep the editable lines, without displaying a fictitious filled area.
    }
    let regions = cad::regions_from_loops(contours.iter().map(|(points, _)| points.clone()).collect());
    // The region classifier preserves each loop's vertices, possibly reversing their order.
    let area_of = |boundary: &cad::Loop| {
        contours
            .iter()
            .find(|(points, _)| points == boundary || points.iter().rev().eq(boundary.iter()))
            .map_or_else(|| cad::region::area(boundary), |(_, area)| *area)
    };
    if let Some(c) = &mut cache { c.resize(regions.len()); }
    for (i, region) in regions.into_iter().enumerate() {
        let (points, triangles) = match &mut cache {
            Some(c) => c.triangulate(i, &region),
            None => region.triangulate(),
        };
        if triangles.is_empty() {
            continue;
        }
        let offset = mesh.fill_positions.len() as u32;
        mesh.fill_indices.extend(triangles.into_iter().flatten().map(|i| offset + i));
        mesh.fill_positions.extend(points.into_iter().map(world));
        mesh.area += area_of(&region.outer) - region.holes.iter().map(area_of).sum::<f64>();
    }
    Ok(mesh)
}

// Keep the lines that can already be drawn when a contour cannot be filled.
fn unfinished_lines(outline: &Outline) -> Vec<[P2; 2]> {
    let mut lines = Vec::new();
    match outline {
        Outline::Rect { size, .. } if size.contains(&0.) && size.iter().any(|&s| s > 0.) => {
            lines.push(outline.bounds());
        }
        Outline::Path { start, segments } => {
            let mut from = *start;
            for seg in segments {
                if let Segment::Arc { through, to } = seg {
                    if let Some(arc) = Arc::through(from, *through, *to) {
                        let steps = tolerance().segments(arc.radius, arc.sweep);
                        for step in 1..steps {
                            let p = arc.at(arc.start + arc.sweep * step as f64 / steps as f64);
                            lines.push([from, p]);
                            from = p;
                        }
                    }
                }
                if from != seg.end() {
                    lines.push([from, seg.end()]);
                }
                from = seg.end();
            }
            if Outline::has_three_corners(*start, segments) && from != *start {
                lines.push([from, *start]);
            }
        }
        _ => {}
    }
    lines
}

mod angle;
mod contact;
mod geometry;
mod notch;
mod revolve;
mod solver;
pub use geometry::*;
pub use solver::*;
