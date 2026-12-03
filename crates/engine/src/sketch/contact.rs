//! Classify the drawn curves before Makepad flattens them into chords.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Issue {
    TouchingHoles,
    TouchingHole,
    SharedSide,
    Overlap,
}

impl Issue {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Overlap => "Two outlines overlap",
            Self::SharedSide => "Two outlines share a side",
            Self::TouchingHole => "The hole only touches the plate's edge, which would leave a wall of no thickness. Move it in, or let it cross the edge",
            Self::TouchingHoles => "Two holes touch",
        }
    }

    pub(super) fn error(self) -> BuildError {
        if self == Self::TouchingHole { return BuildError::new(self.label()); }
        BuildError::new(format!("Cannot build this sketch because {}.", self.label().to_ascii_lowercase()))
    }
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

// Parameters within arithmetic roundoff of a curve endpoint belong to that endpoint.
const END: f64 = 16. * f64::EPSILON;

impl Boundary {
    pub(super) fn at(&self, t: f64) -> P2 {
        match self {
            Self::Line(_, b) if t == 1. => *b,
            Self::Line(a, b) => std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t),
            Self::Round(a) if t == 0. || t == 1. => a.endpoints[usize::from(t == 1.)],
            Self::Round(a) => a.at(a.start + a.sweep * t),
        }
    }

    fn parameter(&self, p: P2) -> f64 {
        match self {
            Self::Line(a, b) => {
                let d = sub(*b, *a);
                let k = usize::from(d[1].abs() > d[0].abs());
                (p[k] - a[k]) / d[k]
            }
            Self::Round(a) => {
                let v = sub(p, a.center);
                let delta = ((v[1].atan2(v[0]) - a.start) * a.sweep.signum()).rem_euclid(TAU);
                if TAU - delta <= END {
                    0.
                } else {
                    delta / a.sweep.abs()
                }
            }
        }
    }

    fn interior(&self, t: f64) -> bool {
        matches!(self, Self::Round(a) if a.sweep.abs() == TAU) || (END..1. - END).contains(&t)
    }

    // Emit each isolated intersection and whether it crosses both open curves.
    // For coincident stretches emit their endpoints, and return true.
    pub(super) fn contacts(&self, b: &Self, mut visit: impl FnMut(P2, f64, f64, bool)) -> bool {
        let mut hit = |p: P2, transversal: bool| {
            let (s, t) = (self.parameter(p), b.parameter(p));
            if (-END..=1. + END).contains(&s) && (-END..=1. + END).contains(&t) {
                visit(p, s.clamp(0., 1.), t.clamp(0., 1.), transversal && self.interior(s) && b.interior(t));
            }
        };
        match (self, b) {
            (&Self::Line(a, z), &Self::Line(c, d)) => {
                let (u, v, w) = (sub(z, a), sub(d, c), sub(c, a));
                let det = cross(u, v);
                if det == 0. {
                    if cross(w, u) != 0. {
                        return false;
                    }
                } else {
                    let (s, t) = (cross(w, v) / det, cross(w, u) / det);
                    if (0. ..=1.).contains(&s) && (0. ..=1.).contains(&t) {
                        let p = if s == 0. {
                            a
                        } else if s == 1. {
                            z
                        } else if t == 0. {
                            c
                        } else if t == 1. {
                            d
                        } else {
                            self.at(s)
                        };
                        visit(p, s, t, self.interior(s) && b.interior(t));
                    }
                    return false;
                }
            }
            (Self::Line(a, z), Self::Round(r)) | (Self::Round(r), Self::Line(a, z)) => {
                let u = sub(*z, *a);
                let len = u[0].hypot(u[1]);
                let w = sub(r.center, *a);
                let along = dot(w, u) / len;
                let dist = (cross(w, u) / len).abs();
                if dist > r.radius {
                    return false;
                }
                let half = ((r.radius - dist) * (r.radius + dist)).sqrt();
                for s in [along - half, along + half] {
                    if !(0. ..=len).contains(&s) {
                        continue;
                    }
                    hit(std::array::from_fn(|i| a[i] + u[i] * (s / len)), half != 0.);
                    if half == 0. {
                        break;
                    }
                }
                return false;
            }
            (Self::Round(a), Self::Round(c)) => {
                let d = sub(c.center, a.center);
                let dist = d[0].hypot(d[1]);
                let (outer, inner) = (a.radius + c.radius, (a.radius - c.radius).abs());
                if dist > outer || dist < inner {
                    return false;
                }
                if dist != 0. {
                    let along = 0.5 * (dist + (a.radius - c.radius) * (a.radius + c.radius) / dist);
                    let half = 0.5
                        * (((outer - dist) * (outer + dist)).sqrt() * ((dist - inner) * (dist + inner)).sqrt() / dist);
                    for h in [-half, half] {
                        hit(
                            [
                                a.center[0] + (along * d[0] - h * d[1]) / dist,
                                a.center[1] + (along * d[1] + h * d[0]) / dist,
                            ],
                            half != 0.,
                        );
                        if half == 0. {
                            break;
                        }
                    }
                    return false;
                }
            }
        }
        for p in [self.at(0.), self.at(1.), b.at(0.), b.at(1.)] {
            hit(p, false);
        }
        self.retraces(b)
    }

    // Half-open horizontal ray test. Split an arc at its vertical extrema so
    // each piece crosses the ray at most once, just like a straight segment.
    pub(super) fn crosses_ray(&self, p: P2) -> bool {
        match self {
            Self::Line(a, b) => {
                (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1])
            }
            Self::Round(r) if r.sweep.abs() == TAU => {
                let d = sub(p, r.center);
                d[0].hypot(d[1]) < r.radius
            }
            Self::Round(r) => {
                let mut ts = vec![0., 1.];
                for angle in [FRAC_PI_2, -FRAC_PI_2] {
                    if r.contains_angle(angle) {
                        ts.push(self.parameter(r.at(angle)).clamp(0., 1.));
                    }
                }
                ts.sort_by(f64::total_cmp);
                let dy = p[1] - r.center[1];
                let x = ((r.radius - dy) * (r.radius + dy)).max(0.).sqrt();
                ts.windows(2).fold(false, |inside, w| {
                    let [s, t] = [w[0], w[1]];
                    let right = (r.start + r.sweep * ((s + t) / 2.)).cos().signum();
                    inside ^ ((self.at(s)[1] > p[1]) != (self.at(t)[1] > p[1]) && p[0] < r.center[0] + right * x)
                })
            }
        }
    }
}

