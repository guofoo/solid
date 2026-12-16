//! The document: its items, the edits on them, and undo/redo.

mod part_names;
mod surface_picks;
pub use surface_picks::PickedSurface;
mod planes;
pub use planes::{PlaneFace, PlaneLink, PlaneSupport, ReferencePlane};
mod sketch;
mod finish;
mod rib;
mod sketch_holes;
mod radial_holes;
pub(crate) use sketch_holes::UNUSED_ENTRY;
mod deletion;
mod delete_plan;
mod curve_repairs;
pub use curve_repairs::CurveRepair;
mod finish_edges;
pub use finish_edges::{FinishAnswer, FinishEdges, FinishReach, LostPick, SavedPick, UnheldWords};
pub use delete_plan::{DeletePlan, MeasuredEnds, Reference};
mod history;
pub use history::{HistoryBuild, HistoryRow};
mod attachment;
mod projection;
mod legacy_picks;
mod extrusions;
pub use extrusions::{DEFAULT_EXTRUSION_DEPTH, DraftExtrusion, ExtrusionEnd, ExtrusionSettings, PreparedExtrusion};
pub use attachment::SketchAttachment;
pub use finish::FinishPick;
mod patterns;
pub use patterns::{Axis, PatternDirection, PatternKind};
pub use sketch::{Dropped, EdgeAnchor, PartEdge, PlacedOn, SketchTie, TargetKind, DrawRelation, FixedFace, LooseCurve, OutlineId, RevolveAxis, Sketch, SketchDatum, SketchPattern, SketchPatternLayout, SketchPatternMember, SketchPoint, SketchRowDirection};
pub(crate) use sketch::PatternEntities;
pub(crate) use sketch::{valid_angle, valid_height, SketchIds};

use crate::shape::{Shape, ShapeKind};
use solid_engine::{placement_matrix, BoolMode, FacePick, Plane3, Solid};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};

/// Repeats named by a pick, including a border or either end of an edge.
/// SurfaceName::slots walks the parents and leaves out originals.
pub(crate) fn repeat_slots(pick: &solid_engine::PickName) -> impl Iterator<Item = ItemId> + '_ {
    pick.faces.iter().chain(pick.ends.iter().flatten())
        .flat_map(|face| face.slots()).map(|(id, _)| id)
}

/// Names an item for as long as its document lives. Never reused within a document.
pub type ItemId = u64;

/// How a combination applies its other inputs to its base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombineMode {
    Union,
    Cut,
    Intersect,
}

impl CombineMode {
    /// The name shown to the user and its tag in a file.
    pub(crate) fn describe(self) -> (&'static str, &'static str) {
        match self {
            Self::Union => ("Union", "union"),
            Self::Cut => ("Cut", "cut"),
            Self::Intersect => ("Intersect", "intersect"),
        }
    }
}

/// The geometry an item represents.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Imported(solid_engine::EmbeddedStep),
    Shape(Shape),
    Sketch(Sketch),
    Plane(ReferencePlane),
    Extrude { sketch: ItemId, height: f64, both: bool, draft: f64 },
    Rib { source: ItemId, sketch: ItemId, thickness: f64, flipped: bool },
    Sweep { profile: ItemId, path: ItemId },
    Loft { sections: Vec<ItemId> },
    Revolve { sketch: ItemId, angle: f64, axis: Option<solid_engine::CurveId> },
    Fillet { source: ItemId, radius: f64, edges: Vec<[f64; 3]> },
    Chamfer { source: ItemId, size: f64, edges: Vec<[f64; 3]> },
    Shell { source: ItemId, thickness: f64, open: Vec<FacePick> },
    /// With `sketch`, one hole at every free-standing point of that sketch (N-080), and `at`
    /// is unused; otherwise one hole at `at`.
    /// `reversed` drills a Hole at the points of a sketch from the other side of the part
    /// (N-083); a Hole on a face always drills into its face.
    /// `to_next`: Up to Next, through the wall each drill first enters and no further (N-082);
    /// `depth` is then kept for Blind.
    Hole { source: ItemId, spec: crate::HoleSpec, diameter: f64, depth: Option<f64>, at: FacePick, sketch: Option<ItemId>, reversed: bool, to_next: bool, side: solid_engine::DrillSide, radial: Option<solid_engine::CylinderLocation> },
    Pattern { source: ItemId, whole_body: bool, pattern: PatternKind },
    Mirror { source: ItemId, whole_body: bool, plane: Plane3, offset: f64, keep: bool },
    /// The first input is the base. The others are applied to it in order.
    Combine { mode: CombineMode, inputs: Vec<ItemId>, end: ExtrusionEnd, negative_default: bool },
}

/// A root or an input to a modeling feature.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Names the item in its document; never changes.
    pub id: ItemId,
    /// What the person calls it.
    pub name: String,
    /// The geometry or operation and its inputs.
    pub kind: Kind,
    /// The item's origin (mm), in its parent's frame for an input.
    pub position: [f64; 3],
    /// Degrees about X, then Y, then Z, in the same frame as `position`.
    pub rotation: [f64; 3],
    /// Red, green, blue.
    pub color: [u8; 3],
    /// Grams per cubic centimetre.
    pub density: f64,
    /// Whether a root is shown. Inputs always participate in their parent feature.
    pub visible: bool,
    /// A suppressed modifier passes through its placed input.
    pub suppressed: bool,
    pub pick_names: Vec<Option<solid_engine::PickName>>,
    pub plane_link: Option<PlaneLink>,
    /// Optional part heading on the first body in its history.
    pub part_name: Option<String>,
}

impl Item {
    /// Sketches draw as planar outlines. All other items build as solids.
    pub fn is_body(&self) -> bool { !matches!(self.kind, Kind::Sketch(_) | Kind::Plane(_)) }

    pub fn is_fixed_face_sketch(&self) -> bool {
        self.sketch().is_some_and(|s| s.fixed_face.is_some())
    }

    pub(crate) fn sketch(&self) -> Option<&Sketch> {
        if let Kind::Sketch(s) = &self.kind { Some(s) } else { None }
    }

    /// A missing support or generator still owns its id, including in a corner's lineage.
    fn highest_item_id(&self) -> ItemId {
        fn highest_surface(face: &solid_engine::SurfaceName) -> ItemId {
            face.parents.iter().map(highest_surface).fold(face.item, ItemId::max)
        }
        let mut highest = self.id;
        if let Some((stock, _)) = self.sketch().and_then(|s| s.fixed_stock) { highest = highest.max(stock); }
        if let Some(attachment) = self.sketch().and_then(|s| s.attachment.as_ref()) {
            highest = highest.max(attachment.target);
        }
        if let Some(sketch) = self.sketch() {
            highest = sketch.projected_sources.values().copied().flatten().fold(highest, ItemId::max);
        }
        if let Some(link) = self.plane_link {
            highest = highest.max(link.plane);
        }
        if let Some(plane) = self.reference_plane() {
            for face in plane.support.faces() {
                highest = highest.max(face.target);
            }
        }
        for name in self.pick_names.iter().flatten() {
            highest = name.faces.iter().chain(name.ends.iter().flatten()).map(highest_surface)
                .chain(name.removed_owners.keys().copied()).fold(highest, ItemId::max);
        }
        highest
    }

    fn place(&self, solid: Solid) -> Solid {
        // A suppressed operation contributes only its pose. Consecutive poses
        // can be composed before the UI clones the display recipe.
        if self.suppressed {
            if let Solid::Placed { solid, position, rotation } = solid {
                let (position, rotation) = solid_engine::compose_placements(
                    (self.position, self.rotation), (position, rotation));
                return Solid::Placed { solid, position, rotation };
            }
        }
        Solid::Placed { solid: Box::new(solid), position: self.position, rotation: self.rotation }
    }

    /// The primitive shape, if this item is a primitive.
    pub fn shape(&self) -> Option<&Shape> {
        match &self.kind {
            Kind::Shape(shape) => Some(shape),
            _ => None,
        }
    }

    /// The body whose material continues through this feature. A Boolean tool
    /// keeps its own material if it later becomes a separate part again.
    pub(crate) fn stock_input(&self) -> Option<ItemId> {
        if self.kind.is_modifier() || matches!(self.kind, Kind::Combine { .. }) {
            self.input_ids().next().copied()
        } else {
            None
        }
    }

    fn input_ids_mut(&mut self) -> impl Iterator<Item = &mut ItemId> {
        let (ids, last): (&mut [ItemId], Option<&mut ItemId>) = match &mut self.kind {
            Kind::Combine { inputs, .. } | Kind::Loft { sections: inputs } => (inputs, None),
            Kind::Sweep { profile, path } => (std::slice::from_mut(profile), Some(path)),
            Kind::Rib { source, sketch, .. } | Kind::Hole { source, sketch: Some(sketch), .. } => (std::slice::from_mut(source), Some(sketch)),
            Kind::Extrude { sketch, .. } | Kind::Revolve { sketch, .. } => (std::slice::from_mut(sketch), None),
            Kind::Fillet { source, .. }
            | Kind::Chamfer { source, .. }
            | Kind::Shell { source, .. }
            | Kind::Hole { source, .. }
            | Kind::Pattern { source, .. }
            | Kind::Mirror { source, .. } => (std::slice::from_mut(source), None),
            Kind::Imported(_) | Kind::Shape(_) | Kind::Sketch(_) | Kind::Plane(_) => (&mut [], None),
        };
        ids.iter_mut().chain(last)
    }

    pub(crate) fn input_ids(&self) -> impl Iterator<Item = &ItemId> {
        let (ids, last): (&[ItemId], Option<&ItemId>) = match &self.kind {
            Kind::Imported(_) | Kind::Shape(_) | Kind::Sketch(_) | Kind::Plane(_) => (&[], None),
            Kind::Extrude { sketch, .. } | Kind::Revolve { sketch, .. } => (std::slice::from_ref(sketch), None),
            Kind::Combine { inputs, .. } | Kind::Loft { sections: inputs } => (inputs, None),
            Kind::Sweep { profile, path } => (std::slice::from_ref(profile), Some(path)),
            Kind::Rib { source, sketch, .. } | Kind::Hole { source, sketch: Some(sketch), .. } => (std::slice::from_ref(source), Some(sketch)),
            Kind::Fillet { source, .. }
            | Kind::Chamfer { source, .. }
            | Kind::Shell { source, .. }
            | Kind::Hole { source, .. }
            | Kind::Pattern { source, .. }
            | Kind::Mirror { source, .. } => (std::slice::from_ref(source), None),
        };
        ids.iter().chain(last)
    }
}

/// The colours new items take in turn: muted, and easy to tell apart.
const PALETTE: [[u8; 3]; 8] = [
    [138, 160, 186], // blue-grey
    [204, 176, 136], // tan
    [150, 178, 146], // sage
    [204, 150, 152], // rose
    [168, 156, 200], // lavender
    [122, 176, 176], // teal
    [214, 194, 128], // straw
    [198, 140, 114], // terracotta
];
/// The space left between a new item and what is already there, and how far a copy is moved (mm).
const GAP: f64 = 20.0;
/// The most undo steps kept.
pub const HISTORY: usize = 200;

/// Revisions are handed out across all documents, so a new or opened document never shows a
/// revision that an earlier one had.
fn next_revision() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Default, PartialEq)]
struct RowSelection {
    ids: Vec<ItemId>,
    headings: HashSet<ItemId>,
}

struct SketchMotion {
    /// What moved, how far, and whether a Fix on it could have held it (N-157: the sketch
    /// still has a freedom after the edit that the moved point or curve has a part in).
    anchors: Vec<(String, String, bool)>,
    dimension: String,
    bore: Option<ItemId>,
}

struct HistoryStep {
    motions: Vec<SketchMotion>,
    legacy_picks: HashMap<ItemId, solid_engine::LegacyPicks>,
    /// Which step this is, counted from the document's start; kept through Undo and Redo.
    serial: u64,
    name: Option<String>,
    items: Vec<Item>,
    before: RowSelection,
    after: RowSelection,
}

