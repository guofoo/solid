//! copysay1, round 2 (N-397): when a repeat leaves while a pick on one of its copies stays, the
//! words kept for that pick are the one maker's, with the repeat's kind and name as they are at
//! that moment. A file that arrives with the repeat already gone keeps its words as saved.
//!
//! The table: the closed list of ways a repeat leaves with such a pick staying ([`Way`]), by every
//! kind of row that holds a saved pick ([`Holder`]), by two repeats (a grid of 2 by 2 and a kept
//! Mirror, each repeating an Extrude whole), by three states of the saved words ([`Saved`]): as
//! the maker says them, as an earlier version saved them, and with the repeat renamed since. Each
//! is read after the removal, after Undo, after Redo and after a save and reopen, the notice and
//! the words Properties is fed, against sentences typed here.
use solid_engine::{Engine, FacePick, MeshEngine, Outline, PickName, Plane, Plane3};
use solid_model::{Axis, CombineMode, Document, ExtrusionEnd, ItemId, Kind, PatternDirection, PatternKind, PlaneFace, PlaneSupport, ReferencePlane};
use std::collections::HashSet;

/// Review BP's first sequence: the sixth read's v0.34.5 file (a 10 x 10 x 20 Extrude in a grid
/// of 2 by 2, a Chamfer on the fourth position's edge, saved with that version's "copy 202"),
/// as the reviewer saved it again unedited (`review-bp-evidence/legacy/before.solid`).
const LEGACY: &str = r#"{
  "format": "solid-document", "version": 34, "units": "mm", "next_id": 6,
  "items": [
    {"id": 1, "name": "Sketch 1",
     "sketch": {"plane": "xy", "next_ids": [5, 5, 5], "points": [{"id": 1, "at": [-5.0, -5.0]}, {"id": 2, "at": [5.0, -5.0]}, {"id": 3, "at": [5.0, 5.0]}, {"id": 4, "at": [-5.0, 5.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}], "outlines": [{"id": 1, "curves": [1, 2, 3, 4], "rectangle": true}]},
     "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0], "color": [138, 160, 186], "visible": true},
    {"id": 3, "name": "Extrude 1", "extrude": {"sketch": 1, "height": 20.0, "both": false, "draft": 0.0},
     "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0], "color": [150, 178, 146], "visible": true},
    {"id": 4, "name": "Linear Pattern 1",
     "pattern": {"source": 3, "type": "linear_grid", "axis": "x", "spacing": 30.0, "count": 2, "second_axis": "y", "second_spacing": 24.0, "second_count": 2},
     "suppressed": false, "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0], "color": [150, 178, 146], "visible": true},
    {"id": 5, "name": "Chamfer 1",
     "pick_names": [{"faces":[{"item":3,"role":"side","curve":2,"parents":[{"item":4,"role":"instance 201","arity":0}]},{"item":3,"role":"top","parents":[{"item":3,"role":"outline 1","arity":0},{"item":4,"role":"instance 201","arity":0}]}],"description":"Extrude 1, copy 202 of Linear Pattern 1 edge (Line 2 / end)","curve_labels":["Line 2",null]}],
     "chamfer": {"source": 4, "size": 1.0, "edges": [[35.0, 24.0, 20.0]]},
     "suppressed": false, "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0], "color": [150, 178, 146], "visible": true}
  ]
}"#;

/// The file of the first sequence as `main` saved it after Remove Feature on the grid (review
/// BP's `legacy-back/part.solid`): a file that arrives with its repeat already gone.
const LEGACY_REMOVED: &str = r#"{
  "format": "solid-document",
  "version": 13,
  "units": "mm",
  "next_id": 6,
  "items": [
    {
      "id": 1,
      "name": "Sketch 1",
      "sketch": {"plane": "xy", "next_ids": [5, 5, 5], "points": [{"id": 1, "at": [-5.0, -5.0]}, {"id": 2, "at": [5.0, -5.0]}, {"id": 3, "at": [5.0, 5.0]}, {"id": 4, "at": [-5.0, 5.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}], "outlines": [{"id": 1, "curves": [1, 2, 3, 4], "rectangle": true}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 3,
      "name": "Extrude 1",
      "extrude": {"sketch": 1, "height": 20.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [150, 178, 146],
      "visible": true
    },
    {
      "id": 5,
      "name": "Chamfer 1",
      "pick_names": [{"faces":[{"item":3,"role":"side","curve":2,"parents":[{"item":4,"role":"instance 201","arity":0}]},{"item":3,"role":"top","parents":[{"item":3,"role":"outline 1","arity":0},{"item":4,"role":"instance 201","arity":0}]}],"description":"Extrude 1, copy 202 of Linear Pattern 1 edge (Line 2 / end)","curve_labels":["Line 2",null],"removed_owners":[[4,"Linear Pattern 1"]]}],
      "chamfer": {"source": 3, "size": 1.0, "edges": [[35.0, 24.0, 20.0]]},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [150, 178, 146],
      "visible": true
    }
  ]
}"#;

/// Review BP's second sequence: the sixth read's Box 60 x 20 x 40 with a Hole at Points 1 and 4,
/// repeated as a feature three times along Z at 8, and a Chamfer on the rim of the third
/// position's bore at Point 4 (`review-bp-evidence/rename/before.solid`).
const RENAME: &str = r#"{
  "format": "solid-document", "version": 33, "units": "mm", "next_id": 6,
  "items": [
    {"id": 1, "name": "Sketch 1",
     "pick_names": [{"faces":[{"item":2,"role":"top"}],"description":"the top of Box 1","curve_labels":[null]}],
     "sketch": {"plane": "xz", "support":{"body":2,"origin":[0.0, 10.0, 0.0],"u":[1.0, 0.0, 0.0],"normal":[0.0, 1.0, 0.0],"separate":false}, "next_ids": [5, 1, 1], "points": [{"id": 1, "at": [-20.0, 0.0]}, {"id": 4, "at": [-10.0, 0.0]}], "curves": [], "constraints": [], "outlines": []},
     "position": [0.0, 20.0, 0.0], "rotation": [0.0, -0.0, 0.0], "color": [138, 160, 186], "visible": true},
    {"id": 2, "name": "Box 1", "shape": {"type": "box", "width": 60.0, "height": 20.0, "depth": 40.0},
     "position": [0.0, 10.0, 0.0], "rotation": [0.0, 0.0, 0.0], "color": [204, 176, 136], "visible": true},
    {"id": 3, "name": "Hole 1", "hole": {"source": 2, "diameter": 4.0, "depth": 6.0, "sketch": 1, "from": "front"},
     "suppressed": false, "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0], "color": [204, 176, 136], "visible": true},
    {"id": 4, "name": "Linear Pattern 1",
     "pattern": {"source": 3, "whole_body": false, "type": "linear", "axis": "z", "spacing": 8.0, "count": 3},
     "suppressed": false, "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0], "color": [204, 176, 136], "visible": true},
    {"id": 5, "name": "Chamfer 1",
     "pick_names": [{"faces":[{"item":2,"role":"top"},{"item":3,"role":"wall","parents":[{"item":3,"role":"instance 4","arity":0},{"item":4,"role":"instance 2","arity":0}]}],"description":"edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall","curve_labels":[null,null]}],
     "chamfer": {"source": 4, "size": 1.0, "edges": [[-12.0, 20.0, 16.0]]},
     "suppressed": false, "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0], "color": [204, 176, 136], "visible": true}
  ]
}"#;

/// Every failure the document's bodies report, as the rows' notices say them.
fn notices(d: &Document) -> String {
    let roots: Vec<ItemId> = d.items().iter().filter(|i| d.parent_of(i.id).is_none() && i.is_body()).map(|i| i.id).collect();
    let mut out = vec![];
    for root in roots {
        let Some(h) = d.build_history(root, &mut MeshEngine::new(), &|| false) else { continue };
        let mut rows: Vec<_> = h.rows.iter().filter_map(|(id, r)| r.reason().map(|s| (*id, s.to_owned()))).collect();
        rows.sort();
        out.extend(rows.into_iter().map(|(_, why)| why));
    }
    out.join(" | ")
}

/// The words of a holder's saved pick, as Properties is fed them.
fn shown(d: &Document, holder: ItemId) -> Option<String> {
    d.item(holder)?.pick_names.iter().flatten().next().map(|p| d.pick_description(p))
}

/// The words stored with a holder's saved pick, as the file keeps them.
fn stored(d: &Document, holder: ItemId) -> Option<String> {
    d.item(holder)?.pick_names.iter().flatten().next().map(|p| p.description.clone())
}

struct Table { cells: usize, faults: Vec<String> }

impl Table {
    fn eq(&mut self, cell: &str, reading: &str, got: Option<String>, want: &str) {
        self.cells += 1;
        if got.as_deref() != Some(want) { self.faults.push(format!("{cell}, {reading}: {got:?}, typed {want:?}")); }
    }
    fn end(self, size: usize) {
        assert_eq!(self.cells, size, "the table's size");
        assert!(self.faults.is_empty(), "{} of {} cells say otherwise:\n{}", self.faults.len(), self.cells, self.faults.join("\n"));
    }
}

fn failure(holder: Holder, pick: &str, part_gone: bool) -> String {
    let gone = format!("{pick} is gone.");
    match holder {
        Holder::Fillet | Holder::Chamfer | Holder::Shell | Holder::Hole =>
            format!("{holder:?} 1: {gone} The saved pick needs a replacement."),
        Holder::Direction => format!("Pattern: {gone} Choose X, Y or Z in Direction, or recreate the pattern with another edge."),
        Holder::MirrorFace => format!("Mirror: {gone} Choose Front, Top or Right in Plane, or recreate the mirror with another face."),
        Holder::UpToFace => format!("Up to Face: {gone} Pick a flat face and set End to Up to Face again."),
        // When the supporting part itself is missing, both rows report
        // the missing support before a face can be looked up.
        Holder::Sketch | Holder::Plane if part_gone => {
            let who = if holder == Holder::Sketch { "Sketch 2" } else { "Plane 1" };
            format!("{who}: {gone} | Extrude 2 waits for Sketch 2, which failed: {who}: {gone}")
        }
        Holder::Sketch => format!("Sketch 2: {gone} Pick a flat face. | Extrude 2 waits for Sketch 2, which failed: {gone} Pick a flat face."),
        Holder::Plane => format!("Plane 1: {gone} Pick a flat face. | Extrude 2 waits for Sketch 2, which failed: Plane 1: {gone} Pick a flat face."),
    }
}

/// Each notice in full, including the reporting row and any waiting row.
fn after_leaving(t: &mut Table, cell: &str, d: &mut Document, holder: ItemId, now: &str, removed: &str, before: &solid_model::Item, way: Way) {
    let gone = failure(Holder::of(&before.kind).unwrap(), removed, way == Way::DeletePart);
    t.eq(cell, "the notice, removed", Some(notices(d)), &gone);
    t.eq(cell, "Properties, removed", shown(d, holder), &removed);

    assert!(d.undo(), "{cell}: Undo");
    t.eq(cell, "the notice, undo", Some(notices(d)), "");
    t.eq(cell, "Properties, undo", shown(d, holder), now);
    t.cells += 1;
    if d.item(holder) != Some(before) { t.faults.push(format!("{cell}: Undo changed the row or its saved words")); }
    assert!(d.redo(), "{cell}: Redo");
    t.eq(cell, "the notice, redo", Some(notices(d)), &gone);
    t.eq(cell, "Properties, redo", shown(d, holder), &removed);
    let back = Document::from_json(&d.to_json()).unwrap();
    t.eq(cell, "the notice, reopened", Some(notices(&back)), &gone);
    t.eq(cell, "Properties, reopened", shown(&back, holder), &removed);
    t.eq(cell, "stored, reopened", stored(&back, holder), removed);
}
const AFTER: usize = 10;

/// The reviewer's two sequences, as cells, and a file that arrives with its repeat already gone.
#[test]
fn review_bps_two_sequences_say_the_copy_as_it_was_called_when_its_repeat_left() {
    let mut t = Table { cells: 0, faults: vec![] };
    // Finding 1: a v0.34.5 file's "copy 202" does not come back when the grid is removed.
    {
        let cell = "review BP finding 1, v0.34.5 grid";
        let mut d = Document::from_json(LEGACY).unwrap();
        let words = "Extrude 1, the copy in row 2, column 2 of Linear Pattern 1 edge (Line 2 / end)";
        t.eq(cell, "standing", shown(&d, 5), words);
        let before = d.item(5).unwrap().clone();
        assert!(d.release(4), "{cell}: Remove Feature on the grid");
        after_leaving(&mut t, cell, &mut d, 5, words, "Extrude 1, the copy in row 2, column 2 of Linear Pattern 1 (removed) edge (Line 2 / end)", &before, Way::RemoveFeature);
    }
    // Finding 2: a repeat renamed since the pick is called by its name at the removal.
    {
        let cell = "review BP finding 2, renamed row";
        let mut d = Document::from_json(RENAME).unwrap();
        d.rename_row(4, "Locating lugs").unwrap();
        let words = "edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs wall";
        t.eq(cell, "standing", shown(&d, 5), words);
        let before = d.item(5).unwrap().clone();
        assert!(d.release(4), "{cell}: Remove Feature on the row");
        after_leaving(&mut t, cell, &mut d, 5, words, "edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs (removed) wall", &before, Way::RemoveFeature);
    }
    // A file that arrives with the repeat already gone (removed by an earlier version) has only
    // its saved words, and they stay as saved, that version's number among them.
    {
        let cell = "a file whose grid an earlier version removed";
        // The same file after `main` removed the grid alone and saved it (review BP's
        // `legacy-back/part.solid`): the grid gone, the words as v0.34.5 saved them.
        let d = Document::from_json(LEGACY_REMOVED).unwrap();
        let old = "Extrude 1, copy 202 of Linear Pattern 1 edge (Line 2 / end)";
        let back = Document::from_json(&d.to_json()).unwrap();
        t.eq(cell, "saved again", stored(&back, 5), old);
        t.eq(cell, "Properties", shown(&d, 5), &format!("{old} (owner removed)"));
        t.eq(cell, "the notice", Some(notices(&d)), &failure(Holder::Chamfer, &format!("{old} (owner removed)"), false));
    }
    t.end(2 * (1 + AFTER) + 3);
}

// BP's second read. In this older file Mirror 1 has left, but there is
// no record of its kind. The other repeat and the Hole can still change.
const FIRST_LOSS: &str = r#"{
  "format": "solid-document",
  "version": 33,
  "units": "mm",
  "next_id": 7,
  "items": [
    {
      "id": 1,
      "name": "Sketch 1",
      "pick_names": [{"faces":[{"item":2,"role":"top"}],"description":"the top of Box 1","curve_labels":[null]}],
      "sketch": {"plane": "xz", "support":{"body":2,"origin":[0.0, 10.0, 0.0],"u":[1.0, 0.0, 0.0],"normal":[0.0, 1.0, 0.0],"separate":false}, "next_ids": [5, 1, 1], "points": [{"id": 1, "at": [-20.0, 0.0]}, {"id": 4, "at": [-10.0, 0.0]}], "curves": [], "constraints": [], "outlines": []},
      "position": [0.0, 20.0, 0.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 2,
      "name": "Box 1",
      "shape": {"type": "box", "width": 60.0, "height": 20.0, "depth": 40.0},
      "position": [0.0, 10.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 3,
      "name": "Hole 1",
      "hole": {"source": 2, "diameter": 4.0, "depth": 6.0, "sketch": 1, "from": "front"},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 4,
      "name": "Linear Pattern 1",
      "pattern": {"source": 3, "whole_body": false, "type": "linear", "axis": "z", "spacing": 8.0, "count": 3},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 6,
      "name": "Chamfer 1",
      "pick_names": [{"faces":[{"item":2,"role":"top"},{"item":3,"role":"wall","parents":[{"item":3,"role":"instance 4","arity":0},{"item":4,"role":"instance 2","arity":0},{"item":5,"role":"instance 1","arity":0}]}],"description":"edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1, the copy of Mirror 1 wall","curve_labels":[null,null],"removed_owners":[[5,"Mirror 1"]]}],
      "chamfer": {"source": 4, "size": 1.0, "edges": [[8.0, 20.0, 16.0]]},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    }
  ]
}"#;

#[test]
fn an_unrecorded_repeat_leaves_only_the_whole_earlier_sentence() {
    let mut t = Table { cells: 0, faults: vec![] };
    let mut d = Document::from_json(FIRST_LOSS).unwrap();
    let old = "edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1, the copy of Mirror 1 wall";
    let said = format!("{old} (owner removed)");
    for stage in ["opened", "renamed", "removed", "undo", "redo", "reopened"] {
        match stage {
            "opened" => (),
            "renamed" => d.rename_row(4, "Locating lugs").unwrap(),
            "removed" => assert!(d.release(4)),
            "undo" => assert!(d.undo()),
            "redo" => assert!(d.redo()),
            "reopened" => d = Document::from_json(&d.to_json()).unwrap(),
            _ => unreachable!(),
        }
        t.eq(stage, "saved", stored(&d, 6), old);
        t.eq(stage, "Properties", shown(&d, 6), &said);
        t.eq(stage, "notice", Some(notices(&d)), &failure(Holder::Chamfer, &said, false));
        let line = d.finish_edges(6).unwrap().stored_words(None, solid_model::FinishAnswer::Failed);
        t.eq(stage, "picked edge", Some(line), &format!("1 edge picked: {said}. How far Chamfer 1 runs on round the edges tangent to it is not known while Chamfer 1 fails"));
    }
    t.end(24);
}

// Emit each list and its enum together. A command or holder needs a drawing and
// an expected outcome in the exhaustive matches below.
macro_rules! cases {
    ($name:ident { $($case:ident),+ }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum $name { $($case),+ }
        impl $name { const ALL: &'static [Self] = &[$(Self::$case),+]; }
    };
}

// release splices a feature, delete_rows can splice or remove a tree, and
// delete_planned also takes the dependants. Exercise the unasked wrapper
// directly as a model call. The window asks when there is a dependant.
cases!(Way { RemoveFeature, DeleteOnly, DeleteUnasked, DeletePart, DeleteAll });

impl Way {
    fn command(self) -> &'static str {
        match self {
            Way::RemoveFeature => "Remove Feature",
            Way::DeleteOnly => "Delete, only the repeat",
            Way::DeleteUnasked => "delete_unasked directly",
            Way::DeletePart => "Delete the part",
            Way::DeleteAll => "Delete with what is built on it",
        }
    }
    /// Whether the holder stays when the repeat leaves this way.
    fn keeps(self, holder: Holder) -> bool {
        match self {
            Way::RemoveFeature | Way::DeleteOnly | Way::DeleteUnasked => true,
            Way::DeletePart => !holder.in_part(),
            Way::DeleteAll => false,
        }
    }
}

// The kinds admitted by file/names.rs for Item::pick_names. Draft is
// an Extrude parameter. A sketch can also keep projected edges past slot 0.
cases!(Holder { Fillet, Chamfer, Shell, Hole, Sketch, Plane, UpToFace, Direction, MirrorFace });

impl Holder {
    fn of(kind: &Kind) -> Option<Self> {
        Some(match kind {
            Kind::Fillet { .. } => Self::Fillet,
            Kind::Chamfer { .. } => Self::Chamfer,
            Kind::Shell { .. } => Self::Shell,
            Kind::Hole { .. } => Self::Hole,
            Kind::Sketch(_) => Self::Sketch,
            Kind::Plane(_) => Self::Plane,
            Kind::Combine { .. } => Self::UpToFace,
            Kind::Pattern { .. } => Self::Direction,
            Kind::Mirror { .. } => Self::MirrorFace,
            Kind::Imported(_) | Kind::Shape(_) | Kind::Extrude { .. } | Kind::Rib { .. }
            | Kind::Sweep { .. } | Kind::Loft { .. } | Kind::Revolve { .. } => return None,
        })
    }
    fn edge(self) -> bool { matches!(self, Self::Fillet | Self::Chamfer | Self::Direction) }
    fn in_part(self) -> bool { !matches!(self, Self::Sketch | Self::Plane) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Saved { Current, EarlierVersion, RenamedSince }

#[derive(Clone, Copy, Debug, PartialEq)]
enum Repeat { Grid, Mirror }

impl Repeat {
    /// The copy's top face and an edge of it (the seed's Line 2 side), where the copy stands.
    fn picks(self) -> ([f64; 3], [f64; 3]) {
        match self { Repeat::Grid => ([30., 24., 20.], [35., 24., 20.]), Repeat::Mirror => ([30., 0., 20.], [25., 0., 20.]) }
    }
    /// The copy as the maker calls it, under the repeat's name `label`.
    fn copy(self, label: &str) -> String {
        match self { Repeat::Grid => format!("the copy in row 2, column 2 of {label}"), Repeat::Mirror => format!("the copy of {label}") }
    }
    fn label(self) -> &'static str { match self { Repeat::Grid => "Linear Pattern 1", Repeat::Mirror => "Mirror 1" } }
    /// The words an earlier version saved for the pick (v0.34.5's numbers).
    fn earlier(self, edge: bool) -> String {
        let copy = match self { Repeat::Grid => "copy 202 of Linear Pattern 1", Repeat::Mirror => "copy 2 of Mirror 1" };
        if edge { format!("Extrude 1, {copy} edge (Line 2 / end)") } else { format!("the end of Extrude 1, {copy}") }
    }
}

/// The words for the pick on the copy, typed: an edge of the copy's end or the end itself.
fn words(repeat: Repeat, edge: bool, label: &str) -> String {
    if edge { format!("Extrude 1, {} edge (Line 2 / end)", repeat.copy(label)) } else { format!("the end of Extrude 1, {}", repeat.copy(label)) }
}

fn removed_words(repeat: Repeat, holder: Holder, label: &str, way: Way) -> String {
    let label = format!("{label} (removed)");
    if way == Way::DeletePart {
        // The Extrude and its sketch left too. No sketch plane remains for the cap.
        format!("the top of Extrude 1 (removed), {}", repeat.copy(&label))
    } else {
        words(repeat, holder.edge(), &label)
    }
}

/// A 10 x 10 x 20 Extrude repeated whole by `repeat`, and `holder` with its pick on the copy.
/// A sketch or a plane carries a part of its own. Returns the document, the repeat and the holder.
fn made(repeat: Repeat, holder: Holder, saved: Saved) -> (Document, ItemId, ItemId) {
    let mut d = Document::new();
    let s = d.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
    let stock = d.extrude(s, 20.).unwrap();
    let row = match repeat {
        Repeat::Grid => d.pattern(stock, PatternKind::LinearGrid { axis: Some(Axis::X), spacing: 30., count: 2,
            second: PatternDirection { axis: Axis::Y, spacing: 24., count: 2 } }).unwrap(),
        Repeat::Mirror => d.mirror_with_mode(stock, Plane3::Yz, 15., true, true).unwrap(),
    };
    let m = MeshEngine::new().build(&d.tagged_solid_of(row).unwrap()).unwrap();
    let (face, edge) = repeat.picks();
    let up = [0., 0., 1.];
    let f = m.face_at(face, up).expect("the copy's end") as usize;
    let at = FacePick { point: face, normal: up };
    let holder_id = match holder {
        Holder::Fillet => d.fillet(row, 0.5, vec![edge]).unwrap(),
        Holder::Chamfer => d.chamfer(row, 0.5, vec![edge]).unwrap(),
        Holder::Shell => d.shell_faces(row, 1., vec![at]).unwrap(),
        Holder::Hole => d.hole(row, 4., Some(6.), at).unwrap(),
        Holder::Direction => {
            let line = m.straight_edge_name(m.edge_at(edge).unwrap() as usize).unwrap();
            d.pattern_on_edge(row, 80., 2, line).unwrap()
        }
        Holder::MirrorFace => d.mirror_on_face(row, m.face_name(f).unwrap().clone()).unwrap(),
        Holder::UpToFace => {
            let k = d.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            d.try_sketch_add(k, Outline::Circle { center: [face[0], face[1]], radius: 2. }).unwrap();
            let tool = d.extrude(k, 10.).unwrap();
            let cut = d.combine(CombineMode::Cut, &[row, tool]).unwrap();
            d.set_extrusion_end(cut, ExtrusionEnd::UpToFace, m.face_name(f).cloned()).unwrap();
            cut
        }
        Holder::Sketch => {
            let (name, grid, plane) = m.sketch_support(f).unwrap();
            let frame = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let k = d.add_sketch(plane);
            d.attach_sketch(k, row, name, grid, plane, (frame.position, frame.rotation)).unwrap();
            k
        }
        Holder::Plane => {
            let (name, grid, plane) = m.sketch_support(f).unwrap();
            d.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: row, grid, plane }), offset: 1. }, vec![name]).unwrap()
        }
    };
    assert_eq!(Holder::of(&d.item(holder_id).unwrap().kind), Some(holder));
    // A part of its own stands on the sketch or the plane, so that its notice says the pick.
    if !holder.in_part() {
        let k = if holder == Holder::Plane { d.add_sketch_on_plane(holder_id).unwrap() } else { holder_id };
        d.try_sketch_add(k, Outline::Rect { center: [0.; 2], size: [4., 4.] }).unwrap();
        d.extrude(k, 3.).unwrap();
    }
    // The pick as the holder saves it, with the words of the state asked for.
    let mut names = d.item(holder_id).unwrap().pick_names.clone();
    if !holder.edge() && matches!(holder, Holder::Shell | Holder::Hole) && names.iter().all(Option::is_none) {
        names = vec![Some(m.face_name(f).unwrap().clone())];
    }
    if holder.edge() && names.iter().all(Option::is_none) {
        names = vec![Some(m.edge_name(m.edge_at(edge).expect("the copy's edge") as usize).expect("a named edge"))];
    }
    let pick: &mut PickName = names.iter_mut().flatten().next().expect("the holder saves a pick");
    pick.description = match saved {
        Saved::EarlierVersion => repeat.earlier(holder.edge()),
        Saved::Current | Saved::RenamedSince => words(repeat, holder.edge(), repeat.label()),
    };
    d.set_pick_names(holder_id, names);
    if saved == Saved::RenamedSince { d.rename_row(row, "Locating lugs").unwrap(); }
    (d, row, holder_id)
}

fn leave(d: &mut Document, way: Way, row: ItemId) -> Result<(), String> {
    let top = std::iter::successors(Some(row), |&id| d.parent_of(id)).last().unwrap();
    match way {
        Way::RemoveFeature => d.release(row).then_some(()).ok_or_else(|| "Remove Feature refused".to_owned()),
        Way::DeleteOnly => d.delete_rows(&[row], &HashSet::new()).map(drop),
        Way::DeleteUnasked => d.delete_unasked(&[row], &HashSet::new()).map(drop),
        Way::DeletePart => d.delete_rows(&[top], &[top].into_iter().collect()).map(drop),
        Way::DeleteAll => { let plan = d.delete_plan(&[row], &HashSet::new())?; d.delete_planned(&plan).map(drop) }
    }
}

#[test]
fn a_repeat_leaving_writes_its_copys_words_as_they_are_then_for_every_holder() {
    assert_eq!((Way::ALL.len(), Holder::ALL.len()), (5, 9));
    let mut t = Table { cells: 0, faults: vec![] };
    let mut gone_with = 0;
    for &way in Way::ALL {
        for &holder in Holder::ALL {
            for repeat in [Repeat::Grid, Repeat::Mirror] {
                for saved in [Saved::Current, Saved::EarlierVersion, Saved::RenamedSince] {
                    let cell = format!("{}, {holder:?} on {repeat:?}'s copy, saved {saved:?}", way.command());
                    let (mut d, row, holder_id) = made(repeat, holder, saved);
                    let label = if saved == Saved::RenamedSince { "Locating lugs" } else { repeat.label() };
                    let now = words(repeat, holder.edge(), label);
                    t.eq(&cell, "standing", shown(&d, holder_id), &now);
                    let before = d.item(holder_id).unwrap().clone();
                    if let Err(why) = leave(&mut d, way, row) { t.faults.push(format!("{cell}: refused: {why}")); continue; }
                    assert!(d.item(row).is_none(), "{cell}: the repeat left");
                    assert_eq!(d.item(holder_id).is_some(), way.keeps(holder), "{cell}: whether the holder stays");
                    if !way.keeps(holder) {
                        // The holder went with the repeat: no pick stays.
                        gone_with += 1;
                        continue;
                    }
                    let gone = removed_words(repeat, holder, label, way);
                    after_leaving(&mut t, &cell, &mut d, holder_id, &now, &gone, &before, way);
                }
            }
        }
    }
    // Seven in-part holders go with the part. All nine go with the plan.
    assert_eq!(gone_with, (7 + 9) * 2 * 3);
    let drawings = Way::ALL.len() * Holder::ALL.len() * 2 * 3;
    t.end(drawings + (drawings - gone_with) * AFTER);
}

#[test]
fn a_group_keeps_the_name_at_removal_even_if_undo_goes_back_further() {
    let mut t = Table { cells: 0, faults: vec![] };
    for &way in Way::ALL {
        if !way.keeps(Holder::Sketch) { continue; }
        for &holder in Holder::ALL {
            if !way.keeps(holder) { continue; }
            for saved in [Saved::Current, Saved::EarlierVersion, Saved::RenamedSince] {
                let cell = format!("group, {}, {holder:?}, {saved:?}", way.command());
                let (mut d, row, id) = made(Repeat::Grid, holder, saved);
                let before = d.to_json();
                d.begin_group();
                d.rename_row(row, "Stops").unwrap();
                leave(&mut d, way, row).unwrap();
                d.end_group();
                let gone = removed_words(Repeat::Grid, holder, "Stops", way);
                t.eq(&cell, "saved on removal", stored(&d, id), &gone);
                t.eq(&cell, "Properties", shown(&d, id), &gone);
                t.eq(&cell, "notice", Some(notices(&d)), &failure(holder, &gone, way == Way::DeletePart));
                assert!(d.undo());
                t.eq(&cell, "Undo, the whole file", Some(d.to_json()), &before);
                assert!(d.redo());
                t.eq(&cell, "Redo", shown(&d, id), &gone);
                let back = Document::from_json(&d.to_json()).unwrap();
                t.eq(&cell, "reopened", stored(&back, id), &gone);
            }
        }
    }
    t.end((3 * 9 + 2) * 3 * 6);
}

// Tripwire for a command bypassing Removal. The content tests above and the
// direct primitive test in document.rs cover what happens inside it.
// This scan misses retain through an alias, Vec::truncate(&mut self.items, 0)
// and replacement of the vector (self.items = Vec::new()).
#[test]
fn only_the_removal_primitive_shortens_the_live_item_list() {
    use std::{fs, path::Path};
    fn inspect(path: &Path, sites: &mut Vec<String>) {
        if path.is_dir() {
            for entry in fs::read_dir(path).unwrap() { inspect(&entry.unwrap().path(), sites); }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let source = fs::read_to_string(path).unwrap();
            let compact: String = source.split_whitespace().collect();
            for op in ["retain", "remove", "swap_remove", "truncate", "pop", "clear", "drain", "split_off", "splice"] {
                for _ in compact.match_indices(&format!(".items.{op}")) {
                    sites.push(format!("{} {op}", path.file_name().unwrap().to_string_lossy()));
                }
            }
        }
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sites = vec![];
    inspect(&src.join("document.rs"), &mut sites);
    inspect(&src.join("document"), &mut sites);
    sites.sort();
    // swap_remove extracts one completed sketch from a disposable worker copy.
    assert_eq!(sites, ["document.rs retain", "document.rs swap_remove"]);
}

/// A saved sentence may disagree with the records (for instance after a
/// later rename). Make it disagree even after the last row is gone.
#[test]
fn records_outlive_two_losses_and_overrule_the_saved_sentence() {
    let mut t = Table { cells: 0, faults: vec![] };
    let mut d = Document::from_json(RENAME).unwrap();
    d.rename_row(1, "Rails East").unwrap();
    d.rename_row(4, "Rails (owner removed) East").unwrap();
    assert!(d.release(4));
    let one = "edge at Box 1 top / Hole 1 at Point 4, copy 3 of Rails (owner removed) East (removed) wall";
    t.eq("first loss", "saved", stored(&d, 5), one);
    t.eq("first loss", "shown", shown(&d, 5), one);
    d.rename_row(3, "Ports").unwrap();
    let live = "edge at Box 1 top / Ports at Point 4, copy 3 of Rails (owner removed) East (removed) wall";
    t.eq("rename", "shown", shown(&d, 5), live);
    t.eq("rename", "saved", stored(&d, 5), one);
    assert!(d.release(3));
    let two = "edge at Box 1 top / Ports (removed) at Point 4, copy 3 of Rails (owner removed) East (removed) wall";
    t.eq("second loss", "saved", stored(&d, 5), two);
    t.eq("second loss", "shown", shown(&d, 5), two);
    let mut names = d.item(5).unwrap().pick_names.clone();
    names[0].as_mut().unwrap().description = "earlier sentence".into();
    d.set_pick_names(5, names);
    let back = Document::from_json(&d.to_json()).unwrap();
    for (at, doc) in [("changed sentence", &d), ("reopened", &back)] {
        t.eq(at, "shown", shown(doc, 5), two);
        t.eq(at, "notice", Some(notices(doc)), &failure(Holder::Chamfer, two, false));
        t.eq(at, "stored", stored(doc, 5), "earlier sentence");
    }
    t.end(12);
}

struct Block { d: Document, extrude: ItemId, sketch: ItemId, groove: ItemId, box2: ItemId, cut2: ItemId, fillet: ItemId }

fn block(points: &[[f64; 3]]) -> Block {
    let mut d = Document::new();
    let sketch = d.add_sketch(Plane::Xy);
    d.sketch_add(sketch, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let extrude = d.extrude(sketch, 20.).unwrap();
    let groove = d.add(ShapeKind::Cylinder);
    d.set_shape(groove, Shape::Cylinder { radius: 5., height: 40. });
    d.set_position(groove, [0., -20., 20.]);
    let cut1 = d.combine(CombineMode::Cut, &[extrude, groove]).unwrap();
    let box2 = d.add(ShapeKind::Box);
    d.set_shape(box2, Shape::Box { width: 10., height: 10., depth: 10. });
    d.set_position(box2, [-45., 15., 20.]);
    let cut2 = d.combine(CombineMode::Cut, &[cut1, box2]).unwrap();
    let stock = stock_mesh(&d, cut2);
    let names = points.iter().map(|&p| {
        let edge = stock.edge_at(p).unwrap_or_else(|| panic!("no edge at {p:?}"));
        stock.edge_name(edge as usize)
    }).collect::<Vec<_>>();
    let fillet = d.fillet(cut2, 2., points.to_vec()).unwrap();
    d.set_pick_names(fillet, names);
    Block { d, extrude, sketch, groove, box2, cut2, fillet }
}

fn stock_mesh(d: &Document, id: ItemId) -> std::sync::Arc<solid_engine::Mesh> {
    let root = d.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap().rows[&id].mesh.clone().unwrap()
}


fn output(d:&Document, name:&str){
 let f=std::path::PathBuf::from(std::env::var("REVIEW").unwrap()).join("drawings").join(format!("{name}.solid"));
 let a=d.to_json();
 let b=Document::from_json(&a).unwrap();
 if a!=b.to_json(){println!("RESAVE CHANGED {name}");}
 println!("DRAW {name} {}",notices(&b));
 std::fs::write(f,a).unwrap();
}
#[test]
fn review_bp_extra_holders(){
 for holder in Holder::ALL.iter().copied(){
  let (mut d,row,id)=made(Repeat::Grid,holder,Saved::RenamedSince);
  output(&d,&format!("{holder:?}-before"));
  if matches!(holder,Holder::Sketch|Holder::Plane){
   let mut part=Document::from_json(&d.to_json()).unwrap();
   leave(&mut part,Way::DeletePart,row).unwrap();output(&part,&format!("{holder:?}-all"));
  }
  assert!(d.release(row));output(&d,&format!("{holder:?}-gone"));
  println!("HELD {holder:?} {:?}",shown(&d,id));
  d.rename_row(2,"Ports").unwrap();output(&d,&format!("{holder:?}-renamed"));
 }
}
#[test]
fn review_bp_extra_group(){
 let root=std::path::PathBuf::from(std::env::var("REVIEW").unwrap());
 for order in ["both","reversed","group","re-remove","reuse","duplicate","partial","conflict"]{
  let mut d=Document::from_json(&std::fs::read_to_string(root.join("side-double/before.solid")).unwrap()).unwrap();
  let before=d.to_json();
  match order{
   "both"|"reversed"=>{
    let ids=if order=="both"{[4,5]}else{[5,4]};
    let plan=d.delete_plan(&ids,&HashSet::new());println!("PLAN {order} {:?}",plan.as_ref().map(|p|p.question()));
    let tried=d.delete_rows(&ids,&HashSet::new());println!("BOTH {order} {tried:?}");
    if tried.is_err(){assert_eq!(before,d.to_json()); if let Ok(p)=plan {println!("DELETE {:?}",d.delete_planned(&p));} }
   },
   "group"=>{d.begin_group();assert!(d.release(5));d.rename_row(4,"Lugs").unwrap();assert!(d.release(4));d.end_group();},
   "re-remove"=>{assert!(d.release(5));assert!(d.undo());d.rename_row(5,"Second").unwrap();assert!(!d.redo());assert!(d.release(5));},
   "reuse"=>{assert!(d.release(5));d.rename_row(1,"Mirror 1").unwrap();},
   "duplicate"=>{assert!(d.release(5));let copies=d.duplicate(&[6]);println!("DUP {copies:?}");},
   "partial"=>{assert!(d.release(5));d=Document::from_json(&d.to_json()).unwrap();d.rename_row(4,"Lugs").unwrap();assert!(d.release(4));},
   _=>{assert!(d.release(5));assert!(d.undo());println!("CONFLICT {}",d.release(4));println!("REDO {}",d.redo());}
  }
  output(&d,order);
  if before!=d.to_json(){let after=d.to_json();if d.undo(){assert!(d.redo());assert_eq!(after,d.to_json());}}
 }
}
use solid_model::{Shape,ShapeKind};
#[test]
fn review_bp_extra_ends(){
 let mut d=Document::new();
 let s=d.add_sketch(Plane::Xy);
 d.sketch_add(s,Outline::Rect{center:[0.,0.],size:[100.,40.]}).unwrap();
 let base=d.extrude(s,20.).unwrap();
 let cyl=d.add(ShapeKind::Cylinder);d.set_shape(cyl,Shape::Cylinder{radius:5.,height:40.});d.set_position(cyl,[0.,-20.,20.]);
 let row=d.pattern(cyl,PatternKind::Linear{axis:Axis::X,spacing:24.,count:2}).unwrap();
 let cut=d.combine(CombineMode::Cut,&[base,row]).unwrap();
 let stock=MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap();
 let at=[12.,-20.,20.];
 let n=stock.edge_name(stock.edge_at(at).unwrap() as usize).unwrap();
 println!("END before {n:?}");
 let f=d.fillet(cut,2.,vec![at]).unwrap();d.set_pick_names(f,vec![Some(n)]);
 output(&d,"end-before");d.rename_row(row,"Grooves").unwrap();assert!(d.release(row));output(&d,"end-after");
 println!("END after {:?}",d.item(f).unwrap().pick_names);
}
#[test]
fn review_bp_extra_ordinary(){
 let mut b=block(&[[-30.,-20.,20.]]);
 b.d.set_shape(b.box2,Shape::Box {width:57.,height:60.,depth:30.});
 b.d.set_position(b.box2,[-31.5,0.,15.]);
 output(&b.d,"ordinary");
}
#[test]
fn review_bp_extra_failed(){
 let mut d=Document::new();
 let stock=d.add(ShapeKind::Box);
 d.set_shape(stock,Shape::Box{width:80.,height:10.,depth:60.});
 let h=d.hole(stock,10.,None,FacePick{point:[6.,5.,0.],normal:[0.,1.,0.]}).unwrap();
 let row=d.pattern(h,PatternKind::Linear{axis:Axis::X,spacing:16.,count:2}).unwrap();
 let m=MeshEngine::new().build(&d.tagged_solid_of(row).unwrap()).unwrap();
 let at=[17.,d.item(h).unwrap().position[1]+5.,0.]; let pick=m.edge_name(m.edge_at(at).unwrap() as usize).unwrap();
 let c=d.chamfer(row,1.,vec![at]).unwrap();d.set_pick_names(c,vec![Some(pick)]);
 d.rename_row(row,"Locating lugs").unwrap();assert!(d.release(row));d.rename_row(h,"Ports").unwrap();
 for (n,w,th) in [("lower",80.,8.),("shrink",4.,10.)]{
   d.set_shape(stock,Shape::Box{width:w,height:th,depth:60.});output(&d,n);
 }
}
#[test]
fn review_bp_extra_stray(){
 for holder in [Holder::Plane, Holder::Sketch] {
  let (mut d,row,id)=made(Repeat::Grid,holder,Saved::RenamedSince);
  let mut picks=d.item(id).unwrap().pick_names.clone();
  let n=picks[0].as_mut().unwrap();
  n.removed_owners.insert(2,"Extrude 1".into());
  n.removed_repeats.insert(2,solid_engine::RepeatName{label:"Extrude 1".into(),kind:solid_engine::RepeatKind::Mirror});
  d.set_pick_names(id,picks);
  let mut d=Document::from_json(&d.to_json()).unwrap();
  output(&d,&format!("{holder:?}-extra"));
  d.rename_row(2,"Raised").unwrap();
  leave(&mut d,Way::DeletePart,row).unwrap();
  let a=d.to_json();
  let p=std::path::PathBuf::from(std::env::var("REVIEW").unwrap()).join("drawings").join(format!("{holder:?}-extra-out.solid"));
  std::fs::write(p,&a).unwrap();
  println!("EXTRA {holder:?} {:?}",Document::from_json(&a).map(|d| d.item(id).unwrap().pick_names.len()));
 }
}

mod extra_rims {
use solid_engine::{
    Constraint, Engine, FacePick, Mesh, MeshEngine, Plane3, ProjectedCurve, ProjectedEdge,
    RoundDistanceFrom, RoundMeasure, P2,
};

use solid_model::{Document, ItemId, Shape, ShapeKind};
use std::sync::Arc;

fn query(doc: &Document, sketch: ItemId, engine: &mut MeshEngine) -> Arc<Mesh> {
    engine.build(&doc.sketch_plane_query(sketch).unwrap()).unwrap()
}

fn attach(doc: &mut Document, body: ItemId, mesh: &Mesh, pick: FacePick) -> ItemId {
    let face = mesh.face_at(pick.point, pick.normal).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let id = doc.add_sketch(plane);
    doc.attach_sketch(id, body, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    id
}

fn dimension(
    doc: &mut Document, sketch: ItemId, from: RoundDistanceFrom, edge: &ProjectedEdge,
) -> u32 {
    doc.edit_on_part(sketch, None, |doc| {
        let rim = doc.convert_edges(sketch, std::slice::from_ref(edge), true)?[0];
        let c = doc.sketch_geometry(sketch).unwrap().dimension_to_round(from, rim, RoundMeasure::Centre)
            .expect("analytic centre distance");
        doc.sketch_constrain_dimension(sketch, c, None)
    }).unwrap()
}

fn xy(mesh: &Mesh, point: u32) -> P2 {
    assert!(mesh.sketch_error.is_none(), "{:?}", mesh.sketch_error);
    mesh.sketch_geometry.as_ref().unwrap().points.iter().find(|row| row.0 == point).unwrap().1
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}

fn two_holes() -> (Document, ItemId, ItemId) {
    let mut d = Document::new();
    let stock = d.add(ShapeKind::Box);
    d.set_shape(stock, Shape::Box { width: 80., height: 10., depth: 60. });
    let first = d.hole(stock, 10., None, FacePick { point: [6., 5., 0.], normal: [0., 1., 0.] }).unwrap();
    let second = d.hole(first, 12., None, FacePick { point: [22., 5., 0.], normal: [0., 1., 0.] }).unwrap();
    (d, first, second)
}

#[test]
fn review_bp_extra_rim() {
    use solid_model::{Axis, PatternKind};
    
    let mut cells = 0;
    for state in ["current", "old", "renamed"] {
        let (mut doc, first, second) = two_holes();
        assert!(doc.release(second));
        let row = doc.pattern(first, PatternKind::Linear { axis: Axis::X, spacing: 16., count: 2 }).unwrap();
        let mut engine = MeshEngine::new();
        let body = engine.build(&doc.tagged_solid_of(row).unwrap()).unwrap();
        let top = doc.item(first).unwrap().position[1] + 5.;
        let sketch = attach(&mut doc, row, &body, FacePick { point: [0., top, 12.], normal: [0., 1., 0.] });
        let p = doc.sketch_add_point(sketch, [13., 0.], &[]).unwrap();
        let mesh = query(&doc, sketch, &mut engine);
        let rim = mesh.sketch_edges.iter().find(|e| e.boundary && matches!(e.curve,
            Some(ProjectedCurve::Circle { center, .. }) if (center[0] - 22.).abs() < 1e-6
        )).unwrap();
        let id = dimension(&mut doc, sketch, RoundDistanceFrom::Point(p), rim);
        doc.rename_row(row,"Locating lugs").unwrap();
        super::output(&doc,"rim-before");assert!(doc.release(row));
        println!("RIM {}",doc.sketch_constraint_name(sketch,id).unwrap());
        super::output(&doc,"rim-after");
        break;
    }
}
}