fn contains(edges: &[Boundary], p: P2) -> bool {
    edges.iter().fold(false, |inside, e| inside ^ e.crosses_ray(p))
}

#[derive(Default)]
struct Cuts {
    points: Vec<f64>,
    shared: Vec<usize>,
}

// Sample each open interval between contacts. Membership is constant there.
// This also catches a crossing that goes exactly through another loop's corner.
fn membership(
    edges: &[Boundary],
    cuts: &mut [Cuts],
    other: &[Boundary],
    stop: &dyn Fn() -> bool,
) -> Result<(bool, bool), BuildError> {
    let (mut inside, mut outside) = (false, false);
    for (edge, cuts) in edges.iter().zip(cuts) {
        crate::mesh_engine::check_cancelled(stop)?;
        cuts.points.extend([0., 1.]);
        cuts.points.sort_by(f64::total_cmp);
        for pair in cuts.points.windows(2) {
            if pair[1] - pair[0] <= END {
                continue;
            }
            let mid = (pair[0] + pair[1]) / 2.;
            let p = edge.at(mid);
            if cuts.shared.iter().any(|&i| (0. ..=1.).contains(&other[i].parameter(p))) {
                continue;
            }
            if contains(other, p) {
                inside = true;
            } else {
                outside = true;
            }
        }
    }
    Ok((inside, outside))
}

pub(super) struct Anchor {
    edge: usize,
    parameter: f64,
    point: P2,
}

