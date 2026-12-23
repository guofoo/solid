//! solid-engine: the seam between the app and any geometry kernel.
//!
//! The app describes a body as a [`Solid`] and gets back a display [`Mesh`]; it never names a
//! kernel type. [`MeshEngine`] is the first backend (triangle meshes, on `makepad-csg-graph`), and
//! [`Worker`] runs any [`Engine`] on a background thread so the UI never blocks.
//!
//! Units are millimetres and Y is up. Rotations are degrees, applied about X, then Y, then Z, and
//! then the body is moved: exactly the convention of `makepad-csg-graph`.

#![forbid(unsafe_code)]

#[cfg(feature = "testtime")]
#[doc(hidden)]
pub mod testtime;
mod display;
pub mod measurement;
mod combination;
pub use combination::CombinationReport;
pub use edge_set::{same_edge_name, LostAs, NamedEdge, StoredEdge, UnheldEnd};
mod exact;
mod exact_cost;
mod digits;
mod finish_spread;
pub use digits::{rounded_within, shown_step, Bounded};
pub use exact_cost::{exact_cost, ExactCost};
#[doc(hidden)]
pub use exact::integral::integrate_exact;
pub use exact::import::{import_step, EmbeddedStep, ImportedBody, StepImport};
pub use exact::step::{read_back_differs, StepError, StepFile, StepOmission};
mod names;
mod pick_words;
pub use pick_words::{EntryName, FaceWords, Place, RepeatKind, RepeatName};

/// The slots a row of a grid pattern's copies holds: a copy's slot is its row times this plus
/// its column, so that its name keeps its place when either count changes. Only
/// [`grid_slot`] and [`grid_place`] read it (N-349).
const GRID_STRIDE: u32 = 200;

/// The slot of the copy in `row` and `column` of a grid pattern, both counted from 0.
pub(crate) fn grid_slot(row: u32, column: u32) -> u32 { row * GRID_STRIDE + column }

/// Where the copy in `slot` of a grid pattern stands: its row and its column, both counted
/// from 0 (the original is in row 0, column 0).
pub fn grid_place(slot: u32) -> (u32, u32) { (slot / GRID_STRIDE, slot % GRID_STRIDE) }
mod approximation;
#[cfg(test)]
extern crate self as solid_engine;
#[cfg(test)]
mod final_answers;
mod bindings;
mod extrusion_end;
pub use extrusion_end::ExtrusionLimit;
mod repeat;
pub use repeat::{Repeat, RepeatOperation, RepeatReference, RepeatReferenceKind, StraightEdge};
mod hole_placement;
mod sketch_holes;
mod hole_copies;
pub use hole_copies::{HoleLayout, HoleCount, coinciding_words, drill_measure, LeftOutCopy, LeftOutKind};
mod radial_hole;
pub use radial_hole::{CylinderHoleGuide, CylinderHolePick, CylinderLocation, RadialHole, ROUND_HOLE_HELP};
pub use sketch_holes::{sketch_plane_side, DrillSide, HolePoint, SketchHoles};
mod feature_refusal;
pub use feature_refusal::FeatureRefusal;
mod hole_shape;
mod rib;
pub use hole_shape::HoleShape;
pub use hole_placement::HolePlacement;
mod legacy_picks;
pub use legacy_picks::LegacyPicks;
pub use names::{NodeTag, PickName, SurfaceName};
mod finish;
mod finish_refusal;
mod footprint;
mod mesh_engine;
mod mesh_boolean;
mod sections;
mod sweep;
mod draft;
mod placement;
pub mod rotation;
mod face_plane;
mod part_reference;
mod mesh_pick;
mod edge_set;
mod edge_match;
pub use edge_match::Makers;
pub use mesh_pick::{MeshHit, MeshPart, PartDetails, PartGeometry};
pub use part_reference::{RoundDistance, RoundDistanceFrom, RoundMeasure, ProjectedCurve, ProjectedEdge, ProjectedFaceTriangle, ReferenceSketch, HeldExternal, hold_external, hold_external_with_origin};
pub use face_plane::{FaceGrid, OnFace, OnPlane, ProjectionFrame, ProjectionStock, SketchPlaneUse, SketchSource};
mod shell;
mod sketch;
pub mod sketch_trace;
pub mod solver_work;
mod stl;
mod topology;
mod worker;
mod display_worker;
pub use display_worker::DisplayWorker;

