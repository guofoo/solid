//! Two picked surface points and the read-only measurements between them.
use super::*;
mod geometry;
use solid_engine::P3;
use solid_viewport::{
    math::{add, apply, cross, dot, length, normalize, scale, sub, IDENTITY},
    LabelLook, Part, SceneLabel, SceneSketch, SketchLook,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tool {
    Select,
    Move,
    Rotate,
    Measure,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hit {
    pub body: ItemId,
    pub part: Option<Part>,
    pub point: P3,
}

#[derive(Debug)]
pub(super) struct PlaneAt {
    pub(super) point: P3,
    pub(super) normal: P3,
}

impl PlaneAt {
    pub(super) fn from_face(matrix: &solid_viewport::math::M34, face: &solid_engine::FaceInfo) -> Option<Self> {
        let normal = face.normal?;
        Some(Self {
            point: apply(matrix, face.middle),
            normal: normalize(matrix.map(|row| dot([row[0], row[1], row[2]], normal))),
        })
    }

    fn distance_from(&self, point: P3) -> f64 {
        dot(sub(point, self.point), self.normal).abs()
    }

    fn parallel_gap(&self, other: &Self) -> Option<f64> {
        (length(cross(self.normal, other.normal)) <= 1e-8)
            .then(|| self.distance_from(other.point))
    }
}

#[derive(Debug)]
pub(super) struct Endpoint {
    anchor: Anchor,
    revision: u64,
    point: P3,
    face: Option<PlaneAt>,
    edge: Option<String>,
    name: String,
    geometry: Option<geometry::Geometry>,
}

/// A position in the source mesh. An unlabelled hit may belong to a section cap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Anchor {
    hit: Hit,
    section: Option<solid_viewport::Section>,
}

pub(super) type Anchors = [Option<Anchor>; 2];

pub(super) struct ReboundMeasure {
    pub before: Anchors,
    after: Anchors,
}

impl ReboundMeasure {
    pub fn new(before: Anchors, old: &Mesh, mesh: &Mesh, view: &MeshData, matrix: &solid_viewport::math::M34) -> Self {
        let after = before.map(|a| {
            let a = a?;
            let Hit { body, point, part } = a.hit;
            let (part, point) = if let Some(part) = part {
                let normal = match part {
                    Part::Face(i) => old.face_info.get(i as usize)?.normal.unwrap_or_default(),
                    Part::Edge(_) => [0.; 3],
                };
                let hit = parts::rebind(PickedPart { body, point, part, normal }, old, mesh)?;
                let point = match hit.part {
                    Part::Face(i) => mesh.point_on_face(i as usize, point)?,
                    Part::Edge(i) => mesh.point_on_edge(i as usize, point)?,
                };
                (Some(hit.part), point)
            } else if a.section.is_some_and(|s| s.contains_cap_point(view, matrix, point)) {
                (None, point)
            } else {
                let face = mesh.face_at(point, [0.; 3])?;
                (None, mesh.point_on_face(face as usize, point)?)
            };
            Some(Anchor { hit: Hit { body, point, part }, ..a })
        });
        Self { before, after }
    }

    pub fn apply(self, state: &mut State, id: ItemId) -> Option<String> {
        if self.before.iter().all(Option::is_none) { return None; }
        let updated = self.after.map(|a| a.and_then(|a| {
            let mut endpoint = state.measurement_point(a.hit).ok()?;
            endpoint.anchor = a;
            Some(endpoint)
        }));
        if self.before.iter().zip(&updated).any(|(old, new)| old.is_some() && new.is_none()) {
            return state.clear_body_measurement(id);
        }
        let [a, b] = updated;
        match &mut state.measurement {
            Measurement::One(p) => if let Some(a) = a { *p = a; },
            Measurement::Two(p, q) => {
                if let Some(a) = a { *p = a; }
                if let Some(b) = b { *q = b; }
            }
            Measurement::Empty => {}
        }
        None
    }
}

#[derive(Default)]
pub(super) enum Measurement {
    #[default]
    Empty,
    One(Endpoint),
    Two(Endpoint, Endpoint),
}

impl Measurement {
    pub(super) fn anchors(&self, id: ItemId) -> Anchors {
        let anchor = |p: &Endpoint| (p.anchor.hit.body == id).then_some(p.anchor);
        match self {
            Self::Empty => [None, None],
            Self::One(p) => [anchor(p), None],
            Self::Two(p, q) => [anchor(p), anchor(q)],
        }
    }

    fn pick(&mut self, point: Endpoint) -> String {
        *self = match std::mem::take(self) {
            Self::One(first) => Self::Two(first, point),
            Self::Empty | Self::Two(..) => Self::One(point),
        };
        self.status()
    }

    pub(super) fn status(&self) -> String {
        match self {
            Self::Empty => "Pick the first point to measure".into(),
            Self::One(point) => {
                if let Some(text) = point.geometry.as_ref().and_then(|g| g.describe()) {
                    return text;
                }
                let mut text = String::from("Pick the second point to measure");
                point.append_edge(&mut text);
                text
            }
            Self::Two(a, b) => {
                if let Some(distance) = geometry::distance(a, b) { return distance.status; }
                let delta = sub(b.point, a.point);
                let [dx, dy, dz] = delta.map(show_number);
                let distance = show_number(length(delta));
                let mut text = format!("Distance {distance} mm (dX {dx}, dY {dy}, dZ {dz})");
                if let Some(face) = &b.face {
                    let square = show_number(face.distance_from(a.point));
                    text.push_str(&format!(". {square} mm from the first point to the face"));
                }
                if let (Some(a), Some(b)) = (&a.face, &b.face) {
                    let sine = length(cross(a.normal, b.normal));
                    let degrees = sine.atan2(dot(a.normal, b.normal)).to_degrees();
                    text.push_str(&format!(". Face angle {}°", show_number(degrees)));
                    if let Some(gap) = a.parallel_gap(b) {
                        text.push_str(&format!(". Faces parallel, {} mm apart", show_number(gap)));
                    }
                }
                a.append_edge(&mut text);
                b.append_edge(&mut text);
                text
            }
        }
    }

    /// The mark on the first point while the second is awaited.
    pub(super) fn first_mark(&self) -> Option<SceneSketch> {
        let Self::One(a) = self else { return None };
        Some(guide_sketch(a.point, Vec::new(), vec![[0.; 3]]))
    }

    pub(super) fn overlay(&self) -> Option<(SceneSketch, SceneLabel, Option<SceneSketch>)> {
        let Self::Two(a, b) = self else { return None };
        if let Some(distance) = geometry::distance(a, b) {
            let [start, end] = distance.points;
            let delta = sub(end, start);
            let local = delta.map(|x| x as f32);
            let guide = guide_sketch(start, vec![[[0.; 3], local]], vec![[0.; 3], local]);
            let label = SceneLabel { id: 0, at: add(start, scale(delta, 0.5)), look: LabelLook::Dimension,
                text: format!("{} mm", show_number(length(delta))), clear_of: Some([start, end]) };
            return Some((guide, label, None));
        }
        let picked = sub(b.point, a.point);
        let gap = a.face.as_ref().zip(b.face.as_ref()).and_then(|(a, b)| a.parallel_gap(b));
        // On a single plane the useful quantity is the distance between picks.
        let (delta, quantity) = match &b.face {
            Some(face) if !gap.is_some_and(|d| d <= 1e-8) => (
                scale(face.normal, dot(sub(face.point, a.point), face.normal)),
                if gap.is_some() { " gap" } else { " to face" },
            ),
            _ => (picked, ""),
        };
        let end = delta.map(|v| v as f32);
        let guide = guide_sketch(a.point, vec![[[0.; 3], end]], vec![[0.; 3], end]);
        let reference = (length(sub(delta, picked)) > 1e-8).then(|| {
            let end = picked.map(|v| v as f32);
            SceneSketch {
                look: SketchLook::OverlayReference,
                ..guide_sketch(a.point, vec![[[0.; 3], end]], vec![end])
            }
        });
        let label = SceneLabel {
            id: 0,
            at: add(a.point, scale(delta, 0.5)),
            look: LabelLook::Dimension,
            text: format!("{} mm{quantity}", show_number(length(delta))),
            clear_of: Some([a.point, add(a.point, delta)]),
        };
        Some((guide, label, reference))
    }
}

/// Lines and point marks in the measurement's look, placed at `at`.
fn guide_sketch(at: P3, lines: Vec<[[f32; 3]; 2]>, points: Vec<[f32; 3]>) -> SceneSketch {
    let mut matrix = IDENTITY;
    for (row, p) in matrix.iter_mut().zip(at) {
        row[3] = p;
    }
    SceneSketch {
        id: 0,
        matrix,
        look: SketchLook::OverlayGuide,
        lines: Arc::new(lines),
        points: Arc::new(points),
        fill_positions: Arc::default(),
        fill_indices: Arc::default(),
    }
}

impl Endpoint {
    fn append_edge(&self, status: &mut String) {
        if let Some(edge) = &self.edge {
            status.push_str(". ");
            status.push_str(edge);
        }
    }
}

impl State {
    pub(super) fn choose_tool(&mut self, tool: Tool) {
        if self.tool != tool {
            self.clear_measurement();
        }
        self.tool = tool;
        if tool != Tool::Select {
            if !self.picks.is_empty() { self.pick_intent += 1; }
            self.picks.clear();
        }
    }

    pub(super) fn measuring(&self) -> bool {
        self.tool == Tool::Measure && self.editor.is_none()
    }

    fn measurement_point(&self, hit: Hit) -> Result<Endpoint, &'static str> {
        let (item, mesh) = self.pickable_body(hit.body)?;
        let matrix = self.scene_matrix(item);
        let mut point = Endpoint {
            anchor: Anchor { hit, section: self.view_section().filter(|_| hit.part.is_none()) },
            revision: self.doc.revision(),
            point: apply(&matrix, hit.point),
            face: None,
            edge: None,
            name: item.name.clone(),
            geometry: None,
        };
        let picked = point.point;
        let axis = |round: solid_engine::RoundGeometry| {
            let center = apply(&matrix, round.center);
            let along = matrix.map(|row| dot([row[0], row[1], row[2]], round.axis));
            geometry::Line::axis(center, along).with_anchor_near(picked)
        };
        match hit.part {
            Some(Part::Face(i)) => {
                let face = mesh
                    .face_info
                    .get(i as usize)
                    .ok_or("Pick the face again")?;
                point.face = PlaneAt::from_face(&matrix, face);
                if let Some(name) = mesh.face_description(i as usize) { point.name = name.into(); }
                if let Some(round) = mesh.round_face(i as usize) {
                    let owner = mesh.face_owner(i as usize).and_then(|id| self.doc.item(id)).unwrap_or(item);
                    point.geometry = Some(geometry::Geometry::Round(axis(round), round.diameter, format!("Axis of {}", owner.name)));
                }
            }
            Some(Part::Edge(i)) => {
                let edge = mesh
                    .edge_info
                    .get(i as usize)
                    .ok_or("Pick the edge again")?;
                point.edge = Some(format!(
                    "Edge of {}, {}{} mm",
                    item.name, if mesh.exact { "" } else { "about " },
                    show_number(edge.length)
                ));
                if let Some(round) = mesh.round_edge(i as usize) {
                    point.geometry = Some(geometry::Geometry::Round(axis(round), round.diameter, format!("Circular edge of {}", item.name)));
                } else if let Some([a, b]) = mesh.straight_edge(i as usize) {
                    let name = mesh.edge_description(i as usize).map_or_else(|| format!("Edge of {}", item.name), str::to_owned);
                    point.geometry = Some(geometry::Geometry::Line(geometry::Line::edge(apply(&matrix,a), apply(&matrix,b)), name));
                }
            }
            None => {}
        }
        Ok(point)
    }

    pub(super) fn clear_measurement(&mut self) {
        self.measurement = Measurement::Empty;
    }

    pub(super) fn clear_body_measurement(&mut self, id: ItemId) -> Option<String> {
        let affected = match &self.measurement {
            Measurement::Empty => false,
            Measurement::One(a) => a.anchor.hit.body == id,
            Measurement::Two(a, b) => a.anchor.hit.body == id || b.anchor.hit.body == id,
        };
        affected.then(|| {
            self.clear_measurement();
            "Measurement cleared because the measured body changed. Pick the first point to measure".into()
        })
    }

    pub(super) fn take_stale_measurement(&mut self) -> Option<Measurement> {
        let first = match &self.measurement {
            Measurement::Empty => return None,
            Measurement::One(p) | Measurement::Two(p, _) => p,
        };
        (first.revision != self.doc.revision() || self.editor.is_some())
            .then(|| std::mem::take(&mut self.measurement))
    }
}