impl Outline {
    // Keep an isolated contact on both faceted boundaries even when it falls
    // between two ordinary circle samples. Only contacting curves take this path.
    pub(super) fn anchored_contour(
        &self,
        anchors: &[Anchor],
        allow_retrace: bool,
        stop: &dyn Fn() -> bool,
    ) -> Result<(cad::Shape, cad::Loop), BuildError> {
        let contour = self.contour(allow_retrace, stop)?;
        if anchors.is_empty() {
            return Ok(contour);
        }
        let mut points = Vec::new();
        for (i, edge) in boundary(self).iter().enumerate() {
            let steps = match edge {
                Boundary::Line(..) => 1,
                Boundary::Round(r) => tolerance().segments(r.radius, r.sweep),
            };
            let mut samples: Vec<_> = (0..steps)
                .map(|k| {
                    let t = k as f64 / steps as f64;
                    (t, edge.at(t))
                })
                .collect();
            for a in anchors.iter().filter(|a| a.edge == i) {
                let t = a.parameter;
                if t >= 1. - END {
                    continue;
                } // The next edge starts there.
                let nearest = (t * steps as f64).round() as usize;
                if nearest < steps && (samples[nearest].0 - t).abs() < END {
                    samples[nearest].1 = a.point;
                } else {
                    samples.push((t, a.point));
                }
            }
            samples.sort_by(|a, b| a.0.total_cmp(&b.0));
            points.extend(samples.into_iter().map(|(_, p)| p));
        }
        let shape = cad::Shape::Polygon { points, fillet: 0. };
        let points = shape_loop(&shape, &tolerance()).map_err(BuildError::new)?;
        Ok((shape, points))
    }
}

impl Profile {
    pub(super) fn contact_issue(&self, stop: &dyn Fn() -> bool) -> Result<Option<Issue>, BuildError> {
        self.analyze_contacts(stop, |_, _| {})
    }

    pub(super) fn mesh_contacts(
        &self,
        stop: &dyn Fn() -> bool,
    ) -> Result<(Option<Issue>, Vec<Vec<Anchor>>), BuildError> {
        let mut anchors: Vec<_> = self.outlines.iter().map(|_| Vec::new()).collect();
        let issue = self.analyze_contacts(stop, |i, a| anchors[i].push(a))?;
        Ok((issue, anchors))
    }

    fn analyze_contacts(
        &self,
        stop: &dyn Fn() -> bool,
        anchor: impl FnMut(usize, Anchor),
    ) -> Result<Option<Issue>, BuildError> {
        Ok(self.contact_analysis(stop, anchor)?.issue)
    }

    /// Outlines in groups that do not touch one another, when some touch at a point from
    /// outside. Makepad's mesh boolean cannot take two closed shells that touch along a line
    /// as one operand: given two touching holes as one tool it drops the plate's whole top
    /// and bottom. A cut or a join applies one group after another instead. `None` when no
    /// outlines touch, or when the sketch is refused for its contacts anyway. Each outline
    /// stays with the outermost outline around it; touching outermost outlines are coloured
    /// greedily, so a row of touching holes makes two groups.
    pub(crate) fn touching_groups(&self, stop: &dyn Fn() -> bool) -> Result<Option<Vec<Profile>>, BuildError> {
        if self.outlines.len() < 2 {
            return Ok(None);
        }
        let simple = self.simple_outlines(stop)?;
        let analysis = simple.contact_analysis(stop, |_, _| {})?;
        if analysis.issue.is_some() || analysis.contacts.is_empty() {
            return Ok(None);
        }
        let loops: Vec<_> = simple.outlines.iter().map(boundary).collect();
        let roots: Vec<usize> = (0..loops.len()).filter(|&i| analysis.depth[i] == 0).collect();
        let mut owner = vec![usize::MAX; loops.len()];
        for (i, slot) in owner.iter_mut().enumerate() {
            crate::mesh_engine::check_cancelled(stop)?;
            *slot = if analysis.depth[i] == 0 {
                i
            } else {
                let Some(edge) = loops[i].first() else { return Ok(None) };
                let Some(&root) = roots.iter().find(|&&r| contains(&loops[r], edge.at(0.5))) else { return Ok(None) };
                root
            };
        }
        let mut colour = vec![usize::MAX; loops.len()];
        for &r in &roots {
            let taken: Vec<usize> = analysis.contacts.iter()
                .filter_map(|&(i, j)| match (owner[i], owner[j]) {
                    (a, b) if a == r && b != r => Some(colour[b]),
                    (a, b) if b == r && a != r => Some(colour[a]),
                    _ => None,
                })
                .collect();
            colour[r] = (0..).find(|c| !taken.contains(c)).unwrap();
        }
        let groups = roots.iter().map(|&r| colour[r]).max().unwrap_or(0) + 1;
        if groups < 2 {
            return Ok(None);
        }
        Ok(Some((0..groups).map(|c| Profile {
            outlines: simple.outlines.iter().enumerate()
                .filter(|&(i, _)| colour[owner[i]] == c)
                .map(|(_, o)| o.clone())
                .collect(),
        }).collect()))
    }