#[cfg(test)]
mod tests;

pub use placement::{
    compose_placement_matrices, compose_placements, inverse_placement_matrix, placed_plane_axes,
    placement_from_matrix, sketch_placement_on_face, PlacementMatrix, IDENTITY_PLACEMENT,
};
pub use mesh_engine::{placement_matrix, MeshEngine, LAST_ALLOWANCE};
pub use sketch::*;
pub use sweep::{sweep_bounds, validate_sweep};
pub use sections::{order_loft_sections, ProfileSection, SketchFrame, SweepPath, validate_loft_sections};
pub use stl::write_stl;
pub use worker::{Built, Job, TaskWorker, Worker};

use std::sync::Arc;

/// A point, vector or triple of angles: x, y, z.
pub type P3 = [f64; 3];

/// A surface point and its outward normal, in the built body's own coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FacePick {
    pub point: P3,
    pub normal: P3,
}

impl FacePick {
    pub fn is_valid(&self) -> bool {
        self.point.iter().all(|x| x.is_finite()) && display::unit(self.normal).is_some()
    }
}

/// A mirror plane perpendicular to X, Y or Z, respectively.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plane3 {
    Yz,
    Xz,
    Xy,
}

/// Placement increment of a repeated body. A circular pattern turns about its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PatternStep {
    Linear(P3),
    Grid { first: P3, second: P3, columns: u32 },
    Circular { degrees: P3, center: P3 },
    About { axis: P3, center: P3, degrees: f64 },
}

impl PatternStep {
    pub(crate) fn check_grid(self, count: u32) -> Result<(), BuildError> {
        let Self::Grid { first, second, columns } = self else { return Ok(()); };
        if !(2..=200).contains(&columns) || count % columns != 0
            || !(2..=200).contains(&(count / columns)) || count > 4096
        {
            return Err(BuildError::new("A grid needs 2 to 200 copies in each direction and at most 4096 copies total."));
        }
        use display::{cross, dot};
        let separation = cross(first, second);
        let a = dot(first, first);
        let b = dot(second, second);
        if !a.is_finite() || !b.is_finite() || a < SMALLEST_LENGTH.powi(2) || b < SMALLEST_LENGTH.powi(2)
            || dot(separation, separation) <= 1e-16 * a * b
        {
            return Err(BuildError::new("Choose two different grid directions with nonzero spacing."));
        }
        Ok(())
    }

    /// Copy names keep their row and column when either count changes.
    pub(crate) fn slot(self, i: u32) -> u32 {
        match self {
            Self::Grid { columns, .. } => grid_slot(i / columns, i % columns),
            _ => i,
        }
    }

    pub fn placement(self, index: u32) -> (P3, P3) {
        let i = f64::from(index);
        match self {
            Self::Linear(delta) => (delta.map(|x| i * x), [0.; 3]),
            Self::Grid { first, second, columns } => {
                let u = f64::from(index % columns);
                let v = f64::from(index / columns);
                (std::array::from_fn(|k| first[k] * u + second[k] * v), [0.; 3])
            }
            Self::About { axis, center, degrees } => {
                use display::{cross, dot};
                let (s, c) = (degrees * i).to_radians().sin_cos();
                let mut matrix = [[0.; 4]; 3];
                for j in 0..3 {
                    let mut basis = [0.; 3];
                    basis[j] = 1.;
                    let turned = cross(axis, basis);
                    for k in 0..3 {
                        matrix[k][j] = c * basis[k] + s * turned[k] + (1. - c) * axis[k] * axis[j];
                    }
                }
                for (k, row) in matrix.iter_mut().enumerate() {
                    row[3] = center[k] - dot([row[0], row[1], row[2]], center);
                }
                placement_from_matrix(matrix)
            }
            Self::Circular { degrees, center } => {
                let rotation = degrees.map(|x| i * x);
                let matrix = placement_matrix([0.; 3], rotation);
                let position = std::array::from_fn(|j| {
                    center[j] - (0..3).map(|k| matrix[j][k] * center[k]).sum::<f64>()
                });
                (position, rotation)
            }
        }
    }
}

