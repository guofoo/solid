//! The document: its items, the edits on them, and undo/redo.

use crate::shape::{Shape, ShapeKind};
use solid_engine::{placement_matrix, BoolMode, Solid};
use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};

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
    Shape(Shape),
    /// The first input is the base. The others are applied to it in order.
    Combine { mode: CombineMode, inputs: Vec<ItemId> },
}

/// One root body or an input to a combination.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Names the item in its document; never changes.
    pub id: ItemId,
    /// What the person calls it.
    pub name: String,
    /// A primitive's shape or a combination's operation and inputs.
    pub kind: Kind,
    /// The item's origin (mm), in its parent's frame for an input.
    pub position: [f64; 3],
    /// Degrees about X, then Y, then Z, in the same frame as `position`.
    pub rotation: [f64; 3],
    /// Red, green, blue.
    pub color: [u8; 3],
    /// Whether a root is shown. Inputs always participate in their combination.
    pub visible: bool,
}

impl Item {
    /// The primitive shape, if this item is a primitive.
    pub fn shape(&self) -> Option<&Shape> {
        match &self.kind {
            Kind::Shape(shape) => Some(shape),
            Kind::Combine { .. } => None,
        }
    }

    pub(crate) fn input_ids(&self) -> &[ItemId] {
        match &self.kind {
            Kind::Shape(_) => &[],
            Kind::Combine { inputs, .. } => inputs,
        }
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
const HISTORY: usize = 200;

/// Revisions are handed out across all documents, so a new or opened document never shows a
/// revision that an earlier one had.
fn next_revision() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// An ordered list of items with undo and redo. Every change goes through a method.
pub struct Document {
    pub(crate) items: Vec<Item>,
    next_id: ItemId,
    revision: u64,
    /// The items as last saved or opened (or none, when new).
    saved: Vec<Item>,
    /// The items before each undoable step, oldest first.
    undo: VecDeque<Vec<Item>>,
    /// The items before each undone step, most recently undone last.
    redo: Vec<Vec<Item>>,
    /// How many groups are open.
    groups: usize,
    /// The items before the first change in the open group.
    group_start: Option<Vec<Item>>,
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
        let next_id = items.iter().map(|item| item.id.saturating_add(1)).fold(next_id, ItemId::max);
        Document { saved: items.clone(), items, next_id, revision: next_revision(), undo: VecDeque::new(), redo: Vec::new(), groups: 0, group_start: None }
    }

    /// The id the next new item gets.
    pub(crate) fn next_id(&self) -> ItemId {
        self.next_id
    }

    /// All items, including combination inputs, in document order.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Items that no combination uses, in document order.
    pub fn roots(&self) -> Vec<&Item> {
        let inputs: HashSet<_> = self.items.iter().flat_map(Item::input_ids).copied().collect();
        self.items.iter().filter(|item| !inputs.contains(&item.id)).collect()
    }

    /// The combination that directly uses this input, if any.
    pub fn parent_of(&self, id: ItemId) -> Option<ItemId> {
        self.items.iter().find(|item| item.input_ids().contains(&id)).map(|item| item.id)
    }

    /// The direct inputs of a combination, base first. Empty for a shape or a missing id.
    pub fn inputs_of(&self, id: ItemId) -> Vec<&Item> {
        self.item(id).into_iter().flat_map(Item::input_ids).filter_map(|id| self.item(*id)).collect()
    }

    /// Combines at least two distinct roots, with the first as the base. One undo step.
    pub fn combine(&mut self, mode: CombineMode, ids: &[ItemId]) -> Option<ItemId> {
        let [base, _, ..] = ids else { return None };
        let mut roots: HashSet<_> = self.roots().into_iter().map(|item| item.id).collect();
        if !ids.iter().all(|id| roots.remove(id)) {
            return None;
        }
        let (label, _) = mode.describe();
        let id = self.next_id;
        let item = Item {
            id,
            name: format!("{label} {}", self.next_number(label)),
            kind: Kind::Combine { mode, inputs: ids.to_vec() },
            position: [0.0; 3],
            rotation: [0.0; 3],
            color: self.item(*base)?.color,
            visible: true,
        };
        self.record();
        self.next_id = id.saturating_add(1);
        self.items.push(item);
        self.changed();
        Some(id)
    }

    /// The solid in the item's own frame, with any input placements included.
    pub fn solid_of(&self, id: ItemId) -> Option<Solid> {
        self.solid(self.item(id)?)
    }

    fn solid(&self, item: &Item) -> Option<Solid> {
        match &item.kind {
            Kind::Shape(shape) => Some(shape.to_solid()),
            Kind::Combine { mode, inputs } => {
                let mode = match mode {
                    CombineMode::Union => BoolMode::Union,
                    CombineMode::Cut => BoolMode::Difference,
                    CombineMode::Intersect => BoolMode::Intersection,
                };
                let (base, tools) = inputs.split_first()?;
                let place = |id: &ItemId| {
                    let item = self.item(*id)?;
                    Some(Solid::Placed {
                        solid: Box::new(self.solid(item)?),
                        position: item.position,
                        rotation: item.rotation,
                    })
                };
                let a = Box::new(place(base)?);
                let tools = tools.iter().map(place).collect::<Option<Vec<_>>>()?;
                Some(Solid::Boolean { mode, a, tools })
            }
        }
    }

    /// The exact volume of a primitive, in mm³. Use the built mesh for a combination.
    pub fn volume_of(&self, id: ItemId) -> Option<f64> {
        Some(self.item(id)?.shape()?.volume())
    }

    /// The item with this id, if the document has it.
    pub fn item(&self, id: ItemId) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }

