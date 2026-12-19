//! What Delete takes with it (v0.34, decisions N-091 and N-097).
//!
//! Every way one row of today's document stands on another, and what Delete does with it.
//! [`Reference`] is this list as a type; `references_of` walks a row's references, and the
//! plan applies the rule of each. A way that a new version adds comes with its entry here,
//! its rule and a test (`crates/model/tests/delete_references.rs` walks the list).
//!
//! | Reference (file version) | The row goes with the other when | Named in the bar |
//! |---|---|---|
//! | Stock: the body a finish, a Boolean or a repeat continues | that body is gone, down to its first feature | yes |
//! | Seed: the feature a Pattern or Mirror repeats | the seed goes | yes |
//! | Tool: a Cut's or Union's other bodies, with everything under them | the Cut goes (an Intersect's stay, in place); the Cut goes when its tool's body is gone (a feature taken out of a tool branch passes its body on) | yes, as going with it |
//! | Sketch: an Extrude's, Revolve's, Sweep's or Loft's sketch | either goes | yes |
//! | A Rib's or a Hole-at-points' sketch | the sketch goes: the feature goes; the feature goes out of a part that stays: the sketch stays, loose where it is, and waits for nothing | yes, or "stays" |
//! | Face in a lasting name, and each face inside it (its parents) | the row that made the face goes | yes |
//! | End face of a named edge (an edge's ends) | the row that made it goes, unless the edge's other stored end is at a face where one of the edge's own faces stops (N-151, the build's own reading: `Makers::excused`) | yes |
//! | Sketch on a face: its attachment | the body is gone (a finish taken out re-points it) | yes |
//! | Plane on a face: its support | the body is gone (re-pointed likewise) | yes |
//! | Sketch or Mirror on a reference plane: its link | the plane goes | yes |
//! | "(fixed)" sketch's stock (40) | the body is gone (re-pointed likewise); it then goes too | yes |
//! | Projection of a part's edge into a sketch on a plane (41) | the body is gone (re-pointed likewise); the edge's name is a lasting name as above | yes |
//! | Dimension to a round edge (39) | through the converted edge's lasting name, as above | yes |
//! | Hole on a round face (38) and its end datum (42) | the face's maker goes (its name), or a row that makes the end it is measured from goes: the rows the end face's name names on the current build (`measured_end_rows`), or, where the build has not said, any row under the Hole but the maker (its stock chain and every Boolean's tool branch) | yes, with a sentence naming the end it is measured from and the row that makes it |
//! | Point tied to a curve | never between rows: inside one sketch | not a reference between rows |
//! | A point picked without a lasting name | cannot be told; the row stays and a rebuild says if it fails | no: cannot be known |
//!
//! What merely comes later in a part is not built on a row: it stays and is rebuilt on what is
//! left. What stays keeps its place in the world: a body whose parent goes takes the pose it had.
use super::{CombineMode, Document, ItemId, Kind};
use std::collections::HashSet;

/// What the current build says each Hole on a round face is measured from: the rows that make
/// the end, by Hole ([`Document::measured_end_rows`]). A Hole not in it is taken as measured from
/// an end any row under it may make.
pub type MeasuredEnds = std::collections::HashMap<ItemId, Vec<ItemId>>;

/// One way a row stands on another (the table at the head of this file).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reference {
    Stock,
    Seed,
    Tool,
    Sketch,
    Face,
    EdgeEnd,
    Attachment,
    PlaneSupport,
    PlaneLink,
    FixedStock,
    Projection,
    CylinderEnd,
}

impl Reference {
    /// Whether the reference breaks only when the other row's body is gone altogether (a finish
    /// taken out of the part passes its body on, and the reference is re-pointed to it).
    fn needs_body(self) -> bool {
        // A tool is a body too: a finish or a Cut inside a tool branch passes its body on to the
        // Boolean that uses it (v0.34.1, found by the table by every route).
        matches!(self, Self::Stock | Self::Tool | Self::Attachment | Self::PlaneSupport | Self::FixedStock | Self::Projection)
    }
}

/// What Delete on some rows would remove, worked out by the document, and the words that ask.
#[derive(Clone, Debug, PartialEq)]
pub struct DeletePlan {
    /// The rows asked for, in the order given.
    pub selected: Vec<ItemId>,
    /// Every row that goes, in the tree's order: the selected ones, the rows under them that go
    /// with them, and what is built on them.
    pub rows: Vec<ItemId>,
    /// What is built on the selected rows, in the tree's order.
    pub built_on: Vec<ItemId>,
    /// The rows under those that go with them (a tool, a sketch), in the tree's order.
    pub with: Vec<ItemId>,
    headings: HashSet<ItemId>,
    whole_parts: bool,
    question: String,
    /// The selected rows alone can go, with what is built on them left to fail with its reason.
    alone: Option<String>,
    /// What the current build said each Hole on a round face is measured from, when asked.
    ends: MeasuredEnds,
    revision: u64,
}

impl DeletePlan {
    /// Whether Delete must ask first: something not asked for goes too.
    pub fn asks(&self) -> bool { !self.built_on.is_empty() || !self.with.is_empty() }

    /// The question the bar shows.
    pub fn question(&self) -> &str { &self.question }

    /// The button that answers yes: how many rows go.
    pub fn confirm_label(&self) -> String { format!("Delete {}", self.rows.len()) }

    /// The second answer, where the selected rows can go alone: "Delete Cut 1 only". What was
    /// built on them stays and shows as failed with its reason (N-050).
    pub fn alone_label(&self) -> Option<&str> { self.alone.as_deref() }

