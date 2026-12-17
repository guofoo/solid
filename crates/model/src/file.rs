//! Documents as files: human-readable, versioned JSON.
//!
//! ```json
//! {
//!   "format": "solid-document",
//!   "version": 13,
//!   "units": "mm",
//!   "next_id": 2,
//!   "items": [
//!     {
//!       "id": 1,
//!       "name": "Box 1",
//!       "shape": {"type": "box", "width": 40.0, "height": 20.0, "depth": 30.0},
//!       "position": [0.0, 10.0, 0.0],
//!       "rotation": [0.0, 0.0, 0.0],
//!       "color": [138, 160, 186],
//!       "visible": true
//!     }
//!   ]
//! }
//! ```
//!
//! A combination stores `"combine": {"mode": "cut", "inputs": [1, 2]}` in place of `"shape"`.
//! Version 1 contains primitives, version 2 also supports combinations, and version 3 adds
//! `sketch`, `extrude` and `revolve` geometry payloads. Version 4 adds the four finishing
//! features. Each stores its source body and body-local picks, with suppression on the item.
//! Version 5 stores solved points, curves, constraints and ordered loops in each sketch.
//! Version 6 adds patterns and mirrors, with parameters in the feature's frame.
//! Version 7 adds an optional sketch-local axis to a revolve. A drawn path can also retain
//! its exact through clicks and its explicitly drawn closing line. Version 8 measures a shared
//! corner angle between outgoing rays. Earlier directed angle values are converted on read.
//! Version 9 adds sweep, ordered loft sections, and a draft angle on extrusions.
//! Version 10 stores whole_body on patterns and mirrors. Older repeats always copy the part.
//! Version 11 stores suppressed Cut and Union features. Legacy pattern previews are ignored.
//! Version 12 stores retained sketch corners and nested feature patterns.
//! Version 13 stores optional names alongside the body-local finishing picks.
//! Version 14 anchors holes in the owner frame. Version 15 stores edge-directed patterns. Version 16 stores named sketch supports.
//! Version 17 preserves outline identity across an opening and distinguishes loose drawing curves.
//! Version 22 stores non-Blind stocked extrusion ends and their named target faces.
//! Version 23 adds part references and two-edge hole placement. Version 24 stores imported STEP solids.
//! Version 25 adds screw hole seats, tapped designations and ribs. A simple hole can
//! still use an older version.
//!
//! `next_id` is the id the next new item gets, so that the id of an item deleted before a save is
//! not handed out again after opening. Written by hand (so it is laid out for reading), read with
//! `makepad-strict-json`. Numbers are written in their shortest form that reads back as the same `f64`.

mod fields;
mod publication;
pub use publication::{publish_checked, CheckedOutput};
mod sketch;
mod finish;
mod patterns;
mod planes;
mod names;
mod legacy_holes;

use crate::document::{CombineMode, Document, ExtrusionEnd, Item, ItemId, Kind};
use crate::shape::{Shape, ShapeKind};
use fields::Value;
use makepad_strict_json::Value as Json;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// The reader's original spelling, reusable while the authored state and the
/// next IDs of the file still match.
#[derive(Clone)]
pub(crate) struct OriginalFile {
    text: std::sync::Arc<str>,
    version: u64,
    next_id: ItemId,
    next_outline_id: crate::OutlineId,
    sketch_ids: HashMap<ItemId, crate::document::SketchIds>,
    part_numbers: HashMap<ItemId, u64>,
}

impl OriginalFile {
    fn matches(&self, doc: &Document, version: u64) -> bool {
        self.version == version && !doc.is_modified()
            && self.next_id == doc.next_id()
            && self.next_outline_id == doc.next_outline_id
            && self.sketch_ids == doc.sketch_ids
            && self.part_numbers == doc.part_numbers
            // Even an untouched file may have arrived with stale copy words.
            && doc.items().iter().all(|item| names::descriptions_current(doc, item))
    }
}

/// Validated document bytes and their atomic save destination.
pub struct PreparedSave {
    path: PathBuf,
    text: String,
}

/// The exact bytes and identity of a document read or published on disk.
#[derive(Clone)]
pub struct FileVersion {
    bytes: std::sync::Arc<Vec<u8>>,
    #[cfg(unix)]
    identity: (u64, u64),
}

impl FileVersion {
    fn new(bytes: Vec<u8>, _metadata: &std::fs::Metadata) -> Self {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        Self { bytes: std::sync::Arc::new(bytes), #[cfg(unix)] identity: (_metadata.dev(), _metadata.ino()) }
    }

    /// Preserve the original Save comparison across an app restart. The bytes
    /// may differ from both the recovery document and the file now at its path.
    pub fn write_baseline(&self, mut out: impl std::io::Write) -> std::io::Result<()> {
        #[cfg(unix)] {
            out.write_all(&self.identity.0.to_le_bytes())?;
            out.write_all(&self.identity.1.to_le_bytes())?;
        }
        out.write_all(&self.bytes)
    }

    /// Restore a baseline written by this platform for use with the ordinary Save guard.
    pub fn read_baseline(mut input: impl std::io::Read) -> std::io::Result<Self> {
        #[cfg(unix)]
        let identity = {
            let mut field = [0; 8];
            input.read_exact(&mut field)?;
            let device = u64::from_le_bytes(field);
            input.read_exact(&mut field)?;
            (device, u64::from_le_bytes(field))
        };
        let mut bytes = Vec::new();
        input.read_to_end(&mut bytes)?;
        Ok(Self { bytes: std::sync::Arc::new(bytes), #[cfg(unix)] identity })
    }

    /// Device and inode of the exact stream read or published, where the OS supplies them.
    pub fn unix_identity(&self) -> Option<(u64, u64)> {
        #[cfg(unix)] { Some(self.identity) }
        #[cfg(not(unix))] { None }
    }

    pub fn read_existing(path: &Path) -> std::io::Result<Option<Self>> {
        use std::io::ErrorKind;
        match path.metadata() {
            Ok(meta) if !meta.is_file() => return Err(std::io::Error::other("That is not a regular file.")),
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
            _ => {}
        }
        Self::read_stream(path).map(Some)
    }

    /// Read an input once, including a named pipe, and record the identity of the opened stream.
    pub fn read_stream(path: &Path) -> std::io::Result<Self> {
        Self::open_stream(path).map(|(version, _)| version)
    }

    /// Return the open file with its snapshot so a document lease can pin the inode just read.
    pub fn open_stream(path: &Path) -> std::io::Result<(Self, std::fs::File)> {
        use std::io::Read;
        let mut file = std::fs::File::open(path)?;
        let meta = file.metadata()?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Ok((Self::new(bytes, &meta), file))
    }

    /// Text and identity come from the same opened stream for content-directed Open.
    pub fn text(&self) -> Result<&str, String> {
        std::str::from_utf8(&self.bytes).map_err(|e| format!("Invalid UTF-8 file text: {e}"))
    }

    pub fn has_document_signature(&self) -> bool {
        let bytes = self.bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&self.bytes);
        bytes.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{')
            && makepad_strict_json::parse_depth(bytes, JSON_DEPTH).is_ok_and(|root|
                root.get("format").and_then(|value| value.as_str()) == Some(FORMAT))
    }

    pub fn matches(&self, path: &Path) -> bool {
        Self::matches_bytes(path, &self.bytes, #[cfg(unix)] self.identity)
    }

    fn matches_bytes(path: &Path, bytes: &[u8], #[cfg(unix)] identity: (u64, u64)) -> bool {
        use std::io::Read;
        // Replacements can be directories, pipes or symlinks; only compare regular files.
        if !path.symlink_metadata().is_ok_and(|meta| meta.is_file()) { return false; }
        let Ok(mut file) = std::fs::File::open(path) else { return false };
        let Ok(meta) = file.metadata() else { return false };
        #[cfg(unix)] {
            use std::os::unix::fs::MetadataExt;
            if identity != (meta.dev(), meta.ino()) { return false; }
        }
        if meta.len() != bytes.len() as u64 { return false; }
        let mut buffer = [0; 16384];
        for expected in bytes.chunks(buffer.len()) {
            let block = &mut buffer[..expected.len()];
            if file.read_exact(block).is_err() || block != expected { return false; }
        }
        matches!(file.read(&mut buffer[..1]), Ok(0))
    }
}

/// Whether the final pathname was chosen explicitly. A suffix the app adds
/// creates a different destination, for which the picker never confirmed replacement.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WriteMode {
    Replace,
    CreateNew,
}

impl WriteMode {
    /// Publish a fully written temporary sibling. Never expose a partial file.
    pub fn publish(self, temporary: &Path, destination: &Path) -> std::io::Result<()> {
        match self {
            Self::Replace => std::fs::rename(temporary, destination),
            Self::CreateNew => {
                std::fs::hard_link(temporary, destination).map_err(|error| {
                    if error.kind() == std::io::ErrorKind::AlreadyExists {
                        let name = destination.file_name().unwrap_or_default().to_string_lossy();
                        std::io::Error::new(error.kind(), format!("{name} already exists. Choose its full name to replace it."))
                    } else {
                        error
                    }
                })?;
                // The destination already contains the complete file, even if
                // removal of its temporary name fails.
                let _ = std::fs::remove_file(temporary);
                Ok(())
            }
        }
    }
}

const FORMAT: &str = "solid-document";
/// The newest file version this code writes and reads.
pub(crate) const VERSION: u64 = TANGENT_AT_SINCE;
/// A Tangent held at a named point both curves pass through (trim2). Version 43 was this
/// branch's own before `main` took 44; no released build wrote it, and it stays refused.
pub(super) const TANGENT_AT_SINCE: u64 = 45;
const SPLIT_JUNCTION_SINCE: u64 = 44;
const EXACT_CYLINDER_END_SINCE: u64 = 42;
const PLANE_PROJECTIONS_SINCE: u64 = 41;
const FIXED_STOCK_SINCE: u64 = 40;
const ROUND_EDGE_DIMENSIONS_SINCE: u64 = 39;
const CYLINDER_HOLE_SINCE: u64 = 38;
const FACE_SKETCH_PLACEMENT_SINCE: u64 = 37;
const AXIS_DIAMETER_SINCE: u64 = 36;
const SKETCH_EDITING_SINCE: u64 = 35;
const LINEAR_GRID_SINCE: u64 = 34;
/// A Hole at the points of a sketch drills from the side of the part its plane is on (N-088).
pub(super) const PLANE_SIDE_SINCE: u64 = 33;
/// A Hole at the points of a sketch drilled from the other side, and a Hole Up to Next (N-083).
pub(super) const HOLE_DIRECTION_SINCE: u64 = 32;
const SKETCH_PATTERNS_SINCE: u64 = 31;
pub(super) const SKETCH_HOLES_SINCE: u64 = 30;
const CENTRED_HOLE_SINCE: u64 = 29;
const CUT_DIRECTION_SINCE: u64 = 28;
const PART_NAME_SINCE: u64 = 27;
const HABITS_SINCE: u64 = 26;
const HOLES_AND_RIBS_SINCE: u64 = 25;
const IMPORT_SINCE: u64 = 24;
const EXTRUSION_END_SINCE: u64 = 22;
const SKETCH_MORE_SINCE: u64 = 21;
const MEASURE_AND_MIRROR_SINCE: u64 = 18;
const OUTLINES_SINCE: u64 = 17;
const MULTI_SHELL_SINCE: u64 = 20;
// An ancestor record at an edge endpoint in a retained pattern takes twelve levels.
const JSON_DEPTH: u32 = 12;
const UNITS: &str = "mm";
pub(crate) const MAX_FEATURE_DEPTH: usize = 2048;

impl Document {
    fn check_file_ids(&self) -> Result<(), String> {
        if self.next_id() >= i64::MAX as u64 || self.next_outline_id >= i64::MAX as u64 {
            return Err(damaged("an item or outline id is too large to allocate the next id"));
        }
        Ok(())
    }