    /// Increases on every change, including undo and redo. No two documents in one run of the
    /// program share a revision, so it also tells a new or opened document from the one before.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Changed since new, open or save: the items differ from what was saved (or from none).
    pub fn is_modified(&self) -> bool {
        self.items != self.saved
    }

    /// Adds a `kind` at its default size, resting on the ground to the right of everything else.
    /// One undo step.
    pub fn add(&mut self, kind: ShapeKind) -> ItemId {
        let shape = Shape::default_of(kind);
        let half = shape.half_extents();
        let right = self.roots().into_iter().map(|item| self.placed_bounds(item)[1][0]).reduce(f64::max);
        let x = right.map_or(0.0, |right| right + GAP + half[0]);
        let id = self.next_id;
        let item = Item {
            id,
            name: format!("{} {}", shape.kind_name(), self.next_number(shape.kind_name())),
            kind: Kind::Shape(shape),
            position: [if x.is_finite() { x } else { 0.0 }, half[1], 0.0],
            rotation: [0.0; 3],
            color: PALETTE[(id.wrapping_sub(1) % PALETTE.len() as u64) as usize],
            visible: true,
        };
        self.record();
        self.next_id = id.saturating_add(1);
        self.items.push(item);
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
                let inputs = parent.input_ids();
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
        if removed.is_empty() {
            return Vec::new();
        }
        self.record();
        self.items.retain_mut(|item| {
            if removed.contains(&item.id) {
                return false;
            }
            if let Kind::Combine { inputs, .. } = &mut item.kind {
                inputs.retain(|id| !removed.contains(id));
            }
            true
        });
        self.changed();
        ids.iter().copied().filter(|id| removed.remove(id)).collect()
    }

    /// Copies the roots with these ids and their subtrees. Each copied root is 20 mm along X and
    /// Z from its original and named "<name> copy". Returns the new roots' ids in request order.
    /// One undo step.
    pub fn duplicate(&mut self, ids: &[ItemId]) -> Vec<ItemId> {
        let mut copies = Vec::new();
        let mut new_roots = Vec::new();
        let mut next_id = self.next_id;
        for id in ids.iter().copied().filter(|id| self.parent_of(*id).is_none()) {
            let Some(mut copy) = self.item(id).cloned() else { continue };
            copy.name.push_str(" copy");
            copy.position[0] += GAP;
            copy.position[2] += GAP;
            new_roots.push(self.copy_subtree(copy, &mut next_id, &mut copies));
        }
        if !copies.is_empty() {
            self.record();
            self.next_id = next_id;
            self.items.extend(copies);
            self.changed();
        }
        new_roots
    }