    /// The document revision this plan was made for.
    pub fn revision(&self) -> u64 { self.revision }
}

/// Every row a lasting name depends on: each face and the faces inside it, then for an edge
/// the faces at each end the build would not excuse once they are gone (N-151): an end is held
/// unless the other stored end is at a face where one of the edge's own faces stops, read from
/// `makers`, the shapes of the rows (`Document::profile_loops`), beside whether the edge is a rim
/// of one feature. A face name's piece borders are
/// left out: when they go, the face is whole.
///
/// `gone`, where a deletion is being planned: whether a row goes with the answer, or makes no
/// face of the build already (`Document::makes_faces`: deleted before, switched off, or a tool of a
/// switched-off row; the stock of a switched-off row is live, N-223). A rim of
/// one feature (`Document::rim_of_one_feature`) is whole again, and found whole (N-142), only
/// once every row at its stored ends is gone: its ends then hold nothing (a maker of an end
/// that is no longer a live row does not hold the rim split: review AL's second read, finding
/// 1, N-214). Where one of them stays, the
/// rim stays split and its ends hold as any edge's ends do (review AL, finding 3: three
/// notches on a rim, the first deleted). Without a deletion, they hold.
fn named_items(name: &solid_engine::PickName, makers: Option<(&solid_engine::Makers, bool)>, gone: Option<&dyn Fn(ItemId) -> bool>)
    -> Vec<(Reference, ItemId)> {
    fn walk(face: &solid_engine::SurfaceName, kind: Reference, out: &mut Vec<(Reference, ItemId)>) {
        // An explicit `instance 0` marks the original only while its repeat is there (N-448):
        // removing the repeat leaves the original intact, so `instance 0` does not hold the repeat.
        if face.is_original_instance() { return; }
        out.push((kind, face.item));
        for parent in &face.parents { walk(parent, kind, out); }
    }
    let mut out = Vec::new();
    for face in &name.faces { walk(face, Reference::Face, &mut out); }
    if let (Some((makers, rim)), [_, _]) = (makers, name.faces.as_slice()) {
        let at_end = |k: usize, out: &mut Vec<(Reference, ItemId)>| {
            for face in name.ends[k].iter().filter(|f| !name.faces.contains(f)) { walk(face, Reference::EdgeEnd, out); }
        };
        if let (true, Some(gone)) = (rim, gone) {
            let mut rows = Vec::new();
            for k in 0..name.ends.len() { at_end(k, &mut rows); }
            if rows.iter().all(|&(_, row)| gone(row)) { return out; }
        }
        for k in 0..name.ends.len() {
            if !makers.excused(name, k, None) { at_end(k, &mut out); }
        }
    }
    out
}

/// Why the selected rows cannot go alone, from Delete's refusal: "Linear Pattern 1 repeats it"
/// of "Hole 3 was not deleted: Linear Pattern 1 repeats it. Delete Linear Pattern 1 first".
fn alone_refusal(refusal: &str) -> String {
    let mut why: Vec<_> = refusal.split(". ").filter_map(|s| s.split_once(" was not deleted: ").map(|(_, why)| why)).collect();
    // Three boxes under one Cut: "Cut 1 is built on it", once.
    let mut seen = HashSet::new();
    why.retain(|w| seen.insert(*w));
    if why.is_empty() { refusal.trim_end_matches('.').to_owned() } else { why.join(", and ") }
}

fn list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

impl Document {
    /// Every reference this row holds to another row, by kind (the table at the head of this file).
    /// A Hole on a round face is taken as measured from an end any row under it may make: what
    /// the current build says is [`Document::references_measured`].
    pub fn references_of(&self, id: ItemId) -> Vec<(Reference, ItemId)> {
        self.references_measured(id, &MeasuredEnds::new())
    }

    /// The rows under a Hole on a round face that may make the end it is measured from: its
    /// stock chain and every Boolean's tool branch (a nested Cut can make the end; v0.34.1,
    /// review I third pass, finding 4), but the face's maker and what it is made from.
    fn below_round_hole(&self, item: &super::Item) -> Option<(Option<ItemId>, Vec<ItemId>)> {
        let Kind::Hole { radial: Some(_), source, .. } = item.kind else { return None };
        let maker = item.pick_names.first().and_then(Option::as_ref).and_then(|n| n.faces.first()).map(|f| f.item);
        let mut below = vec![source];
        let mut rows = Vec::new();
        while let Some(row) = below.pop() {
            if Some(row) == maker { continue; }
            rows.push(row);
            below.extend(self.inputs_of(row).into_iter().map(|i| i.id));
        }
        Some((maker, rows))
    }

    /// The rows that make the end a Hole on a round face is measured from, read on `mesh`, a body
    /// of the current build its face is on (delete4, ruling 1): the rows the end face's lasting
    /// name names, each one under the Hole. `None` where the body does not say: the end is not a
    /// face of its own there, or a row the body names there is not under the Hole (a later row
    /// shaped that end on the final body).
    pub fn measured_end_rows(&self, hole: ItemId, mesh: &solid_engine::Mesh) -> Option<Vec<ItemId>> {
        let item = self.item(hole)?;
        let (maker, below) = self.below_round_hole(item)?;
        let location = self.cylinder_hole(hole)?;
        let end = mesh.cylinder_end_name(self.cylinder_hole_name(hole)?, location.upper)?;
        let mut rows = Vec::new();
        for (_, row) in named_items(end, None, None) {
            if Some(row) == maker { continue; }
            if !below.contains(&row) { return None; }
            if !rows.contains(&row) { rows.push(row); }
        }
        // A Fillet or a Chamfer on the edge between the Hole's face and that end makes the end
        // where it meets the face, though its round face is named for a face it rounds: the
        // bushing's foot Fillet, on "Line 5 / Line 6", makes the foot end of the face along Line 6.
        let face = self.cylinder_hole_name(hole)?.faces.first()?;
        let same = |a: &solid_engine::SurfaceName, b: &solid_engine::SurfaceName| (a.item, &a.role, a.curve) == (b.item, &b.role, b.curve);
        let ends_at = |edge: &solid_engine::PickName| match edge.faces.as_slice() {
            [x, y] => end.faces.iter().any(|e| (same(x, face) && same(y, e)) || (same(y, face) && same(x, e))),
            _ => false,
        };
        for &row in &below {
            let Some(finish) = self.item(row) else { continue };
            if matches!(finish.kind, Kind::Fillet { .. } | Kind::Chamfer { .. })
                && finish.pick_names.iter().flatten().any(ends_at) && !rows.contains(&row) {
                rows.push(row);
            }
        }
        Some(rows)
    }

