//! Two picked surface points and the read-only measurements between them.
use super::*;
mod geometry;
use solid_engine::{MeshHit, P3, PartGeometry, measurement::{Line, MeasureShape}};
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

impl Tool {
    /// Every tool of the part, in the top bar's order; the bar's buttons are shown open from
    /// this list.
    pub(super) const ALL: [Tool; 4] = [Tool::Select, Tool::Move, Tool::Rotate, Tool::Measure];

    /// The top bar's button that takes this tool: a match with no default arm, so that a tool
    /// added here has a button before it compiles.
    pub(super) fn button(self) -> &'static [LiveId] {
        match self {
            Tool::Select => ids!(tool_select),
            Tool::Move => ids!(tool_move),
            Tool::Rotate => ids!(tool_rotate),
            Tool::Measure => ids!(tool_measure),
        }
    }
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
    shape: MeasureShape,
    geometry: Option<geometry::Geometry>,
}

/// A position in the source mesh, with the displayed plane if the hit was on a cap.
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
                    Part::Face(i) => old.face(i)?.normal.unwrap_or_default(),
                    Part::Edge(_) => [0.; 3],
                };
                let hit = parts::rebind(PickedPart { body, point, part, normal }, old, mesh)?;
                let point = match hit.part {
                    Part::Face(i) => mesh.point_on_face(i as usize, point)?,
                    Part::Edge(i) => mesh.point_on_edge(i as usize, point)?,
                };
                (Some(hit.part), point)
            } else if let Some(section) = a.section {
                if !section.contains_cap_point(view, matrix, point) { return None; }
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
            Measurement::Two(p, q, distance) => {
                if let Some(a) = a { *p = a; }
                if let Some(b) = b { *q = b; }
                *distance = geometry::distance(p,q);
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
    Two(Endpoint, Endpoint, geometry::Distance),
}

impl Measurement {
    pub(super) fn anchors(&self, id: ItemId) -> Anchors {
        let anchor = |p: &Endpoint| (p.anchor.hit.body == id).then_some(p.anchor);
        match self {
            Self::Empty => [None, None],
            Self::One(p) => [anchor(p), None],
            Self::Two(p, q, _) => [anchor(p), anchor(q)],
        }
    }

    fn pick(&mut self, point: Endpoint) -> String {
        *self = match std::mem::take(self) {
            Self::One(first) => Self::pair(first, point),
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
            Self::Two(_, _, distance) => distance.status.clone(),
        }
    }

    fn pair(a: Endpoint, b: Endpoint) -> Self {
        let distance = geometry::distance(&a,&b);
        Self::Two(a,b,distance)
    }

    /// The mark on the first point while the second is awaited.
    pub(super) fn first_mark(&self) -> Option<SceneSketch> {
        let Self::One(a) = self else { return None };
        Some(guide_sketch(a.point, Vec::new(), vec![[0.; 3]]))
    }

    pub(super) fn overlay(&self) -> Option<(SceneSketch, SceneLabel, Option<SceneSketch>)> {
        let Self::Two(_, _, distance) = self else { return None };
        let [start, end] = distance.points;
        let delta = sub(end, start);
        let local = delta.map(|x| x as f32);
        let guide = guide_sketch(start, vec![[[0.; 3], local]], vec![[0.; 3], local]);
        let label = SceneLabel { id: 0, at: add(start, scale(delta, 0.5)), look: LabelLook::Dimension,
            text: distance.label.clone(), clear_of: Some([start, end]) };
        Some((guide, label, None))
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
    }

    pub(super) fn measuring(&self) -> bool {
        self.tool == Tool::Measure && self.editor.is_none()
    }

    fn measurement_point(&self, hit: Hit) -> Result<Endpoint, &'static str> {
        let (item, mesh) = self.pickable_body(hit.body)?;
        let matrix = self.scene_matrix(item);
        let mut point = Endpoint {
            anchor: Anchor { hit, section: None },
            revision: self.doc.revision(),
            point: apply(&matrix, hit.point),
            face: None,
            edge: None,
            name: item.name.clone(),
            geometry: None,
            shape: MeasureShape::point(apply(&matrix, hit.point)),
        };
        let picked = point.point;
        let axis = |round: solid_engine::RoundGeometry| {
            let center = apply(&matrix, round.center);
            let along = matrix.map(|row| dot([row[0], row[1], row[2]], round.axis));
            Line::axis(center, along).with_anchor_near(picked)
        };
        let Some(part) = hit.part else { return Ok(point); };
        let surface = self.doc.picked_surface(item, mesh, MeshHit {
            part: parts::mesh_part(part), point: hit.point, normal: [0.; 3],
        })?;
        let origin = surface.origin;
        let description = surface.details.description;
        match (part, surface.details.geometry) {
            (Part::Face(i), PartGeometry::Face(face)) => {
                point.face = PlaneAt::from_face(&matrix, face);
                point.name = description.map_or_else(|| format!("Face {origin}"), str::to_owned);
                if let Some(round) = mesh.round_face(i as usize) {
                    let line = axis(round);
                    point.shape = MeasureShape::line(line);
                    point.geometry = Some(geometry::Geometry::Round(line, round.diameter, format!("Axis {origin}")));
                } else {
                    point.shape = MeasureShape::face(mesh,i,|p| apply(&matrix,p)).ok_or("Pick the face again")?;
                    if let Some(seat) = mesh.counterbore_axis(i) {
                        point.geometry = Some(geometry::Geometry::Seat(axis(seat), seat.diameter, format!("Axis of counterbore seat {origin}")));
                    }
                }
            }
            (Part::Edge(i), PartGeometry::Edge(edge)) => {
                point.edge = Some(format!(
                    "Edge {origin}, {}{} mm",
                    if surface.details.approximate { "about " } else { "" },
                    show_number(edge.length)
                ));
                if let Some(round) = mesh.round_edge(i as usize) {
                    let line = axis(round);
                    point.shape = MeasureShape::line(line);
                    point.geometry = Some(geometry::Geometry::Round(line, round.diameter, format!("Axis of circular edge {origin}")));
                } else if let Some([a, b]) = mesh.straight_edge(i as usize) {
                    let name = description.map_or_else(|| format!("Edge {origin}"), str::to_owned);
                    let line = Line::edge(apply(&matrix,a), apply(&matrix,b));
                    point.shape = MeasureShape::line(line);
                    point.geometry = Some(geometry::Geometry::Line(line, name));
                } else {
                    point.name = format!("Edge {origin}");
                    point.shape = MeasureShape::edge(mesh,i,|p| apply(&matrix,p)).ok_or("Pick the edge again")?;
                }
            }
            _ => unreachable!("the geometry describes the requested part"),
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
            Measurement::Two(a, b, _) => a.anchor.hit.body == id || b.anchor.hit.body == id,
        };
        affected.then(|| {
            self.clear_measurement();
            "Measurement cleared because the measured body changed. Pick the first point to measure".into()
        })
    }

    pub(super) fn take_stale_measurement(&mut self) -> Option<Measurement> {
        let first = match &self.measurement {
            Measurement::Empty => return None,
            Measurement::One(p) | Measurement::Two(p, _, _) => p,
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
            self.view_answer(cx, fallback);
        }
    }

    pub(super) fn measure_click(&mut self, cx: &mut Cx, hit: Hit) {
        self.measure_surface_click(cx, hit, None);
    }

    pub(super) fn measure_surface_click(&mut self, cx: &mut Cx, hit: Hit, cap: Option<solid_viewport::Section>) {
        let message = match self.s.measurement_point(hit) {
            Ok(mut point) => {
                point.anchor.section = cap;
                self.s.measurement.pick(point)
            }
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
        if let Some((guide, label)) = self.s.cylinder_hole_overlay() {
            sketches.push(guide);
            labels.push(label);
        }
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