/// The smallest length (mm) and turn (degrees) that tell two positions apart: the sketch
/// solver's absolute tolerance. A step between copies below it puts them on one another.
pub const SMALLEST_LENGTH: f64 = 1e-6;
pub const SMALLEST_ANGLE: f64 = 1e-6;

/// Maximum exact tools per boolean or sketch, hole entries per row, or whole copies per pattern.
pub const EXACT_GROUP_LIMIT: usize = 32;

/// A solid to build, in its own local frame (mm, Y up).
#[derive(Clone, Debug, PartialEq)]
pub enum Solid {
    Imported(ImportedBody),
    Embedded(EmbeddedStep),
    /// Resolve a stocked extrusion end on the worker before evaluating its Boolean.
    ExtrudeUntil { stock: Box<Solid>, tool: Box<Solid>, mode: BoolMode, end: ExtrusionLimit },
    OnFace(Box<OnFace>),
    OnPlane(Box<OnPlane>),
    Tagged { tag: Box<NodeTag>, solid: Box<Solid> },
    /// A document feature whose input cannot produce the requested operation.
    Invalid(String),
    /// A box centred on the origin; `size` is its extent along X, Y, Z.
    Box { size: P3 },
    /// A cylinder along Y, centred on the origin. `top_radius` 0 gives a pointed cone.
    Cylinder { radius: f64, top_radius: f64, height: f64 },
    /// A sphere centred on the origin.
    Sphere { radius: f64 },
    /// A torus in the XZ plane: `radius` from its centre to the middle of the tube, `tube` the tube's radius.
    Torus { radius: f64, tube: f64 },
    /// Extrudes along the plane normal, centred on the plane when `both` is set.
    Extrude { profile: Profile, plane: Plane, height: f64, both: bool },
    /// A signed extrusion whose far end is inset by abs(height) * tan(draft).
    DraftedExtrude { profile: Profile, plane: Plane, height: f64, both: bool, draft: f64 },
    /// Derive a prism from the stock section. Feature repeats copy only the prism.
    Rib { solid: Box<Solid>, path: Box<SweepPath>, thickness: f64, flipped: bool, include_stock: bool },
    Sweep { profile: Box<ProfileSection>, path: Box<SweepPath> },
    Loft { sections: Vec<ProfileSection> },
    /// Revolves about the plane's v axis by an angle in (0, 360] degrees.
    Revolve { profile: Profile, plane: Plane, angle: f64 },
    /// Revolves about a directed line in sketch coordinates, on either side of the profile.
    RevolveAbout { profile: Profile, plane: Plane, axis: [P2; 2], angle: f64 },
    /// `solid` rotated about X, then Y, then Z (degrees), then moved by `position`.
    Placed { solid: Box<Solid>, position: P3, rotation: P3 },
    Pattern { solid: Box<Solid>, step: PatternStep, count: u32 },
    DeferredRepeat { solid: Box<Solid>, repeat: Box<Repeat>, owner: Option<u64> },
    /// Round the sharp chain nearest each point. An empty list selects every chain.
    Fillet { solid: Box<Solid>, radius: f64, edges: Vec<P3> },
    /// Bevel the selected chains by this distance along their faces.
    Chamfer { solid: Box<Solid>, size: f64, edges: Vec<P3> },
    /// Hollow inward, leaving the picked outermost flat faces open. An empty list keeps a closed cavity.
    Shell { solid: Box<Solid>, thickness: f64, open: Vec<FacePick> },
    /// Drill inward from the picked point. No depth means through the whole body.
    Hole { solid: Box<Solid>, shape: HoleShape, diameter: f64, depth: Option<f64>, at: FacePick },
    /// Drill these entries against the same uncut body, reporting the failing instance.
    /// With a seed, every entry is a copy that must land where the seed's displacement
    /// along its axis puts it; without one, each entry was found on this body by itself
    /// (a Hole at the points of a sketch drilled from a plane, N-083) and starts on the
    /// surface its axis meets.
    /// `ends`, when not empty, gives each entry its own depth from where it starts in place
    /// of `depth`: a Hole Up to Next (N-082, N-083).
    Holes { layout: HoleLayout, solid: Box<Solid>, shape: HoleShape, diameter: f64, depth: Option<f64>, seed: Option<FacePick>, picks: Vec<FacePick>, ends: Vec<f64> },
    /// Drill at the free-standing points of a sketch; the worker resolves it into `Holes`.
    SketchHoles(Box<SketchHoles>),
    /// Resolve a drill on a named cylindrical face.
    RadialHole(Box<RadialHole>),
    /// A Hole, or a Hole at the points of a sketch, Up to Next: through the wall each drill
    /// first enters and no further (N-082, N-083). The worker resolves the depths on the
    /// exact stock.
    HoleToNext(Box<Solid>),
    /// Reflect across the plane at `offset` along its normal. With `keep`, union the two halves.
    Mirror { solid: Box<Solid>, plane: Plane3, offset: f64, keep: bool },
    /// `a` combined with every tool in order.
    Boolean { mode: BoolMode, a: Box<Solid>, tools: Vec<Solid> },
}