    /// Every reference this row holds to another row, with what the current build says each
    /// Hole on a round face is measured from (`ends`, from [`Document::measured_end_rows`]): the
    /// rows that make that end. A Hole the build has not answered for is taken as measured from
    /// an end any row under it may make.
    pub fn references_measured(&self, id: ItemId, ends: &MeasuredEnds) -> Vec<(Reference, ItemId)> {
        self.references_given(id, ends, None)
    }

    /// The references, where a deletion is planned (`gone`: whether a row goes with the answer):
    /// a rim's ends hold nothing once every row at them goes (`named_items`).
    fn references_given(&self, id: ItemId, ends: &MeasuredEnds, gone: Option<&dyn Fn(ItemId) -> bool>) -> Vec<(Reference, ItemId)> {
        let Some(item) = self.item(id) else { return vec![] };
        let mut out = Vec::new();
        let stock = item.stock_input();
        for &input in item.input_ids() {
            let kind = if Some(input) == stock {
                if item.kind.whole_body() == Some(false) { Reference::Seed } else { Reference::Stock }
            } else if matches!(item.kind, Kind::Combine { .. }) { Reference::Tool } else { Reference::Sketch };
            out.push((kind, input));
        }
        // What it stands on besides its inputs: the same list the history waits on.
        out.extend(item.supports());
        if item.pick_names.iter().flatten().any(|n| n.faces.len() == 2 && !n.ends.is_empty()) {
            let makers = solid_engine::Makers::from_profiles(self.items().iter().map(|i| (i.id, self.profile_loops(i))));
            for name in item.pick_names.iter().flatten() { out.extend(named_items(name, Some((&makers, self.rim_of_one_feature(name))), gone)); }
        } else {
            for name in item.pick_names.iter().flatten() { out.extend(named_items(name, None, None)); }
        }
        if let Some((_, below)) = self.below_round_hole(item) {
            let rows = ends.get(&id).cloned().unwrap_or(below);
            out.extend(rows.into_iter().map(|row| (Reference::CylinderEnd, row)));
        }
        out
    }

    /// The one choice of survivor for what stood on a face of a body that goes (v0.34.1, N-097;
    /// delete6): where the rows that go under `target` include an Intersect whose other operand
    /// stays and makes the face the name names first, that operand. Deleting the Intersect and
    /// deleting the part's first feature are two routes to it, and give the same answer.
    pub(super) fn surviving_operand(&self, target: ItemId, name: Option<&solid_engine::PickName>, gone: &dyn Fn(ItemId) -> bool) -> Option<ItemId> {
        let face = name?.faces.first()?.item;
        let mut pending = vec![target];
        let mut seen = HashSet::new();
        while let Some(row) = pending.pop() {
            if !gone(row) || !seen.insert(row) { continue; }
            let Some(item) = self.item(row) else { continue };
            if let Kind::Combine { mode: CombineMode::Intersect, inputs, .. } = &item.kind {
                for &tool in &inputs[1..] {
                    if gone(tool) { continue; }
                    let mut under = vec![tool];
                    while let Some(r) = under.pop() {
                        if r == face { return Some(tool); }
                        under.extend(self.inputs_of(r).into_iter().map(|i| i.id));
                    }
                }
            }
            pending.extend(self.inputs_of(row).into_iter().map(|i| i.id));
        }
        None
    }

    fn is_stock_feature(&self, id: ItemId) -> bool {
        self.item(id).is_some_and(|i| i.stock_input().is_some())
    }

    /// The parts' rows in the order the tree lists them: a part's stock first, then the feature,
    /// then the other inputs under it.
    pub fn tree_order(&self) -> Vec<ItemId> {
        let mut order = Vec::with_capacity(self.items.len());
        for root in self.roots() {
            let mut pending = vec![(root.id, false)];
            while let Some((id, emit)) = pending.pop() {
                if emit { order.push(id); continue; }
                let mut inputs = self.inputs_of(id).into_iter().peekable();
                let stock = inputs.next_if(|i| i.is_body()).map(|i| i.id);
                pending.extend(inputs.rev().map(|i| (i.id, false)));
                pending.push((id, true));
                if let Some(stock) = stock { pending.push((stock, false)); }
            }
        }
        order
    }