fn describe_edit(mut before: &[Item], mut after: &[Item]) -> Option<String> {
    let original = before;
    while let (Some((a, rest_a)), Some((b, rest_b))) = (before.split_first(), after.split_first()) {
        if a != b { break; }
        before = rest_a;
        after = rest_b;
    }
    while let (Some((a, rest_a)), Some((b, rest_b))) = (before.split_last(), after.split_last()) {
        if a != b { break; }
        before = rest_a;
        after = rest_b;
    }
    match (before, after) {
        ([], [item]) => Some(format!("creation of {}", item.name)),
        ([item], []) => Some(format!("deletion of {}", item.name)),
        ([a], [b]) if a.id == b.id => {
            if let (Some(old), Some(new)) = (a.sketch(), b.sketch()) {
                if old.curves.len() == new.curves.len() + 1 {
                    if let Some((id, _)) = old.curves.iter().find(|(id, _)| !new.curves.iter().any(|(k, _)| k == id)) {
                        return Some(format!("deletion of {} from {}", old.curve_name(*id)?, b.name));
                    }
                }
            }
            Some(format!("edit to {}", b.name))
        }
        _ => {
            let old: HashMap<_,_> = before.iter().map(|i| (i.id,i)).collect();
            let new: HashMap<_,_> = after.iter().map(|i| (i.id,i)).collect();
            let created: Vec<_> = after.iter().filter(|i| !old.contains_key(&i.id)).collect();
            let deleted: Vec<_> = before.iter().filter(|i| !new.contains_key(&i.id)).collect();
            let (verb, items) = if !created.is_empty() { ("creation of",created) }
                else if !deleted.is_empty() { ("deletion of",deleted) }
                else {
                    let edited: Vec<_> = after.iter().filter(|i| old.get(&i.id).is_some_and(|a| a != i)).collect();
                    if edited.is_empty() { return Some("change to item order".into()); }
                    let verb = if edited.iter().all(|i| old[&i.id].rotation != i.rotation) { "rotation of" }
                        else if edited.iter().all(|i| old[&i.id].position != i.position) { "move of" }
                        else { "edit to" };
                    (verb,edited)
                };
            let inputs: HashSet<_> = items.iter().flat_map(|i| i.input_ids().copied()).collect();
            let roots: Vec<_> = items.iter().filter(|i| !inputs.contains(&i.id)).map(|i| i.name.as_str()).collect();
            let names = match roots.as_slice() {
                [first] => first.to_string(),
                [a,b] => format!("{a} and {b}"),
                [first, rest @ ..] => format!("{first} and {} other items",rest.len()),
                [] => "the selected items".into(),
            };
            if verb == "deletion of" && items.len() > roots.len() {
                // A removed tool and its sketch can also be a complete subtree.
                // Call it a part only when all its rows were removed at a root.
                let removed: HashSet<_> = items.iter().map(|i| i.id).collect();
                if original.iter().all(|i| i.input_ids().all(|id| removed.contains(id) == removed.contains(&i.id))) {
                    let count = items.len();
                    return Some(if roots.len() == 1 { format!("deletion of the part {names} ({count} items)") }
                        else { format!("deletion of {} parts ({count} items): {names}", roots.len()) });
                }
            }
            Some(format!("{verb} {names}"))
        }
    }
}

/// Immutable inputs to a native-file write. The worker reconstructs the document
/// index; taking a snapshot copies neither the undo history nor the last saved version.
pub struct FileSnapshot {
    items: Vec<Item>,
    part_numbers: HashMap<ItemId, u64>,
    next_id: ItemId,
    next_outline_id: OutlineId,
    sketch_ids: HashMap<ItemId, SketchIds>,
    revision: u64,
    original_hole_rows: HashMap<ItemId, String>,
    original_file: Option<crate::file::OriginalFile>,
}

impl FileSnapshot {
    pub fn into_document(self) -> Document {
        let mut doc = Document::with_items(self.items, self.next_id);
        doc.part_numbers = self.part_numbers;
        doc.next_outline_id = self.next_outline_id;
        doc.sketch_ids = self.sketch_ids;
        doc.original_hole_rows = self.original_hole_rows;
        doc.original_file = self.original_file;
        doc
    }

    /// Run an edit that changes one sketch on a worker. Its result can be
    /// committed against the original revision as one ordinary undo step.
    pub fn edit_sketch<T>(self, id: ItemId, edit: impl FnOnce(&mut Document) -> T) -> (T, Option<SketchEditResult>) {
        let revision = self.revision;
        let mut candidate = self.into_document();
        let before = candidate.revision();
        let answer = edit(&mut candidate);
        let solved = (before != candidate.revision()).then(|| {
            let item = candidate.items.swap_remove(candidate.index.locations[&id]);
            let (name, motions) = candidate.undo.pop_back().map(|s| (s.name, s.motions)).unwrap_or_default();
            SketchEditResult {
                revision, item, name, motions,
                ids: candidate.sketch_ids.remove(&id), next_outline: candidate.next_outline_id,
            }
        });
        (answer, solved)
    }
}

/// A worker's proposed edit, tied to the document it read.
pub struct SketchEditResult {
    motions: Vec<SketchMotion>,
    revision: u64,
    item: Item,
    name: Option<String>,
    ids: Option<SketchIds>,
    next_outline: OutlineId,
}

#[derive(Default)]
struct ItemIndex {
    locations: HashMap<ItemId, usize>,
    parents: HashMap<ItemId, ItemId>,
    sketches: Vec<ItemId>,
    has_planes: bool,
}

impl ItemIndex {
    fn new(items: &[Item]) -> Self {
        let mut index = Self::default();
        for (slot, item) in items.iter().enumerate() { index.insert(slot, item); }
        index
    }

    fn insert(&mut self, slot: usize, item: &Item) {
        self.locations.insert(item.id, slot);
        for &child in item.input_ids() {
            // A model transaction may briefly have two owners before it replaces a stock slot.
            self.parents.entry(child).or_insert(item.id);
        }
        match item.kind {
            Kind::Sketch(_) => self.sketches.push(item.id),
            Kind::Plane(_) => self.has_planes = true,
            _ => {}
        }
    }
}

/// An ordered list of items with undo and redo. Every change goes through a method.
pub struct Document {
    legacy_picks: HashMap<ItemId, solid_engine::LegacyPicks>,
    // Only set on the isolated document used by wrap_body.
    insertion_body: Option<ItemId>,
    pub(crate) part_numbers: HashMap<ItemId,u64>,
    part_labels: std::sync::OnceLock<Vec<(ItemId, String)>>,
    pub(crate) items: Vec<Item>,
    index: ItemIndex,
    next_id: ItemId,
    pub(crate) next_outline_id: OutlineId,
    pub(crate) sketch_ids: HashMap<ItemId, SketchIds>,
    revision: u64,
    /// Which document this is: given once, when it is made or read, and kept through every
    /// edit, Undo and Redo. A record of a selection belongs to the document it was taken in.
    identity: u64,
    /// The revision of the document this one was cut from by [`Document::build_snapshot`]
    /// (revisions are not shared between documents), so an edit made on it is taken only by
    /// that document as it then stood ([`Document::take_sketch_edit`]).
    pub(crate) cut_from: Option<u64>,
    // First revision before a consecutive run of edits to the same item.
    local_edits: Option<(ItemId, u64)>,
    revolve_notices: Vec<(ItemId, &'static str)>,
    sketch_motion_notices: Vec<String>,
    referenced_revolves: HashMap<ItemId, bool>,
    /// The items as last saved or opened (or none, when new).
    saved: Vec<Item>,
    /// Byte-preserving output for an untouched file with version 13 Hole offsets.
    pub(crate) original_hole_rows: HashMap<ItemId, String>,
    pub(crate) original_file: Option<crate::file::OriginalFile>,
    recovered: bool,
    pub(crate) open_notes: Vec<String>,
    /// Rows renamed because they came back into view beside a row of their name (review I3, 12).
    pub(crate) name_notes: Vec<String>,
    pub(crate) unknown_fields: Option<String>,
    /// The items before each undoable step, oldest first.
    undo: VecDeque<HistoryStep>,
    /// The items before each undone step, most recently undone last.
    redo: Vec<HistoryStep>,
    selection: RowSelection,
    awaiting_selection: bool,
    /// How many groups are open.
    groups: usize,
    /// The items before the first change in the open group.
    group_start: Option<HistoryStep>,
    /// How many undo steps have been made: the serial of the latest.
    steps_made: u64,
    /// The serial of the newest step let go at the history's limit.
    steps_forgotten: u64,
}

impl Default for Document {
    fn default() -> Document {
        Document::new()
    }
}

impl Document {
    /// An empty document.
    pub fn new() -> Document {
        Document::with_items(Vec::new(), 1)
    }

    /// A document that holds `items`, as if just opened: no history, not modified. New items get
    /// ids from `next_id` on, or from above the largest id in `items` if that is higher.
    pub(crate) fn with_items(items: Vec<Item>, next_id: ItemId) -> Document {
        let next_id = items.iter().map(|item| item.highest_item_id().saturating_add(1)).fold(next_id, ItemId::max);
        let next_outline_id = Self::largest_outline_id(&items).saturating_add(1);
        Document {
            legacy_picks: HashMap::new(),
            original_hole_rows: HashMap::new(),
            original_file: None,
            index: ItemIndex::new(&items),
            part_labels: Default::default(),
            part_numbers: HashMap::new(), insertion_body: None, sketch_ids: HashMap::new(), next_outline_id, recovered: false, saved: items.clone(), items, next_id,
            selection: RowSelection::default(), awaiting_selection: false,
            open_notes: Vec::new(), name_notes: Vec::new(), unknown_fields: None, revision: next_revision(), identity: next_revision(), cut_from: None, local_edits: None, revolve_notices: Vec::new(), sketch_motion_notices: Vec::new(), referenced_revolves: HashMap::new(), undo: VecDeque::new(), redo: Vec::new(), groups: 0, group_start: None, steps_made: 0, steps_forgotten: 0,
        }
    }

    pub(crate) fn largest_outline_id(items: &[Item]) -> OutlineId {
        items.iter().filter_map(Item::sketch).flat_map(|s| s.outlines.iter().map(|(id, _)| id).chain(s.open_caps.values())).copied().max().unwrap_or(0)
    }

    pub(crate) fn sketch_next_ids(&self, id: ItemId, sketch: &Sketch) -> SketchIds {
        self.sketch_ids.get(&id).copied().unwrap_or_else(|| sketch.minimum_ids())
    }

    /// The id the next new item gets.
    pub(crate) fn next_id(&self) -> ItemId {
        self.next_id
    }

    /// Remaining allocations before the file's signed integer range is exhausted.
    /// The id the next new row takes. Ids are never reused, so every row made after this
    /// moment has this id or a higher one: a tool knows by it what it made.
    pub fn next_item_id(&self) -> ItemId {
        self.next_id
    }

    pub fn remaining_item_ids(&self) -> u64 {
        (i64::MAX as u64 - 1).saturating_sub(self.next_id)
    }

    pub fn can_add_outline(&self) -> bool {
        self.next_outline_id < i64::MAX as u64 - 1
    }

    /// All items, including feature inputs, in document order.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Items that no feature uses, in document order.
    pub fn roots(&self) -> Vec<&Item> {
        self.items.iter().filter(|item| self.parent_of(item.id).is_none()).collect()
    }

    /// The feature that directly uses this input, if any.
    pub fn parent_of(&self, id: ItemId) -> Option<ItemId> {
        self.index.parents.get(&id).copied()
    }

    pub fn sketches(&self) -> impl Iterator<Item = &Item> {
        self.index.sketches.iter().map(|id| &self.items[self.index.locations[id]])
    }

    pub fn has_planes(&self) -> bool { self.index.has_planes }

    /// The direct inputs of a feature, base first for a combination.
    pub fn inputs_of(&self, id: ItemId) -> Vec<&Item> {
        self.item(id).into_iter().flat_map(Item::input_ids).filter_map(|id| self.item(*id)).collect()
    }

    /// Preflight a new parent before allocating its ID or recording an undo step.
    pub fn check_feature_inputs(&self, ids: &[ItemId]) -> Result<(), String> {
        if self.remaining_item_ids() == 0 { return Err("There are not enough item ids for this edit".into()); }
        self.check_depth_at(ids,1)
    }

    fn check_depth_at(&self,ids:&[ItemId],start:usize) -> Result<(),String> {
        use crate::file::MAX_FEATURE_DEPTH;
        if self.items.len().saturating_add(start) <= MAX_FEATURE_DEPTH { return Ok(()); }
        let by_id: HashMap<_, _> = self.items.iter().map(|i| (i.id, i)).collect();
        let mut pending: Vec<_> = ids.iter().map(|id| (*id, start)).collect();
        while let Some((id, depth)) = pending.pop() {
            if depth > MAX_FEATURE_DEPTH {
                return Err(format!("A feature can have at most {MAX_FEATURE_DEPTH} nested items."));
            }
            if let Some(item) = by_id.get(&id) {
                pending.extend(item.input_ids().map(|&input| (input, depth + 1)));
            }
        }
        Ok(())
    }

