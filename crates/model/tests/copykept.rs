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
use solid_model::{Axis, Document, ItemId, PatternDirection, PatternKind, PlaneFace, PlaneSupport, ReferencePlane};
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
        for (id, why) in rows {
            if let Some(item) = d.item(id) { out.push(format!("{}: {why}", item.name)); }
        }
    }
    out.join(" | ")
}

/// The words of a holder's saved pick, as Properties is fed them.
fn shown(d: &Document, holder: ItemId) -> Option<String> {
    d.item(holder)?.pick_names.iter().flatten().next().map(|p| d.pick_description(p))
}

/// The words stored with a holder's saved pick, as the file keeps them.
fn stored(d: &Document, holder: ItemId) -> Option<String> {
    d.item(holder)?.pick_names.iter().flatten().next().map(|p| d.saved_pick(p).text)
}

struct Table { cells: usize, faults: Vec<String> }

impl Table {
    fn eq(&mut self, cell: &str, reading: &str, got: Option<String>, want: &str) {
        self.cells += 1;
        if got.as_deref() != Some(want) { self.faults.push(format!("{cell}, {reading}: {got:?}, typed {want:?}")); }
    }
    fn has(&mut self, cell: &str, reading: &str, got: &str, want: &str, never: &str) {
        self.cells += 1;
        if !got.contains(want) || (!never.is_empty() && got.contains(never)) {
            self.faults.push(format!("{cell}, {reading}: {got:?}, typed {want:?}{}", if never.is_empty() { String::new() } else { format!(" and never {never:?}") }));
        }
    }
    fn end(self, size: usize) {
        assert_eq!(self.cells, size, "the table's size");
        assert!(self.faults.is_empty(), "{} of {} cells say otherwise:\n{}", self.faults.len(), self.cells, self.faults.join("\n"));
    }
}

/// The readings after a repeat has left: the notice and Properties, then Undo (the words standing
/// and the row as it was, saved words included), Redo (as after the removal), and the file saved
/// after the removal read back (with the words it stores). `never` is a phrase no reading may hold.
fn after_leaving(t: &mut Table, cell: &str, d: &mut Document, holder: ItemId, now: &str, never: &str, before: &solid_model::Item) {
    let removed = format!("{now} (owner removed)");
    t.has(cell, "the notice, removed", &notices(d), &removed, never);
    t.eq(cell, "Properties, removed", shown(d, holder), &removed);
    let file = d.to_json();
    assert!(d.undo(), "{cell}: Undo");
    t.eq(cell, "Properties, undo", shown(d, holder), now);
    t.eq(cell, "the row, undo (saved words as they were)", Some(format!("{:?}", d.item(holder))), &format!("{:?}", Some(before)));
    assert!(d.redo(), "{cell}: Redo");
    t.has(cell, "the notice, redo", &notices(d), &removed, never);
    t.eq(cell, "Properties, redo", shown(d, holder), &removed);
    let back = Document::from_json(&file).unwrap();
    t.has(cell, "the notice, reopened", &notices(&back), &removed, never);
    t.eq(cell, "Properties, reopened", shown(&back, holder), &removed);
    t.eq(cell, "stored, reopened", stored(&back, holder), now);
}
const AFTER: usize = 9;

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
        after_leaving(&mut t, cell, &mut d, 5, words, "202", &before);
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
        after_leaving(&mut t, cell, &mut d, 5, words, "Linear Pattern 1", &before);
    }
    // A file that arrives with the repeat already gone (removed by an earlier version) has only
    // its saved words, and they stay as saved, that version's number among them.
    {
        let cell = "a file whose grid an earlier version removed";
        // The same file after `main` removed the grid alone and saved it (review BP's
        // `legacy-back/part.solid`): the grid gone, the words as v0.34.5 saved them.
        let d = Document::from_json(LEGACY_REMOVED).unwrap();
        let old = "Extrude 1, copy 202 of Linear Pattern 1 edge (Line 2 / end)";
        t.eq(cell, "Properties", shown(&d, 5), &format!("{old} (owner removed)"));
        t.has(cell, "the notice", &notices(&d), &format!("Chamfer 1: {old} (owner removed) is gone"), "");
    }
    t.end(2 * (1 + AFTER) + 2);
}