    /// Whether row `id` may make faces of the build: false only where it certainly makes none
    /// (the ruling on review AL's third read, N-223): it is no longer in the document; it is
    /// itself switched off; or it is a tool, not the stock, of a switched-off row at any depth
    /// above it. A switched-off row passes its stock on and drops its tools, as `history_recipe`
    /// builds it, so the stock of a switched-off row is live, and the walk goes on up past it
    /// without reading its own switch. A row rolled back is live: the document does not know
    /// the bar, and the rows after it come back on Roll Forward.
    fn makes_faces(&self, id: ItemId) -> bool {
        let Some(item) = self.item(id) else { return false };
        if item.suppressed { return false; }
        let mut row = id;
        while let Some(parent) = self.parent_of(row).and_then(|p| self.item(p)) {
            if parent.suppressed && parent.input_ids().next() != Some(&row) { return false; }
            row = parent.id;
        }
        true
    }

    fn top_of(&self, id: ItemId) -> ItemId {
        let mut top = id;
        while let Some(p) = self.parent_of(top) { top = p; }
        top
    }

    /// What Delete on these rows removes. Part headings in `headings` stand for their whole part.
    /// Nothing changes; [`Document::delete_planned`] carries the plan out.
    pub fn delete_plan(&self, ids: &[ItemId], headings: &HashSet<ItemId>) -> Result<DeletePlan, String> {
        self.plan_deletion(ids, headings, false)
    }

    /// Plan every route, preserving the selected rows even when Shift expands them to whole parts.
    pub fn plan_deletion(&self, ids: &[ItemId], headings: &HashSet<ItemId>, whole_parts: bool) -> Result<DeletePlan, String> {
        self.plan_deletion_measured(ids, headings, whole_parts, &MeasuredEnds::new())
    }