    /// Combines at least two distinct roots, with the first as the base. One undo step.
    pub fn combine(&mut self, mode: CombineMode, ids: &[ItemId]) -> Option<ItemId> {
        self.check_feature_inputs(ids).ok()?;
        let [base, _, ..] = ids else { return None };
        let mut roots: HashSet<_> = self.roots().into_iter().filter(|item| item.is_body()).map(|item| item.id).collect();
        if self.insertion_body == Some(*base) { roots.insert(*base); }
        if !ids.iter().all(|id| roots.remove(id)) {
            return None;
        }
        self.insert_combination(mode,ids)
    }

    fn insert_combination(&mut self, mode:CombineMode, ids:&[ItemId]) -> Option<ItemId> {
        let base = ids.first()?;
        let (label, _) = mode.describe();
        let id = self.next_id;
        let item = Item {
            id,
            name: format!("{label} {}", self.next_number(label)),
            kind: Kind::Combine { mode, inputs: ids.to_vec(), end: ExtrusionEnd::Blind, negative_default: false },
            position: [0.0; 3],
            rotation: [0.0; 3],
            color: self.item(*base)?.color,
            density: self.item(*base)?.density,
            visible: true,
            pick_names: vec![], part_name: None, plane_link: None, suppressed: false,
        };
        Some(self.insert(item))
    }

    /// Read-only modeling inputs for a background build, independent of future edits.
    /// A copy to prepare an edit aside, with the rows and every allocator that hands out
    /// their ids, so that what it prepares can be committed whole by [`Document::adopt_staged`].
    pub fn build_snapshot(&self) -> Self {
        let mut doc = Self::with_items(self.items.clone(), self.next_id);
        doc.legacy_picks.clone_from(&self.legacy_picks);
        doc.part_numbers.clone_from(&self.part_numbers);
        doc.next_outline_id = self.next_outline_id;
        doc.sketch_ids.clone_from(&self.sketch_ids);
        doc.cut_from = Some(self.revision);
        doc
    }

    /// Commit what a copy from [`Document::build_snapshot`] prepared, as one undo step: the
    /// rows together with every allocator that handed out their ids (item ids, part numbers,
    /// outline ids, and each sketch's point, curve and constraint ids). The one way a
    /// transaction prepared aside is committed, so that no allocator is left behind (review I3,
    /// finding 8: a Revolve Cut's new Horizontal guide left the sketch's ids behind).
    pub(crate) fn adopt_staged(&mut self, mut staged: Document) {
        self.record();
        self.items = std::mem::take(&mut staged.items);
        self.adopt_allocators(staged);
        self.structure_changed();
    }

    /// Every allocator of a staged copy: what [`Document::adopt_staged`] takes with the rows,
    /// and what an edit that commits its one changed row by itself takes after it
    /// (`edit_on_part`, whose row goes through `change` for a sketch's motion and a Revolve's
    /// touching check, which a whole-row commit would skip).
    pub(crate) fn adopt_allocators(&mut self, staged: Document) {
        self.part_numbers = staged.part_numbers;
        self.next_id = self.next_id.max(staged.next_id);
        self.next_outline_id = staged.next_outline_id;
        self.sketch_ids = staged.sketch_ids;
    }

    /// Native file inputs for a background writer. Excludes undo history and build state.
    pub fn file_snapshot(&self) -> FileSnapshot {
        FileSnapshot { items: self.items.clone(), part_numbers: self.part_numbers.clone(), next_id: self.next_id, next_outline_id: self.next_outline_id,
            sketch_ids: self.sketch_ids.clone(), revision: self.revision, original_hole_rows: HashMap::new(), original_file: None }
    }

    /// Native Save can preserve the original file of an unchanged document.
    /// Recovery snapshots always carry the current representation.
    pub fn save_snapshot(&self) -> FileSnapshot {
        let mut snapshot = self.file_snapshot();
        if !self.is_modified() {
            snapshot.original_hole_rows = self.original_hole_rows.clone();
            snapshot.original_file = self.original_file.clone();
        }
        snapshot
    }

    pub fn commit_sketch_edit(&mut self, edit: SketchEditResult) -> bool {
        if self.revision != edit.revision { return false; }
        let id = edit.item.id;
        if !self.change(id, |item| *item = edit.item) { return false; }
        for motion in edit.motions { self.record_sketch_motion(motion); }
        if let Some(name) = edit.name { self.name_last_edit(&name); }
        if let Some(ids) = edit.ids { self.sketch_ids.insert(id, ids); }
        self.next_outline_id = edit.next_outline;
        true
    }

    /// A restored document still needs saving, including a recovered deletion of every item.
    pub fn mark_recovered(&mut self) {
        self.recovered = true;
    }

    /// The solid in the item's own frame, with any input placements included.
    pub fn solid_of(&self, id: ItemId) -> Option<Solid> {
        self.recipe_of(id, false)
    }

    /// Also publish identities for a new picking command or display.
    pub fn tagged_solid_of(&self, id: ItemId) -> Option<Solid> {
        self.recipe_of(id, true)
    }

    /// The tag of a feature about to be made (a preview's): `label` is its kind's word ("Mirror",
    /// "Linear Pattern"). What kind of repeat it is comes from the feature's kind
    /// (`Kind::repeat_kind`), which the preview sets when it has made that kind (N-367); until
    /// then the tag says its copies without a number.
    pub fn new_feature_tag(&self, label: &str) -> solid_engine::NodeTag {
        solid_engine::NodeTag::new(self.next_id, format!("{label} {}", self.next_number(label)))
    }

    pub fn set_pick_names(&mut self, id: ItemId, names: Vec<Option<solid_engine::PickName>>) {
        let names = if names.iter().any(Option::is_some) { names } else { Vec::new() };
        self.change(id, |i| i.pick_names = names);
    }

    pub fn pick_description(&self, pick: &solid_engine::PickName) -> String {
        self.pick_words(pick, None)
    }

    /// Describe this face in the plane the person sees. A copied or cut surface can
    /// have a different outward normal than its generating sketch.
    pub fn pick_description_on_face(&self, pick: &solid_engine::PickName, normal: solid_engine::P3) -> String {
        self.pick_words(pick, Some(normal[1]))
    }

    /// Speak from the rows whenever possible. A missing repeat kind can
    /// leave only the sentence stored with the pick.
    fn pick_words(&self, pick: &solid_engine::PickName, face_up: Option<f64>) -> String {
        self.words_from_rows(pick, face_up, None).unwrap_or_else(|| self.saved_pick(pick).words())
    }

    fn words_from_rows(
        &self,
        pick: &solid_engine::PickName,
        face_up: Option<f64>,
        leaving: Option<&HashSet<ItemId>>,
    ) -> Option<String> {
        // A single face can be qualified by a piece beside another face.
        // The maker normally omits unknown borders. Here even that clause
        // must survive a trip through an older reader.
        if pick.faces.len() == 1 && !pick.ends.is_empty() && self.has_returned_sentence(pick) { return None; }
        pick.words(|face, curve| self.face_words(pick, face, curve, face_up, None, leaving))
    }

    /// An older Save drops the kinds but keeps the owners. Recognise our
    /// sentence by a missing slot's whole recorded name and its inline
    /// mark (N-421). The name itself can contain either kind of mark.
    fn has_returned_sentence(&self, pick: &solid_engine::PickName) -> bool {
        if pick.removed_owners.is_empty() { return false; }
        repeat_slots(pick).any(|id| {
            if self.item(id).is_some() || pick.removed_repeats.contains_key(&id) { return false; }
            let Some(label) = pick.removed_owners.get(&id) else { return false };
            if label.is_empty() { return false; }
            let marked = format!("{label} (removed)");
            pick.description.match_indices(&marked).any(|(at, _)| {
                at == 0 || pick.description[..at].ends_with(char::is_whitespace)
            })
        })
    }

    /// Preserve a returned sentence whole. Only legacy text needs the
    /// N-254 cleaning and a separate mark from the state of the document.
    pub fn saved_pick(&self, pick: &solid_engine::PickName) -> SavedPick {
        let edge = pick.faces.len() != 1;
        if self.has_returned_sentence(pick) {
            return SavedPick { text: pick.description.clone(), owner_removed: true, inline: true, edge };
        }
        // The mark is taken out wherever it stands, every time it stands (N-267: a zero-width
        // space after it left it at no end), and nothing else (N-275, review AL's eighth read,
        // finding 3: a sign, a unit or a symbol beside it is kept): what is either side of it is
        // kept as it is, one space apart, only spaces and invisible marks closed up.
        let blank = |c: char| c.is_whitespace() || matches!(c, '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}');
        let parts: Vec<&str> = pick.description.split(SavedPick::MARK).map(|t| t.trim_matches(blank))
            .filter(|t| !t.is_empty()).collect();
        let mut text = parts.join(" ");
        // A stored text names something only if it has a letter or a number (N-259): a
        // zero-width space, punctuation or a no-break space alone is said as no description.
        if !text.chars().any(char::is_alphanumeric) { text.clear(); }
        SavedPick { text, owner_removed: self.pick_owner_removed(pick), inline: false, edge }
    }

    /// An owner is the face's row or a repeat it is a copy of.
    fn pick_owner_removed(&self, pick: &solid_engine::PickName) -> bool {
        pick.faces.iter().chain(pick.ends.iter().flatten())
            .any(|f| self.item(f.item).is_none() || f.slots().iter().any(|&(repeat, _)| self.item(repeat).is_none()))
    }

    /// The words of a stored pick made now from the document, or none where they cannot be
    /// (an owner gone and recorded nowhere): then only the text stored with the pick is known,
    /// and it is of no known form (N-223).
    pub(crate) fn pick_words_now(&self, pick: &solid_engine::PickName) -> Option<String> {
        self.words_from_rows(pick, None, None)
    }

    /// One face's words for a pick's description. A face along a sketch curve its sketch no
    /// longer has is said along `absent` where given ("a curve no longer in its sketch"), else
    /// by the label saved with the pick or the stand-in "Curve N": decided from the face's
    /// curve and the sketch, never from words (N-223).
    pub(crate) fn face_words(&self, pick: &solid_engine::PickName, face: &solid_engine::SurfaceName, saved_curve: Option<&str>,
        face_up: Option<f64>, absent: Option<&str>, leaving: Option<&HashSet<ItemId>>) -> Option<solid_engine::FaceWords> {
        // During a splice the row is still in the vector. Describe the same
        // pick as just after the splice, without consulting an Undo snapshot.
        let here = |id| !leaving.is_some_and(|rows| rows.contains(&id));
        let repeat = |id| {
            if here(id) {
                if let Some(live) = self.repeat_name(id) { return Some(live); }
            }
            let old = pick.removed_repeats.get(&id)?;
            Some(solid_engine::RepeatName { label: format!("{} (removed)", old.label), kind: old.kind })
        };
        // A missing kind makes the entire old sentence the only witness.
        // FaceWords would silently omit a slot it couldn't name.
        if face.slots().iter().any(|&(id, _)| repeat(id).is_none()) { return None; }
        let owner = self.item(face.item).filter(|_| here(face.item));
        let label = match owner {
            Some(item) => item.name.clone(),
            None => format!("{} (removed)", pick.removed_owners.get(&face.item)?),
        };
        let curve = face.curve.map(|id| {
            let sketch = match owner.map(|i| &i.kind) {
                Some(Kind::Extrude {sketch,..} | Kind::Revolve {sketch,..} | Kind::Rib {sketch,..} | Kind::Sweep {profile:sketch,..}) => self.item(*sketch).and_then(Item::sketch),
                // A Loft's side is named by a curve of its first section (loftnames1).
                Some(Kind::Loft {sections}) => sections.first().and_then(|s| self.item(*s)).and_then(Item::sketch),
                _ => None,
            };
            match (sketch.and_then(|s| s.curve_name(id)), sketch.is_some(), absent) {
                (Some(name), _, _) => name,
                (None, true, Some(absent)) => absent.to_owned(),
                _ => saved_curve.map(str::to_owned).unwrap_or_else(|| format!("Curve {id}")),
            }
        });
        let up = face_up.filter(|_| pick.faces.contains(face)).or_else(|| {
            let item = owner?;
            let sign = face.cap_outward_sign()?;
            let (id,axis) = match &item.kind {
                Kind::Extrude {sketch,height,..} => {
                    let plane = self.item(*sketch)?.sketch()?.plane;
                    (*sketch,solid_engine::plane_axes(plane).2.map(|v|v*height.signum()))
                }
                Kind::Shape(_) => (item.id,[0.,1.,0.]),
                _ => return None,
            };
            let [x,y,z,_] = solid_engine::placement_matrix([0.;3],self.world_pose(id).1)[1];
            Some(sign*(x*axis[0]+y*axis[1]+z*axis[2]))
        });
        Some(solid_engine::FaceWords::new(face, &label, curve, up, repeat))
    }

