use solid_engine::*;
use solid_model::{Document,Kind};
#[path="/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm/crates/engine/tests/support/display.rs"] mod display;
pub(crate) fn show_number(v: f64) -> String {
    if v.abs() < solid_engine::SMALLEST_LENGTH { return "0".into(); }
    let text = if below_half_thousandth(v) { format!("{v:.6}") } else { format!("{v:.3}") };
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

// The original three-decimal tolerance is also used for construction
// decisions (N-181) and copy names. A finer label must not move a point.
pub(crate) fn below_half_thousandth(v: f64) -> bool { v.abs() < 0.0005 }
pub(crate) fn measure_text(measure: solid_engine::Bounded, span: Option<f64>) -> Option<String> {
    measure.readable(span).map(show_number)
}

#[derive(Clone)]
pub(super) struct BodyMeasures {
    pub(super) exact: bool,
    pub(super) hole_counts: Vec<solid_engine::HoleCount>,
    pub(super) finish_runs: Vec<solid_engine::FinishRun>,
    pub(super) combination: Option<solid_engine::CombinationReport>,
    /// Hole entries left out of this body's history because they have nothing to cut.
    pub(super) left_out: Vec<solid_engine::LeftOutCopy>,
    /// Stored edges of this body's rows found with an end they were picked at no longer at
    /// them (N-162).
    pub(super) unheld_ends: Vec<solid_engine::UnheldEnd>,
    pub(super) reason: Option<String>,
    size: [solid_engine::Bounded; 3],
    /// The volume, area and centre the window writes, each with how far it can be off (N-088):
    /// all from one body, the engine's `Mesh::shown_*` (the one place that decides the digits).
    pub(super) volume: solid_engine::Bounded,
    area: solid_engine::Bounded,
    centre: (P3, f64),
    // A cached nested measure may be turned after evaluation.
    approximate: Option<std::sync::Arc<Mesh>>,
}

impl BodyMeasures {
    /// The measures of `mesh`, a body built from sketches that miss their own dimensions by up
    /// to `sketch_miss` mm (`Document::sketch_miss`).
    pub(super) fn from_mesh(mesh: &std::sync::Arc<Mesh>, sketch_miss: f64) -> Self {
        Self {
            exact: mesh.exact, hole_counts: mesh.hole_counts.clone(), finish_runs: mesh.finish_runs.clone(), combination: mesh.combination, left_out: mesh.left_out.clone(),
            unheld_ends: mesh.unheld_ends.clone(),
            reason: mesh.approximation_reason().map(str::to_owned),
            size: mesh.shown_size(sketch_miss),
            volume: mesh.shown_volume(sketch_miss),
            area: mesh.shown_area(sketch_miss),
            centre: mesh.shown_centre(sketch_miss),
            approximate: (!mesh.exact).then(|| mesh.clone()),
        }
    }

    // If the error bound leaves no significant digit, neither a zero
    // volume nor a mass or centre derived from it describes the solid.
    fn has_volume(&self) -> bool {
        self.volume.readable(None).is_some()
    }

    pub(super) fn size_and_volume(&self) -> String {
        let [x, y, z] = self.size.map(|side| measure_text(side, None).unwrap_or_else(|| "—".into()));
        let prefix = if self.exact { "" } else { "about " };
        let volume = match measure_text(self.volume, None) {
            Some(value) if self.exact => format!("volume {value} mm3"),
            Some(value) => format!("about {value} mm3"),
            None => "volume unavailable".into(),
        };
        format!("{prefix}{x} x {y} x {z} mm, {volume}")
    }

    fn has_area(&self) -> bool {
        self.area.readable(None).is_some()
    }

}
#[path="review_cq2_display.rs"] mod disp; include!("review_cq2_f.rs");