    /// The document as the text of a file.
    pub fn to_json(&self) -> String {
        #[cfg(feature = "testtime")]
        let _phase = solid_engine::testtime::span(solid_engine::testtime::Phase::Json);
        let suppressed_combine = self.items().iter().any(|i| i.suppressed && matches!(i.kind, Kind::Combine { .. }));
        let needs_twelve = self.items().iter().any(|i| {
            matches!(&i.kind, Kind::Sketch(sk) if sk.constraints.iter().any(|(_, c)| matches!(c, solid_engine::Constraint::FilletCorner(..)))) ||
            i.kind.whole_body() == Some(false) && self.inputs_of(i.id)[0].kind.whole_body().is_some()
        });
        let open_section = self.items().iter().any(|i| self.empty_section(&i.kind).is_some());
        let more = self.items().iter().filter_map(Item::sketch).any(|s| !s.guides.is_empty() || s.constraints.iter().any(|(_, c)| {
            use solid_engine::Constraint::*;
            matches!(c, Diameter(..) | Midpoint(..) | Symmetric(..) | TranslationX(..) | TranslationY(..) | OffsetRadius(..) | ArcContact(..))
        }));
        let multiple_openings = self.items().iter().any(|i| matches!(&i.kind, Kind::Shell { open, .. } if open.len() > 1));
        let part_references = self.items().iter().any(|item| match &item.kind {
            Kind::Sketch(sketch) => !sketch.part_curves.is_empty(),
            Kind::Hole { .. } => item.pick_names.len() == 3,
            _ => false,
        });
        let (part_names,part_numbers)=self.stored_headings();
        let special = self.items().iter().any(|i| matches!(i.kind, Kind::Rib { .. })
            || matches!(i.kind, Kind::Hole { spec, .. } if spec.kind() != crate::HoleKind::Simple));
        let repeats_rib = self.items().iter().any(|i| match i.kind {
            Kind::Pattern { source, whole_body: false, .. } | Kind::Mirror { source, whole_body: false, .. } =>
                self.item(source).is_some_and(|seed| matches!(seed.kind, Kind::Rib { .. })),
            _ => false,
        });
        let datums = self.sketches().filter_map(Item::sketch).any(|s| s.datum_ids().iter().any(Option::is_some));
        let new_sketch_edit = self.sketches().filter_map(Item::sketch).any(sketch::needs_sketch_editing_version);
        let split_support = self.items().iter().any(|i| {
            let count = match &i.kind {
                Kind::Sketch(s) => usize::from(s.attachment.is_some()),
                Kind::Plane(p) => p.support.faces().len(),
                _ => 0,
            };
            i.pick_names.iter().take(count).flatten().any(|n| !n.ends.is_empty())
        });
        let axis_diameter = self.sketches().filter_map(Item::sketch)
            .any(|s| s.constraints.iter().any(|(_, c)| matches!(c, solid_engine::Constraint::DiameterToLine(..))));
        let round_edge_dimensions = self.sketches().filter_map(Item::sketch)
            .any(|s| s.constraints.iter().any(|(_, c)| matches!(c, solid_engine::Constraint::DistanceToRound(..))));
        let plane_projections = self.sketches().filter_map(Item::sketch).any(|s| !s.projected_sources.is_empty());
        let tangent_at = self.sketches().filter_map(Item::sketch)
            .any(|s| s.constraints.iter().any(|(_, c)| matches!(c, solid_engine::Constraint::TangentAt(..))));
        let version = if tangent_at { TANGENT_AT_SINCE }
            else if self.items().iter().flat_map(|i| i.pick_names.iter().flatten()).any(|n| n.split_junction) { SPLIT_JUNCTION_SINCE }
            else if self.items().iter().any(|i| matches!(i.kind, Kind::Hole { radial: Some(p), .. } if p.exact_end)) { EXACT_CYLINDER_END_SINCE }
            else if plane_projections { PLANE_PROJECTIONS_SINCE }
            else if self.items().iter().any(|i| i.sketch().is_some_and(|s| s.fixed_stock.is_some())
            || i.pick_names.iter().flatten().any(|n| n.piece_beside.is_some())) { FIXED_STOCK_SINCE }
            else if round_edge_dimensions { ROUND_EDGE_DIMENSIONS_SINCE }
            else if self.items().iter().any(|i| matches!(i.kind,
                Kind::Hole { radial: Some(_), .. } | Kind::Pattern { pattern: crate::PatternKind::LinearCylinder { .. }, .. })) {
                CYLINDER_HOLE_SINCE
            }
            else if split_support || self.sketches().filter_map(Item::sketch).any(|s| s.fixed_face.is_some()) { FACE_SKETCH_PLACEMENT_SINCE }
            else if axis_diameter { AXIS_DIAMETER_SINCE }
            else if new_sketch_edit { SKETCH_EDITING_SINCE }
            else if self.items().iter().any(|i| matches!(i.kind, Kind::Pattern { pattern: crate::PatternKind::LinearGrid { .. }, .. })) { LINEAR_GRID_SINCE }
            else if self.items().iter().any(|i| matches!(i.kind, Kind::Hole { sketch: Some(_), side: solid_engine::DrillSide::PlaneSide(_), .. })) { PLANE_SIDE_SINCE }
            else if self.items().iter().any(|i| matches!(i.kind, Kind::Hole { sketch: Some(_), reversed: true, .. } | Kind::Hole { to_next: true, .. })) { HOLE_DIRECTION_SINCE }
            else if self.sketches().filter_map(Item::sketch).any(|s| !s.patterns.is_empty()) { SKETCH_PATTERNS_SINCE }
            else if self.items().iter().any(|i| matches!(i.kind, Kind::Hole { sketch: Some(_), .. })) { SKETCH_HOLES_SINCE }
            else if self.items().iter().any(|i| i.pick_names.iter().flatten().any(|n| n.is_centred())) { CENTRED_HOLE_SINCE }
            else if self.items().iter().any(|i| matches!(i.kind, Kind::Combine { negative_default: true, .. })) { CUT_DIRECTION_SINCE }
            else if !part_names.is_empty() || !part_numbers.is_empty() { PART_NAME_SINCE }
            else if datums || repeats_rib { HABITS_SINCE }
            else if special { HOLES_AND_RIBS_SINCE }
            else if self.items().iter().any(|i| matches!(i.kind, Kind::Imported(_))) { IMPORT_SINCE }
            else if part_references { sketch::PART_REFERENCES_SINCE }
            else if self.items().iter().any(|i| matches!(i.kind, Kind::Combine { end, .. } if end != ExtrusionEnd::Blind)) { EXTRUSION_END_SINCE }
            else if more { SKETCH_MORE_SINCE }
            else if multiple_openings { MULTI_SHELL_SINCE }
            else if self.items().iter().any(|i| i.reference_plane().is_some()) { planes::SINCE }
            else if self.items().iter().any(|i| i.density != 1. || match i.kind {
                Kind::Pattern { pattern: crate::PatternKind::CircularPick { .. }, .. } => true,
                Kind::Mirror { .. } => !i.pick_names.is_empty(),
                _ => false,
            }) { MEASURE_AND_MIRROR_SINCE }
            else if open_section || self.items().iter().filter_map(Item::sketch).any(|s| s.needs_drawing_flags()) { OUTLINES_SINCE }
            else if self.items().iter().any(|i| matches!(&i.kind, Kind::Sketch(s) if s.attachment.is_some())) { sketch::SUPPORT_SINCE }
            else if self.items().iter().any(|i| matches!(i.kind, Kind::Pattern { pattern: crate::PatternKind::LinearEdge { .. }, .. })) { 15 }
            else if self.items().iter().flat_map(|i|i.pick_names.iter().flatten()).any(|n|n.anchor().is_some()) { 14 }
            else if self.items().iter().any(|i| !i.pick_names.is_empty()) { names::SINCE }
            else if needs_twelve { 12 } else if suppressed_combine { 11 } else { 10 };
        if let Some(source) = self.original_file.as_ref().filter(|source| source.matches(self, version)) {
            return source.text.to_string();
        }
        let mut out = format!("{{\n  \"format\": {},\n  \"version\": {version},\n  \"units\": {},\n  \"next_id\": {},\n", quoted(FORMAT), quoted(UNITS), self.next_id());
        if self.next_outline_id > Self::largest_outline_id(&self.items).saturating_add(1) {
            let _ = writeln!(out, "  \"next_outline_id\": {},", self.next_outline_id);
        }
        out.push_str("  \"items\": [");
        let preserve_offsets = version == names::SINCE && !self.original_hole_rows.is_empty() && !self.is_modified();
        for (i, item) in self.items.iter().enumerate() {
            out.push_str(if i == 0 { "\n    " } else { ",\n    " });
            if preserve_offsets && names::descriptions_current(self, item) {
                if let Some(original) = self.original_hole_rows.get(&item.id) {
                    out.push_str(original);
                    continue;
                }
            }
            out.push_str("{\n");
            let _ = writeln!(out, "      \"id\": {},", item.id);
            let _ = writeln!(out, "      \"name\": {},", quoted(&item.name));
            if let Some(number) = part_numbers.get(&item.id) {
                let _ = writeln!(out, "      \"part_number\": {},", number);
            }
            if let Some(name) = part_names.get(&item.id) {
                let _ = writeln!(out, "      \"part_name\": {},", quoted(name));
            }
            if item.density != 1. {
                let _ = writeln!(out, "      \"density\": {:?},", item.density);
            }
            if !item.pick_names.is_empty() {
                let _ = writeln!(out, "      \"pick_names\": [{}],", names::write(self, &item.pick_names));
            }
            if let Some(link) = item.plane_link { planes::write_link(&mut out, link); }
            match &item.kind {
                Kind::Imported(source) => {
                    let _ = writeln!(out, r#"      "imported_step": {},"#, quoted(source.step()));
                }
                Kind::Plane(plane) => planes::write(&mut out, plane),
                Kind::Sketch(s) => sketch::write_sketch(&mut out, s, self.sketch_next_ids(item.id, s), version),
                Kind::Extrude { sketch, height, both, draft } => {
                    let _ = writeln!(out, r#"      "extrude": {{"sketch": {sketch}, "height": {height:?}, "both": {both}, "draft": {draft:?}}},"#);
                }
                Kind::Rib { source, sketch, thickness, flipped } => {
                    let _ = writeln!(out, r#"      "rib": {{"source": {source}, "sketch": {sketch}, "thickness": {thickness:?}, "flipped": {flipped}}},"#);
                }
                Kind::Sweep { profile, path } => {
                    let _ = writeln!(out, r#"      "sweep": {{"profile": {profile}, "path": {path}}},"#);
                }
                Kind::Loft { sections } => {
                    let _ = writeln!(out, r#"      "loft": {{"sections": {sections:?}}},"#);
                }
                Kind::Revolve { sketch, angle, axis } => {
                    let axis = axis.map(|id| format!(r#", "axis": {id}"#)).unwrap_or_default();
                    let _ = writeln!(out, r#"      "revolve": {{"sketch": {sketch}, "angle": {angle:?}{axis}}},"#);
                }
                Kind::Fillet { .. } | Kind::Chamfer { .. } | Kind::Shell { .. } | Kind::Hole { .. } => {
                    finish::write(&mut out, &item.kind)
                }
                Kind::Pattern { .. } | Kind::Mirror { .. } => patterns::write(&mut out, &item.kind, !item.pick_names.is_empty()),
                Kind::Shape(shape) => {
                    let (_, tag, params) = shape.kind().describe();
                    let _ = write!(out, "      \"shape\": {{\"type\": {}", quoted(tag));
                    for ((_, key), value) in params.iter().zip(shape.values()) {
                        let _ = write!(out, ", {}: {value:?}", quoted(key));
                    }
                    out.push_str("},\n");
                }
                Kind::Combine { mode, inputs, end, negative_default } => {
                    let _ = write!(out, "      \"combine\": {{\"mode\": {}, \"inputs\": {inputs:?}", quoted(mode.describe().1));
                    let tag = match end {
                        ExtrusionEnd::Blind => None,
                        ExtrusionEnd::ThroughAll => Some("through_all"),
                        ExtrusionEnd::UpToFace => Some("up_to_face"),
                        ExtrusionEnd::UpToNext => Some("up_to_next"),
                    };
                    if let Some(tag) = tag { let _ = write!(out, ", \"end\": {}", quoted(tag)); }
                    if *negative_default { out.push_str(", \"negative_default\": true"); }
                    out.push_str("},\n");
                }
            }
            if item.kind.is_modifier() || item.suppressed {
                let _ = writeln!(out, "      \"suppressed\": {},", item.suppressed);
            }
            let _ = writeln!(out, "      \"position\": {:?},", item.position);
            let _ = writeln!(out, "      \"rotation\": {:?},", item.rotation);
            let _ = writeln!(out, "      \"color\": {:?},", item.color);
            let _ = write!(out, "      \"visible\": {}\n    }}", item.visible);
        }
        out.push_str(if self.items.is_empty() { "]\n}\n" } else { "\n  ]\n}\n" });
        out
    }

    /// The document in the text of a file. Geometry adjusted on open is reported by `open_notes` and marked modified. The error
    /// is a sentence for the person who tried to open the file.
    pub fn from_json(text: &str) -> Result<Document, String> {
        #[cfg(feature = "testtime")]
        let _phase = solid_engine::testtime::span(solid_engine::testtime::Phase::Json);
        read(text.as_bytes())
    }

    /// Writes the document to `path` (to a temporary file beside it, then renamed over it, so a
    /// failure never leaves half a file) and clears [`Document::is_modified`].
    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        self.prepare_save(path)?.write()?;
        self.mark_saved();
        Ok(())
    }

    pub fn prepare_save(&self, path: &Path) -> Result<PreparedSave, String> {
        let failed = |why: String| format!("Could not save \"{}\". {why}", path.display());
        self.check_file_ids().map_err(failed)?;
        if self.items.len() > MAX_FEATURE_DEPTH + 1 {
            let indices = self.items.iter().enumerate().map(|(index, item)| (item.id, index)).collect();
            validate_depth(&self.items, &indices, self.roots().into_iter()).map_err(failed)?;
        }
        Ok(PreparedSave { path: path.to_owned(), text: self.to_json() })
    }
}

impl PreparedSave {
    pub fn write(self) -> Result<(), String> {
        self.write_with_mode(WriteMode::Replace)
    }

    pub fn write_with_mode(self, mode: WriteMode) -> Result<(), String> {
        self.write_version(mode).map(|_| ())
    }

    /// Save to a destination explicitly chosen by the caller and record the bytes published.
    pub fn write_version(self, mode: WriteMode) -> Result<FileVersion, String> {
        let display = self.path.clone();
        self.write_recorded(mode, |stage, dest, _| {
            mode.publish_output(stage, dest, |why| format!("Could not save \"{}\". {why}", display.display()))
        })
    }

    /// The callback owns the fully synced temporary file, including cleanup.
    pub fn write_recorded(self, mode: WriteMode,
        publish: impl FnOnce(&Path, &Path, &FileVersion) -> Result<(), String>) -> Result<FileVersion, String> {
        let path = &self.path;
        let target = mode.destination(path).map_err(|e| format!("Could not save \"{}\". {}", path.display(), sentence(&e.to_string())))?;
        self.write_recorded_at(mode, &target, publish)
    }

    /// Use the same resolved entry that the file worker reserved before starting to write.
    pub fn write_recorded_at<E: From<String>>(self, mode: WriteMode, target: &Path,
        publish: impl FnOnce(&Path, &Path, &FileVersion) -> Result<(), E>) -> Result<FileVersion, E> {
        let path = &self.path;
        // Run Open's actual reader on the immutable bytes, on the file worker, before publication.
        read(self.text.as_bytes()).map_err(|why| format!("Could not save \"{}\". {why}", path.display()))?;
        mode.stage_file(target, self.text.into_bytes(),
            |why| format!("Could not save \"{}\". {why}", path.display()),
            |stage, dest, bytes, meta| {
                let version = FileVersion::new(bytes, meta);
                publish(stage, dest, &version)?;
                Ok(version)
            })
    }
}

impl WriteMode {
    fn publish_output(self, stage: &Path, dest: &Path, failed: impl Fn(String) -> String) -> Result<(), String> {
        self.publish(stage, dest).map_err(|error| {
            let _ = std::fs::remove_file(stage);
            if self == Self::CreateNew && error.kind() == std::io::ErrorKind::AlreadyExists { error.to_string() }
            else { failed(sentence(&error.to_string())) }
        })
    }

    pub fn destination(self, path: &Path) -> std::io::Result<PathBuf> {
        // Resolve the leaf as well as its parents before choosing the atomic rename target.
        let mut target = path.to_owned();
        while self == WriteMode::Replace {
            match target.canonicalize() {
                Ok(resolved) => return Ok(resolved),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    if !target.is_symlink() { break; }
                    target = target.with_file_name(target.read_link()?);
                }
                Err(e) => return Err(e),
            }
        }
        let parent = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let name = target.file_name().ok_or_else(|| std::io::Error::other("That is not the name of a file."))?;
        Ok(parent.canonicalize()?.join(name))
    }

    fn stage_file<B: AsRef<[u8]>, T, E: From<String>>(self, path: &Path, bytes: B,
        failed: impl Fn(String) -> String,
        publish: impl FnOnce(&Path, &Path, B, &std::fs::Metadata) -> Result<T, E>) -> Result<T, E> {
        let mode = self;
        let name = path.file_name().ok_or_else(|| failed("That is not the name of a file.".into()))?.to_string_lossy();
        let permissions = match std::fs::symlink_metadata(path) {
            Ok(_) if mode == WriteMode::CreateNew => None,
            Ok(meta) => {
                if !meta.is_file() { return Err(failed("That is not a regular file.".into()).into()); }
                if meta.permissions().readonly() { return Err(format!("{name} is read-only").into()); }
                // A rename only checks the directory. Ask the OS whether this user can write
                // the existing file, including its access rules, without truncating it.
                std::fs::OpenOptions::new().write(true).open(path).map_err(|e| {
                    if e.kind() == std::io::ErrorKind::PermissionDenied { format!("{name} is read-only") }
                    else { failed(sentence(&e.to_string())) }
                })?;
                Some(meta.permissions())
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(failed(sentence(&e.to_string())).into()),
        };
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        if permissions.is_some() {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut attempt = 0u64;
        let (temporary, mut file) = loop {
            let candidate = path.with_file_name(format!(".solid.{}.{attempt}.saving", std::process::id()));
            if candidate == path {
                attempt += 1;
                continue;
            }
            let path = candidate;
            match options.open(&path) {
                Ok(file) => break (path, file),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => attempt += 1,
                Err(e) => return Err(failed(sentence(&e.to_string())).into()),
            }
        };
        let written = file.write_all(bytes.as_ref()).and_then(|()| {
            if let Some(mode) = permissions { file.set_permissions(mode)?; }
            file.sync_all()?;
            file.metadata()
        });
        drop(file);
        let meta = written.map_err(|error| {
            let _ = std::fs::remove_file(&temporary);
            failed(sentence(&error.to_string()))
        })?;
        publish(&temporary, path, bytes, &meta)
    }
}

impl Document {
    /// Recognize document contents under any extension without solving or building them.
    pub fn has_file_signature(path: &Path) -> std::io::Result<bool> {
        use std::io::{BufRead, BufReader, Read};
        let mut input = BufReader::new(std::fs::File::open(path)?);
        if input.fill_buf()?.starts_with(&[0xef, 0xbb, 0xbf]) { input.consume(3); }
        loop {
            let chunk = input.fill_buf()?;
            if chunk.is_empty() { return Ok(false); }
            if let Some(first) = chunk.iter().find(|b| !b.is_ascii_whitespace()) {
                if *first != b'{' { return Ok(false); }
                break;
            }
            let used = chunk.len();
            input.consume(used);
        }
        let mut bytes = Vec::new();
        input.read_to_end(&mut bytes)?;
        Ok(makepad_strict_json::parse_depth(&bytes, JSON_DEPTH).is_ok_and(|root|
            root.get("format").and_then(Json::as_str) == Some(FORMAT)))
    }

    /// Reads the document saved at `path`. It has no undo history.
    pub fn open(path: &Path) -> Result<Document, String> {
        Self::open_recorded(path).map(|(doc, _)| doc)
    }

    pub fn open_recorded(path: &Path) -> Result<(Document, FileVersion), String> {
        let failed = |why: String| format!("Could not open \"{}\". {why}", path.display());
        let version = FileVersion::read_stream(path).map_err(|e| failed(sentence(&e.to_string())))?;
        let doc = read(&version.bytes).map_err(failed)?;
        Ok((doc, version))
    }
}

/// `text` as a JSON string.
fn quoted(text: &str) -> String {
    makepad_strict_json::s(text).to_json()
}

/// An operating system message as a sentence: "No such file or directory (os error 2)."
fn sentence(message: &str) -> String {
    let mut letters = message.chars();
    match letters.next() {
        Some(first) => format!("{}{}.", first.to_uppercase(), letters.as_str()),
        None => "The reason is not known.".to_string(),
    }
}

fn read(original: &[u8]) -> Result<Document, String> {
    // A byte order mark is accepted and can be preserved in the unchanged file.
    let bytes = original.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(original);
    // A number in a path segment's "through" point is nine levels below the document.
    let root = makepad_strict_json::parse_depth(bytes, JSON_DEPTH).map_err(|problem| format!("This is not a Solid document: its text is damaged or is not JSON ({problem})."))?;
    let root: Value = root.into();
    let (mut doc, settled) = read_document(&root)?;
    let version = root.get("version").and_then(Value::as_u64).expect("validated version");
    if version == names::SINCE {
        legacy_holes::remember(&mut doc, bytes);
    }
    // A repaired sketch or a discarded field must be written by the serializer, and so must a
    // sketch whose numbers opening settled (N-119): a save writes the pose that is drawn.
    if !doc.is_modified() && !settled && doc.unknown_fields.is_none() && root.get("pattern_previews").is_none() {
        doc.original_file = Some(OriginalFile {
            text: std::str::from_utf8(original).expect("validated JSON").into(),
            version,
            next_id: doc.next_id(),
            next_outline_id: doc.next_outline_id,
            sketch_ids: doc.sketch_ids.clone(),
            part_numbers: doc.part_numbers.clone(),
        });
    }
    Ok(doc)
}

/// The document, and whether opening moved any sketch's stored numbers (by less than the
/// tolerance: a larger move is a repair, which marks the document changed).
fn read_document(root: &Value) -> Result<(Document, bool), String> {
    if root.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err("This is not a Solid document.".to_string());
    }
    let version = match root.get("version").and_then(Value::as_u64) {
        Some(43) => return Err("This version of Solid does not read file version 43. Update Solid to open it.".into()),
        Some(version) if version > VERSION => return Err(format!("This document was saved by a newer version of Solid (file version {version}; this version of Solid reads up to version {VERSION}). Update Solid to open it.")),
        Some(version) if version >= 1 => version,
        _ => return Err(damaged("it does not say which file version it is")),
    };
    match root.get("units") {
        None => {}
        Some(units) if units.as_str() == Some(UNITS) => {}
        Some(units) => return Err(format!("This document is measured in {}, and this version of Solid only reads millimetres (\"{UNITS}\").", units.scalar().map(Json::to_json).unwrap_or_else(|| "invalid units".into()))),
    }
    // Files without it (written by hand) continue above the largest id they hold.
    let next_id = match root.get("next_id") {
        None => 1,
        Some(next_id) => next_id.as_u64().ok_or_else(|| damaged("its \"next_id\" is not a whole number, zero or more"))?,
    };
    let entries = root.get("items").and_then(Value::as_arr).ok_or_else(|| damaged("its list of items is missing"))?;
    let mut items = Vec::with_capacity(entries.len());
    let mut indices = HashMap::new();
    let mut part_numbers = HashMap::new();
    let mut sketch_ids = HashMap::new();
    let mut open_notes = Vec::new();
    let mut settled = false;
    for (index, entry) in entries.iter().enumerate() {
        let item = read_item(entry, version, &mut open_notes, &mut settled).map_err(|problem| damaged(&format!("item {} {problem}", index + 1)))?;
        if version>=PART_NAME_SINCE {
            if let Some(v)=entry.get("part_number") {
                let number=v.as_u64().filter(|n|*n>0 && *n <= i64::MAX as u64).ok_or_else(||damaged("invalid part number"))?;
                part_numbers.insert(item.id,number);
            }
        }
        if indices.insert(item.id, index).is_some() {
            return Err(damaged(&format!("two items have the id {}", item.id)));
        }
        if let Kind::Sketch(s) = &item.kind {
            if version >= 5 {
                let stored = entry.get("sketch").unwrap();
                let next = sketch::next_ids(stored, s)
                    .map_err(|e| damaged(&format!("item {} {e}", index + 1)))?;
                sketch_ids.insert(item.id, next);
            }
        }
        items.push(item);
    }
    if version >= OUTLINES_SINCE {
        // The file carries cap names and tool metadata. The curves decide what is closed.
        let mut next = Document::largest_outline_id(&items).saturating_add(1)
            .max(root.get("next_outline_id").and_then(Value::as_u64).unwrap_or(1));
        for item in &mut items {
            if let Kind::Sketch(s) = &mut item.kind {
                let stored_order = s.outlines.clone();
                s.find_outlines(&mut next).map_err(|e| damaged(&format!("sketch {}: {e}", item.id)))?;
                if s.outlines != stored_order {
                    let (movement, moved) = sketch::solve_stored(s, false)
                        .map_err(|e| damaged(&format!("sketch {}: {e}", item.id)))?;
                    settled |= moved;
                    sketch::note_adjustment(&mut open_notes, &item.name, movement);
                }
            }
        }
    }
    validate_inputs(&items, &indices)?;
    // Earlier files could store a different density at each history position.
    // The last feature of each stock chain carries the chosen part material.
    if items.iter().any(|i| i.stock_input().is_some_and(|id| items[indices[&id]].density != i.density)) {
        let stocks: std::collections::HashSet<_> = items.iter().filter_map(Item::stock_input).collect();
        let heads: Vec<_> = items.iter().filter(|i| !stocks.contains(&i.id))
            .map(|i| (i.stock_input(), i.density)).collect();
        for (mut next, density) in heads {
            while let Some(id) = next {
                let stock = &mut items[indices[&id]];
                stock.density = density;
                next = stock.stock_input();
            }
        }
    }
    for feature in &items {
        if matches!(feature.kind, Kind::Sweep { .. } | Kind::Loft { .. }) {
            for id in feature.input_ids() {
                if let Kind::Sketch(s) = &items[indices[id]].kind {
                    if version >= OUTLINES_SINCE && !s.has_closed_profile() && !matches!(feature.kind, Kind::Sweep { path, .. } if path == *id) {
                        continue;
                    }
                    s.check_section_input(*id, &feature.kind).map_err(|e| damaged(&format!("feature {}: {e}", feature.id)))?;
                }
            }
        }
    }
    names::restore_cap_outlines(&mut items, &indices, &mut open_notes);
    for (entry, item) in entries.iter().zip(&mut items) {
        names::read_removed_repeats(entry, item, &indices, &mut open_notes);
    }
    let mut doc = Document::with_items(items, next_id);
    doc.part_numbers=part_numbers;
    doc.remember_part_numbers();
    for item in doc.items() {
        if let Some((stock, _)) = item.sketch().and_then(|s| s.fixed_stock) {
            if item.plane_link.is_some() || doc.item(stock).is_some_and(|i| !i.is_body()) {
                return Err(damaged("invalid stock for fixed sketch"));
            }
            doc.check_sketch_support(item.id, stock).map_err(|why| damaged(&why))?;
        }
        if let Some(a)=doc.sketch_attachment(item.id) {
            doc.check_sketch_support(item.id,a.target).map_err(|why| damaged(&why))?;
        }
        if let Some(link) = item.plane_link {
            if doc.item(link.plane).and_then(Item::reference_plane).is_none() {
                return Err(damaged("a plane link does not name a Plane item"));
            }
            doc.check_reference(item.id, link.plane, "a plane reference would make a cycle").map_err(|why| damaged(&why))?;
        }
        if let Some(plane) = item.reference_plane() {
            for face in plane.support.faces() {
                if doc.item(face.target).is_some_and(|i| !i.is_body()) {
                    return Err(damaged("a plane face does not name a body"));
                }
                doc.check_reference(item.id, face.target, "a plane reference would make a cycle").map_err(|why| damaged(&why))?;
            }
        }
    }
    doc.check_duplicate_copies(&[])?;
    doc.sketch_ids = sketch_ids;
    if let Some(v) = root.get("next_outline_id").filter(|_| version >= 5) {
        doc.next_outline_id = doc.next_outline_id.max(v.as_u64().ok_or_else(|| damaged("invalid next outline id"))?);
    }
    doc.check_file_ids()?;
    doc.open_notes = open_notes;
    doc.unknown_fields = root.unknown_fields();
    doc.observe_file_picks();
    Ok((doc, settled))
}

fn validate_inputs(items: &[Item], indices: &HashMap<ItemId, usize>) -> Result<(), String> {
    let mut parents = HashMap::new();
    for item in items {
        let id = item.id;
        let inputs = item.input_ids();
        let combination = matches!(item.kind, Kind::Combine { .. });
        let modifier = match &item.kind {
            Kind::Pattern { .. } => Some("pattern"),
            Kind::Mirror { .. } => Some("mirror"),
            Kind::Rib { .. } => None,
            kind if kind.is_modifier() => Some("modifier"),
            _ => None,
        };
        if matches!(&item.kind, Kind::Combine { inputs, .. } if inputs.len() < 2) {
            return Err(damaged(&format!("combination {id} needs at least two bodies")));
        }
        if let Kind::Combine { inputs, end, .. } = &item.kind {
            if *end != ExtrusionEnd::Blind {
                let [_, tool] = inputs.as_slice() else { return Err(damaged("an extrusion End needs one stock and one extrusion")); };
                let tool = indices.get(tool).and_then(|&index| items.get(index));
                let Some(Kind::Extrude { both, draft, .. }) = tool.map(|item| &item.kind) else {
                    return Err(damaged("an extrusion End needs an extrusion tool"));
                };
                if *draft != 0. || (*both && *end != ExtrusionEnd::ThroughAll) {
                    return Err(damaged("the extrusion tool's draft or Both sides conflicts with its End"));
                }
            }
        }
        for &input in inputs {
            let Some(&index) = indices.get(&input) else {
                let (label, field) = if combination { ("combination", "body") }
                    else if let Some(label) = modifier { (label, "source") }
                    else { ("feature", "sketch") };
                return Err(damaged(&format!("{label} {id}'s {field} {input} does not exist")));
            };
            let child = &items[index];
            let rib_stock = matches!(item.kind, Kind::Rib { source, .. } if source == input);
            let hole_sketch = matches!(item.kind, Kind::Hole { sketch: Some(sketch), .. } if sketch == input);
            let modifier = modifier.filter(|_| !hole_sketch);
            if (combination || rib_stock) && !child.is_body() {
                return Err(damaged(&format!("item {input} in combination {id} must be a body")));
            }
            if let Some(label) = modifier {
                if !child.is_body() {
                    return Err(damaged(&format!(
                        "{label} {id} needs a body as its source, but {input} is a sketch"
                    )));
                }
            }
            if !combination && !rib_stock && modifier.is_none() {
                let Kind::Sketch(s) = &child.kind else {
                    return Err(damaged(&format!("item {input} in feature {id} is not a sketch")));
                };
                if let Kind::Revolve { axis, .. } = item.kind {
                    s.check_axis(&s.profile(), axis).map_err(|e| damaged(&format!("revolve {id}: {e}")))?;
                }
            }
            match parents.insert(input, id) {
                Some(parent) if parent == id => {
                    let label = if combination { "combination" } else { "feature" };
                    return Err(damaged(&format!("{label} {id} lists item {input} more than once")));
                }
                Some(parent) if modifier.is_some() || items[indices[&parent]].kind.is_modifier() => {
                    return Err(damaged(&format!(
                        "body {input} is used by more than one feature ({parent} and {id})"
                    )));
                }
                Some(parent) if !combination => {
                    return Err(damaged(&format!("sketch {input} is used by more than one feature ({parent} and {id})")));
                }
                Some(parent) => {
                    return Err(damaged(&format!("item {input} is used by more than one combination ({parent} and {id})")));
                }
                None => {}
            }
        }
    }

    // With at most one parent per item, every acyclic item is reachable from a root.
    validate_depth(items, indices, items.iter().filter(|item| !parents.contains_key(&item.id)))
}

pub(crate) fn validate_depth<'a>(items: &'a [Item], indices: &HashMap<ItemId, usize>, roots: impl Iterator<Item = &'a Item>) -> Result<(), String> {
    let mut pending: Vec<_> = roots.map(|item| (item, 0)).collect();
    let mut visited = 0;
    while let Some((item, depth)) = pending.pop() {
        if depth > MAX_FEATURE_DEPTH {
            return Err(damaged(&format!("feature history exceeds the limit of {MAX_FEATURE_DEPTH} nested items")));
        }
        visited += 1;
        pending.extend(item.input_ids().map(|id| (&items[indices[id]], depth + 1)));
    }
    if visited != items.len() {
        return Err(damaged("the features form a cycle"));
    }
    Ok(())
}

fn damaged(problem: &str) -> String {
    format!("This Solid document is damaged: {problem}.")
}

/// One item of the file; the error finishes the sentence "item 3 ...".
fn read_item(entry: &Value, version: u64, open_notes: &mut Vec<String>, settled: &mut bool) -> Result<Item, String> {
    let field = |key: &str| entry.get(key).ok_or_else(|| format!("has no \"{key}\""));
    let id = field("id")?.as_u64().ok_or("has an \"id\" that is not a whole number, zero or more")?;
    let name = field("name")?.as_str().ok_or("has a \"name\" that is not text")?.to_string();
    let mut kind = if version == 1 {
        Kind::Shape(read_shape(field("shape")?)?)
    } else {
        const TAGS: &[(&str, u64)] = &[
            ("imported_step", IMPORT_SINCE), ("shape", 1), ("combine", 2), ("sketch", 3), ("extrude", 3), ("revolve", 3),
            ("fillet", 4), ("chamfer", 4), ("shell", 4), ("hole", 4),
            ("pattern", 6), ("mirror", 6), ("sweep", 9), ("loft", 9), ("rib", HOLES_AND_RIBS_SINCE), ("plane", planes::SINCE),
        ];
        let mut found = TAGS.iter()
            .filter(|&&(_, since)| since <= version)
            .filter_map(|&(tag, _)| entry.get(tag).map(|value| (tag, value)));
        let (tag, value) = found.next().ok_or("has no geometry")?;
        if let Some((other, _)) = found.next() {
            return Err(format!("has both a \"{tag}\" and a \"{other}\""));
        }
        match tag {
            "imported_step" => Kind::Imported(solid_engine::EmbeddedStep::read(value.as_str().ok_or("needs STEP source text")?)?),
            "shape" => Kind::Shape(read_shape(value)?),
            "plane" => Kind::Plane(planes::read(value)?),
            "combine" => read_combine(value, version)?,
            "sketch" => {
                let (kind, movement, moved) = sketch::read_sketch(value, version)?;
                sketch::note_adjustment(open_notes, &name, movement);
                *settled |= moved;
                kind
            }
            "extrude" | "revolve" => sketch::read_feature(tag, value, version)?,
            "rib" => Kind::Rib {
                source: value.get("source").and_then(Value::as_u64).ok_or("needs a Rib stock id")?,
                sketch: value.get("sketch").and_then(Value::as_u64).ok_or("needs a Rib sketch id")?,
                thickness: value.get("thickness").and_then(number).filter(|n| n.is_finite() && *n>0.).ok_or("needs positive Rib thickness")?,
                flipped: value.get("flipped").and_then(Value::as_bool).ok_or("needs a Rib side")?,
            },
            "sweep" => Kind::Sweep {
                profile: value.get("profile").and_then(Value::as_u64).ok_or("needs a sweep profile sketch id")?,
                path: value.get("path").and_then(Value::as_u64).ok_or("needs a sweep path sketch id")?,
            },
            "loft" => {
                let ids = value.get("sections").and_then(Value::as_arr).ok_or("needs a list of loft sections")?;
                if ids.len() < 2 { return Err("needs at least two loft sections".into()); }
                Kind::Loft { sections: ids.iter().map(|id| id.as_u64().ok_or("needs a sketch id for each loft section")).collect::<Result<_, _>>()? }
            }
            "pattern" | "mirror" => patterns::read(tag, value, version)?,
            _ => finish::read(tag, value, version)?,
        }
    };
    let position = numbers(field("position")?).ok_or("has a \"position\" that is not three numbers")?;
    let rotation = numbers(field("rotation")?).ok_or("has a \"rotation\" that is not three numbers")?;
    let color = numbers(field("color")?).filter(|c| c.iter().all(|v| v.fract() == 0.0 && (0.0..=255.0).contains(v))).ok_or("has a \"color\" that is not three whole numbers from 0 to 255")?;
    let density = match entry.get("density").filter(|_| version >= 18) {
        Some(value) if !matches!(kind, Kind::Sketch(_)) => number(value)
            .filter(|n| n.is_finite() && *n > 0.).ok_or("needs a positive finite density")?,
        Some(_) => return Err("a sketch cannot have a density".into()),
        None => 1.,
    };
    let visible = field("visible")?.as_bool().ok_or("has a \"visible\" that is not true or false")?;
    let suppressed = if kind.is_modifier() || (version >= 11 && kind.repeatable()) {
        entry
            .get("suppressed")
            .map(|v| v.as_bool().ok_or("needs true or false for suppression"))
            .transpose()?
            .unwrap_or(false)
    } else {
        false
    };
    let mut repaired = false;
    let mut pick_names = names::read(entry, &kind, version, &mut repaired).unwrap_or_else(|_| {
        repaired = true;
        Vec::new()
    });
    let named_reference = entry.get("mirror").and_then(|m| m.get("plane")).and_then(Value::as_str) == Some("face")
        || matches!(kind, Kind::Pattern { pattern: crate::PatternKind::CircularPick { .. } | crate::PatternKind::LinearCylinder { .. }, .. });
    if named_reference && pick_names.first().and_then(Option::as_ref).is_none() {
        return Err("needs a valid name for its picked plane or axis".into());
    }
    if matches!(kind, Kind::Hole { radial: Some(_), .. }) && !matches!(pick_names.as_slice(), [Some(_)]) {
        return Err("needs the name of the Hole’s cylindrical face".into());
    }
    if matches!(kind, Kind::Combine { end: ExtrusionEnd::UpToFace, .. }) && pick_names.first().and_then(Option::as_ref).is_none() {
        return Err("needs the name of the Up to Face target".into());
    }
    if let Kind::Sketch(sk)=&mut kind {
        if !sk.part_curves.is_empty() && sk.attachment.is_none() {
            if pick_names.len() != sk.part_curves.len() + 1 || pick_names[1..].iter().any(Option::is_none) {
                return Err("needs a name for each projected part edge".into());
            }
        } else if !sk.part_curves.is_empty() && !matches!(pick_names.first(), Some(Some(_))) {
            sk.part_curves.clear();
            sk.projected_sources.clear();
            sk.attachment = None;
            pick_names.clear();
            open_notes.push(format!("{name} uses its saved curves because its support face could not be read"));
            repaired = false;
        } else if sk.attachment.is_some() && pick_names.is_empty() {
            sk.attachment=None;
            open_notes.push(format!("{name} uses its saved plane because its face name could not be read"));
            repaired=false;
        }
    }
    if matches!(kind,Kind::Hole { .. }) && pick_names.len() == 3 && pick_names.iter().any(Option::is_none) {
        pick_names.truncate(1);
        if pick_names.iter().all(Option::is_none) { pick_names.clear(); }
        open_notes.push(format!("{name} uses its saved centre because its two edge distances could not be read"));
        repaired = false;
    }
    if matches!(kind, Kind::Sketch(ref s) if !s.part_curves.is_empty()) && repaired {
        open_notes.push(format!("{name} has a missing support edge. Replace or release its reference"));
    } else if matches!(kind, Kind::Pattern { pattern, .. } if pattern.uses_edge())
        && pick_names.first().and_then(Option::as_ref).is_none() {
        open_notes.push(format!("{name} is missing its picked edge"));
    } else if repaired {
        open_notes.push(format!("{name} uses its stored point for a pick whose name could not be read"));
    }
    if let Kind::Plane(plane) = &kind {
        if plane.support.faces().len() != pick_names.len() || pick_names.iter().any(Option::is_none) {
            return Err("needs a name for each of its plane faces".into());
        }
    }
    let plane_link = entry.get("plane_link").map(planes::read_link).transpose()?;
    if let Some(link) = plane_link {
        let valid = match &kind {
            Kind::Sketch(sk) => sk.plane == solid_engine::Plane::Xy && sk.attachment.is_none(),
            Kind::Mirror { .. } => !link.separate,
            _ => false,
        };
        let projected = matches!(&kind, Kind::Sketch(sk) if !sk.projected_sources.is_empty());
        if version < planes::SINCE || !valid || !pick_names.is_empty() && !projected {
            return Err("has an invalid plane link".into());
        }
    }
    let part_name = (version >= PART_NAME_SINCE).then(|| entry.get("part_name")).flatten()
        .map(|v| v.as_str().filter(|n| !n.trim().is_empty()).map(str::to_owned).ok_or("needs a nonempty part name")).transpose()?;
    Ok(Item { id, name, part_name, pick_names, kind, position, rotation, color: color.map(|v| v as u8), density, visible, suppressed, plane_link })
}

fn read_combine(entry: &Value, version: u64) -> Result<Kind, String> {
    let tag = entry.get("mode")
        .and_then(Value::as_str)
        .ok_or("has a combination without a \"mode\"")?;
    let mode = [CombineMode::Union, CombineMode::Cut, CombineMode::Intersect]
        .into_iter()
        .find(|mode| mode.describe().1 == tag)
        .ok_or_else(|| format!("has an unknown combination mode (\"{tag}\")"))?;
    let inputs = entry.get("inputs")
        .and_then(Value::as_arr)
        .ok_or("has a combination without a list of bodies")?
        .iter()
        .map(|input| input.as_u64().ok_or("has a combination whose body number is not a whole number, zero or more"))
        .collect::<Result<Vec<_>, _>>()?;
    let end = match entry.get("end") {
        None => ExtrusionEnd::Blind,
        Some(_) if version < EXTRUSION_END_SINCE => return Err("uses an extrusion End from a newer file version".into()),
        Some(v) => match (mode, v.as_str()) {
            (CombineMode::Cut, Some("through_all")) => ExtrusionEnd::ThroughAll,
            (CombineMode::Cut | CombineMode::Union, Some("up_to_face")) => ExtrusionEnd::UpToFace,
            (CombineMode::Cut | CombineMode::Union, Some("up_to_next")) => ExtrusionEnd::UpToNext,
            _ => return Err("has an invalid extrusion End".into()),
        },
    };
    let negative_default = match entry.get("negative_default") {
        None => false,
        Some(_) if version < CUT_DIRECTION_SINCE => return Err("uses a cut direction from a newer file version".into()),
        Some(value) if mode == CombineMode::Cut && inputs.len() == 2 =>
            value.as_bool().ok_or("needs true or false for the default cut direction")?,
        Some(_) => return Err("has a default cut direction without one stock and one tool".into()),
    };
    Ok(Kind::Combine { mode, inputs, end, negative_default })
}

fn read_shape(entry: &Value) -> Result<Shape, String> {
    let tag = entry.get("type").and_then(Value::as_str).ok_or("has a shape without a \"type\"")?;
    let kind = ShapeKind::ALL.into_iter().find(|kind| kind.describe().1 == tag).ok_or_else(|| format!("has a shape of a type this version of Solid does not know (\"{tag}\")"))?;
    let values = kind.describe().2.iter().map(|(_, key)| entry.get(key).and_then(number).ok_or_else(|| format!("is a {tag} without a number for \"{key}\""))).collect::<Result<Vec<f64>, String>>()?;
    Shape::from_values(kind, &values).filter(Shape::is_valid).ok_or_else(|| format!("is a {tag} with sizes that do not make a solid"))
}

/// A JSON number, written with or without a fraction.
fn number(value: &Value) -> Option<f64> {
    match value.scalar()? {
        Json::F64(f) => Some(*f),
        Json::Int(i) => Some(*i as f64),
        _ => None,
    }
}

fn numbers(value: &Value) -> Option<[f64; 3]> {
    match value.as_arr()? {
        [x, y, z] => Some([number(x)?, number(y)?, number(z)?]),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../tests/support/child.rs"]
mod child;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_refuses_an_unreadable_snapshot_before_replacing_the_destination() {
        let mut doc = Document::new();
        let sketch = doc.add_sketch(solid_engine::Plane::Xz);
        doc.sketch_add(sketch, solid_engine::Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
        let body = doc.extrude(sketch, 4.).unwrap();
        let place = crate::temp_place::TempPlace::new("save-validation"); let path = place.join("save-validation");
        doc.save(&path).unwrap();
        let before = std::fs::read(&path).unwrap();
        // A broken feature edit with the correct id range and a shallow tree.
        if let Kind::Extrude { sketch, .. } = &mut doc.items.iter_mut().find(|i| i.id == body).unwrap().kind {
            *sketch = body;
        }
        assert!(Document::from_json(&doc.to_json()).is_err());
        assert!(doc.save(&path).unwrap_err().contains("Could not save"));
        assert_eq!(std::fs::read(&path).unwrap(), before);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn export_preserves_a_file_installed_after_validation() {
        for (extension, existing) in [("step", true), ("stl", false)] {
            let dir = crate::temp_place::TempPlace::new(&format!("export-race-{extension}"));
            let output = dir.join(format!("part.{extension}"));
            if existing { std::fs::write(&output, b"previous export").unwrap(); }
            let document = dir.join("arriving.solid");
            Document::new().save(&document).unwrap();
            let original = std::fs::read(&document).unwrap();
            let checked = WriteMode::Replace.check_output(&output, |_, observed| {
                assert!(!observed.is_some_and(FileVersion::has_document_signature));
                Ok(())
            }).unwrap();
            std::fs::rename(document, &output).unwrap();
            let result = checked.write(b"new export", |_, _| panic!("a known conflict must stop before exchange"));
            let after = std::fs::read(&output).unwrap();
            std::fs::remove_dir_all(dir).unwrap();
            assert!(result.is_err(), "export replaced the arriving {extension} destination");
            assert_eq!(after, original);
        }
    }

    #[test]
    fn allocating_the_last_item_id_does_not_replace_a_readable_file_with_an_unreadable_one() {
        let json = Document::new().to_json().replace(r#""next_id": 1"#, r#""next_id": 9223372036854775806"#);
        let mut penultimate = Document::from_json(&json.replace("9223372036854775806", "9223372036854775805")).unwrap();
        assert_eq!(penultimate.remaining_item_ids(), 1);
        penultimate.add(ShapeKind::Box);
        assert_eq!(Document::from_json(&penultimate.to_json()).unwrap().remaining_item_ids(), 0);
        let mut doc = Document::from_json(&json).unwrap();
        doc.add(ShapeKind::Box);
        let place = crate::temp_place::TempPlace::new("id-limit"); let path = place.join("id-limit");
        std::fs::write(&path, &json).unwrap();
        let result = doc.save(&path);
        assert!(result.unwrap_err().contains("id is too large"));
        assert_eq!(Document::open(&path).unwrap().to_json(), json);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), json);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn nesting_commands_stop_before_making_a_revision_unsavable() {
        use crate::{Axis, CombineMode, FacePick, PatternKind, Plane3};
        let place = crate::temp_place::TempPlace::new("depth-boundary"); let dir = place.join("depth-boundary");
        for depth in [2047, 2048] {
            let mut doc = Document::new();
            let other = doc.add(ShapeKind::Box);
            let mut root = doc.add(ShapeKind::Box);
            let mut items = doc.items().to_vec();
            for _ in 0..depth {
                let mut next = items.last().unwrap().clone();
                next.kind = Kind::Mirror { whole_body: true, source: root, plane: Plane3::Yz, offset: 0., keep: false };
                next.suppressed = true;
                root += 1;
                next.id = root;
                items.push(next);
            }
            for cmd in 0..9 {
                let mut d = Document::with_items(items.clone(), root + 1);
                let rev = d.revision();
                let result = match cmd {
                    0 => d.fillet(root, 1., vec![]),
                    1 => d.chamfer(root, 1., vec![]),
                    2 => d.shell(root, 1., None),
                    3 => d.hole(root, 2., Some(1.), FacePick { point: [0.;3], normal: [0.,1.,0.] }),
                    4 => d.mirror(root, Plane3::Yz, 0., false),
                    5 => d.pattern(root, PatternKind::Linear { axis: Axis::X, count: 2, spacing: 2. }),
                    6 => d.combine(CombineMode::Union, &[other, root]),
                    7 => d.combine(CombineMode::Cut, &[root, other]),
                    _ => d.combine(CombineMode::Intersect, &[other, root]),
                };
                assert_eq!(result.is_some(), depth < 2048, "command {cmd}, depth {depth}");
                if result.is_none() {
                    assert_eq!(d.revision(), rev);
                    assert_eq!(d.next_id(), root + 1);
                    assert!(!d.can_undo());
                }
                d.save(&dir).unwrap();
                assert_eq!(Document::open(&dir).unwrap().items(), d.items());
            }
            // These features own root sketches. Deep unrelated roots do not
            // consume any of their input depth.
            for command in ["Extrude", "Revolve", "Sweep", "Loft"] {
                let mut d = Document::with_items(items.clone(), root + 1);
                let s = d.add_sketch(solid_engine::Plane::Xy);
                d.try_sketch_add(s, solid_engine::Outline::Circle { center: [10.,0.], radius: 1. }).unwrap();
                match command {
                    "Extrude" => d.extrude(s, 1.).unwrap(),
                    "Revolve" => d.revolve(s, 360.).unwrap(),
                    "Sweep" => {
                        let path = d.add_sketch(solid_engine::Plane::Xy);
                        d.sketch_add_path(path, [0.; 2], &[solid_engine::Segment::Line { to: [10., 0.] }], &[]).unwrap();
                        d.sweep(s, path).unwrap()
                    }
                    _ => {
                        let top = d.add_sketch_placed(solid_engine::Plane::Xy, [0., 0., 5.], [0.; 3]).unwrap();
                        d.try_sketch_add(top, solid_engine::Outline::Circle { center: [10., 0.], radius: 2. }).unwrap();
                        d.loft(&[s, top]).unwrap()
                    }
                };
                d.save(&dir).unwrap();
                assert_eq!(Document::open(&dir).unwrap().items(), d.items());
            }
        }
        std::fs::remove_file(dir).unwrap();
    }

    #[test]
    fn deep_feature_chain_opens_builds_and_saves_in_a_subprocess() {
        const CHILD: &str = "SOLID_DEEP_CHAIN_TEST";
        if std::env::var_os(CHILD).is_none() {
            child::run_test_in_child("file::tests::deep_feature_chain_opens_builds_and_saves_in_a_subprocess",
                std::process::Command::new(std::env::current_exe().unwrap()).env(CHILD, "1"));
            return;
        }
        let mut doc = Document::new();
        let base = doc.add(ShapeKind::Box);
        let mut root = base;
        let mut items = doc.items().to_vec();
        for _ in 0..2000 {
            let mut feature = items[0].clone();
            feature.id = root + 1;
            feature.kind = Kind::Shell { source: root, thickness: 1., open: vec![] };
            feature.position = [0.001, 0., 0.];
            feature.suppressed = true;
            root = feature.id;
            items.push(feature);
        }
        let serialized = Document::with_items(items, root + 1).to_json();
        let opened = Document::from_json(&serialized).unwrap();
        let solid = opened.solid_of(root).unwrap();
        let (wake, ready) = std::sync::mpsc::channel();
        let worker = solid_engine::Worker::new(Box::new(solid_engine::MeshEngine::new()), Box::new(move || wake.send(()).unwrap())).unwrap();
        worker.submit(solid_engine::Job { revision: 1, bodies: vec![(root, solid.clone())] });
        ready.recv_timeout(crate::GATE_WAIT).unwrap();
        assert!(worker.poll().unwrap().bodies[0].1.is_ok());
        let place = crate::temp_place::TempPlace::new("deep-chain"); let path = place.join("deep-chain");
        let mut opened = opened;
        opened.save(&path).unwrap();
        assert_eq!(Document::open(&path).unwrap().to_json(), serialized);
        std::fs::remove_file(path).unwrap();

        let mut items = opened.items().to_vec();
        for _ in 0..49 {
            let mut next = items.last().unwrap().clone();
            next.kind = Kind::Shell { source: next.id, thickness: 1., open: vec![] };
            next.id += 1;
            items.push(next);
        }
        let mut too_deep = Document::with_items(items, 1);
        assert!(Document::from_json(&too_deep.to_json()).err().unwrap().contains("2048 nested items"));
        // Each new modifier also counts as one link, even when suppressed.
        let (last, ancestors) = too_deep.items.split_last_mut().unwrap();
        last.kind = Kind::Mirror { whole_body: true, source: last.id - 1, plane: crate::Plane3::Yz, offset: 0., keep: true };
        let previous = ancestors.last_mut().unwrap();
        previous.kind = Kind::Pattern { whole_body: true, source: previous.id - 1, pattern: crate::PatternKind::Linear {
            axis: crate::Axis::X, spacing: 2., count: 3,
        } };
        assert!(Document::from_json(&too_deep.to_json()).err().unwrap().contains("2048 nested items"));
        too_deep.items.pop();
        assert!(Document::from_json(&too_deep.to_json()).is_ok());
    }

    #[test]
    fn recovery_keeps_part_headings_after_a_part_is_removed() {
        let mut doc = Document::new();
        let first = doc.add(ShapeKind::Box);
        let second = doc.add(ShapeKind::Cylinder);
        let third = doc.add(ShapeKind::Cone);
        assert!(doc.rename_part(third, "Housing"));
        doc.remove(&[first]);
        let recovered = Document::from_json(&doc.file_snapshot().into_document().to_json()).unwrap();
        assert_eq!(recovered.part_name(second).as_deref(), Some("Part 2"));
        assert_eq!(recovered.part_name(third).as_deref(), Some("Housing"));
        assert_eq!(recovered.to_json(), doc.to_json());
    }

    #[test]
    fn recovery_snapshot_keeps_identifiers_of_deleted_geometry_and_no_undo_history() {
        let mut doc = Document::new();
        let sketch = doc.add_sketch(solid_engine::Plane::Xy);
        let id = doc.try_sketch_add(sketch, solid_engine::Outline::Circle {
            center: [2., 3.], radius: 5.,
        }).unwrap();
        assert!(doc.sketch_remove(sketch, id));
        let copy = doc.file_snapshot().into_document();
        assert_eq!(copy.item(sketch), doc.item(sketch));
        assert_eq!(copy.to_json(), doc.to_json());
        assert!(doc.can_undo() && !copy.can_undo());
    }

    #[test]
    fn opening_an_adjusted_circle_marks_it_modified_until_saved() {
        use solid_engine::{Constraint, Outline, Plane};
        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        doc.try_sketch_add(id, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        doc.sketch_constrain(id, Constraint::Radius(1, 5.)).unwrap();
        let json = doc.to_json().replace(r#""value": 5.0"#, r#""value": 10.0"#);
        let mut opened = Document::from_json(&json).unwrap();
        assert!(opened.is_modified());
        assert_eq!(opened.open_notes(), &["Sketch 1 was adjusted to meet its dimensions. It moved by at most 5 mm"]);
        opened.mark_saved();
        assert!(!opened.is_modified());
        assert!(!Document::from_json(&opened.to_json()).unwrap().is_modified());
    }

    #[test]
    fn save_preserves_an_occupied_staging_name() {
        let dir = crate::temp_place::TempPlace::new("stage");
        let sibling = dir.join(format!(".part.solid.{}.saving", std::process::id()));
        std::fs::write(&sibling, b"unrelated").unwrap();
        let occupied = dir.join(format!(".solid.{}.0.saving", std::process::id()));
        std::fs::write(&occupied, b"also unrelated").unwrap();
        Document::new().save(&dir.join("part.solid")).unwrap();
        assert_eq!(std::fs::read(&occupied).unwrap(), b"also unrelated");
        assert_eq!(std::fs::read(&sibling).unwrap(), b"unrelated");

        let blocked = dir.join("blocked.solid");
        std::fs::create_dir(&blocked).unwrap();
        let owned_by_other = dir.join(format!(".solid.{}.0.saving", std::process::id()));
        std::fs::write(&owned_by_other, b"keep on failure").unwrap();
        assert!(Document::new().save(&blocked).is_err());
        assert_eq!(std::fs::read(owned_by_other).unwrap(), b"keep on failure");
        assert!(!dir.join(format!(".solid.{}.1.saving", std::process::id())).exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn save_refuses_read_only_files_and_preserves_the_existing_mode() {
        use std::os::unix::fs::PermissionsExt;
        let dir = crate::temp_place::TempPlace::new("save-mode");
        let path = dir.join("part.solid");
        let mut doc = Document::new();
        doc.save(&path).unwrap();
        let original = std::fs::read(&path).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o400)).unwrap();
        doc.add(ShapeKind::Cone);
        assert_eq!(doc.save(&path).unwrap_err(), "part.solid is read-only");
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o7777, 0o400);
        assert!(doc.is_modified());

        for mode in [0o600, 0o660] {
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
            doc.save(&path).unwrap();
            assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o7777, mode);
            assert_eq!(Document::open(&path).unwrap().items(), doc.items());
            assert!(!doc.is_modified());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn exhausted_item_and_outline_ids_are_refused_on_open() {
        let mut doc = Document::new();
        doc.add(ShapeKind::Box);
        let json = doc.to_json();
        for bad in [
            json.replace(r#""next_id": 2"#, r#""next_id": 9223372036854775807"#),
            json.replace(r#""id": 1"#, r#""id": 9223372036854775807"#),
            json.replace(r#""next_id": 2"#, r#""next_id": 2, "next_outline_id": 9223372036854775807"#),
        ] {
            assert!(Document::from_json(&bad).err().is_some_and(|e| e.contains("id") && e.contains("too large")));
        }
    }
}
