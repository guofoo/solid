//! Exact support edges in an attached sketch's local coordinates.
mod solve;
mod seed;
mod round_distance;
pub use round_distance::{RoundDistance, RoundDistanceFrom, RoundMeasure};
use crate::display::{cross, dot, sub, unit};
use crate::{BuildError, Mesh, PickName, SketchFrame, P2, P3};
pub use solve::{HeldExternal, hold_external, hold_external_with_origin, ReferenceSketch};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProjectedCurve {
    Line {
        a: P2,
        b: P2,
    },
    Arc {
        center: P2,
        start: P2,
        end: P2,
        clockwise: bool,
    },
    Circle {
        center: P2,
        radius: f64,
    },
}

impl ProjectedCurve {
    pub fn nearest(self, p: P2) -> P2 {
        let delta = |a: P2, b: P2| [a[0] - b[0], a[1] - b[1]];
        let length = |v: P2| v[0].hypot(v[1]);
        let radial = |c: P2, r: f64| {
            let d = delta(p, c);
            let n = length(d);
            if n == 0. {
                [c[0] + r, c[1]]
            } else {
                [c[0] + r * d[0] / n, c[1] + r * d[1] / n]
            }
        };
        match self {
            Self::Line { a, b } => {
                let d = delta(b, a);
                let t = delta(p, a);
                let f = ((t[0] * d[0] + t[1] * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0., 1.);
                [a[0] + f * d[0], a[1] + f * d[1]]
            }
            Self::Circle { center, radius } => radial(center, radius),
            Self::Arc {
                center,
                start,
                end,
                clockwise,
            } => {
                let angle = |a: P2| (a[1] - center[1]).atan2(a[0] - center[0]);
                let sweep = |a: P2| {
                    ((angle(a) - angle(start)) * if clockwise { -1. } else { 1. })
                        .rem_euclid(std::f64::consts::TAU)
                };
                if sweep(p) <= sweep(end) {
                    radial(center, length(delta(start, center)))
                } else if length(delta(p, start)) < length(delta(p, end)) {
                    start
                } else {
                    end
                }
            }
        }
    }
    pub fn ends(self) -> Option<[P2; 2]> {
        match self {
            Self::Line { a, b } => Some([a, b]),
            Self::Arc { start, end, .. } => Some([start, end]),
            _ => None,
        }
    }
    pub fn center(self) -> Option<P2> {
        match self {
            Self::Circle { center, .. } | Self::Arc { center, .. } => Some(center),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectedEdge {
    pub name: PickName,
    /// The displayed body chosen by the user for a projection onto a free plane.
    pub source: Option<u64>,
    pub seen_edge_on: bool,
    pub curve: Option<ProjectedCurve>,
    pub boundary: bool,
    pub unique: bool,
    depth: [f64; 2],
    pub faces: [u32; 2],
    corner_faces: std::sync::Arc<[Vec<crate::SurfaceName>; 2]>,
    /// Projected display polyline. A non-analytic projection remains pickable for an explanation.
    pub trace: std::sync::Arc<[P2]>,
    /// What the projected body's recipe still makes (N-135).
    pub(crate) makers: Option<std::sync::Arc<crate::Makers>>,
    /// The whole of the one curve where its plane and its round face meet (N-142).
    pub(crate) whole: bool,
}

impl ProjectedEdge {
    pub fn round_dimension_refusal() -> &'static str {
        "Pick a straight edge, or a circular rim or arc in a plane parallel to this sketch."
    }

    /// The gap between parallel straight members or between the centres of two rims.
    pub fn dimension_gap(&self, other: &Self) -> Result<f64, &'static str> {
        match (self.curve, other.curve) {
            (Some(ProjectedCurve::Line { a, b }), Some(ProjectedCurve::Line { a: c, b: d })) => {
                let line = PartLine::through(c, d).ok_or("Pick a straight support edge with distinct ends.")?;
                let (p, q) = (line.distance(a), line.distance(b));
                if (p - q).abs() > 1e-8 * (a[0] - b[0]).hypot(a[1] - b[1]) {
                    return Err("Those edges are not parallel. Pick a parallel support edge or empty space for the first edge’s length.");
                }
                Ok(p.abs())
            }
            (Some(a), Some(b)) => {
                let (Some(p), Some(q)) = (a.center(), b.center()) else {
                    return Err("Pick two parallel straight edges or two round edges, or click empty space to measure the first edge.");
                };
                Ok((p[0] - q[0]).hypot(p[1] - q[1]))
            }
            _ => Err(Self::round_dimension_refusal()),
        }
    }

    /// Height towards the viewer at a point in the sketch grid. A round analytic
    /// projection has constant height. A line interpolates between its endpoints.
    pub fn depth_at(&self, p: P2) -> f64 {
        let [start, end] = self.depth;
        if (start - end).abs() < 1e-12 {
            return start;
        }
        let (a, b) = (self.trace[0], self.trace[self.trace.len() - 1]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let length2 = d[0] * d[0] + d[1] * d[1];
        if length2 < 1e-16 {
            return start.max(end);
        }
        let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / length2).clamp(0., 1.);
        start + t * (end - start)
    }
    /// A corner is identified by the faces meeting at this end alone. Trimming the
    /// other end is harmless. Refuse indistinguishable ends on a periodic surface.
    pub fn has_corner(&self, first: bool) -> bool {
        !self.corner_faces[usize::from(!first)].is_empty() && self.corner_faces[0] != self.corner_faces[1]
    }

    pub fn corner(&self, first: bool) -> Option<Self> {
        if !self.has_corner(first) {
            return None;
        }
        let surfaces = &self.corner_faces[usize::from(!first)];
        let mut selected = self.clone();
        selected.name.set_corner(first, surfaces.clone());
        Some(selected)
    }

    /// Equality of face lists as a projection reads them: by the one absent-repeat rule (N-448),
    /// and for a free-plane projection also across an explicit "instance 0" of a whole-part repeat.
    pub(crate) fn same_faces(&self, ours: &[crate::SurfaceName], saved: &[crate::SurfaceName]) -> bool {
        crate::SurfaceName::same_saved_faces(ours, saved, self.makers.as_deref())
            || self.source.is_some() && same_original_surfaces(ours, saved)
    }

    /// Returns whether the canonical curve runs opposite to this stored corner.
    fn orientation_for(&self, name: &PickName) -> Option<bool> {
        let same = |ours: &[crate::SurfaceName], saved: &[crate::SurfaceName]| self.same_faces(ours, saved);
        if !same(&self.name.faces, &name.faces) {
            return None;
        }
        if let Some(first) = name.corner_first() {
            let matches = self
                .corner_faces
                .each_ref()
                .map(|end| name.ends.first().is_some_and(|stored| same(end, stored)));
            let now_first = match matches {
                [true, false] => true,
                [false, true] => false,
                _ => return None,
            };
            Some(now_first != first)
        } else {
            (name.ends.is_empty() || name.ends.len() == self.name.ends.len() && self.name.ends.iter()
                .zip(&name.ends).all(|(ours, saved)| same(ours, saved))).then_some(false)
        }
    }
}

// A whole-part repeat can give the surviving original an explicit "instance 0".
// Preserve that edge's identity and continue distinguishing every actual copy.
fn same_original_surfaces(a: &[crate::SurfaceName], b: &[crate::SurfaceName]) -> bool {
    let mut a = a.iter().filter(|f| f.role != "instance 0");
    let mut b = b.iter().filter(|f| f.role != "instance 0");
    loop {
        match (a.next(), b.next()) {
            (None, None) => return true,
            (Some(x), Some(y)) if x.item == y.item && x.role == y.role && x.curve == y.curve
                && same_original_surfaces(&x.parents, &y.parents) => {}
            _ => return false,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct PartEdge {
    pub name: PickName,
    pub shape: SpatialCurve,
    pub display_edge: Option<usize>,
    pub unique: bool,
    pub corner_faces: std::sync::Arc<[Vec<crate::SurfaceName>; 2]>,
    pub points: std::sync::Arc<[P3]>,
    pub faces: [u32; 2],
}

#[derive(Clone, Debug)]
pub(crate) enum SpatialCurve {
    Line(P3, P3),
    Round {
        a: P3,
        mid: P3,
        b: P3,
        closed: bool,
        radius: f64,
    },
    Other,
}

impl SpatialCurve {
    pub(crate) fn from_entity(edge: &makepad_csg_graph::BrepEntity, reversed: bool) -> Self {
        let pts = &edge.points;
        if pts.len() < 2 {
            return Self::Other;
        }
        let (mut a, mut b) = (pts[0], pts[pts.len() - 1]);
        if reversed {
            std::mem::swap(&mut a, &mut b);
        }
        if crate::repeat::straight_edge(edge) {
            return Self::Line(a, b);
        }
        let Some(radius) = edge.radius.filter(|r| *r > 0.) else {
            return Self::Other;
        };
        if edge.kind != "circle" || pts.len() < 3 {
            return Self::Other;
        }
        let d = sub(a, b);
        let closed = dot(d, d) < 1e-18;
        let (mid, b) = if closed {
            (pts[pts.len() / 3], pts[2 * pts.len() / 3])
        } else {
            (pts[pts.len() / 2], b)
        };
        Self::Round {
            a,
            mid,
            b,
            closed,
            radius,
        }
    }

    fn project(&self, frame: SketchFrame) -> Option<ProjectedCurve> {
        let (u, v, n) = frame.axes();
        let on = |p| {
            let d = sub(p, frame.position);
            [dot(d, u), dot(d, v)]
        };
        match *self {
            Self::Line(a, b) => {
                let (a, b) = (on(a), on(b));
                ((b[0] - a[0]).hypot(b[1] - a[1]) > 1e-8).then_some(ProjectedCurve::Line { a, b })
            }
            Self::Round {
                a,
                mid,
                b,
                closed,
                radius,
            } => {
                let normal = unit(cross(sub(mid, a), sub(b, a)))?;
                let alignment = dot(normal, n).abs();
                if alignment <= 1e-10 {
                    // In the circle's plane the shared direction is the only coordinate
                    // that survives. Use the analytic extrema, including those between
                    // the three samples of a trimmed arc.
                    let along = unit(cross(n, normal))?;
                    let across = cross(normal, along);
                    let coordinates = |p| {
                        let d = sub(p, a);
                        [dot(d, along), dot(d, across)]
                    };
                    let (start, through, end) = (coordinates(a), coordinates(mid), coordinates(b));
                    let outline = if closed {
                        let (center, _) = crate::arc_center(start, through, end).ok()?;
                        crate::Outline::Circle { center, radius }
                    } else {
                        crate::Outline::Path { start, segments: vec![crate::Segment::Arc { through, to: end }] }
                    };
                    let [[lo, _], [hi, _]] = outline.bounds();
                    let project = |t| on(std::array::from_fn(|i| a[i] + along[i] * t));
                    return (hi - lo > crate::SMALLEST_LENGTH)
                        .then(|| ProjectedCurve::Line { a: project(lo), b: project(hi) });
                }
                if alignment < 1. - 1e-10 {
                    return None;
                }
                let (a, mid, b) = (on(a), on(mid), on(b));
                let (center, clockwise) = crate::arc_center(a, mid, b).ok()?;
                Some(if closed {
                    ProjectedCurve::Circle { center, radius }
                } else {
                    ProjectedCurve::Arc {
                        center,
                        start: a,
                        end: b,
                        clockwise,
                    }
                })
            }
            Self::Other => None,
        }
    }
}

impl Mesh {
    /// A settled Rib can retain individual named references from its exact stock.
    pub fn has_reference_geometry(&self) -> bool {
        self.exact || self.face_names.iter().any(Option::is_some)
    }

    pub fn project_edges(
        &self,
        face: &PickName,
        frame: SketchFrame,
    ) -> Result<Vec<ProjectedEdge>, BuildError> {
        let face = self.resolve_saved_pick(face);
        let selected = self.sketch_face_index(&face).ok().map(|i| i as u32);
        if !self.exact && selected.is_none() {
            return Err(BuildError::new("Part references need an exact support body."));
        }
        Ok(self.project_catalogue(frame, None, |e| selected.map_or_else(
            || face.faces.iter().any(|s| e.name.faces.contains(s)),
            |i| e.faces.contains(&i),
        )))
    }

    /// A plane need not be supported by the body whose edge it projects.
    pub fn project_part_edges(&self, source: u64, frame: SketchFrame) -> Result<Vec<ProjectedEdge>, BuildError> {
        if !self.has_reference_geometry() {
            return Err(BuildError::new("Part references need an exact support body."));
        }
        Ok(self.project_catalogue(frame, Some(source), |_| false))
    }

    /// A closed part edge between a plane and a cylinder, a cone or a sphere: the whole of the
    /// one curve where its two faces meet (N-142).
    pub(crate) fn whole_rim(&self, e: &PartEdge) -> bool {
        let closed = matches!(e.shape, SpatialCurve::Round { closed: true, .. })
            || e.points.len() > 2 && { let d = sub(e.points[0], *e.points.last().unwrap()); dot(d, d) < 1e-12 };
        let plane = |f: u32| self.face_info.get(f as usize).is_some_and(|i| i.normal.is_some());
        let round = |f: u32| self.quadric.get(f as usize).copied().unwrap_or(false);
        let [a, b] = e.faces;
        closed && (plane(a) && round(b) || plane(b) && round(a))
    }

    fn project_catalogue(&self, frame: SketchFrame, source: Option<u64>, boundary: impl Fn(&PartEdge) -> bool) -> Vec<ProjectedEdge> {
        let (u, v, n) = frame.axes();
        let mut edges: Vec<_> = self
            .part_edges
            .iter()
            .map(|e| {
                let curve = e.shape.project(frame);
                ProjectedEdge {
                    source,
                    seen_edge_on: matches!(e.shape, SpatialCurve::Round { .. })
                        && matches!(curve, Some(ProjectedCurve::Line { .. })),
                    boundary: boundary(e),
                    faces: e.faces,
                    unique: e.unique,
                    depth: [e.points[0], *e.points.last().unwrap()].map(|p| dot(sub(p, frame.position), n)),
                    corner_faces: e.corner_faces.clone(),
                    name: e.name.clone(),
                    trace: e.points.iter().map(|p| {
                        let d = sub(*p, frame.position);
                        [dot(d, u), dot(d, v)]
                    }).collect(),
                    curve,
                    makers: self.makers.clone(),
                    whole: self.whole_rim(e),
                }
            })
            .collect();
        let faces = self.face_info.iter().enumerate().filter_map(|(face, info)| {
            let normal = info.normal.filter(|normal| dot(*normal, n).abs() <= 1e-10)?;
            let name = self.face_name(face)?.clone();
            let along = unit(cross(n, normal))?;
            let origin = self.face_boundaries.get(face)?.centroid;
            let (lo, hi) = edges.iter().filter(|edge| edge.faces.contains(&(face as u32)))
                .filter_map(|edge| edge.curve?.ends())
                .flatten()
                .map(|p| {
                    let delta = sub(origin, frame.position);
                    (p[0] - dot(delta, u)) * dot(along, u) + (p[1] - dot(delta, v)) * dot(along, v)
                }).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (lo.min(x), hi.max(x)));
            if hi - lo <= crate::SMALLEST_LENGTH { return None; }
            let on = |t| {
                let d = sub(std::array::from_fn(|i| origin[i] + along[i] * t), frame.position);
                [dot(d, u), dot(d, v)]
            };
            let [a, b] = [on(lo), on(hi)];
            Some(ProjectedEdge {
                name, source, seen_edge_on: true, boundary: false, unique: true,
                depth: [dot(sub(info.middle, frame.position), n); 2],
                faces: [face as u32; 2],
                corner_faces: std::sync::Arc::new([vec![], vec![]]),
                trace: [a, b].into(),
                curve: Some(ProjectedCurve::Line { a, b }),
                makers: self.makers.clone(),
                whole: false,
            })
        }).collect::<Vec<_>>();
        edges.extend(faces);
        edges
    }
}

/// One triangle for deciding which support face is under a sketch click.
#[derive(Clone, Debug)]
pub struct ProjectedFaceTriangle {
    pub face: u32,
    pub complete: bool,
    points: [P3; 3],
}
impl ProjectedFaceTriangle {
    pub fn depth_at(&self, p: P2) -> Option<f64> {
        let [a, b, c] = self.points;
        let v = [b[0] - a[0], b[1] - a[1]];
        let w = [c[0] - a[0], c[1] - a[1]];
        let q = [p[0] - a[0], p[1] - a[1]];
        let cross = |v: P2, w: P2| v[0] * w[1] - v[1] * w[0];
        let det = cross(v, w);
        if det.abs() < 1e-14 {
            return None;
        }
        let s = cross(q, w) / det;
        let t = cross(v, q) / det;
        (s >= -1e-10 && t >= -1e-10 && s + t <= 1. + 1e-10)
            .then(|| a[2] + s * (b[2] - a[2]) + t * (c[2] - a[2]))
    }
}

impl Mesh {
    pub fn project_face_fill(&self, frame: SketchFrame) -> Vec<ProjectedFaceTriangle> {
        let (u, v, n) = frame.axes();
        self.face_triangles()
            .map(|(face, tri)| ProjectedFaceTriangle {
                face,
                complete: !self.incomplete_reference_faces.contains(&face),
                points: tri.map(|p| {
                    let d = sub(p, frame.position);
                    [dot(d, u), dot(d, v), dot(d, n)]
                }),
            })
            .collect()
    }
}

/// Directed line in millimetres, n·p = h, with unit left normal.
#[derive(Clone, Copy)]
pub(crate) struct PartLine {
    n: P2,
    h: f64,
}
impl PartLine {
    pub(crate) fn through(a: P2, b: P2) -> Option<Self> {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let l = dx.hypot(dy);
        if l < 1e-9 {
            return None;
        }
        let n = [-dy / l, dx / l];
        Some(Self {
            n,
            h: n[0] * a[0] + n[1] * a[1],
        })
    }
    pub(crate) fn distance(self, p: P2) -> f64 {
        self.n[0] * p[0] + self.n[1] * p[1] - self.h
    }
    fn offset(self, d: f64) -> Self {
        Self {
            h: self.h + d,
            ..self
        }
    }
    fn foot(self, p: P2) -> P2 {
        let d = self.distance(p);
        [p[0] - d * self.n[0], p[1] - d * self.n[1]]
    }
    fn meet(self, b: Self) -> Option<P2> {
        let det = self.n[0] * b.n[1] - self.n[1] * b.n[0];
        (det.abs() > 1e-8).then(|| {
            [
                (self.h * b.n[1] - self.n[1] * b.h) / det,
                (self.n[0] * b.h - self.h * b.n[0]) / det,
            ]
        })
    }
}

impl Mesh {
    /// Resolve the selected display edge to its bounded analytic member: any straight edge
    /// of the part that runs parallel to the hole's face, on the face or not (N-083).
    pub(crate) fn hole_edge_at(&self, face: u32, edge: usize, point: P3) -> Result<PickName, BuildError> {
        let hit = self.point_on_edge(edge, point).filter(|hit| {
            let d = sub(*hit, point);
            self.within_rebind_tolerance(dot(d, d))
        }).ok_or_else(|| BuildError::new("Pick a straight edge of the part."))?;
        let member = self
            .part_edges
            .iter()
            .filter(|e| e.unique && e.display_edge == Some(edge))
            .flat_map(|e| {
                e.points.windows(2).map(move |p| {
                    let d = sub(makepad_csg_brep_model::query::on_segment(hit, p[0], p[1]), hit);
                    (dot(d, d), e)
                })
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|(d, _)| self.within_rebind_tolerance(*d))
            .map(|(_, e)| e)
            .ok_or_else(|| BuildError::new("Pick a named straight edge of the part."))?;
        let frame = self.hole_frame(face as usize)?;
        self.parallel_line(member, frame)?;
        Ok(member.name.clone())
    }

    /// The edge as a line in the plane of the hole's face, if it is straight and parallel to it.
    fn parallel_line(&self, e: &PartEdge, frame: SketchFrame) -> Result<PartLine, BuildError> {
        let what = if e.name.description.is_empty() { "That edge".to_owned() } else { e.name.description.clone() };
        let SpatialCurve::Line(a, b) = e.shape else {
            return Err(BuildError::new(format!("{what} is not straight. Pick a straight edge of the part.")));
        };
        let (_, _, n) = frame.axes();
        let along = unit(sub(b, a)).ok_or_else(|| BuildError::new("Pick a straight edge of the part."))?;
        if dot(along, n).abs() > 1e-9 {
            return Err(BuildError::new(format!(
                "{what} is not parallel to the hole's face. Pick a straight edge that runs along the face, on it or anywhere on the part.")));
        }
        let Some(ProjectedCurve::Line { a, b }) = e.shape.project(frame) else {
            return Err(BuildError::new("Pick a straight edge of the part."));
        };
        PartLine::through(a, b).ok_or_else(|| BuildError::new("Pick a straight edge of the part."))
    }

    fn hole_frame(&self, face: usize) -> Result<SketchFrame, BuildError> {
        let f = self
            .face_info
            .get(face)
            .ok_or_else(|| BuildError::stale_pick("Pick the hole face again."))?;
        let normal = f
            .normal
            .ok_or_else(|| BuildError::new("Two edge distances need a flat hole face."))?;
        let (plane, position, rotation) = crate::sketch_placement_on_face(crate::FacePick {
            point: f.middle,
            normal,
        });
        Ok(SketchFrame {
            plane,
            position,
            rotation,
        })
    }
    fn boundary_line(
        &self,
        name: &PickName,
        frame: SketchFrame,
    ) -> Result<PartLine, BuildError> {
        use crate::edge_match::{find, Context, EdgeMatch};
        let name = self.resolve_saved_pick(name);
        let same = |a: &[crate::SurfaceName], b: &[crate::SurfaceName]| a == b;
        let at_end = |i: usize, f: &crate::SurfaceName| self.part_edges[i].corner_faces.iter().flatten().any(|g| g == f);
        let whole = |i: usize| self.whole_rim(&self.part_edges[i]);
        let end_faces = |i: usize, k: usize| self.part_edges[i].corner_faces[k].clone();
        let cx = Context { same: &same, makers: self.makers.as_deref(), at_end: &at_end, others: &[], near: None, whole: &whole, end_faces: &end_faces };
        let e = match find(self.part_edges.iter().enumerate().map(|(i, e)| (i, &e.name)), &name, &cx) {
            EdgeMatch::Found(i) => &self.part_edges[i],
            EdgeMatch::Gone => return Err(BuildError::stale_pick(format!(
                "{} Pick two edges again.", EdgeMatch::Gone.words(&name.description).unwrap_or_default()))),
            EdgeMatch::Split => return Err(BuildError::split_pick(format!(
                "{} Pick two edges again.", EdgeMatch::Split.words(&name.description).unwrap_or_default()))),
            other => return Err(BuildError::stale_pick(format!(
                "{} Pick two edges again.", other.words(&name.description).unwrap_or_default()))),
        };
        self.parallel_line(e, frame)
    }
    pub(crate) fn hole_between_edges(
        &self,
        face: usize,
        names: [&PickName; 2],
    ) -> Result<crate::FacePick, BuildError> {
        if !self.exact && self.face_name(face).is_none() {
            return Err(BuildError::new("Two edge distances need an exact support body."));
        }
        let frame = self.hole_frame(face)?;
        let [a, b] = names.map(|name| {
            self.boundary_line(name, frame).and_then(|l| {
                name.edge_distance()
                    .map(|d| l.offset(d))
                    .ok_or_else(|| BuildError::stale_pick("Pick two edges for the hole again."))
            })
        });
        let p = a?.meet(b?).ok_or_else(|| BuildError::new(format!(
            "{} and {} are parallel to each other. Pick two edges that cross, such as the two edges at a corner.",
            names[0].description, names[1].description)))?;
        let (u, v, normal) = frame.axes();
        let pick = crate::FacePick {
            point: crate::sections::along(frame.position, u, v, p),
            normal,
        };
        if !self.hole_entry(pick).is_some_and(|(id, _)| id == face as u32) {
            return Err(BuildError::new("The hole centre must lie on its picked face"));
        }
        Ok(pick)
    }
    pub(crate) fn distances_to_edges(
        &self,
        face: usize,
        names: &[PickName; 2],
        entry: P3,
    ) -> Result<[PickName; 2], BuildError> {
        if !self.exact && self.face_name(face).is_none() {
            return Err(BuildError::new("Two edge distances need an exact support body."));
        }
        let frame = self.hole_frame(face)?;
        let (u, v, _) = frame.axes();
        let delta = sub(entry, frame.position);
        let point = [dot(delta, u), dot(delta, v)];
        let mut result = names.clone();
        for name in &mut result {
            let d = self.boundary_line(name, frame)?.distance(point);
            name.set_edge_distance(d);
        }
        self.hole_between_edges(face, [&result[0], &result[1]])?;
        Ok(result)
    }
}

impl Mesh {
    /// The drawing can return to a different piece of the same plane if a
    /// slot reopens on the other side of its outline. Only the edge catalogue
    /// changes. The stored support and all explicit edge references keep their identities.
    pub(crate) fn mark_sketch_piece(&self, name: &PickName, fill: &[ProjectedFaceTriangle],
        bounds: [P2;2], edges: &mut [ProjectedEdge]) {
        if name.ends.is_empty() { return; }
        let pieces = self.outline_pieces(name, fill, bounds);
        if !pieces.is_empty() {
            for edge in edges { edge.boundary = edge.faces.iter().any(|i| pieces.contains(i)); }
        }
    }

    pub(crate) fn outline_pieces(&self, name: &PickName, fill: &[ProjectedFaceTriangle],
        bounds: [P2;2]) -> std::collections::HashSet<u32> {
        let name = self.resolve_saved_pick(name);
        let mut pieces = std::collections::HashSet::new();
        for tri in fill {
            let Some(n) = self.face_names.get(tri.face as usize).and_then(Option::as_ref) else { continue };
            if n.faces != name.faces || n.ends.is_empty() || pieces.contains(&tri.face) { continue; }
            if tri.points.iter().all(|p| p[2].abs() <= 1e-7) && tri.overlaps_box(bounds) {
                pieces.insert(tri.face);
            }
        }
        pieces
    }
}

impl ProjectedFaceTriangle {
    // Separating axes of an axis-aligned rectangle and a triangle. Checking the
    // entire outline's box conservatively includes both pieces for a straddling profile.
    fn overlaps_box(&self, [lo,hi]: [P2;2]) -> bool {
        let p = &self.points;
        let axes = (0..3).map(|i| {
            let q = p[(i+1)%3];
            [p[i][1]-q[1], q[0]-p[i][0]]
        });
        [[1.,0.],[0.,1.]].into_iter().chain(axes).all(|[x,y]| {
            let a = p.map(|v| x*v[0]+y*v[1]);
            let bx = [lo[0]*x, hi[0]*x];
            let by = [lo[1]*y, hi[1]*y];
            a.iter().any(|v| *v >= bx[0].min(bx[1])+by[0].min(by[1]))
                && a.iter().any(|v| *v <= bx[0].max(bx[1])+by[0].max(by[1]))
        })
    }
}