impl App {
    pub(super) fn view_status(&mut self, cx: &mut Cx, fallback: &str) {
        if self.s.measuring() && matches!(self.s.measurement, Measurement::Two(..)) {
            self.status(cx, &self.s.measurement.status());
        } else {
            self.status(cx, fallback);
        }
    }

    pub(super) fn measure_click(&mut self, cx: &mut Cx, hit: Hit) {
        let message = match self.s.measurement_point(hit) {
            Ok(point) => self.s.measurement.pick(point),
            Err(reason) => reason.into(),
        };
        self.status(cx, &message);
        self.refresh_measure_overlay(cx);
    }

    pub(super) fn clear_measurement(&mut self, cx: &mut Cx) {
        self.ui.solid_viewport(cx, ids!(viewport)).end_press(cx);
        self.s.clear_measurement();
        self.status(cx, &self.s.measurement.status());
        self.refresh_measure_overlay(cx);
    }

    pub(super) fn refresh_measure_overlay(&self, cx: &mut Cx) {
        let mut sketches = self.committed_sketches.clone();
        let (planes, mut labels) = self.s.reference_scene();
        sketches.extend(planes);
        if let Some(inspector) = &self.inspector { labels.extend(inspector.labels()); }
        if self.s.measuring() {
            if let Some((guide, label, reference)) = self.s.measurement.overlay() {
                sketches.extend(reference);
                sketches.push(guide);
                labels.push(label);
            }
            sketches.extend(self.s.measurement.first_mark());
        }
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        viewport.set_sketches(cx, sketches);
        viewport.set_labels(cx, labels);
    }
}

#[cfg(test)]
mod tests;