    /// A repeat's name and its kind (`Kind::repeat_kind`), from which the words for its
    /// instances are made (N-367).
    pub(crate) fn repeat_name(&self, id: ItemId) -> Option<solid_engine::RepeatName> {
        self.item(id).map(|i| solid_engine::RepeatName { label: i.name.clone(), kind: i.kind.repeat_kind() })
    }

    fn describe_pick(&self, pick: &mut solid_engine::PickName) {
        pick.description = self.pick_description(pick);
    }

    /// Every removal is a splice (the placed child takes the feature's slot)
    /// or a deletion of a set of rows. Staged commands call this on their own
    /// document. Undo and Redo exchange complete states, including these words.
    fn take_rows_out(&mut self, how: Removal<'_>) {
        let one;
        let removed = match how {
            Removal::Splice { row, .. } => {
                one = HashSet::from([row]);
                &one
            }
            Removal::Delete(rows) => rows,
        };
        self.remember_removed_names(removed);
        self.items.retain_mut(|item| match how {
            Removal::Splice { source, .. } => item.id != source,
            Removal::Delete(rows) => {
                if rows.contains(&item.id) { return false; }
                if let Kind::Combine { inputs, .. } = &mut item.kind {
                    inputs.retain(|id| !rows.contains(id));
                }
                true
            }
        });
    }

    /// Each loss adds to the same pick, including a loss after another
    /// owner has gone (N-410). Keep the last sentence for earlier readers.
    /// Never replace an older file's only witness if a record is missing.
    fn remember_removed_names(&mut self, removed: &HashSet<ItemId>) {
        for at in 0..self.items.len() {
            if removed.contains(&self.items[at].id) { continue; }
            for slot in 0..self.items[at].pick_names.len() {
                let Some(pick) = &self.items[at].pick_names[slot] else { continue };
                let mut faces: Vec<_> = pick.faces.iter().chain(pick.ends.iter().flatten()).collect();
                let slots: HashSet<_> = repeat_slots(pick).collect();
                let mut changed = None;
                while let Some(face) = faces.pop() {
                    faces.extend(&face.parents);
                    let id = face.item;
                    if !removed.contains(&id) { continue; }
                    let Some(row) = self.repeat_name(id) else { continue };
                    let name = changed.get_or_insert_with(|| pick.clone());
                    name.removed_owners.insert(id, row.label.clone());
                    if slots.contains(&id) {
                        name.removed_repeats.insert(id, row);
                    } else {
                        // A fresh owner entry supersedes even a stale pair.
                        name.removed_repeats.remove(&id);
                    }
                }
                let Some(mut name) = changed else { continue };
                if !slots.is_empty() {
                    let words = self.words_from_rows(&name, None, Some(removed));
                    if let Some(words) = words { name.description = words; }
                }
                self.items[at].pick_names[slot] = Some(name);
            }
        }
    }

    fn recipe_of(&self, id: ItemId, request_tags: bool) -> Option<Solid> {
        self.history_recipe(id, request_tags, &HashSet::new())
    }

    /// The recipe used when the window inspects a body inside a later feature.
    pub fn nested_body_recipe(&self, id: ItemId, omitted: &HashSet<ItemId>) -> Option<Solid> {
        let item = self.item(id)?;
        if item.reference_plane().is_some() || self.sketch_has_support(item.id) {
            self.drawing_plane_in_history(item.id, omitted)
        } else {
            // A failed nested Fillet or Chamfer names the same limiting face as the root
            // build (fillet2).
            let need_names = self.is_hole_repeater(item.id)
                || matches!(item.kind, Kind::Fillet { .. } | Kind::Chamfer { .. })
                || self.parent_of(item.id).and_then(|id| self.item(id))
                    .is_some_and(|parent| matches!(parent.kind, Kind::Hole { .. }));
            self.history_recipe(item.id, need_names, omitted)
        }
    }

    /// Compile the displayed body when failed features have passed their stock on.
    pub fn history_recipe(&self, id: ItemId, request_tags: bool, omitted: &HashSet<ItemId>) -> Option<Solid> {
        self.recipe_using(id, request_tags, &mut attachment::Sources::with_omissions(omitted))
    }

    fn recipe_using(&self,id:ItemId,request_tags:bool,sources:&mut attachment::Sources) -> Option<Solid> {
        let omitted = sources.omitted;
        let root = self.item(id)?;
        let mut pending = vec![root];
        let mut order = Vec::new();
        while let Some(item) = pending.pop() {
            let omitted_here = omitted.is_some_and(|ids| ids.contains(&item.id));
            order.push(item);
            if let Kind::Rib { source, .. } | Kind::Hole { source, sketch: Some(_), .. } = item.kind { pending.push(self.item(source)?); }
            else if item.kind.is_modifier() || matches!(item.kind, Kind::Combine { .. }) {
                for input in item.input_ids() {
                    pending.push(self.item(*input)?);
                    if item.suppressed || omitted_here { break; }
                }
            }
        }
        let drill_row = order.iter().any(|i| matches!(i.kind, Kind::Hole { .. }))
            && order.iter().any(|i| i.kind.whole_body() == Some(false));
        let tagged = order.iter().any(|i| !i.pick_names.is_empty()) || drill_row || (request_tags && order.len() <= 64);
        let mut frames = HashMap::new();
        if tagged {
            let matrix = solid_engine::placement_matrix([0.;3],self.world_pose(id).1);
            frames.insert(id, [matrix[1][0],matrix[1][1],matrix[1][2]]);
            for parent in &order {
                let up = frames[&parent.id];
                for child in parent.input_ids().filter_map(|id| self.item(*id)) {
                    let local = if child.rotation == [0.;3] { up } else {
                        let m = solid_engine::placement_matrix([0.;3],child.rotation);
                        std::array::from_fn(|j| (0..3).map(|i| up[i]*m[i][j]).sum())
                    };
                    frames.insert(child.id,local);
                }
            }
        }
        let mut built = HashMap::new();
        // The rows that made nothing of their own: switched off, passed over after a failure,
        // or a feature repeat standing on such a row (seedoff, ruling 1).
        let mut made_nothing = HashSet::new();
        for item in order.into_iter().rev() {
            let tag_for = || {
                let mut tag = solid_engine::NodeTag::new(item.id, &item.name);
                tag.set_display_up(frames[&item.id]);
                tag.repeat = item.kind.repeat_kind();
                tag
            };
            let mut placed = |id: &ItemId| Some(self.item(*id)?.place(built.remove(id)?));
            let pass_stock = item.suppressed || omitted.is_some_and(|ids| ids.contains(&item.id));
            if pass_stock { made_nothing.insert(item.id); }
            let solid = match &item.kind {
                Kind::Imported(source) => Some(Solid::Embedded(source.clone())),
                Kind::Shape(shape) => Some(shape.to_solid()),
                Kind::Sketch(_) | Kind::Plane(_) => None,
                Kind::Extrude { sketch, height, both, draft } => self.sketch_solid(*sketch, |profile, plane| {
                    if *draft == 0. { Solid::Extrude { profile, plane, height: *height, both: *both } }
                    else { Solid::DraftedExtrude { profile, plane, height: *height, both: *both, draft: *draft } }
                }),
                kind @ (Kind::Sweep { .. } | Kind::Loft { .. }) if self.empty_section(kind).is_some() =>
                    Some(Solid::Invalid(format!("{} has no closed outline", self.empty_section(kind)?.name))),
                Kind::Rib { source, .. } if pass_stock => placed(source),
                Kind::Rib {source,sketch,thickness,flipped} => Some(match self.rib_path(*sketch) {
                    Ok(path) => Solid::Rib {solid:Box::new(placed(source)?), path:Box::new(path), thickness:*thickness, flipped:*flipped, include_stock:true},
                    Err(reason) => Solid::Invalid(reason),
                }),
                Kind::Sweep { profile, path } => Some(Solid::Sweep { profile: Box::new(self.section(*profile)?), path: Box::new(self.rail(*path).ok()?) }),
                Kind::Loft { sections } => Some(Solid::Loft { sections: sections.iter().map(|&id| self.section(id)).collect::<Option<_>>()? }),
                Kind::Revolve { sketch, angle, axis: None } => self.sketch_solid(*sketch, |profile, plane| Solid::Revolve { profile, plane, angle: *angle }),
                Kind::Revolve { sketch, angle, axis: Some(axis) } => {
                    let line = self.item(*sketch)?.sketch()?.axis_points(*axis).ok()?;
                    self.sketch_solid(*sketch, |profile, plane| Solid::RevolveAbout { profile, plane, angle: *angle, axis: line })
                }
                Kind::Hole { source, radial: Some(location), spec, diameter, depth, .. } if !pass_stock => {
                    let stock = Box::new(placed(source)?);
                    Some(match item.pick_names.first().and_then(Clone::clone) {
                        Some(mut face) => {
                            self.describe_pick(&mut face);
                            Solid::RadialHole(Box::new(solid_engine::RadialHole {
                                stock, face, location: *location, shape: spec.shape, diameter: *diameter,
                                depth: *depth, label: item.name.clone(),
                            }))
                        }
                        None => Solid::Invalid(format!("{} has lost its cylindrical face. Pick a replacement.", item.name)),
                    })
                }
                Kind::Hole { source, sketch: Some(_), .. } if pass_stock => placed(source),
                Kind::Hole { source, sketch: Some(sketch), .. } => {
                    let body = placed(source)?;
                    Some(self.sketch_holes(item, *sketch, body, sources))
                }
                Kind::Fillet { source, .. }
                | Kind::Chamfer { source, .. }
                | Kind::Shell { source, .. }
                | Kind::Hole { source, .. }
                | Kind::Pattern { source, .. }
                | Kind::Mirror { source, .. } => {
                    let input = self.item(*source)?;
                    if !pass_stock && item.kind.whole_body().is_some() {
                        let name = item.pick_names.first().cloned().flatten().map(|mut name| {
                            self.describe_pick(&mut name);
                            name
                        });
                        let source = built.remove(source)?;
                        // A feature repeat repeats what the row below it made. A row that made
                        // nothing hands its stock on, and so does every repeat above it: none
                        // takes the feature that happens to top that stock (seedoff, ruling 1).
                        let solid = if item.kind.whole_body() == Some(false) && made_nothing.contains(&input.id) {
                            made_nothing.insert(item.id);
                            input.place(source)
                        } else if let (Some(link), Kind::Mirror { whole_body, offset, keep, .. }) = (item.plane_link, &item.kind) {
                            self.on_reference_plane(link.plane, Some(item.id),
                                Self::mirror_plane_use(input, *whole_body, source, *offset, *keep, tagged.then_some(item.id), self.feature_seed(input.id), &item.name), sources)?
                        } else {
                            {
                            // The engine repeats a placed input only under its seed's tag, so a
                            // repeat about a picked line (the one whose input is placed) is always
                            // built in a tagged recipe: a pick name makes the recipe tagged.
                            assert!(tagged || name.is_none(), "{} has a pick but its recipe has no tags", item.name);
                            item.kind.repeated_by(input, source, name, tagged.then_some(item.id), self.feature_seed(input.id), &item.name)?
                        }
                        };
                        let solid = if tagged {solid.tagged(tag_for())} else {solid};
                        built.insert(item.id, solid);
                        continue;
                    }
                    let body = placed(source)?;
                    if pass_stock {
                        Some(body)
                    } else {
                        item.kind.modified_solid(Box::new(body))
                    }
                }
                Kind::Combine { inputs, .. } if pass_stock => Some(placed(inputs.first()?)?),
                Kind::Combine { mode, inputs, end, .. } => {
                    let mode = match mode {
                        CombineMode::Union => BoolMode::Union,
                        CombineMode::Cut => BoolMode::Difference,
                        CombineMode::Intersect => BoolMode::Intersection,
                    };
                    let (base, tools) = inputs.split_first()?;
                    let a = Box::new(placed(base)?);
                    let tools = tools.iter().map(placed).collect::<Option<Vec<_>>>()?;
                    if *end == ExtrusionEnd::Blind {
                        Some(Solid::Boolean { mode, a, tools })
                    } else {
                        let mut tools = tools.into_iter();
                        let end = match end {
                            ExtrusionEnd::ThroughAll => solid_engine::ExtrusionLimit::ThroughAll,
                            ExtrusionEnd::UpToNext => solid_engine::ExtrusionLimit::Next,
                            ExtrusionEnd::UpToFace => {
                                let mut name = item.pick_names.first()?.clone()?;
                                self.describe_pick(&mut name);
                                solid_engine::ExtrusionLimit::Face(Box::new(name))
                            }
                            ExtrusionEnd::Blind => unreachable!(),
                        };
                        Some(Solid::ExtrudeUntil { stock: a, tool: Box::new(tools.next()?), mode, end })
                    }
                }
            }?;
            let solid = match &item.kind {
                _ if matches!(solid, Solid::Invalid(_)) => solid,
                Kind::Extrude {sketch,..} | Kind::Revolve {sketch,..} if self.sketch_has_support(*sketch) => {
                    let Solid::Placed {solid,..}=solid else { unreachable!("sketch feature placement") };
                    self.on_sketch_support(*sketch,solid_engine::SketchPlaneUse::Place(solid),sources)?
                }
                Kind::Rib {sketch,..} if !pass_stock => self.attach_sections(&[*sketch],solid,sources),
                Kind::Sweep {profile,path} => self.attach_sections(&[*profile,*path],solid,sources),
                Kind::Loft {sections} => self.attach_sections(sections,solid,sources),
                _ => solid,
            };
            let solid = if tagged && !pass_stock {
                let mut tag = tag_for();
                // An observer of the file's picks rides only in the display's recipe. The plain
                // recipe of a file reopened is the recipe it was saved with.
                if request_tags && omitted.is_none_or(HashSet::is_empty) { tag.legacy = self.legacy_picks.get(&item.id).cloned(); }
                if !matches!(item.kind, Kind::Combine { .. } | Kind::Hole { radial: Some(_), .. }) {
                    tag.picks.clone_from(&item.pick_names);
                    for n in tag.picks.iter_mut().flatten() { self.describe_pick(n); }
                }
                let section = match &item.kind {
                    Kind::Extrude {sketch,..} | Kind::Revolve {sketch,..} | Kind::Sweep {profile:sketch,..} => Some(*sketch),
                    Kind::Loft {sections} => { tag.loft_sections.clone_from(sections); sections.first().copied() },
                    _ => None,
                };
                if let Some(s) = section.and_then(|id| self.item(id)?.sketch()) {
                    if matches!(item.kind, Kind::Extrude { .. }) {
                        tag.outline_ids = s.outlines.iter().map(|(id, _)| *id).collect();
                    }
                    tag.loops = s.outlines.iter().map(|(_,curves)| curves.iter().map(|&id|
                        (id, s.curve_name(id).unwrap_or_else(|| format!("Curve {id}")))).collect()).collect();
                    if let [single] = tag.loops.as_slice() { tag.curves.clone_from(single); }
                }
                if let Kind::Rib { sketch, .. } = item.kind {
                    let s = self.item(sketch)?.sketch()?;
                    tag.curves = s.rib_curve_order().into_iter().flatten().map(|(id, _)|
                        (id, s.curve_name(id).unwrap_or_else(|| format!("Curve {id}")))).collect();
                }
                solid.tagged(tag)
            } else { solid };
            // A Hole Up to Next finds each drill's depth on the worker, after its picks.
            let solid = match item.kind {
                Kind::Hole { to_next: true, .. } if !pass_stock && !matches!(solid, Solid::Invalid(_)) => Solid::HoleToNext(Box::new(solid)),
                _ => solid,
            };
            built.insert(item.id, solid);
        }
        built.remove(&id)
    }

