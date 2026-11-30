//! The document: its items, the edits on them, and undo/redo.

use crate::shape::{Shape, ShapeKind};
use solid_engine::placement_matrix;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};

/// Names an item for as long as its document lives. Never reused within a document.
pub type ItemId = u64;

/// One body of the document.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Names the item in its document; never changes.
    pub id: ItemId,
    /// What the person calls it.
    pub name: String,
    /// What it is, and its sizes.
    pub shape: Shape,
    /// Where the shape's centre is (mm).
    pub position: [f64; 3],
    /// Degrees about X, then Y, then Z.
    pub rotation: [f64; 3],
    /// Red, green, blue.
    pub color: [u8; 3],
    /// Whether it is shown.
    pub visible: bool,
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

    /// The items, in the order they were added.
    pub fn items(&self) -> &[Item] {
        &self.items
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
        let right = self.items.iter().map(|item| item.position[0] + world_half_extents(item)[0]).reduce(f64::max);
        let x = right.map_or(0.0, |right| right + GAP + half[0]);
        let id = self.next_id;
        let item = Item {
            id,
            name: format!("{} {}", shape.kind_name(), self.next_number(shape.kind_name())),
            shape,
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

    /// Removes the items with these ids. One undo step.
    pub fn remove(&mut self, ids: &[ItemId]) {
        if self.items.iter().any(|item| ids.contains(&item.id)) {
            self.record();
            self.items.retain(|item| !ids.contains(&item.id));
            self.changed();
        }
    }

    /// Copies the items with these ids, each 20 mm along X and Z from its original and named
    /// "<name> copy". Returns the copies' ids, in the order of `ids`. One undo step.
    pub fn duplicate(&mut self, ids: &[ItemId]) -> Vec<ItemId> {
        let mut copies: Vec<Item> = ids.iter().filter_map(|id| self.item(*id).cloned()).collect();
        if copies.is_empty() {
            return Vec::new();
        }
        self.record();
        for copy in &mut copies {
            copy.id = self.next_id;
            self.next_id = self.next_id.saturating_add(1);
            copy.name.push_str(" copy");
            copy.position[0] += GAP;
            copy.position[2] += GAP;
        }
        let new_ids = copies.iter().map(|copy| copy.id).collect();
        self.items.extend(copies);
        self.changed();
        new_ids
    }

    /// Renames an item. One undo step.
    pub fn rename(&mut self, id: ItemId, name: &str) {
        self.change(id, |item| item.name = name.to_string());
    }

    /// Gives an item another shape or other sizes. A shape that is not a solid (a size that is
    /// zero, negative or not a number; a torus tube as wide as its radius) is ignored. One undo step.
    pub fn set_shape(&mut self, id: ItemId, shape: Shape) {
        if shape.is_valid() {
            self.change(id, |item| item.shape = shape);
        }
    }

    /// Moves an item's centre. A position that is not a number is ignored. One undo step.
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

    /// Shows or hides an item. One undo step.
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
}

/// Half the extent along X, Y, Z of the box around an item as it is turned.
fn world_half_extents(item: &Item) -> [f64; 3] {
    let turn = placement_matrix([0.0; 3], item.rotation);
    let half = item.shape.half_extents();
    std::array::from_fn(|row| (0..3).map(|axis| turn[row][axis].abs() * half[axis]).sum())
}