    /// The plan, with what the current build says each Hole on a round face is measured from
    /// (`ends`): a Hole whose end stays is not asked about, and one whose end goes is named
    /// with the row that makes it.
    pub fn plan_deletion_measured(&self, ids: &[ItemId], headings: &HashSet<ItemId>, whole_parts: bool, ends: &MeasuredEnds)
        -> Result<DeletePlan, String> {
        let mut gone: HashSet<ItemId> = HashSet::new();
        let mut found: HashSet<ItemId> = HashSet::new();
        let mut measured: HashSet<ItemId> = HashSet::new();
        let mut pending = Vec::new();
        for &id in ids {
            if self.item(id).is_none() { return Err("The selected item no longer exists".into()); }
            if whole_parts || headings.contains(&id) && self.parent_of(id).is_none() {
                let mut tree = vec![self.top_of(id)];
                while let Some(id) = tree.pop() {
                    pending.push(id);
                    tree.extend(self.inputs_of(id).into_iter().map(|i| i.id));
                }
            } else {
                pending.push(id);
            }
        }
        // `whole`: an item whose body is gone, so that what stands on it as its stock goes too.
        let whole = |gone: &HashSet<ItemId>, mut id: ItemId| loop {
            if !gone.contains(&id) { return false; }
            match self.item(id).and_then(|i| i.stock_input()) {
                Some(stock) => id = stock,
                None => return true,
            }
        };
        loop {
            while let Some(id) = pending.pop() {
                if !gone.insert(id) { continue; }
                let Some(item) = self.item(id) else { continue };
                // The rows under a feature that go with it, each with everything under it: a Cut's
                // or a Union's tools, the sketch of an Extrude, a Revolve, a Rib or a Hole at points.
                let keeps_tools = matches!(item.kind, Kind::Combine { mode: CombineMode::Intersect, .. });
                let stock = item.stock_input();
                for &input in item.input_ids() {
                    if Some(input) == stock || keeps_tools { continue; }
                    let mut tree = vec![input];
                    while let Some(row) = tree.pop() {
                        pending.push(row);
                        tree.extend(self.inputs_of(row).into_iter().map(|i| i.id));
                    }
                }
            }
            let mut more = Vec::new();
            for item in &self.items {
                if gone.contains(&item.id) { continue; }
                // A support whose body goes but whose face an Intersect's operand that stays
                // makes is re-pointed to that operand, not broken (`surviving_operand`).
                let (mut kept, mut lost) = (HashSet::new(), HashSet::new());
                item.clone().repoint_supports(|kind, target, name| {
                    if kind.needs_body() && whole(&gone, target) {
                        if self.surviving_operand(target, name, &|r| gone.contains(&r)).is_some() { kept.insert((kind, target)); }
                        else { lost.insert((kind, target)); }
                    }
                    None
                });
                let built_on = self.references_given(item.id, ends, Some(&|row| gone.contains(&row) || !self.makes_faces(row))).into_iter().any(|(kind, other)| {
                    if kept.contains(&(kind, other)) && !lost.contains(&(kind, other)) { return false; }
                    if kind == Reference::CylinderEnd && gone.contains(&other) { measured.insert(item.id); }
                    if kind.needs_body() { whole(&gone, other) } else { gone.contains(&other) }
                });
                if built_on { more.push(item.id); }
            }
            if more.is_empty() { break; }
            found.extend(more.iter().copied());
            pending = more;
        }
        // The sketch of a Rib or of a Hole at the points of a sketch stays, a loose sketch where it
        // is, when its feature is taken out of a part that stays (as Delete on the feature alone
        // does); it goes with the part when the whole part goes, and when it is itself built on
        // what goes (v0.34.1).
        let released: Vec<_> = gone.iter().copied().filter_map(|id| match self.item(id)?.kind {
            Kind::Rib { sketch, .. } | Kind::Hole { sketch: Some(sketch), .. }
                if !whole(&gone, id) && !ids.contains(&sketch) && !found.contains(&sketch) => Some(sketch),
            _ => None,
        }).collect();
        for sketch in released { gone.remove(&sketch); }
        let selected: HashSet<_> = ids.iter().copied().collect();
        let in_selected_part = |id| ids.iter().any(|&s| self.top_of(s) == self.top_of(id));
        let mut rows = Vec::new();
        let mut built_on = Vec::new();
        let mut with = Vec::new();
        for id in self.tree_order() {
            if !gone.contains(&id) { continue; }
            rows.push(id);
            if found.contains(&id) { built_on.push(id); }
            else if !selected.contains(&id) {
                with.push(id);
            }
        }
        let label = |id: ItemId| {
            let item = self.item(id).unwrap();
            if headings.contains(&id) && selected.contains(&id) {
                let part = self.part_name(id).unwrap_or_else(|| item.name.clone());
                return if rows.len() > 1 && part != item.name { format!("{part} ({})", item.name) } else { part };
            }
            if in_selected_part(id) { return item.name.clone(); }
            let top = self.top_of(id);
            match self.part_name(top) {
                Some(part) if self.item(top).is_some_and(|i| i.is_body()) => format!("{} in {part}", item.name),
                _ => item.name.clone(),
            }
        };
        let asked: Vec<_> = ids.iter().copied().filter(|id| self.item(*id).is_some()).map(label).collect();
        let names = |ids: &[ItemId]| list(&ids.iter().copied().map(label).collect::<Vec<_>>());
        let it = if asked.len() == 1 { "it" } else { "them" };
        let mut sentences = if built_on.is_empty() {
            vec![if with.is_empty() { format!("Delete {}?", list(&asked)) }
                else { format!("Delete {} together with {}?", list(&asked), names(&with)) }]
        } else {
            let mut words = vec![format!("Delete {} and what is built on {it}: {}?", list(&asked), names(&built_on))];
            if !with.is_empty() { words.push(format!("{} {} with them", names(&with), if with.len() == 1 { "goes" } else { "go" })); }
            words
        };
        // A Hole on a round face named for its end: the row that makes that end, as the current
        // build says; where it has not said, that any row under it may (delete4, ruling 1).
        for &hole in built_on.iter().filter(|id| measured.contains(id)) {
            sentences.push(match ends.get(&hole) {
                Some(rows) => {
                    let makers: Vec<_> = rows.iter().copied().filter(|r| gone.contains(r)).collect();
                    format!("{} is measured from the end of its round face that {} {}", label(hole), names(&makers),
                        if makers.len() == 1 { "makes" } else { "make" })
                }
                None => format!("{} is measured from an end of a round face that what goes may make", label(hole)),
            });
        }
        // The first feature of a part: everything in it is built on it.
        // Said only when it is: every row of the part goes.
        let all_of = |root: ItemId| {
            let mut tree = vec![root];
            while let Some(row) = tree.pop() {
                if !gone.contains(&row) { return false; }
                tree.extend(self.inputs_of(row).into_iter().map(|i| i.id));
            }
            true
        };
        // What stays of a part whose rows above it go stands on its own, where it was.
        let loose: Vec<_> = self.tree_order().into_iter()
            .filter(|&id| !gone.contains(&id) && self.item(id).is_some_and(|i| i.is_body())
                && self.parent_of(id).is_some_and(|p| gone.contains(&p)
                    && self.item(p).and_then(|p| p.stock_input()) != Some(id)))
            .collect();
        if !loose.is_empty() {
            sentences.push(format!("{} {} as a part of {}, where {}",
                names(&loose), if loose.len() == 1 { "stays" } else { "stay" },
                if loose.len() == 1 { "its own" } else { "their own" }, if loose.len() == 1 { "it is" } else { "they are" }));
        }
        let part_roots: HashSet<ItemId> = self.part_headings().iter().map(|(root, _)| *root).collect();
        for (root, part) in self.part_headings() {
            if all_of(*root) && !(headings.contains(root) && selected.contains(root)) {
                // Other parts' rows that go: a plane or a sketch of no part is not another part
                // (smalls2 D.4: Delete Plane 1 said "and what other parts build on it" of a
                // plane under Part 1 alone).
                // Said only where another part that goes builds on this one: one of its rows
                // refers to a row of this part, directly or through a plane or a sketch of no part
                // (review AS, 5: two parts on one plane, each its own, were called dependents).
                let others_going: HashSet<ItemId> = rows.iter().map(|&id| self.top_of(id))
                    .filter(|top| top != root && part_roots.contains(top)).collect();
                let outside = others_going.into_iter().any(|other| {
                    let mut seen = HashSet::new();
                    let mut pending: Vec<ItemId> = rows.iter().copied().filter(|&id| self.top_of(id) == other).collect();
                    while let Some(id) = pending.pop() {
                        if !seen.insert(id) { continue; }
                        for (_, target) in self.references_of(id) {
                            let top = self.top_of(target);
                            if top == *root { return true; }
                            if !part_roots.contains(&top) { pending.push(target); }
                        }
                    }
                    false
                });
                let others = rows.iter().any(|&id| self.top_of(id) != *root);
                sentences.push(if outside {
                    format!("That is all of {part}, and what other parts build on it")
                } else if others {
                    format!("That is all of {part}")
                } else {
                    format!("That is all of {part}, as Shift+Delete")
                });
            }
        }
        // "Only" is offered wherever it can be taken (delete4, ruling 1): what stood on the
        // selected rows stays, and fails with its reason or is re-pointed. It is withheld only
        // where the document could not hold the rows left without the selected ones (a repeat
        // without its seed, a feature without its sketch, a sketch on a plane that goes): a file
        // could not be saved that way, and the bar says why.
        let mut alone = None;
        if !whole_parts && !built_on.is_empty() {
            match self.build_snapshot().delete_rows(ids, headings) {
                Ok(_) => alone = Some(format!("Delete {} only", list(&asked))),
                Err(refusal) => sentences.push(format!("{} cannot go alone: {}", list(&asked), alone_refusal(&refusal))),
            }
        }
        // The question, then what it means, one sentence each: "Delete Cut 1 ...: Chamfer 1? Extrude 1
        // and Sketch 3 go with them".
        let question = match sentences.split_first() {
            Some((ask, [])) => ask.clone(),
            Some((ask, rest)) => format!("{ask} {}", rest.join(". ")),
            None => unreachable!(),
        };
        Ok(DeletePlan {
            selected: ids.to_vec(), rows, built_on, with, headings: headings.clone(), whole_parts, question, alone, ends: ends.clone(), revision: self.revision,
        })
    }