/// The ways a repeat leaves the document while a pick on one of its copies stays: the model's
/// commands that take rows out, each as the window reaches it. A row leaves the document only
/// through `structure_changed`, where the words are written; `Way::ALL` is checked against this
/// list by an exhaustive match, and the unit test `a_row_taken_out_by_a_way_not_yet_written_keeps_its_copys_words`
/// takes a repeat out by the lowest means there is, with none of these commands.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// Remove Feature on the repeat (`Document::release`).
    RemoveFeature,
    /// Delete, the "only" answer (`Document::delete_rows`, the repeat alone).
    DeleteOnly,
    /// Delete where nothing asks (`Document::delete_unasked`).
    DeleteUnasked,
    /// Delete of the whole part the repeat is in, by its heading (`Document::delete_rows` with
    /// the heading): a pick held by a row of another part stays.
    DeletePart,
    /// Delete with what is built on it (`Document::delete_planned`, the plan's answer to take
    /// it all): what stands on the copy is built on the repeat and goes with it.
    DeleteAll,
}

impl Way {
    const ALL: [Way; 5] = [Way::RemoveFeature, Way::DeleteOnly, Way::DeleteUnasked, Way::DeletePart, Way::DeleteAll];
    fn command(self) -> &'static str {
        match self {
            Way::RemoveFeature => "Remove Feature",
            Way::DeleteOnly => "Delete, only the repeat",
            Way::DeleteUnasked => "Delete, nothing asked",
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

/// Every kind of row that saves a pick (`Item::pick_names`): a finish's edges, a Shell's faces, a
/// Hole's face, a sketch's support face and a plane's face.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Holder { Fillet, Chamfer, Shell, Hole, Sketch, Plane }

impl Holder {
    const ALL: [Holder; 6] = [Holder::Fillet, Holder::Chamfer, Holder::Shell, Holder::Hole, Holder::Sketch, Holder::Plane];
    fn edge(self) -> bool { matches!(self, Holder::Fillet | Holder::Chamfer) }
    /// Whether the holder is a row of the repeat's own part (it goes when the part goes).
    fn in_part(self) -> bool { !matches!(self, Holder::Sketch | Holder::Plane) }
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
    // The list of ways is closed by the compiler: a way added to the enum is in `ALL` or this
    // match does not see it.
    for way in Way::ALL { match way { Way::RemoveFeature | Way::DeleteOnly | Way::DeleteUnasked | Way::DeletePart | Way::DeleteAll => {} } }
    for holder in Holder::ALL { match holder { Holder::Fillet | Holder::Chamfer | Holder::Shell | Holder::Hole | Holder::Sketch | Holder::Plane => {} } }
    let mut t = Table { cells: 0, faults: vec![] };
    let mut gone_with = 0;
    for way in Way::ALL {
        for holder in Holder::ALL {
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
                    let never = match saved {
                        Saved::Current => "",
                        Saved::EarlierVersion => if repeat == Repeat::Grid { "202" } else { "copy 2" },
                        Saved::RenamedSince => repeat.label(),
                    };
                    after_leaving(&mut t, &cell, &mut d, holder_id, &now, never, &before);
                }
            }
        }
    }
    // Delete the part takes the four holders of its own part with it, and Delete with what is
    // built on it all six, in both repeats and all three states: (4 + 6) x 2 x 3 = 60
    // arrangements with no pick left.
    assert_eq!(gone_with, 60, "the holders that go with the repeat");
    let arrangements = Way::ALL.len() * Holder::ALL.len() * 2 * 3 - gone_with;
    t.end(Way::ALL.len() * Holder::ALL.len() * 2 * 3 + arrangements * AFTER);
}