/// How a [`Solid::Boolean`] combines its solids.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BoolMode {
    /// Everything inside `a` or any tool.
    Union,
    /// `a` with every tool cut away.
    Difference,
    /// What `a` and every tool have in common.
    Intersection,
}

/// The supporting circle or cylinder in the body's local frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundGeometry {
    pub center: P3,
    pub axis: P3,
    pub diameter: f64,
}

/// One chain of sharp segments.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeInfo {
    pub length: f64,
    /// Point halfway along the chain, including its closing segment.
    pub middle: P3,
    pub closed: bool,
}

/// A distinguished flat patch or a connected remainder of the smooth surface.
#[derive(Clone, Debug, PartialEq)]
pub struct FaceInfo {
    pub area: f64,
    /// A point inside a triangle of the face.
    pub middle: P3,
    /// Outward unit normal of a planar face.
    pub normal: Option<P3>,
}

/// Cutter entries actually applied by the outermost hole pattern.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BuiltHoleRow {
    pub entries: usize,
    pub all_coincide: bool,
}

/// Kernel measurements of a trimmed face before its interior display point replaces its centroid.
#[derive(Clone, Debug)]
pub(crate) struct FaceBoundary {
    centroid: P3,
    edges: usize,
    // True only when the kernel holds this face as an exact `Plane` surface (N-446).
    kernel_plane: bool,
    // A curved trim lies on its adjacent plane, when that face is planar.
    curved_trims: Vec<Option<(P3, P3)>>,
    // The ends of each straight trim. A chord along one of them has no error.
    straight_trims: Vec<[P3; 2]>,
}