    /// Carry out a plan made on this revision of the document: every row it names goes, in one
    /// step that one Undo brings back. Anything else that comes later stays and is rebuilt.
    /// Returns the surviving stock to select and what was done.
    pub fn delete_planned(&mut self, plan: &DeletePlan) -> Result<(Vec<ItemId>, String), String> {
        let current = self.plan_deletion_measured(&plan.selected, &plan.headings, plan.whole_parts, &plan.ends)?;
        if current != *plan {
            return Err("The document changed while Delete asked. Nothing was deleted; press Delete again".into());
        }
        if (plan.whole_parts || plan.selected.iter().all(|id| plan.headings.contains(id))) && plan.built_on.is_empty() {
            let mut roots = Vec::new();
            for &id in &plan.selected {
                let root = self.top_of(id);
                if !roots.contains(&root) { roots.push(root); }
            }
            let kind = |id| match self.item(id) {
                Some(item) if item.is_body() => ("part", "parts"),
                Some(item) if item.reference_plane().is_some() => ("plane", "planes"),
                Some(item) if matches!(item.kind, Kind::Sketch(_)) => ("sketch", "sketches"),
                _ => ("row", "rows"),
            };
            let noun = roots.first().map(|&id| kind(id)).filter(|k| roots.iter().all(|&id| kind(id) == *k))
                .unwrap_or(("row", "rows"));
            let removed = self.remove_parts(&roots);
            let count = removed.len();
            return Ok((Vec::new(), format!("Deleted {count} {}: {}", if count == 1 { noun.0 } else { noun.1 }, removed.join(", "))));
        }
        let gone: HashSet<_> = plan.rows.iter().copied().collect();
        let whole = |doc: &Document, mut id: ItemId| loop {
            if !gone.contains(&id) { return false; }
            match doc.item(id).and_then(|i| i.stock_input()) {
                Some(stock) => id = stock,
                None => return true,
            }
        };
        let depth = |doc: &Document, id: ItemId| std::iter::successors(doc.parent_of(id), |&p| doc.parent_of(p)).count();
        // Features whose stock stays are taken out of their part, outermost first; then every
        // row that goes is removed.
        let mut splices: Vec<_> = plan.rows.iter().copied()
            .filter(|&id| self.is_stock_feature(id) && !whole(self, id))
            .map(|id| (depth(self, id), id)).collect();
        splices.sort();
        let mut work = self.build_snapshot();
        let mut survivors = Vec::new();
        for (_, id) in splices {
            let item = work.item(id).unwrap().clone();
            if let Kind::Combine { mode: CombineMode::Intersect, inputs, .. } = &item.kind {
                // An Intersect's other inputs become bodies of their own where they were.
                let mut placement = (item.position, item.rotation);
                let mut parent = work.parent_of(id);
                while let Some(p) = parent.and_then(|p| work.item(p)) {
                    placement = solid_engine::compose_placements((p.position, p.rotation), placement);
                    parent = work.parent_of(p.id);
                }
                for &tool in &inputs[1..] {
                    let t = work.items.iter_mut().find(|i| i.id == tool).unwrap();
                    (t.position, t.rotation) = solid_engine::compose_placements(placement, (t.position, t.rotation));
                    t.visible = true;
                }
            }
            let stock = item.stock_input().unwrap();
            if !work.splice_source(id) { return Err(format!("{} could not be removed", item.name)); }
            if plan.selected.contains(&id) { survivors.push(stock); }
        }
        // What stood on a face of an Intersect's operand that stays now stands on that operand,
        // as when the Intersect alone is deleted (`surviving_operand`).
        let repointed: Vec<super::Item> = work.items.iter().filter(|i| !gone.contains(&i.id)).filter_map(|item| {
            let mut item = item.clone();
            let mut changed = false;
            item.repoint_supports(|_, target, name| {
                let to = gone.contains(&target).then(|| work.surviving_operand(target, name, &|r| gone.contains(&r))).flatten();
                changed |= to.is_some();
                to
            });
            changed.then_some(item)
        }).collect();
        for item in repointed {
            let slot = work.items.iter_mut().find(|i| i.id == item.id).unwrap();
            slot.kind = item.kind;
        }
        work.remember_removed_names(&gone);
        work.items.retain_mut(|item| {
            if gone.contains(&item.id) { return false; }
            if let Kind::Combine { inputs, .. } = &mut item.kind { inputs.retain(|id| !gone.contains(id)); }
            true
        });
        work.structure_changed();
        // What stays keeps its place in the world: a row that was inside a part and now stands on
        // its own takes the pose it had.
        let loose: Vec<_> = work.items.iter().map(|i| i.id)
            .filter(|&id| self.parent_of(id).is_some() && work.parent_of(id).is_none()).collect();
        for id in loose {
            let pose = self.world_pose(id);
            let item = work.items.iter_mut().find(|i| i.id == id).unwrap();
            (item.position, item.rotation) = pose;
            if item.is_body() { item.visible = true; }
        }
        // Whatever goes was named, and whatever was named goes.
        let left: HashSet<_> = work.items.iter().map(|i| i.id).collect();
        let removed: HashSet<_> = self.items.iter().map(|i| i.id).filter(|id| !left.contains(id)).collect();
        if removed != gone {
            return Err("Delete would remove something it did not name. Nothing was deleted".into());
        }
        // A part that goes whole is named with its top row: "Part 2 (Loft 1)" (delete4, ruling 4).
        let whole_part = |root: ItemId| {
            let mut tree = vec![root];
            while let Some(row) = tree.pop() {
                if !gone.contains(&row) { return false; }
                tree.extend(self.inputs_of(row).into_iter().map(|i| i.id));
            }
            true
        };
        let names: Vec<_> = plan.rows.iter().map(|&id| {
            let item = self.item(id).unwrap();
            match self.part_name(id).filter(|part| item.is_body() && self.parent_of(id).is_none() && *part != item.name && whole_part(id)) {
                Some(part) => format!("{part} ({})", item.name),
                None => item.name.clone(),
            }
        }).collect();
        let asked: Vec<_> = plan.selected.iter().filter_map(|&id| {
            let item = self.item(id)?;
            Some(if plan.headings.contains(&id) { self.part_name(id).unwrap_or_else(|| item.name.clone()) } else { item.name.clone() })
        }).collect();
        // The rows and every allocator together (adopt_staged), then the notes about names that
        // came back into view, which the staged copy collected.
        let mut notes = std::mem::take(&mut work.name_notes);
        self.adopt_staged(work);
        self.name_notes.append(&mut notes);
        let count = names.len();
        self.name_last_edit(&format!("deletion of {} and what is built on it ({count} rows)", list(&asked)));
        survivors.retain(|&id| self.item(id).is_some());
        survivors.dedup();
        Ok((survivors, format!("Deleted {count} rows: {}", list(&names))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PlaneFace, PlaneSupport, ReferencePlane, ShapeKind};
    use solid_engine::{FaceGrid, Outline, PickName, Plane, SurfaceName};

    fn face(item: u64) -> SurfaceName {
        SurfaceName { item, role: "side".into(), curve: None, parents: vec![] }
    }
    const GRID: FaceGrid = FaceGrid { origin: [0.; 3], u: [1., 0., 0.], normal: [0., 1., 0.] };

    fn plan(doc: &Document, ids: &[ItemId]) -> DeletePlan { doc.delete_plan(ids, &HashSet::new()).unwrap() }

    fn sketch_with(doc: &mut Document, edit: impl FnOnce(&mut crate::Sketch)) -> ItemId {
        let id = doc.add_sketch(Plane::Xy);
        doc.change(id, |item| if let Kind::Sketch(sk) = &mut item.kind { edit(sk) });
        id
    }

    #[test]
    fn a_fixed_sketch_on_a_body_that_goes_is_named_and_goes_and_no_row_keeps_it_as_owner() {
        // Finding 12: the sketch is fixed where it is, but it was drawn on the body that goes.
        let mut d = Document::new();
        let block = d.add(ShapeKind::Box);
        let other = d.add(ShapeKind::Sphere);
        let loose = sketch_with(&mut d, |sk| sk.fixed_stock = Some((block, false)));
        let drawn = sketch_with(&mut d, |sk| sk.fixed_stock = Some((block, true)));
        d.sketch_add(drawn, Outline::Rect { center: [0.; 2], size: [4.; 2] }).unwrap();
        let separate = d.extrude(drawn, 3.).unwrap();
        let asked = plan(&d, &[block]);
        assert_eq!(asked.built_on.iter().copied().collect::<HashSet<_>>(), [loose, drawn, separate].into());
        d.delete_planned(&asked).unwrap();
        let reopened = Document::from_json(&d.to_json()).unwrap();
        assert_eq!(reopened.items().iter().map(|i| i.id).collect::<Vec<_>>(), [other]);
        // A finish taken out passes its body on, and the fixed sketch now names that body.
        let mut d = Document::new();
        let block = d.add(ShapeKind::Box);
        let round = d.fillet(block, 1., vec![]).unwrap();
        let sketch = sketch_with(&mut d, |sk| sk.fixed_stock = Some((round, false)));
        assert!(!plan(&d, &[round]).asks());
        d.delete_unasked(&[round], &HashSet::new()).unwrap();
        assert_eq!(d.item(sketch).unwrap().sketch().unwrap().fixed_stock, Some((block, false)));
    }

    #[test]
    fn a_projection_through_a_finish_that_goes_is_repointed_to_the_body_it_passes_on() {
        // Finding 13: the edge still exists on the stock below the Fillet.
        let mut d = Document::new();
        let block = d.add(ShapeKind::Box);
        let round = d.fillet(block, 1., vec![[0., 10., 15.]]).unwrap();
        let mut sketches = vec![];
        for _ in 0..2 {
            let id = sketch_with(&mut d, |sk| { sk.projected_sources.insert(1, Some(round)); });
            d.change(id, |i| i.pick_names = vec![None, Some(PickName::new(vec![face(block), face(block)], "front/right".into()))]);
            sketches.push(id);
        }
        assert!(!plan(&d, &[round]).asks());
        d.delete_unasked(&[round], &HashSet::new()).unwrap();
        for &id in &sketches {
            assert_eq!(d.item(id).unwrap().sketch().unwrap().projected_sources[&1], Some(block));
        }
        // The body itself goes: both sketches on planes that refer to it are named and go.
        let asked = plan(&d, &[block]);
        assert_eq!(asked.built_on, sketches);
    }

    /// One document in which every kind of reference in the table occurs.
    fn every_reference() -> Document {
        let mut d = Document::new();
        let block = d.add(ShapeKind::Box);
        let tool = d.add(ShapeKind::Cylinder);
        let cut = d.combine(CombineMode::Cut, &[block, tool]).unwrap();
        let mirror = d.mirror_with_mode(cut, solid_engine::Plane3::Yz, 0., true, false).unwrap();
        let chamfer = d.chamfer(mirror, 0.5, vec![[0.; 3]]).unwrap();
        let mut named = PickName::new(vec![face(block), SurfaceName { parents: vec![face(cut)], ..face(block) }], "an edge".into());
        named.ends = vec![vec![face(tool)], vec![]];
        d.set_pick_names(chamfer, vec![Some(named)]);
        let plane = d.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset: 5. }, vec![]).unwrap();
        d.add_sketch_on_plane(plane).unwrap();
        d.change(plane, |i| if let Kind::Plane(p) = &mut i.kind {
            p.support = PlaneSupport::Face(PlaneFace { target: chamfer, grid: GRID, plane: Plane::Xz });
        });
        let profile = sketch_with(&mut d, |sk| {
            sk.attachment = Some(Box::new(crate::SketchAttachment { target: chamfer, grid: GRID, separate: false }));
            sk.fixed_stock = Some((chamfer, false));
            sk.projected_sources.insert(1, Some(chamfer));
        });
        d.sketch_add(profile, Outline::Rect { center: [0.; 2], size: [2.; 2] }).unwrap();
        d.extrude(profile, 1.).unwrap();
        let cylinder = d.add(ShapeKind::Cylinder);
        let round = d.fillet(cylinder, 1., vec![]).unwrap();
        let location = solid_engine::CylinderLocation { from_end: 5., angle: 0., upper: false, exact_end: false };
        let hole = d.hole(round, 2., None, solid_engine::FacePick { point: [15., 0., 0.], normal: [1., 0., 0.] }).unwrap();
        d.change(hole, |i| {
            if let Kind::Hole { radial, .. } = &mut i.kind { *radial = Some(location); }
            i.pick_names = vec![Some(PickName::new(vec![face(cylinder)], "the round side".into()))];
        });
        d
    }