    /// Volume in mm³ from primitive dimensions or straight extrusion area and height.
    pub fn volume_of(&self, id: ItemId) -> Option<f64> {
        match &self.item(id)?.kind {
            Kind::Imported(source) => source.known_volume(),
            Kind::Shape(shape) => Some(shape.volume()),
            Kind::Extrude { sketch, height, draft, .. } if *draft == 0. => {
                let input = self.item(*sketch)?.sketch()?;
                let mesh = solid_engine::sketch_mesh(&input.profile(), input.plane).ok()?;
                (!mesh.fill_indices.is_empty()).then_some(mesh.area * height.abs())
            }
            _ => None,
        }
    }

    /// The item with this id, if the document has it.
    /// The curves of each profile loop a row is made from, in order (N-151): its sketch's
    /// outlines for an Extrude, Revolve or Sweep and a Loft's first section, as its recipe's tag
    /// carries them; a Rib's chain as one. Delete's bar reads the same shapes as the build.
    pub(crate) fn profile_loops(&self, item: &Item) -> Vec<Vec<u32>> {
        let section = match &item.kind {
            Kind::Extrude { sketch, .. } | Kind::Revolve { sketch, .. } | Kind::Sweep { profile: sketch, .. } => Some(*sketch),
            Kind::Loft { sections } => sections.first().copied(),
            Kind::Rib { sketch, .. } => {
                return self.item(*sketch).and_then(|s| s.sketch()).and_then(|s| s.rib_curve_order())
                    .map(|order| vec![order.into_iter().map(|(id, _)| id).collect()]).unwrap_or_default();
            }
            _ => None,
        };
        section.and_then(|id| self.item(id)?.sketch())
            .map(|s| s.outlines.iter().map(|(_, curves)| curves.clone()).collect()).unwrap_or_default()
    }

    /// Whether an edge's two faces are a flat cap and the round wall of one feature: the one
    /// closed rim they meet in (a Cylinder's or a Cone's end, an Extrude's cap on the side of a
    /// circle). Such an edge, split by another row's faces, is whole again once they go, and is
    /// found whole (N-142): Delete's bar reads this from the name where the build reads the body.
    pub(crate) fn rim_of_one_feature(&self, name: &solid_engine::PickName) -> bool {
        let [a, b] = name.faces.as_slice() else { return false };
        if a.item != b.item { return false; }
        let cap = |s: &solid_engine::SurfaceName| s.curve.is_none() && matches!(s.role.as_str(), "top" | "bottom");
        let round = |s: &solid_engine::SurfaceName| match s.curve {
            None => s.role == "wall" && self.item(s.item).is_some_and(|i| matches!(i.kind, Kind::Shape(_))),
            Some(c) => self.item(s.item).and_then(|i| match &i.kind { Kind::Extrude { sketch, .. } => Some(*sketch), _ => None })
                .and_then(|id| self.item(id)?.sketch()).is_some_and(|s| s.is_circle(c)),
        };
        (cap(a) && round(b)) || (cap(b) && round(a))
    }

    pub fn item(&self, id: ItemId) -> Option<&Item> {
        self.index.locations.get(&id).map(|&slot| &self.items[slot])
    }

    /// Where the item stands in `items()`: the document's order of its rows.
    pub fn position(&self, id: ItemId) -> Option<usize> {
        self.index.locations.get(&id).copied()
    }

    /// Increases on every change, including undo and redo. No two documents in one run of the
    /// program share a revision, so it also tells a new or opened document from the one before.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Which document this is, unlike every other document of this run of the program (a new,
    /// opened, imported or recovered one), and the same through every edit of it.
    pub fn identity(&self) -> u64 {
        self.identity
    }

    /// Changed since new, open or save: the items differ from what was saved (or from none).
    pub fn is_modified(&self) -> bool {
        self.recovered || !self.open_notes.is_empty() || self.items != self.saved
    }

    /// Adds a `kind` at its default size, resting on the ground to the right of everything else.
    /// One undo step.
    pub fn add(&mut self, kind: ShapeKind) -> ItemId {
        use solid_engine::Engine;
        let mut engine = None;
        self.add_with_meshes(kind, |doc, id| {
            let mesh = doc.tagged_solid_of(id).and_then(|solid|
                engine.get_or_insert_with(solid_engine::MeshEngine::new).build(&solid).ok());
            Ok::<_, std::convert::Infallible>(mesh)
        }).unwrap()
    }

    /// A support-dependent sketch can move, and additive features can reach beyond
    /// their stock. The window supplies their root bounds from the geometry worker.
    pub fn add_with_meshes<E>(&mut self, kind: ShapeKind,
        mut mesh_for: impl FnMut(&Self, ItemId) -> Result<Option<std::sync::Arc<solid_engine::Mesh>>, E>,
    ) -> Result<ItemId, E> {
        let mut measured: HashSet<_> = self.items.iter().filter(|item|
            item.plane_link.is_some() || item.sketch().is_some_and(|s| s.attachment.is_some())
                || match item.kind {
                    Kind::Rib { .. } => true,
                    Kind::Pattern { pattern, .. } => pattern.uses_pick(),
                    Kind::Mirror { .. } => !item.pick_names.is_empty(),
                    Kind::Combine { mode: CombineMode::Union, end, .. } => end != ExtrusionEnd::Blind,
                    _ => false,
                }
        ).map(|item| item.id).collect();
        if !measured.is_empty() {
            let mut pending: Vec<_> = measured.iter().copied().collect();
            while let Some(id) = pending.pop() {
                if let Some(parent) = self.parent_of(id) {
                    if measured.insert(parent) { pending.push(parent); }
                }
            }
        }
        let mut right = None::<f64>;
        for item in self.roots().into_iter().filter(|item| item.is_body()) {
            let mesh = if measured.contains(&item.id) { mesh_for(self, item.id)? } else { None };
            let bounds = match mesh {
                Some(mesh) => {
                    let bounds = mesh.exact_bounds.unwrap_or_else(|| [mesh.min, mesh.max].map(|p| p.map(f64::from)));
                    transform_bounds(item.position, item.rotation, bounds)
                }
                None => self.placed_bounds(item),
            };
            right = Some(right.map_or(bounds[1][0], |x| x.max(bounds[1][0])));
        }
        let shape = Shape::default_of(kind);
        let half = shape.half_extents();
        let x = right.map_or(0.0, |right| right + GAP + half[0]);
        let id = self.next_id;
        let item = Item {
            id,
            name: format!("{} {}", shape.kind_name(), self.next_number(shape.kind_name())),
            kind: Kind::Shape(shape),
            position: [if x.is_finite() { x } else { 0.0 }, half[1], 0.0],
            rotation: [0.0; 3],
            color: self.next_color(),
            density: 1.,
            visible: true,
            pick_names: vec![], part_name: None, plane_link: None, suppressed: false,
        };
        Ok(self.insert(item))
    }

    /// A new, unsaved native document. The STEP source is in each item, with its own placement.
    pub fn from_step(text: &str) -> Result<(Self, Vec<String>), String> {
        let mut imported = solid_engine::import_step(text)?;
        let mut doc = Self::new();
        for (name, body) in imported.bodies {
            let id = doc.next_id;
            let color = doc.next_color();
            doc.next_id += 1;
            let (source, position, rotation) = body.into_document_source();
            doc.items.push(Item {
                id, name, kind: Kind::Imported(source), color,
                position, rotation, density: 1.,
                visible: true, suppressed: false, pick_names: vec![], part_name: None, plane_link: None,
            });
        }
        doc.structure_changed();
        doc.remember_part_numbers();
        imported.omitted.extend(imported.notes);
        Ok((doc, imported.omitted))
    }

    fn next_color(&self) -> [u8; 3] {
        PALETTE[(self.next_id.wrapping_sub(1) % PALETTE.len() as u64) as usize]
    }

    fn insert(&mut self, item: Item) -> ItemId {
        let id = item.id;
        let new_stock = item.is_body() && !item.input_ids().next().and_then(|id|self.item(*id)).is_some_and(Item::is_body);
        self.record();
        self.next_id = item.highest_item_id().saturating_add(1);
        self.index.insert(self.items.len(), &item);
        self.items.push(item);
        if new_stock && self.insertion_body.is_none() { self.remember_part_numbers(); }
        self.changed();
        id
    }