/// A body ready to draw: f32, indexed triangles, per-vertex unit normals (vertices are split along
/// creases so flat faces shade flat and round faces shade smooth).
#[derive(Clone, Debug)]
pub struct Mesh {
    /// True when this entire recipe was evaluated by the exact kernel.
    pub exact: bool,
    /// Count of chamfer targets whose rails could not be fully measured on this exact build (N-511).
    pub chamfer_unmeasured: usize,
    pub(crate) approximation: std::sync::OnceLock<approximation::Approximation>,
    /// Origin tag of a fully attributed root, for reusing a command result in the scene.
    pub(crate) named_root: Option<u64>,
    /// Local placement answer to a sketch plane query on the geometry worker.
    pub sketch_frame: Option<SketchFrame>,
    pub(crate) item_frames: names::frames::ItemFrames,
    pub face_names: Vec<Option<PickName>>,
    pub edge_names: Vec<Option<PickName>>,
    pub sketch_face_fill: std::sync::Arc<Vec<ProjectedFaceTriangle>>,
    pub(crate) incomplete_reference_faces: std::collections::HashSet<u32>,
    pub sketch_error: Option<BuildError>,
    pub sketch_edges: std::sync::Arc<Vec<ProjectedEdge>>,
    pub sketch_geometry: Option<std::sync::Arc<SketchGeometry>>,
    /// Largest miss (mm) of the sketch poses solved during this build.
    pub(crate) projected_miss: f64,
    /// Pattern owner and whether its resolved edge is a rim (otherwise a straight line).
    pub(crate) edge_pattern_axes: Vec<(u64, bool)>,
    pub(crate) referenced_revolves: Vec<(u64, bool)>,
    pub(crate) measure_trims: std::collections::HashMap<u32, measurement::trim::FaceTrim>,
    pub(crate) part_edges: Vec<part_reference::PartEdge>,
    /// What this body's exact recipe still makes, for finding an edge again (N-135).
    pub(crate) makers: Option<std::sync::Arc<edge_match::Makers>>,
    pub(crate) straight_edges: Vec<Option<P3>>,
    pub(crate) straight_segments: Vec<Option<[P3; 2]>>,
    /// Of each display edge, the tangent run a finish picked on it covers, by its first
    /// display edge (smalls2 B); empty for a body built from triangles.
    pub(crate) tangent_runs: Vec<u32>,
    pub(crate) round_edges: Vec<Option<RoundGeometry>>,
    /// B-rep centroid and number of incident topological edges, in face order.
    pub(crate) face_boundaries: Vec<FaceBoundary>,
    pub(crate) cylinder_frames: Vec<Option<radial_hole::CylinderFrame>>,
    pub(crate) surface_axes: std::collections::HashMap<usize, (P3, P3)>,
    pub(crate) round_faces: Vec<Option<RoundGeometry>>,
    /// Per face: a cylinder, a cone or a sphere, which meets a plane in at most one closed
    /// curve (N-142).
    pub(crate) quadric: Vec<bool>,
    pub captured: Vec<Option<PickName>>,
    /// Actual drill point validated by an explicit repair command.
    pub repaired_hole_entry: Option<(FacePick, bool)>,
    pub(crate) resolved: Vec<bindings::Hint>,
    pub(crate) hole_command_input: Option<std::sync::Arc<Mesh>>,
    /// Validated kernel bounds in model coordinates, before display rounding.
    pub exact_bounds: Option<[P3; 2]>,
    /// Bounds of the evaluated facets before conversion to display coordinates.
    pub(crate) facet_bounds: [P3; 2],
    // Requested only by Up to Next, for faces the display could not classify as planar.
    pub(crate) extrusion_next_faces: std::sync::OnceLock<Arc<[Option<extrusion_end::NextSurface>]>>,
    pub hole_row: Option<BuiltHoleRow>,
    pub hole_counts: Vec<HoleCount>,
    /// Each Fillet and Chamfer of this body that lists its edges: how many were picked and how
    /// many edges it rounds or bevels, run on round the tangent chains (smalls2 B, item 8).
    pub finish_runs: Vec<FinishRun>,
    pub combination: Option<CombinationReport>,
    /// The entries of Hole rows in this body's history that were left out because they have
    /// nothing to cut (`hole_copies`), with their words.
    pub left_out: Vec<LeftOutCopy>,
    /// The stored edges of this body's rows found with an end they were picked at no longer
    /// at them (N-162): a Fillet's or a Chamfer's edge, a sketch's projected line.
    pub unheld_ends: Vec<UnheldEnd>,
    // STL checks rounding against the unrounded tessellation of an exact body.
    pub(crate) tessellated_volume: Option<f64>,
    // Apply STL placement before narrowing tessellation coordinates to f32.
    pub(crate) source_positions: Vec<P3>,
    /// One per vertex.
    pub positions: Vec<[f32; 3]>,
    /// One unit normal per vertex, pointing out of the body.
    pub normals: Vec<[f32; 3]>,
    /// Three per triangle, counter-clockwise seen from outside.
    pub indices: Vec<u32>,
    /// Sharp edges as line segments, for drawing outlines.
    pub edges: Vec<[[f32; 3]; 2]>,
    /// One index into edge_info per line segment.
    pub edge_of: Vec<u32>,
    pub edge_info: Vec<EdgeInfo>,
    /// One index into face_info per triangle.
    pub face_of: Vec<u32>,
    pub face_info: Vec<FaceInfo>,
    /// The smallest corner of the box around `positions`.
    pub min: [f32; 3],
    /// The largest corner of the box around `positions`.
    pub max: [f32; 3],
    /// mm^3
    pub volume: f64,
    /// Surface area of the triangles, in mm^2.
    pub area: f64,
    /// Centre of mass at uniform density, in the built body's frame (mm).
    /// For a body with zero volume this is the middle of its bounds.
    pub centre: P3,
    /// Narrowing to display coordinates flattened a source facet or distorted an extent beyond STL tolerance.
    pub lost_display_facets: bool,
    /// A body built from triangles: how far its facets fall short of its round faces (N-088).
    pub(crate) facets: Option<digits::Facets>,
    /// An exact body: what its fitted edges can move, N-088 ([`digits::Fitted`]).
    pub(crate) fitted: digits::Fitted,
}