    fn contact_analysis(
        &self,
        stop: &dyn Fn() -> bool,
        mut anchor: impl FnMut(usize, Anchor),
    ) -> Result<ContactAnalysis, BuildError> {
        let none = |issue| ContactAnalysis { issue, contacts: Vec::new(), depth: Vec::new() };
        if self.outlines.len() < 2 {
            return Ok(none(None));
        }
        let loops: Vec<_> = self.outlines.iter().map(boundary).collect();
        let bounds: Vec<_> = self.outlines.iter().map(Outline::bounds).collect();
        let mut depth = vec![0; loops.len()];
        let mut contacts = Vec::new();
        let mut issue = None;
        for (i, a) in loops.iter().enumerate() {
            for (j, b) in loops[..i].iter().enumerate() {
                crate::mesh_engine::check_cancelled(stop)?;
                if a.is_empty()
                    || b.is_empty()
                    || (0..2).any(|k| bounds[i][0][k] > bounds[j][1][k] || bounds[j][0][k] > bounds[i][1][k])
                {
                    continue;
                }
                let mut ca: Vec<_> = (0..a.len()).map(|_| Cuts::default()).collect();
                let mut cb: Vec<_> = (0..b.len()).map(|_| Cuts::default()).collect();
                let (mut touch, mut shared) = (false, false);
                for (ai, e) in a.iter().enumerate() {
                    for (bi, f) in b.iter().enumerate() {
                        if bi % 256 == 0 {
                            crate::mesh_engine::check_cancelled(stop)?;
                        }
                        let mut crossing = false;
                        if e.contacts(f, |p, s, t, proper| {
                            if !proper {
                                if matches!(e, Boundary::Round(_)) {
                                    anchor(i, Anchor { edge: ai, parameter: s, point: p });
                                }
                                if matches!(f, Boundary::Round(_)) {
                                    anchor(j, Anchor { edge: bi, parameter: t, point: p });
                                }
                            }
                            touch = true;
                            crossing |= proper;
                            ca[ai].points.push(s);
                            cb[bi].points.push(t);
                        }) {
                            shared = true;
                            // Same material side even when either path is drawn backwards.
                            let sense = match (e, f) {
                                (Boundary::Line(p, q), Boundary::Line(r, s)) => dot(sub(*q, *p), sub(*s, *r)),
                                (Boundary::Round(p), Boundary::Round(q)) => p.sweep * q.sweep,
                                _ => unreachable!(),
                            };
                            if sense.signum()
                                == (self.outlines[i].signed_area() * self.outlines[j].signed_area()).signum()
                            {
                                return Ok(none(Some(Issue::Overlap)));
                            }
                            ca[ai].shared.push(bi);
                            cb[bi].shared.push(ai);
                        }
                        if crossing {
                            return Ok(none(Some(Issue::Overlap)));
                        }
                    }
                }
                if !touch {
                    depth[i] += usize::from(contains(b, a[0].at(0.5)));
                    depth[j] += usize::from(contains(a, b[0].at(0.5)));
                    continue;
                }
                let (a_in, a_out) = membership(a, &mut ca, b, stop)?;
                let (b_in, b_out) = membership(b, &mut cb, a, stop)?;
                if (a_in && a_out) || (b_in && b_out) || (a_in && b_in) || (shared && (a_in || b_in)) {
                    return Ok(none(Some(Issue::Overlap)));
                }
                if shared {
                    issue = Some(Issue::SharedSide);
                } else if a_in || b_in {
                    issue = issue.max(Some(Issue::TouchingHole));
                } else {
                    contacts.push((i, j));
                }
            }
        }
        if contacts.iter().any(|&(i, j)| depth[i] % 2 == 1 && depth[j] % 2 == 1) {
            issue = issue.max(Some(Issue::TouchingHoles));
        }
        Ok(ContactAnalysis { issue, contacts, depth })
    }
}

struct ContactAnalysis {
    issue: Option<Issue>,
    /// Pairs of outlines that touch at points, each outside the other.
    contacts: Vec<(usize, usize)>,
    /// How many outlines that it does not touch contain each outline.
    depth: Vec<usize>,
}