    /// Removes roots or eligible tools, including their subtrees. A tool can be removed when
    /// its parent will still have at least two inputs. Requests are handled in the given order.
    /// Returns the requested ids that were removed, once each in that order. One undo step.
    pub fn remove(&mut self, ids: &[ItemId]) -> Vec<ItemId> {
        let mut removed = HashSet::new();
        for &id in ids {
            let Some(item) = self.item(id) else { continue };
            if removed.contains(&id) {
                continue;
            }
            if let Some(parent) = self.parent_of(id).and_then(|parent| self.item(parent)) {
                let Kind::Combine { inputs, .. } = &parent.kind else { continue };
                if inputs[0] == id || inputs.iter().filter(|id| !removed.contains(*id)).count() <= 2 {
                    continue;
                }
            }
            let mut pending = vec![item];
            while let Some(item) = pending.pop() {
                if removed.insert(item.id) {
                    pending.extend(self.inputs_of(item.id));
                }
            }
        }
        for item in &self.items {
            if !removed.contains(&item.id) {
                if let Some(link) = item.plane_link { removed.remove(&link.plane); }
            }
        }
        if removed.is_empty() {
            return Vec::new();
        }
        self.record();
        self.take_rows_out(Removal::Delete(&removed));
        self.structure_changed();
        ids.iter().copied().filter(|id| removed.remove(id)).collect()
    }

    /// Copies the roots with these ids and their subtrees. Each copied root is 20 mm along X and
    /// Z from its original and named "<name> copy". Returns the new roots' ids in request order.
    /// One undo step.
    pub fn duplicate(&mut self, ids: &[ItemId]) -> Vec<ItemId> {
        if self.check_duplicate_copies(ids).is_err() { return Vec::new(); }
        let mut copies = Vec::new();
        let mut new_roots = Vec::new();
        let mut copied_ids = HashMap::new();
        let mut sketch_ids = Vec::new();
        let mut next_id = self.next_id;
        for id in ids.iter().copied().filter(|id| self.parent_of(*id).is_none()) {
            let Some(root) = self.item(id) else { continue };
            new_roots.push(self.copy_subtree(root, ids, &mut next_id, &mut copies, &mut sketch_ids, &mut copied_ids));
        }
        // A datum is a separate tree row. Bring it along once if a copied feature
        // uses it and at least one of its support faces belongs to the copied parts.
        let linked: Vec<_> = copies.iter().filter_map(|item| item.plane_link).collect();
        for link in linked {
            if copied_ids.contains_key(&link.plane) { continue; }
            let Some(item) = self.item(link.plane) else { continue };
            let Some(plane) = item.reference_plane() else { continue };
            if plane.support.faces().iter().any(|face| copied_ids.contains_key(&face.target)) {
                let mut copy = item.clone();
                copy.id = next_id;
                next_id = next_id.saturating_add(1);
                copy.name = format!("Plane {}", Self::free_number("Plane", self.items.iter().chain(copies.iter())));
                copied_ids.insert(link.plane, copy.id);
                copies.push(copy);
            }
        }
        if copies.len() as u64 > self.remaining_item_ids() { return Vec::new(); }
        if !copies.is_empty() {
            self.record();
            self.next_id = next_id;
            self.sketch_ids.extend(sketch_ids);
            let copied = |id| copied_ids.get(&id).copied().unwrap_or(id);
            for copy in &mut copies {
                if let Some(link) = &mut copy.plane_link {
                    link.plane = copied(link.plane);
                }
                if let Kind::Plane(plane) = &mut copy.kind {
                    for face in plane.support.faces_mut() { face.target = copied(face.target); }
                }
                if let Kind::Sketch(sketch) = &mut copy.kind {
                    if let Some(a) = &mut sketch.attachment { a.target = copied(a.target); }
                    for source in sketch.projected_sources.values_mut().flatten() { *source = copied(*source); }
                    if let Some((stock, _)) = &mut sketch.fixed_stock { *stock = copied(*stock); }
                }
                for name in copy.pick_names.iter_mut().flatten() {
                    Self::remap_pick(name, &copied_ids);
                }
            }
            self.items.extend(copies);
            self.structure_changed();
            self.remember_part_numbers();
        }
        new_roots
    }

    fn remap_surface(f:&mut solid_engine::SurfaceName,ids:&HashMap<ItemId,ItemId>) {
        if let Some(&new)=ids.get(&f.item) { f.item=new; }
        for parent in &mut f.parents { Self::remap_surface(parent,ids); }
        f.parents.sort();
    }

    fn remap_pick(n: &mut solid_engine::PickName, ids: &HashMap<ItemId, ItemId>) {
        for f in &mut n.faces { Self::remap_surface(f, ids); }
        for end in &mut n.ends {
            for f in end.iter_mut() { Self::remap_surface(f,ids); }
            let beside = n.piece_beside.and_then(|index| end.get(index)).cloned();
            end.sort();
            n.piece_beside = beside.and_then(|side| end.binary_search(&side).ok());
        }
        n.ends.sort();
        if n.faces.len()==2 && n.faces[1]<n.faces[0] {
            n.faces.swap(0,1);
            if n.curve_labels.len()==2 { n.curve_labels.swap(0,1); }
        }
    }

    fn sections_follow_other_copies(&self, item: &Item, root: ItemId, selection: &[ItemId]) -> bool {
        if !matches!(item.kind, Kind::Extrude { .. } | Kind::Revolve { .. } | Kind::Sweep { .. } | Kind::Loft { .. }) {
            return false;
        }
        let also_moved = |mut id| {
            while let Some(parent) = self.parent_of(id) { id = parent; }
            id != root && selection.contains(&id)
        };
        item.input_ids().all(|&sketch| {
            if let Some(a) = self.sketch_attachment(sketch) { return also_moved(a.target); }
            let plane = self.item(sketch).and_then(|i| i.plane_link)
                .and_then(|link| self.item(link.plane)?.reference_plane());
            plane.is_some_and(|p| {
                let faces = p.support.faces();
                !faces.is_empty() && faces.iter().all(|f| also_moved(f.target))
            })
        })
    }

    fn copy_subtree(&self, root: &Item, selection: &[ItemId], next_id: &mut ItemId, copies: &mut Vec<Item>, sketch_ids: &mut Vec<(ItemId, SketchIds)>, copied_ids: &mut HashMap<ItemId,ItemId>) -> ItemId {
        // Children receive IDs and names in their original traversal order,
        // including in a file at the full history depth.
        let mut pending = vec![root];
        let mut order = Vec::new();
        while let Some(item) = pending.pop() {
            order.push(item);
            pending.extend(item.input_ids().map(|&id| self.item(id).expect("a feature owns its inputs")));
        }
        let mut assigned = HashMap::new();
        for item in order.into_iter().rev() {
            let mut copy = item.clone();
            // A copy's names go through the one check: "Box 1 copy", then "Box 1 copy 2".
            let given: Vec<&str> = copies.iter().filter_map(|c: &Item| c.part_name.as_deref()).chain(copies.iter().map(|c| c.name.as_str())).collect();
            if let Some(name) = &copy.part_name { copy.part_name = Some(self.free_name(&format!("{name} copy"), &given)); }
            for id in copy.input_ids_mut() {
                *id = assigned[id];
            }
            if item.id == root.id {
                let given: Vec<&str> = copies.iter().filter_map(|c: &Item| c.part_name.as_deref()).chain(copies.iter().map(|c| c.name.as_str())).collect();
                copy.name = self.free_name(&format!("{} copy", item.name), &given);
                copy.position[0] += GAP;
                copy.position[2] += GAP;
            } else {
                let label = match &copy.kind {
                    Kind::Fillet { .. } => "Fillet",
                    Kind::Chamfer { .. } => "Chamfer",
                    Kind::Shell { .. } => "Shell",
                    Kind::Hole { .. } => "Hole",
                    Kind::Pattern { pattern, .. } => pattern.name(),
                    Kind::Mirror { .. } => "Mirror",
                    Kind::Imported(_) => "Imported solid",
                    Kind::Shape(shape) => shape.kind_name(),
                    Kind::Sketch(_) => "Sketch",
                    Kind::Plane(_) => "Plane",
                    Kind::Extrude { .. } => "Extrude",
                    Kind::Rib { .. } => "Rib",
                    Kind::Sweep { .. } => "Sweep",
                    Kind::Loft { .. } => "Loft",
                    Kind::Revolve { .. } => "Revolve",
                    Kind::Combine { mode, .. } => mode.describe().0,
                };
                let number = Self::free_number(label, self.items.iter().chain(copies.iter()));
                copy.name = format!("{label} {number}");
            }
            // A separate section's copied stock already moves its frame by GAP.
            // Cancel that movement in feature coordinates before the copied root's
            // own translation is applied. This also works under a rotated modifier.
            if selection.len() > 1 && self.sections_follow_other_copies(item, root.id, selection) {
                let rotation = placement_matrix([0.; 3], copy.rotation);
                for (p, row) in copy.position.iter_mut().zip(rotation) {
                    *p -= GAP * (row[0] + row[2]);
                }
            }
            copy.id = *next_id;
            *next_id = copy.id.saturating_add(1);
            if let Some(sketch) = item.sketch() {
                sketch_ids.push((copy.id, self.sketch_next_ids(item.id, sketch)));
            }
            assigned.insert(item.id, copy.id);
            copied_ids.insert(item.id,copy.id);
            copies.push(copy);
        }
        assigned[&root.id]
    }

    /// Renames an item. One undo step.
    pub fn rename(&mut self, id: ItemId, name: &str) {
        self.change(id, |item| item.name = name.to_string());
    }

    /// A person's rename of a row: a name another row has is refused in words, since a
    /// name says which row it is (N-090). One undo step.
    pub fn rename_row(&mut self, id: ItemId, name: &str) -> Result<(), String> {
        let name = name.trim();
        let kept = self.item(id).ok_or("The row is no longer in the tree")?.name.clone();
        if name.is_empty() { return Err(format!("Name cannot be empty. Kept {kept}")); }
        if self.name_in_use(name, Some(RowName::Item(id))) {
            return Err(format!("Another row is named {name}. Each row needs a name of its own. Kept {kept}"));
        }
        self.rename(id, name);
        Ok(())
    }

    /// The names the tree shows, one per row: each part's heading, then every item's name
    /// except an imported stock's, whose row is its part's heading.
    /// A row is a part's heading (by its root) or an item's (by its id).
    pub(crate) fn row_names(&self) -> Vec<(RowName, &str)> {
        let imported: HashSet<ItemId> = self.part_stock_ids().into_iter().map(|(_, stock)| stock)
            .filter(|id| self.item(*id).is_some_and(|i| matches!(i.kind, Kind::Imported(_)))).collect();
        let stocks: HashMap<ItemId, ItemId> = self.part_stock_ids().into_iter().collect();
        let headings = self.part_headings().iter().map(|(root, name)| (RowName::Heading(stocks.get(root).copied().unwrap_or(*root)), name.as_str()));
        let items = self.items.iter().filter(|i| !imported.contains(&i.id)).map(|i| (RowName::Item(i.id), i.name.as_str()));
        headings.chain(items).collect()
    }

    /// The one check every row's name goes through (N-090; review I, finding 12): a rename,
    /// a part's heading, a Duplicate's copy, an imported part. A name is in use when another
    /// row reads it. Names are compared with the spaces at their ends taken off and their case
    /// kept: "Box 1" and "box 1" read differently in the tree, and no name the program makes
    /// differs from another only in case, so only a person typing it can make such a pair.
    /// `own` is the row this name is for, which may keep it.
    pub fn name_in_use(&self, name: &str, own: Option<RowName>) -> bool {
        let name = name.trim();
        self.row_names().into_iter().any(|(row, other)| Some(row) != own && other.trim() == name)
    }

    /// The rows the tree shows now and their names.
    pub(crate) fn shown_names(&self) -> HashMap<RowName, String> {
        self.row_names().into_iter().map(|(row, name)| (row, name.trim().to_owned())).collect()
    }

    /// After an edit that brings rows back into view (a Boolean removed, a finish taken off):
    /// a row that comes back with a name a row already shown has is given a number, and a
    /// note says so once (review I3, finding 12). The rows that stayed keep their names.
    pub(crate) fn rename_returned_rows(&mut self, before: &HashMap<RowName, String>) {
        let now = self.shown_names();
        let mut returned: Vec<_> = now.iter()
            .filter(|(row, name)| before.get(row) != Some(*name)
                && now.iter().any(|(other, n)| other != *row && n == *name && before.get(other) == Some(n)))
            .map(|(row, name)| (*row, name.clone())).collect();
        returned.sort_by_key(|(row, _)| match row { RowName::Heading(id) | RowName::Item(id) => *id });
        for (row, name) in returned {
            let new = self.free_name(&name, &[]);
            match row {
                RowName::Heading(stock) => if let Some(item) = self.items.iter_mut().find(|i| i.id == stock) {
                    item.part_name = Some(new.clone());
                },
                RowName::Item(id) => if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
                    item.name = new.clone();
                },
            }
            self.part_labels.take();
            self.name_notes.push(format!("{name} came back beside another {name}, so it is {new} now"));
        }
    }