/// A Fillet's or a Chamfer's edges as its exact build took them: the edges picked, and every
/// edge it finishes, the picked ones and those tangent to them, with their length in all, mm
/// (`Mesh::finish_runs`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FinishRun {
    /// The feature's row.
    pub owner: u64,
    pub picked: usize,
    pub edges: usize,
    pub length: f64,
}

/// Why a solid could not be built, including the subject when the builder knows it.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildError {
    /// What is wrong, e.g. "the sphere radius must be greater than zero (it is -1)".
    pub message: String,
    pub hole_failure: Option<Box<(HoleCount, Vec<LeftOutCopy>)>>,
    feature: Option<ErrorFeature>,
    kind: BuildErrorKind,
    // The preview's error and its classification still belong to the feature.
    // Retain a separate failure of the exact pass when there was no mesh to mark.
    exact_failure: Option<Box<approximation::Approximation>>,
    /// A fillet's or a chamfer's face too narrow for it: the edge it is beside (smalls2 B).
    beside: Option<Box<BesideEdge>>,
    /// Where a stored edge's name is refused, how it was lost, decided where the match is
    /// (N-259): gone, changed its ends, or split with its pieces; none for any other failure.
    pub(crate) lost: Option<LostAs>,
}

/// The edge a face too narrow for a fillet or a chamfer is beside, by its lasting name, and
/// the words of the message that stand for it until the model names it ([`BuildError::name_beside`]).
#[derive(Clone, Debug, PartialEq)]
struct BesideEdge {
    name: PickName,
    said: String,
    picked: bool,
    tool: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
struct ErrorFeature {
    label: String,
    detail_start: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
enum BuildErrorKind {
    General,
    MeshFinish,
    InvalidFeature(FeatureRefusal),
    MissingPick,
    /// A picked face that is now in several pieces: a lost reference, as one that is gone.
    SplitPick,
    /// A pick that is not where it was stored: gone, off its stored point, or no longer flat or
    /// round (N-166). Made where the failure was `General` before, it keeps `General`'s retry.
    StalePick,
    /// A Boolean that leaves nothing ("The cut removes the entire base body"): for a Hole, a
    /// failure of its size.
    EmptyResult,
    LostCurve,
    Cancelled,
    Refused(approximation::Approximation),
}

impl BuildError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), feature: None, hole_failure: None, exact_failure: None, kind: BuildErrorKind::General, beside: None, lost: None }
    }

    /// The lasting name of the edge a face too narrow for a fillet or a chamfer is beside: the
    /// model words it from the body the finish is made on, as the Edges panel words a pick.
    pub fn beside_edge(&self) -> Option<&PickName> {
        self.beside.as_deref().map(|b| &b.name)
    }

    /// The message with the edge the narrow face is beside named in these words ("the edge
    /// between ... and ..."): "this edge, the edge between ...", or "the edge between ..., which
    /// this fillet runs on to from the edge picked". Words already given are not given again.
    pub fn name_beside(&mut self, words: &str) {
        let Some(beside) = self.beside.take() else { return };
        let words = words.trim().trim_end_matches('.');
        let named = if beside.picked {
            format!(" beside this edge, {words}.")
        } else {
            format!(" beside {words}, which this {} runs on to from the edge picked.", beside.tool)
        };
        if let Some(at) = self.message.rfind(&beside.said) {
            self.message.replace_range(at..at + beside.said.len(), &named);
        }
    }

    pub fn about_feature(feature: &str, reason: impl std::fmt::Display) -> Self {
        Self::new(reason.to_string()).with_feature(feature)
    }

    pub fn waiting_for(feature: &str, input: &str, failure: Option<&Self>) -> Self {
        let detail = failure.map(|error| error.feature_detail(input).unwrap_or(&error.message))
            .unwrap_or("there is no body");
        Self {
            feature: Some(ErrorFeature { label: feature.into(), detail_start: None }),
            ..Self::new(format!("{feature} waits for {input}, which failed: {detail}"))
        }
    }

    pub fn names_feature(&self, feature: &str) -> bool {
        self.feature.as_ref().is_some_and(|context| context.label == feature)
    }

    pub fn feature_detail(&self, feature: &str) -> Option<&str> {
        let context = self.feature.as_ref().filter(|context| context.label == feature)?;
        self.message.get(context.detail_start?..)
    }

    pub fn feature_refusal(&self) -> Option<FeatureRefusal> {
        match self.kind { BuildErrorKind::InvalidFeature(cause) => Some(cause), _ => None }
    }

    /// A sketch's curve brought in from a part's edge, whose edge is gone or has split. What
    /// repairs it depends on where the sketch is; the model says (`lost_curve_order`).
    pub fn lost_curve(message: impl Into<String>) -> Self {
        Self { kind: BuildErrorKind::LostCurve, ..Self::new(message) }
    }

    /// "Sketch 4: ...": the error of a sketch's evaluation, named for the sketch, of the same kind.
    pub(crate) fn in_sketch(self, sketch: &str) -> Self {
        Self { message: format!("{sketch}: {}", self.message), feature: None, ..self }
    }

    pub fn is_lost_curve(&self) -> bool {
        matches!(self.kind, BuildErrorKind::LostCurve)
    }

    pub fn is_missing_pick(&self) -> bool {
        matches!(self.kind, BuildErrorKind::MissingPick)
    }

    /// Whether a new pick may repair this failure (N-166): a lost reference, or a failure whose
    /// kind is not known (`General`), which keeps the repair it was offered before kinds were
    /// named. Only a kind known not to be a lost reference answers no: a failure of size, a
    /// Boolean that leaves nothing, a finish the triangle model could not verify, a refusal, a
    /// cancelled build. Every kind answers here, with no catch-all.
    pub fn may_be_lost_reference(&self) -> bool {
        use BuildErrorKind::*;
        match self.kind {
            General | MissingPick | SplitPick | StalePick | LostCurve => true,
            EmptyResult | MeshFinish | InvalidFeature(_) | Cancelled | Refused(_) => false,
        }
    }

    /// A failure of size: the feature's own size does not fit (a fillet or a chamfer wider than
    /// the face beside its edge, a recess that does not fit its drill, a rib with no
    /// thickness), or the Boolean it makes leaves nothing. Its repair is a number typed, not a
    /// pick (smalls1 item 2). Every kind answers here, with no catch-all.
    pub fn is_size(&self) -> bool {
        use BuildErrorKind::*;
        match self.kind {
            EmptyResult => true,
            InvalidFeature(refusal) => matches!(refusal, FeatureRefusal::FinishWidth | FeatureRefusal::RecessDiameter
                | FeatureRefusal::RecessDepth | FeatureRefusal::RibThickness),
            General | MeshFinish | MissingPick | SplitPick | StalePick | LostCurve | Cancelled | Refused(_) => false,
        }
    }

    /// One failure of every kind the engine names, for the tables that hold what each kind
    /// offers. Made from the kinds the match below lists, which has no catch-all.
    pub fn one_of_each_kind() -> Vec<Self> {
        use BuildErrorKind::*;
        use FeatureRefusal::*;
        let refusals = [ShellCovered, FinishWidth, CountersinkAngle, RecessDiameter, RecessDepth, CountersinkOpensIntoFace,
            RibEndsDoNotEnclose, RibCrossesMaterial, RibOpenSide, RibThickness, RibOpenChain, RibStraightLines,
            RibZeroLength, RibPlaneMissesStock, RibWallsChange, RibFirstEndOpen, RibLastEndOpen];
        for refusal in &refusals {
            // A refusal added to the type and not to the list above stops the build here.
            match refusal {
                ShellCovered | FinishWidth | CountersinkAngle | RecessDiameter | RecessDepth | CountersinkOpensIntoFace
                | RibEndsDoNotEnclose | RibCrossesMaterial | RibOpenSide | RibThickness | RibOpenChain
                | RibStraightLines | RibZeroLength | RibPlaneMissesStock | RibWallsChange | RibFirstEndOpen
                | RibLastEndOpen => {}
            }
        }
        let kinds = [General, EmptyResult, MeshFinish, MissingPick, SplitPick, StalePick, LostCurve, Cancelled,
            Refused(approximation::Approximation::TimedOut)].into_iter()
            .chain(refusals.into_iter().map(InvalidFeature)).collect::<Vec<_>>();
        for kind in &kinds {
            // A kind added to the type and not to the list above stops the build here.
            match kind { General | EmptyResult | MeshFinish | InvalidFeature(_) | MissingPick | SplitPick | StalePick | LostCurve | Cancelled | Refused(_) => {} }
        }
        kinds.into_iter().map(|kind| { let message = format!("A failure of the kind {kind:?}."); Self { kind, ..Self::new(message) } }).collect()
    }

    /// The exact build was given up for time (out of CPU, or stopped by the watchdog), not
    /// refused: the feature is valid as far as anyone knows, and can be built again (N-088).
    pub fn gave_up_for_time(&self) -> bool {
        self.given_up().is_some()
    }

    /// Why the build was given up for time, in a row's words (see [`Mesh::exact_given_up`]).
    pub fn given_up(&self) -> Option<&'static str> {
        match &self.kind { BuildErrorKind::Refused(reason) => reason.given_up(), _ => None }
    }

    fn with_feature(mut self, feature: &str) -> Self {
        self.message = format!("{feature}: {}", self.message);
        self.feature = Some(ErrorFeature { label: feature.into(), detail_start: Some(feature.len() + 2) });
        self
    }

    fn missing_pick(message: impl Into<String>) -> Self {
        Self { kind: BuildErrorKind::MissingPick, ..Self::new(message) }
    }

    fn empty_result(message: impl Into<String>) -> Self {
        Self { kind: BuildErrorKind::EmptyResult, ..Self::new(message) }
    }

    pub(crate) fn split_pick(message: impl Into<String>) -> Self {
        Self { kind: BuildErrorKind::SplitPick, ..Self::new(message) }
    }

    /// This refusal of a stored edge's name, lost as `lost`.
    pub(crate) fn lost_as(mut self, lost: LostAs) -> Self {
        self.lost = Some(lost);
        self
    }

    pub(crate) fn stale_pick(message: impl Into<String>) -> Self {
        Self { kind: BuildErrorKind::StalePick, ..Self::new(message) }
    }

    /// A command was superseded or cancelled before evaluation completed.
    pub fn cancelled() -> Self {
        Self { kind: BuildErrorKind::Cancelled, ..Self::new("Build cancelled.") }
    }

    /// An exact build that ran out of its CPU allowance and had no preview to show.
    pub fn out_of_time() -> Self {
        Self::refused("Exact geometry timed out. Choose Rebuild in the row's menu (right button) to build it again.",
            approximation::Approximation::TimedOut)
    }

    fn refused(message: impl Into<String>, reason: approximation::Approximation) -> Self {
        Self { kind: BuildErrorKind::Refused(reason), ..Self::new(message) }
    }
}

impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for BuildError {}

/// A geometry backend: solids in, display meshes out.
pub trait Engine: Send {
    /// Builds `solid`. Bad input and kernel failures are errors, never panics. Building a solid
    /// equal to one still cached returns the same `Arc`, so a caller can skip work with `Arc::ptr_eq`.
    fn build(&mut self, solid: &Solid) -> Result<Arc<Mesh>, BuildError>;

    /// A worker build with a cooperative stop check.
    fn build_cancellable(&mut self, solid: &Solid, _stop: &dyn Fn() -> bool) -> Result<Arc<Mesh>, BuildError> {
        self.build(solid)
    }

    /// Marks the start of one batch of builds (the bodies of one document revision), letting the
    /// backend drop cached results that the last few batches did not ask for. [`Worker`] calls it
    /// before every job; an engine that is never told keeps everything it has built.
    fn begin_batch(&mut self) {}
}

#[cfg(test)]
const GATE_WAIT: std::time::Duration = std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