    #[test]
    fn the_walk_of_the_list_every_reference_kind_occurs_and_its_rule_holds() {
        let d = every_reference();
        let mut kinds = HashSet::new();
        for item in d.items() {
            for (kind, other) in d.references_of(item.id) {
                kinds.insert(kind);
                // The rule of each kind: the row goes when the other goes, or, for a reference that
                // needs a body, when the other's body is gone (it has no stock to pass on).
                let breaks = !kind.needs_body() || !d.is_stock_feature(other);
                if breaks {
                    let asked = plan(&d, &[other]);
                    assert!(asked.rows.contains(&item.id), "{:?} of {} on {}: {}", kind, item.name, d.item(other).unwrap().name, asked.question());
                }
            }
        }
        use Reference::*;
        let all: HashSet<_> = [Stock, Seed, Tool, Sketch, Face, EdgeEnd, Attachment, PlaneSupport, PlaneLink, FixedStock, Projection, CylinderEnd].into();
        assert_eq!(kinds, all);
    }

    #[test]
    fn what_a_row_waits_for_and_what_it_is_built_on_are_one_relation_read_both_ways() {
        // B waits for A when A fails (`support_ids`, the history) exactly when B holds a support
        // reference to A here; and B is built on A when A is deleted with its body. The one pair
        // that differs on purpose: A a finish (a Fillet) that B's face sits on. When A fails, B
        // waits; when A is deleted, its body passes on and B is re-pointed to it, not deleted.
        let d = every_reference();
        let supports = [Reference::Attachment, Reference::Projection, Reference::FixedStock, Reference::PlaneLink, Reference::PlaneSupport];
        let mut pairs = 0;
        for item in d.items() {
            let waits: HashSet<_> = d.support_ids(item.id).into_iter().collect();
            let held: HashSet<_> = d.references_of(item.id).into_iter()
                .filter(|(kind, _)| supports.contains(kind)).map(|(_, other)| other).collect();
            assert_eq!(waits, held, "{}", item.name);
            for other in waits {
                pairs += 1;
                let asked = plan(&d, &[other]);
                if !d.is_stock_feature(other) {
                    assert!(asked.rows.contains(&item.id), "{} waits for {}", item.name, d.item(other).unwrap().name);
                }
            }
        }
        assert!(pairs >= 3, "{pairs}");
    }

    #[test]
    fn an_inner_operands_projected_edge_follows_it_when_the_intersect_goes() {
        // Review I, third pass, finding 9: one function chooses the survivor, for attachments
        // and projections alike.
        let mut d = Document::new();
        let cube = d.add(ShapeKind::Box);
        let inner = d.add(ShapeKind::Box);
        let both = d.combine(CombineMode::Intersect, &[cube, inner]).unwrap();
        let sketch = sketch_with(&mut d, |sk| { sk.projected_sources.insert(7, Some(both)); });
        d.change(sketch, |i| {
            if let Kind::Sketch(sk) = &mut i.kind { sk.part_curves.push((7, None)); }
            i.pick_names = vec![None, Some(PickName::new(vec![face(inner), face(inner)], "an edge of Box 2".into()))];
        });
        let asked = plan(&d, &[both]);
        assert!(!asked.rows.contains(&sketch), "{}", asked.question());
        d.delete_unasked(&[both], &HashSet::new()).unwrap();
        assert_eq!(d.item(sketch).unwrap().sketch().unwrap().projected_sources[&7], Some(inner));
    }
}