    /// What `rename_returned_rows` said, once.
    pub fn take_name_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.name_notes)
    }

    /// `wanted`, or the first of "<wanted> 2", "<wanted> 3" and on that no row reads and none
    /// of `also` (names given in the same edit) is.
    pub(crate) fn free_name(&self, wanted: &str, also: &[&str]) -> String {
        let taken = |name: &str| self.name_in_use(name, None) || also.iter().any(|a| a.trim() == name.trim());
        if !taken(wanted) { return wanted.to_owned(); }
        (2..).map(|n| format!("{wanted} {n}")).find(|name| !taken(name)).unwrap()
    }

    /// Names that more than one row has, once each, as the second row of each is met. Files from before rows had
    /// names of their own can hold them (N-090).
    pub fn repeated_names(&self) -> Vec<String> {
        let mut seen = HashSet::new();
        let mut repeated = Vec::new();
        for (_, name) in self.row_names() {
            let name = name.trim();
            if !seen.insert(name) && !repeated.iter().any(|r: &String| r == name) {
                repeated.push(name.to_owned());
            }
        }
        repeated
    }

    /// Gives a primitive another shape or other sizes. Invalid shapes and combinations are
    /// ignored. One undo step.
    pub fn set_shape(&mut self, id: ItemId, shape: Shape) {
        if shape.is_valid() {
            let position = self.grounded_resize_position(id, &shape);
            self.change(id, |item| {
                if let Kind::Shape(old) = &mut item.kind {
                    *old = shape;
                    if let Some(position) = position { item.position = position; }
                }
            });
        }
    }

    fn grounded_resize_position(&self, id: ItemId, shape: &Shape) -> Option<[f64; 3]> {
        let item = self.item(id)?;
        let old = item.shape()?;
        if old.kind() != shape.kind() || !matches!(shape, Shape::Box { .. } | Shape::Cylinder { .. } | Shape::Cone { .. }) {
            return None;
        }
        let (before, after) = (old.half_extents()[1], shape.half_extents()[1]);
        if before == after { return None; }
        let mut world = (item.position, item.rotation);
        let mut ancestor = self.parent_of(id);
        while let Some(parent) = ancestor {
            let outer = self.item(parent)?;
            world = solid_engine::compose_placements((outer.position, outer.rotation), world);
            ancestor = self.parent_of(parent);
        }
        if world.1.iter().any(|r| (r % 360.).abs() > 1e-10) || (world.0[1] - before).abs() > 1e-9 {
            return None;
        }
        // Local Y points straight up in world space. Keep the lower end still in the parent's frame.
        let axes = placement_matrix([0.; 3], item.rotation);
        let position = std::array::from_fn(|i| (item.position[i] - axes[i][1] * before) + axes[i][1] * after);
        position.iter().all(|v| v.is_finite()).then_some(position)
    }

    /// Moves an item's origin in its parent's frame, or the document frame for a root.
    /// A position that is not a number is ignored. One undo step.
    pub fn set_position(&mut self, id: ItemId, position: [f64; 3]) {
        if position.iter().all(|c| c.is_finite()) {
            self.change(id, |item| item.position = position);
        }
    }

    /// Turns an item (degrees about X, then Y, then Z). A rotation that is not a number is
    /// ignored. One undo step.
    pub fn set_rotation(&mut self, id: ItemId, rotation: [f64; 3]) {
        if rotation.iter().all(|c| c.is_finite()) {
            self.change(id, |item| item.rotation = rotation);
        }
    }

    /// Sets the density along the part's stock history. One undo step.
    pub fn set_density(&mut self, id: ItemId, density: f64) -> bool {
        if !density.is_finite() || density <= 0.
            || !self.item(id).is_some_and(|i| i.is_body() && i.density != density) {
            return false;
        }
        let mut head = id;
        while let Some(parent) = self.parent_of(head).and_then(|id| self.item(id)).filter(|i| i.stock_input() == Some(head)) {
            head = parent.id;
        }
        self.record();
        let mut next = Some(head);
        while let Some(id) = next {
            let item = &mut self.items[self.index.locations[&id]];
            item.density = density;
            next = item.stock_input();
        }
        self.changed();
        true
    }

    pub fn set_color(&mut self, id: ItemId, color: [u8; 3]) {
        self.change(id, |item| item.color = color);
    }

    /// Sets the visibility flag. It is used while the item is a root. One undo step.
    pub fn set_visible(&mut self, id: ItemId, visible: bool) {
        self.change(id, |item| item.visible = visible);
    }

    /// Everything between begin_group and end_group is one undo step (a drag). Nothing changed:
    /// nothing recorded. Groups may nest; the outermost one is the step.
    pub fn begin_group(&mut self) {
        self.groups += 1;
    }

    /// Closes the group opened by the matching [`Document::begin_group`].
    pub fn end_group(&mut self) {
        if self.groups > 1 {
            self.groups -= 1;
        } else {
            self.close_groups();
        }
    }

    /// Whether [`Document::undo`] would change anything.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || self.group_changed()
    }

    /// Whether [`Document::redo`] would change anything.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty() && !self.group_changed()
    }

    /// A mark in the history: Undo and Redo can be kept to the steps made after it (an open
    /// sketch keeps them to its own edits, N-093).
    pub fn history_mark(&self) -> u64 {
        self.steps_made
    }

    /// Whether the next Undo takes back a step made after `mark`.
    pub fn can_undo_after(&self, mark: u64) -> bool {
        self.group_changed() || self.undo.back().is_some_and(|step| step.serial > mark)
    }

    /// Whether steps made after `mark` were let go at the history's limit (N-095): then the
    /// sketch opened at `mark` cannot be brought back by Undo.
    pub fn history_forgot_after(&self, mark: u64) -> bool {
        self.steps_forgotten > mark
    }

    /// Whether the next Redo does again a step made after `mark`.
    pub fn can_redo_after(&self, mark: u64) -> bool {
        !self.group_changed() && self.redo.last().is_some_and(|step| step.serial > mark)
    }

    /// What the next Undo or Redo changes, including grouped edits and feature trees.
    pub fn undo_description(&self) -> Option<String> {
        let step = self.group_start.as_ref().filter(|_| self.group_changed()).or_else(|| self.undo.back())?;
        step.name.clone().or_else(|| describe_edit(&step.items, &self.items))
    }

    pub fn redo_description(&self) -> Option<String> {
        let step = self.redo.last()?;
        step.name.clone().or_else(|| describe_edit(&self.items, &step.items))
    }

    fn name_last_edit(&mut self, name: &str) {
        if let Some(step) = self.group_start.as_mut().or_else(|| self.undo.back_mut()) {
            step.name = Some(name.into());
        }
    }

    /// Takes back the last step; false when there is none. A group still open is closed first.
    pub fn undo(&mut self) -> bool {
        self.close_groups();
        let Some(mut step) = self.undo.pop_back() else { return false };
        std::mem::swap(&mut self.items, &mut step.items);
        let observed = std::mem::replace(&mut step.legacy_picks, std::mem::take(&mut self.legacy_picks));
        if step.before != step.after { self.selection.clone_from(&step.before); }
        self.awaiting_selection = false;
        self.structure_changed();
        self.legacy_picks = observed;
        for m in step.motions.iter().rev() { self.note_sketch_motion(m, true); }
        self.note_revolved_history(&step.items);
        self.redo.push(step);
        true
    }

    /// Does the last undone step again; false when there is none. A group still open is closed first.
    pub fn redo(&mut self) -> bool {
        self.close_groups();
        let Some(mut step) = self.redo.pop() else { return false };
        std::mem::swap(&mut self.items, &mut step.items);
        let observed = std::mem::replace(&mut step.legacy_picks, std::mem::take(&mut self.legacy_picks));
        if step.before != step.after { self.selection.clone_from(&step.after); }
        self.awaiting_selection = false;
        self.structure_changed();
        self.legacy_picks = observed;
        for m in &step.motions { self.note_sketch_motion(m, false); }
        self.note_revolved_history(&step.items);
        self.undo.push_back(step);
        true
    }

    /// Remember the item selection accompanying an edit without creating a history step.
    pub fn remember_selection(&mut self, ids: &[ItemId]) {
        self.remember_rows(ids, &HashSet::new());
    }

    /// A heading and its top feature address the same root but have different Delete targets.
    pub fn remember_rows(&mut self, ids: &[ItemId], headings: &HashSet<ItemId>) {
        if self.selection.ids != ids { self.selection.ids = ids.to_vec(); }
        if &self.selection.headings != headings { self.selection.headings.clone_from(headings); }
        if self.awaiting_selection {
            if let Some(step) = self.group_start.as_mut().or_else(|| self.undo.back_mut()) {
                step.after.clone_from(&self.selection);
            }
            self.awaiting_selection = false;
        }
    }

    pub fn history_selection(&self) -> &[ItemId] {
        &self.selection.ids
    }

    pub fn history_headings(&self) -> &HashSet<ItemId> {
        &self.selection.headings
    }

    /// Informational warning about fields a subsequent save will discard.
    pub fn unknown_fields(&self) -> Option<&str> { self.unknown_fields.as_deref() }

    /// Repairs made while opening this document. A successful save acknowledges them.
    pub fn open_notes(&self) -> &[String] {
        &self.open_notes
    }

    /// A report for this revision, independent of whether the feature has rebuilt yet.
    pub fn revolve_notices(&self) -> &[(ItemId, &'static str)] {
        &self.revolve_notices
    }

    /// Temporary anchors that moved during a successful dimension edit in this revision.
    pub fn sketch_motion_notices(&self) -> &[String] {
        &self.sketch_motion_notices
    }

    fn sketch_motion(&self, id: ItemId, old: &Sketch, new: &Sketch) -> Option<SketchMotion> {
        let (dimension, anchors) = new.dimension_movement(old)?;
        let resized_bore = self.parent_of(id).and_then(|id| {
            let Kind::Revolve { axis, .. } = self.item(id).filter(|item| !item.suppressed)?.kind else { return None };
            let before = old.axis_line(old.named_axis(axis)).ok()?;
            let after = new.axis_line(new.named_axis(axis)).ok()?;
            if before.into_iter().zip(after).all(|(a, b)|
                (a[0] - b[0]).hypot(a[1] - b[1]) <= solid_engine::SMALLEST_LENGTH) { return None; }
            let a = old.profile().revolve_inner_radius(old.plane, before)?;
            let b = new.profile().revolve_inner_radius(new.plane, after)?;
            let tolerance = solid_engine::SMALLEST_LENGTH;
            (a > tolerance && b > tolerance && (a - b).abs() > tolerance).then_some(id)
        });
        Some(SketchMotion { dimension, anchors, bore: resized_bore })
    }

    fn record_sketch_motion(&mut self, motion: SketchMotion) {
        self.note_sketch_motion(&motion, false);
        if let Some(step) = self.group_start.as_mut().or_else(|| self.undo.back_mut()) {
            step.motions.push(motion);
        }
    }

    fn note_sketch_motion(&mut self, motion: &SketchMotion, undo: bool) {
        let dimension = &motion.dimension;
        for (name, distance, could_hold) in &motion.anchors {
            self.sketch_motion_notices.push(if undo {
                format!("{name} moved back {distance} mm when {dimension} was restored.")
            } else if *could_hold {
                format!("{name} moved {distance} mm to make room for {dimension}. Fix it to hold it.")
            } else {
                format!("{name} moved {distance} mm to make room for {dimension}.")
            });
        }
        if let Some(id) = motion.bore {
            self.revolve_notices.push((id, if undo { "The centreline moved back. The previous bore size was restored" }
                else { "The centreline moved. This revolve's bore changed size" }));
        }
    }

    fn note_revolve(&mut self, id: ItemId, before: bool) {
        if let Some(after) = self.revolve_touching(id) { self.note_revolve_change(id, before, after); }
    }

    fn note_revolve_change(&mut self, id: ItemId, before: bool, after: bool) {
        let message = match (before, after) {
            (true, false) => "The profile moved off the axis. This revolve now has a bore",
            (false, true) => "The profile reaches the axis. This revolve no longer has a bore",
            _ => return,
        };
        self.revolve_notices.push((id, message));
    }

    /// Observe the evaluated sketch for Revolves driven by part references.
    /// The first evaluated build establishes a baseline. Repeated replies do not repeat a notice.
    pub fn observe_referenced_revolves(&mut self, mesh: &solid_engine::Mesh, rolled: &HashSet<ItemId>) {
        for &(id, touching) in mesh.referenced_revolves() {
            if rolled.contains(&id) || !self.item(id).is_some_and(|item|
                !item.suppressed && matches!(item.kind, Kind::Revolve { .. })) { continue; }
            if let Some(previous) = self.referenced_revolves.insert(id, touching) {
                self.note_revolve_change(id, previous, touching);
            }
        }
    }

    fn note_revolved_history(&mut self, previous: &[Item]) {
        let prior: HashMap<_, _> = previous.iter().map(|i| (i.id, i)).collect();
        let changed: Vec<_> = self.items.iter().filter_map(|feature| {
            let Kind::Revolve { sketch, axis, .. } = feature.kind else { return None };
            let before = prior.get(&feature.id).filter(|item| !item.suppressed)?;
            let Kind::Revolve { sketch: old_sketch, axis: old_axis, .. } = before.kind else { return None };
            let old = prior.get(&old_sketch)?.sketch()?;
            if old_axis == axis && self.item(sketch).and_then(Item::sketch) == Some(old) { return None; }
            Some((feature.id, Self::profile_touches_axis(old, old_axis)?))
        }).collect();
        for (id, before) in changed { self.note_revolve(id, before); }
    }

    /// Apply a successful background save only to the revision that supplied its bytes.
    pub fn acknowledge_save(&mut self, revision: u64) {
        if self.revision == revision { self.mark_saved(); }
    }

    /// Notes that the items are now what the file holds.
    pub(crate) fn mark_saved(&mut self) {
        if self.is_modified() {
            self.original_hole_rows.clear();
            self.original_file = None;
        }
        self.recovered = false;
        self.open_notes.clear();
        self.unknown_fields = None;
        self.saved = self.items.clone();
    }

    /// Edits the item `id` and records the step, unless the edit leaves it as it was.
    fn change(&mut self, id: ItemId, edit: impl FnOnce(&mut Item)) -> bool {
        let Some(&index) = self.index.locations.get(&id) else { return false };
        let mut item = self.items[index].clone();
        edit(&mut item);
        if item != self.items[index] {
            self.record();
            let old = &self.items[index];
            let structural = std::mem::discriminant(&old.kind) != std::mem::discriminant(&item.kind)
                || !old.input_ids().eq(item.input_ids());
            let revolve = match (&old.kind, &item.kind) {
                (Kind::Sketch(a), Kind::Sketch(b)) if a != b => self.parent_of(id),
                (Kind::Revolve { axis: a, .. }, Kind::Revolve { axis: b, .. }) if a != b => Some(id),
                _ => None,
            };
            let touching = revolve.and_then(|feature| self.revolve_touching(feature).map(|before| (feature, before)));
            self.next_id = self.next_id.max(item.highest_item_id().saturating_add(1));
            self.items[index] = item;
            if structural {
                self.structure_changed();
            } else {
                let since = self.local_edits.filter(|r| r.0 == id).map_or(self.revision, |r| r.1);
                if !self.changed() { self.local_edits = Some((id, since)); }
            }
            if let Some((feature, before)) = touching { self.note_revolve(feature, before); }
            return true;
        }
        false
    }

    /// Call before changing the items: keeps what they were, as an undo step or for the open group.
    fn record(&mut self) {
        self.awaiting_selection = true;
        if self.group_start.is_none() {
            let step = HistoryStep { motions: Vec::new(), serial: 0, legacy_picks: self.legacy_picks.clone(), name: None, items: self.items.clone(), before: self.selection.clone(), after: self.selection.clone() };
            if self.groups == 0 { self.step(step); } else { self.group_start = Some(step); }
        }
    }

    fn reindex(&mut self) { self.index = ItemIndex::new(&self.items); }

    fn structure_changed(&mut self) {
        self.reindex();
        self.changed();
    }

    /// Call after changing the items.
    fn changed(&mut self) -> bool {
        let adopted = self.adopt_observed_picks();
        self.part_labels.take();
        self.revision = next_revision();
        self.local_edits = None;
        self.revolve_notices.clear();
        self.sketch_motion_notices.clear();
        adopted
    }

    /// A sketch edit cannot change the support below it. Any edit elsewhere, including
    /// Undo or a grouped tree change, invalidates this guarantee.
    pub fn only_item_edited_since(&self, id: ItemId, revision: u64) -> bool {
        revision == self.revision || self.local_edits.is_some_and(|(item, since)|
            item == id && (since..=self.revision).contains(&revision))
    }

    /// A new undo step back to `before`. Whatever was undone can no longer be redone.
    fn step(&mut self, mut before: HistoryStep) {
        self.steps_made += 1;
        before.serial = self.steps_made;
        self.undo.push_back(before);
        if self.undo.len() > HISTORY {
            if let Some(gone) = self.undo.pop_front() { self.steps_forgotten = gone.serial; }
        }
        self.redo.clear();
    }

    /// Whether the open group has changed anything so far.
    fn group_changed(&self) -> bool {
        self.group_start.as_ref().is_some_and(|before| before.items != self.items)
    }

    /// Closes every open group; what they changed, if anything, becomes one undo step.
    fn close_groups(&mut self) {
        self.groups = 0;
        if let Some(before) = self.group_start.take() {
            if before.items != self.items {
                self.step(before);
            } else {
                self.awaiting_selection = false;
            }
        }
    }

    /// The number for the next "<kind> <number>" name: one more than the largest in use.
    fn next_number(&self, kind_name: &str) -> u64 {
        Self::free_number(kind_name, self.items.iter())
    }

    fn free_number<'a>(kind_name: &str, items: impl Iterator<Item = &'a Item>) -> u64 {
        // A heading a person gave counts too: a new row's name never equals it (review I3, 12).
        let number = |name: &str| name.trim().strip_prefix(kind_name)?.strip_prefix(' ')?.parse::<u64>().ok();
        let used: HashSet<_> = items.flat_map(|item| [Some(item.name.as_str()), item.part_name.as_deref()])
            .flatten().filter_map(number).collect();
        used.iter()
            .max()
            .copied()
            .unwrap_or(0)
            .checked_add(1)
            .unwrap_or_else(|| (1..).find(|n| !used.contains(n)).unwrap())
    }

    /// A rough bounding box in the parent's frame, for placing new shapes beside existing roots.
    fn placed_bounds(&self, item: &Item) -> [[f64; 3]; 2] {
        let bounds = match &item.kind {
            Kind::Imported(source) => source.bounds(),
            Kind::Sketch(_) | Kind::Plane(_) => [[0.; 3]; 2],
            Kind::Extrude { sketch, height, both, draft } => {
                let [lo, hi] = self.feature_bounds(*sketch, Some((*height, *both)), None);
                // Kernel offset miters are clamped to four times the wall inset.
                let margin = 4. * (height.abs() * (-draft.to_radians().tan()).max(0.));
                [lo.map(|v| v - margin), hi.map(|v| v + margin)]
            }
            Kind::Rib { source, .. } => self.placed_bounds(self.item(*source).expect("a rib owns its stock")),
            Kind::Sweep { profile, path } => self.section(*profile).zip(self.rail(*path).ok())
                .and_then(|(section, path)| solid_engine::sweep_bounds(&section, &path)).unwrap_or([[0.; 3]; 2]),
            Kind::Loft { sections } => sections.iter().map(|&id| self.feature_bounds(id, Some((0., false)), None))
                .reduce(|[a,b], [c,d]| [std::array::from_fn(|i| a[i].min(c[i])), std::array::from_fn(|i| b[i].max(d[i]))])
                .unwrap_or([[0.; 3]; 2]),
            Kind::Revolve { sketch, axis, .. } => self.feature_bounds(*sketch, None, *axis),
            Kind::Shape(shape) => {
                let half = shape.half_extents();
                [half.map(|extent| -extent), half]
            }
            Kind::Fillet { source, .. }
            | Kind::Chamfer { source, .. }
            | Kind::Shell { source, .. }
            | Kind::Hole { source, .. } => {
                self.placed_bounds(self.item(*source).expect("a modifier owns its source"))
            }
            Kind::Pattern { source, whole_body: false, .. } | Kind::Mirror { source, whole_body: false, .. }
                if self.item(*source).is_some_and(|i| i.kind.repeatable()) => {
                self.feature_repeat_bounds(item)
            }
            Kind::Pattern { source, pattern, .. } => {
                let bounds = self.placed_bounds(self.item(*source).expect("a pattern owns its source"));
                if item.suppressed { bounds } else { pattern.bounds(bounds) }
            }
            Kind::Mirror { source, plane, offset, keep, .. } => {
                let bounds = self.placed_bounds(self.item(*source).expect("a mirror owns its source"));
                if item.suppressed { bounds } else { patterns::mirror_bounds(bounds, *plane, *offset, *keep) }
            }
            Kind::Combine { mode, .. } => {
                let mut inputs = self.inputs_of(item.id).into_iter();
                // A cut or intersection cannot extend beyond its base.
                let mut bounds = self.placed_bounds(inputs.next().expect("a combination has a base"));
                if *mode == CombineMode::Union && !item.suppressed {
                    for input in inputs {
                        let [min, max] = self.placed_bounds(input);
                        for axis in 0..3 {
                            bounds[0][axis] = bounds[0][axis].min(min[axis]);
                            bounds[1][axis] = bounds[1][axis].max(max[axis]);
                        }
                    }
                }
                bounds
            }
        };
        transform_bounds(item.position, item.rotation, bounds)
    }
}

