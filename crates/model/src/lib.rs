//! solid-model: the document.
//!
//! A [`Document`] is an ordered list of [`Item`]s. Each item has geometry, with
//! a placement, a name, a colour and a visible flag. Every edit goes through a `Document` method,
//! so undo and redo are automatic. Documents save to and open from versioned JSON.
//!
//! Units are millimetres and Y is up. Rotations are degrees, applied about X, then Y, then Z, as
//! in `solid-engine`.

#![forbid(unsafe_code)]

mod document;
mod file;
mod shape;
mod hole;
pub use hole::{HoleSpec, HoleShape, HoleKind, Metric};

#[cfg(test)]
mod tests;
#[cfg(test)]
#[path = "../tests/support/temp_place.rs"]
mod temp_place;
#[cfg(test)]
mod extrusion_tests;
#[cfg(test)]
mod revolve_cut_tests;

pub use document::{HISTORY, Axis, HistoryBuild, HistoryRow, FinishPick, CombineMode, Document, FileSnapshot, DrawRelation, FixedFace, LooseCurve, SketchDatum, SketchPoint, SketchRowDirection, Item, ItemId, Kind, OutlineId, PatternDirection, PatternKind, Sketch, SketchAttachment};
pub use document::{Dropped, EdgeAnchor, PartEdge, PlacedOn, SketchTie, TargetKind, RowName, RevolveAxis, SketchEditResult, SketchPattern, SketchPatternLayout, SketchPatternMember};
pub use document::{DEFAULT_EXTRUSION_DEPTH, DraftExtrusion, ExtrusionEnd, ExtrusionSettings, PreparedExtrusion};
pub use document::{CurveRepair, DeletePlan, MeasuredEnds, Reference, FinishAnswer, FinishEdges, FinishReach, LostPick, SavedPick, UnheldWords, PickedSurface, PlaneFace, PlaneLink, PlaneSupport, ReferencePlane};
pub use file::{publish_checked, CheckedOutput, FileVersion, PreparedSave, WriteMode};
pub use shape::{Shape, ShapeKind};

pub use solid_engine::{FacePick, Plane3};

/// N-396. A numeric field and every sentence repeating it share six
/// decimal places. This is for display only, never for storage.
pub fn field_number(value: f64) -> String {
    if value.abs() < solid_engine::SMALLEST_LENGTH {
        return "0".into();
    }
    let text = format!("{value:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

#[cfg(test)]
const GATE_WAIT: std::time::Duration = std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