impl Outline {
    // Cut the cyclic walk at repeated positions before Makepad computes signed
    // area or caps it. Two oppositely wound lobes can have zero signed sum.
    pub(super) fn lobes(&self, stop: &dyn Fn() -> bool) -> Result<Option<Vec<Outline>>, BuildError> {
        let Self::Path { start, segments } = self else {
            return Ok(None);
        };
        let edges = boundary(self);
        if edges.len() < 3 || edges.iter().zip(edges.iter().cycle().skip(1)).any(|(a, b)| a.retraces(b)) {
            return Ok(None);
        }
        let mut ends = Vec::new();
        let mut from = *start;
        for s in segments {
            let to = s.end();
            if from != to {
                ends.push(to);
            }
            from = to;
        }
        if from != *start {
            ends.push(*start);
        }
        // Leave invalid arcs to shape_loop's normal diagnostic.
        if ends.len() != edges.len() {
            return Ok(None);
        }
        let mut cuts = vec![Vec::new(); edges.len()];
        let mut touched = false;
        for (i, a) in edges.iter().enumerate() {
            for (j, b) in edges[..i.saturating_sub(1)].iter().enumerate() {
                if j % 256 == 0 {
                    crate::mesh_engine::check_cancelled(stop)?;
                }
                if j == 0 && i + 1 == edges.len() {
                    continue;
                }
                let mut crosses = false;
                let shared = a.contacts(b, |p, s, t, proper| {
                    crosses |= proper;
                    touched = true;
                    let vertex = |i: usize, t: f64| {
                        if t <= END {
                            Some(ends[(i + ends.len() - 1) % ends.len()])
                        } else if t >= 1. - END {
                            Some(ends[i])
                        } else {
                            None
                        }
                    };
                    let p = vertex(i, s).or_else(|| vertex(j, t)).unwrap_or(p);
                    cuts[i].push((s, p));
                    cuts[j].push((t, p));
                });
                if shared {
                    // The existing retrace diagnostic takes precedence.
                    return Ok(None);
                }
                if crosses {
                    return Err(BuildError::new("The outline crosses itself"));
                }
            }
        }
        if !touched {
            return Ok(None);
        }
        let mut vertices = vec![*start];
        let mut walk = Vec::new();
        let mut lobes = Vec::new();
        for (i, e) in edges.iter().enumerate() {
            cuts[i].push((1., ends[i]));
            cuts[i].sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut prev = 0.;
            for &(t, to) in &cuts[i] {
                if t - prev <= END {
                    continue;
                }
                walk.push(match e {
                    Boundary::Line(..) => Segment::Line { to },
                    Boundary::Round(_) => Segment::Arc { through: e.at((prev + t) / 2.), to },
                });
                prev = t;
                if let Some(k) = vertices.iter().position(|p| *p == to) {
                    lobes.push(Self::Path { start: to, segments: walk.split_off(k) });
                    vertices.truncate(k + 1);
                } else {
                    vertices.push(to);
                }
            }
        }
        Ok(Some(lobes))
    }
}

impl Profile {
    /// Contours of a prism, in material/hole/island order. A shared boundary
    /// needs the contact-aware mesh builder, including two lines meeting at a corner.
    pub(crate) fn separate_contours(&self, stop: &dyn Fn() -> bool) -> Result<Option<Vec<(usize, usize)>>, BuildError> {
        let loops: Vec<_> = self.outlines.iter().map(boundary).collect();
        let mut order = Vec::new();
        for (i, a) in loops.iter().enumerate() {
            let Some(edge) = a.first() else { return Ok(None) };
            let mut depth = 0;
            for (j, b) in loops.iter().enumerate() {
                if i == j { continue; }
                crate::mesh_engine::check_cancelled(stop)?;
                if i < j {
                    for edge in a {
                        crate::mesh_engine::check_cancelled(stop)?;
                        if b.iter().any(|other| edge.meets(other)) { return Ok(None); }
                    }
                }
                depth += usize::from(contains(b, edge.at(0.)));
            }
            order.push((depth, i));
        }
        order.sort_unstable();
        Ok(Some(order))
    }
}


impl Profile {
    pub(crate) fn simple_outlines(&self, stop: &dyn Fn() -> bool) -> Result<std::borrow::Cow<'_, Profile>, BuildError> {
        let mut expanded = std::borrow::Cow::Borrowed(self);
        for (i, o) in self.outlines.iter().enumerate().rev() {
            if let Some(lobes) = o.lobes(stop)? {
                expanded.to_mut().outlines.splice(i..=i, lobes);
            }
        }
        Ok(expanded)
    }
}