fn transform_bounds(position: [f64; 3], rotation: [f64; 3], [min, max]: [[f64; 3]; 2]) -> [[f64; 3]; 2] {
    let placement = placement_matrix(position, rotation);
    let side = |positive: [f64; 3], negative: [f64; 3]| {
        placement.map(|row| {
            let extent = (0..3)
                .map(|axis| {
                    let scale = row[axis];
                    if scale > 0.0 {
                        scale * positive[axis]
                    } else if scale < 0.0 {
                        scale * negative[axis]
                    } else {
                        0.0
                    }
                })
                .sum::<f64>();
            extent + row[3]
        })
    };
    [side(min, max), side(max, min)]
}

/// A row of the tree, for the one check of its name: a part's heading (by the part's root)
/// or an item's row.
/// A heading is known by its part's stock, which keeps its identity when a Boolean over the
/// part is made or removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RowName {
    Heading(ItemId),
    Item(ItemId),
}

/// The two ways a command can shorten the item list. In a splice the
/// caller replaces the row with its placed source immediately afterwards.
#[derive(Clone, Copy)]
enum Removal<'a> {
    Splice { row: ItemId, source: ItemId },
    Delete(&'a HashSet<ItemId>),
}

/// Exercise the common primitive directly, outside any existing command.
#[cfg(test)]
mod a_way_not_yet_written {
    use super::*;
    use solid_engine::{Engine, MeshEngine, Outline, Plane};

    #[test]
    fn a_row_taken_out_by_a_way_not_yet_written_keeps_its_copys_words() {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
        let stock = d.extrude(s, 20.).unwrap();
        let row = d.pattern(stock, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 2 }).unwrap();
        let m = MeshEngine::new().build(&d.tagged_solid_of(row).unwrap()).unwrap();
        let mut pick = m.edge_name(m.edge_at([35., 0., 20.]).expect("the copy's edge") as usize).expect("a named edge");
        pick.description = "words saved long ago".into();
        let chamfer = d.chamfer(row, 0.5, vec![[35., 0., 20.]]).unwrap();
        d.set_pick_names(chamfer, vec![Some(pick)]);
        d.rename_row(row, "Locating lugs").unwrap();
        d.record();
        d.take_rows_out(Removal::Delete(&HashSet::from([row])));
        for item in &mut d.items {
            for input in item.input_ids_mut() { if *input == row { *input = stock; } }
        }
        d.structure_changed();
        assert!(d.item(row).is_none());
        let kept = d.item(chamfer).unwrap().pick_names[0].as_ref().unwrap();
        assert_eq!(kept.description, "Extrude 1, copy 2 of Locating lugs (removed) edge (Line 2 / end)");
        assert_eq!(d.pick_description(kept), "Extrude 1, copy 2 of Locating lugs (removed) edge (Line 2 / end)");
    }
}
