//! Two picked surface points and the read-only measurements between them.
use super::*;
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

#[derive(Clone, Copy, Debug)]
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
    body: ItemId,
    revision: u64,
    point: P3,
    face: Option<PlaneAt>,
    edge: Option<String>,
}

#[derive(Default)]
pub(super) enum Measurement {
    #[default]
    Empty,
    One(Endpoint),
    Two(Endpoint, Endpoint),
}

impl Measurement {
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
                let mut text = String::from("Pick the second point to measure");
                point.append_edge(&mut text);
                text
            }
            Self::Two(a, b) => {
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
        let matrix = solid_engine::placement_matrix(item.position, item.rotation);
        let mut point = Endpoint {
            body: hit.body,
            revision: self.doc.revision(),
            point: apply(&matrix, hit.point),
            face: None,
            edge: None,
        };
        match hit.part {
            Some(Part::Face(i)) => {
                let face = mesh
                    .face_info
                    .get(i as usize)
                    .ok_or("Pick the face again")?;
                point.face = PlaneAt::from_face(&matrix, face);
            }
            Some(Part::Edge(i)) => {
                let edge = mesh
                    .edge_info
                    .get(i as usize)
                    .ok_or("Pick the edge again")?;
                point.edge = Some(format!(
                    "Edge of {}, {} mm",
                    item.name,
                    show_number(edge.length)
                ));
            }
            None => {}
        }
        Ok(point)
    }

    pub(super) fn clear_measurement(&mut self) {
        self.measurement = Measurement::Empty;
    }

    pub(super) fn clear_body_measurement(&mut self, id: ItemId, removed: bool) -> Option<String> {
        // Bare surface points carry only world coordinates. Their readout is calculated
        // from those coordinates; only edge lengths and face planes belong to a tessellation.
        let stale = |p: &Endpoint| p.body == id && (removed || p.edge.is_some() || p.face.is_some());
        let affected = match &self.measurement {
            Measurement::Empty => false,
            Measurement::One(a) => stale(a),
            Measurement::Two(a, b) => stale(a) || stale(b),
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
        let mut labels = Vec::new();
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