    fn copy_subtree(&self, mut copy: Item, next_id: &mut ItemId, copies: &mut Vec<Item>) -> ItemId {
        if let Kind::Combine { inputs, .. } = &mut copy.kind {
            for id in inputs {
                let input = self.item(*id).expect("a combination's input exists").clone();
                *id = self.copy_subtree(input, next_id, copies);
            }
        }
        let id = *next_id;
        copy.id = id;
        *next_id = id.saturating_add(1);
        copies.push(copy);
        id
    }

    /// Renames an item. One undo step.
    pub fn rename(&mut self, id: ItemId, name: &str) {
        self.change(id, |item| item.name = name.to_string());
    }

    /// Gives a primitive another shape or other sizes. Invalid shapes and combinations are
    /// ignored. One undo step.
    pub fn set_shape(&mut self, id: ItemId, shape: Shape) {
        if shape.is_valid() {
            self.change(id, |item| {
                if let Kind::Shape(old) = &mut item.kind {
                    *old = shape;
                }
            });
        }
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

    /// Recolours an item. One undo step.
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

    /// Takes back the last step; false when there is none. A group still open is closed first.
    pub fn undo(&mut self) -> bool {
        self.close_groups();
        let Some(before) = self.undo.pop_back() else { return false };
        self.redo.push(std::mem::replace(&mut self.items, before));
        self.changed();
        true
    }

    /// Does the last undone step again; false when there is none. A group still open is closed first.
    pub fn redo(&mut self) -> bool {
        self.close_groups();
        let Some(after) = self.redo.pop() else { return false };
        self.undo.push_back(std::mem::replace(&mut self.items, after));
        self.changed();
        true
    }

    /// Notes that the items are now what the file holds.
    pub(crate) fn mark_saved(&mut self) {
        self.saved = self.items.clone();
    }

    /// Edits the item `id` and records the step, unless the edit leaves it as it was.
    fn change(&mut self, id: ItemId, edit: impl FnOnce(&mut Item)) {
        let Some(index) = self.items.iter().position(|item| item.id == id) else { return };
        let mut item = self.items[index].clone();
        edit(&mut item);
        if item != self.items[index] {
            self.record();
            self.items[index] = item;
            self.changed();
        }
    }

    /// Call before changing the items: keeps what they were, as an undo step or for the open group.
    fn record(&mut self) {
        if self.groups == 0 {
            self.step(self.items.clone());
        } else if self.group_start.is_none() {
            self.group_start = Some(self.items.clone());
        }
    }

    /// Call after changing the items.
    fn changed(&mut self) {
        self.revision = next_revision();
    }

    /// A new undo step back to `before`. Whatever was undone can no longer be redone.
    fn step(&mut self, before: Vec<Item>) {
        self.undo.push_back(before);
        if self.undo.len() > HISTORY {
            self.undo.pop_front();
        }
        self.redo.clear();
    }

    /// Whether the open group has changed anything so far.
    fn group_changed(&self) -> bool {
        self.group_start.as_ref().is_some_and(|before| *before != self.items)
    }

    /// Closes every open group; what they changed, if anything, becomes one undo step.
    fn close_groups(&mut self) {
        self.groups = 0;
        if let Some(before) = self.group_start.take() {
            if before != self.items {
                self.step(before);
            }
        }
    }

    /// The number for the next "<kind> <number>" name: one more than the largest in use.
    fn next_number(&self, kind_name: &str) -> u64 {
        let number = |item: &Item| item.name.strip_prefix(kind_name)?.strip_prefix(' ')?.parse::<u64>().ok();
        self.items.iter().filter_map(number).max().map_or(1, |n| n.saturating_add(1))
    }

    /// A rough bounding box in the parent's frame, for placing new shapes beside existing roots.
    fn placed_bounds(&self, item: &Item) -> [[f64; 3]; 2] {
        let [min, max] = match &item.kind {
            Kind::Shape(shape) => {
                let half = shape.half_extents();
                [half.map(|extent| -extent), half]
            }
            Kind::Combine { mode, .. } => {
                let mut inputs = self.inputs_of(item.id).into_iter();
                // A cut or intersection cannot extend beyond its base.
                let mut bounds = self.placed_bounds(inputs.next().expect("a combination has a base"));
                if *mode == CombineMode::Union {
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
        let placement = placement_matrix(item.position, item.rotation);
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
}
