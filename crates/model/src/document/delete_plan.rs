//! What Delete takes with it (v0.34, decision N-091).
//!
//! An item is *built on* another when it cannot be built without it:
//! - a feature on a body whose material is gone (the first feature of a part, or a tool,
//!   a sketch or another input it uses beside its stock);
//! - a pattern or a mirror of that feature (its seed);
//! - an item whose lasting name of a face or an edge names a face that the deleted items made
//!   (a Fillet's edges, a Hole's face, a sketch on a face or its converted edges, a plane on a face),
//!   or a sketch or a mirror on a plane that is deleted.
//!
//! What merely comes later in a part is not built on it: it stays and is rebuilt on what is
//! left. A point picked without a name cannot be told apart, so it stays too, and a rebuild
//! says whether it still finds its place (N-050).
use super::{CombineMode, Document, ItemId, Kind};
use std::collections::HashSet;

/// How many rows the question names before it says how many more there are.
const NAMED: usize = 4;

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
    question: String,
    /// The selected rows alone can go, with what is built on them left to fail with its reason.
    alone: Option<String>,
    revision: u64,
}

impl DeletePlan {
    /// Whether Delete must ask first: something not asked for goes too.
    pub fn asks(&self) -> bool { !self.built_on.is_empty() }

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

/// Every item a lasting name of a face or an edge depends on, with the faces it came from.
fn named_items(name: &solid_engine::PickName) -> impl Iterator<Item = ItemId> + '_ {
    let mut pending: Vec<_> = name.faces.iter().collect();
    std::iter::from_fn(move || {
        let face = pending.pop()?;
        pending.extend(face.parents.iter());
        Some(face.item)
    })
}

fn list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

impl Document {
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

    fn top_of(&self, id: ItemId) -> ItemId {
        let mut top = id;
        while let Some(p) = self.parent_of(top) { top = p; }
        top
    }

    /// What Delete on these rows removes. Part headings in `headings` stand for their whole part.
    /// Nothing changes; [`Document::delete_planned`] carries the plan out.
    pub fn delete_plan(&self, ids: &[ItemId], headings: &HashSet<ItemId>) -> Result<DeletePlan, String> {
        let mut gone: HashSet<ItemId> = HashSet::new();
        let mut found: HashSet<ItemId> = HashSet::new();
        let mut pending = Vec::new();
        for &id in ids {
            if self.item(id).is_none() { return Err("The selected item no longer exists".into()); }
            if headings.contains(&id) && self.parent_of(id).is_none() {
                let mut tree = vec![id];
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
                // The rows under a feature that go with it: a Cut's or a Union's tools, the sketch
                // of an Extrude, a Revolve, a Rib or a Hole at the points of a sketch.
                let keeps_tools = matches!(item.kind, Kind::Combine { mode: CombineMode::Intersect, .. });
                let stock = item.stock_input();
                for input in item.input_ids() {
                    if Some(*input) != stock && !keeps_tools { pending.push(*input); }
                }
            }
            let mut more = Vec::new();
            for item in &self.items {
                if gone.contains(&item.id) { continue; }
                let stock = item.stock_input();
                let built_on = item.input_ids().any(|&input| {
                    if Some(input) == stock {
                        whole(&gone, input) || (item.kind.whole_body() == Some(false) && gone.contains(&input))
                    } else {
                        gone.contains(&input)
                    }
                }) || item.plane_link.is_some_and(|l| gone.contains(&l.plane))
                    || item.sketch().and_then(|s| s.attachment.as_ref()).is_some_and(|a| whole(&gone, a.target))
                    || item.reference_plane().is_some_and(|p| p.support.faces().iter().any(|f| whole(&gone, f.target)))
                    || item.pick_names.iter().flatten().flat_map(named_items).any(|named| gone.contains(&named));
                if built_on { more.push(item.id); }
            }
            if more.is_empty() { break; }
            found.extend(more.iter().copied());
            pending = more;
        }
        let selected: HashSet<_> = ids.iter().copied().collect();
        let in_selected_part = |id| ids.iter().any(|&s| self.top_of(s) == self.top_of(id));
        let mut rows = Vec::new();
        let mut built_on = Vec::new();
        let mut with = Vec::new();
        for id in self.tree_order() {
            if !gone.contains(&id) { continue; }
            rows.push(id);
            if found.contains(&id) { built_on.push(id); }
            else if !selected.contains(&id) && !(headings.contains(&self.top_of(id)) && selected.contains(&self.top_of(id))) {
                with.push(id);
            }
        }
        let label = |id: ItemId| {
            let item = self.item(id).unwrap();
            if headings.contains(&id) && selected.contains(&id) {
                return self.part_name(id).unwrap_or_else(|| item.name.clone());
            }
            if in_selected_part(id) { return item.name.clone(); }
            let top = self.top_of(id);
            match self.part_name(top) {
                Some(part) if self.item(top).is_some_and(|i| i.is_body()) => format!("{} in {part}", item.name),
                _ => item.name.clone(),
            }
        };
        let asked: Vec<_> = ids.iter().copied().filter(|id| self.item(*id).is_some()).map(label).collect();
        let names = |ids: &[ItemId]| {
            let mut named: Vec<_> = ids.iter().take(NAMED).map(|&id| label(id)).collect();
            let more = ids.len().saturating_sub(NAMED);
            if more > 0 { named.push(format!("{more} more, marked in the tree")); }
            list(&named)
        };
        let it = if asked.len() == 1 { "it" } else { "them" };
        let mut sentences = vec![format!("Delete {} and what is built on {it}: {}?", list(&asked), names(&built_on))];
        if !with.is_empty() {
            sentences.push(format!("{} {} with them", names(&with), if with.len() == 1 { "goes" } else { "go" }));
        }
        // The first feature of a part: everything in it is built on it.
        for (root, part) in self.part_headings() {
            if whole(&gone, *root) && !(headings.contains(root) && selected.contains(root)) {
                let outside = rows.iter().any(|&id| self.top_of(id) != *root);
                sentences.push(if outside {
                    format!("That is all of {part}, and what other parts build on it")
                } else {
                    format!("That is all of {part}, as Shift+Delete")
                });
            }
        }
        // The question, then what it means, one sentence each: "Delete Cut 1 ...: Chamfer 1? Extrude 1
        // and Sketch 3 go with them".
        let question = match sentences.split_first() {
            Some((ask, [])) => ask.clone(),
            Some((ask, rest)) => format!("{ask} {}", rest.join(". ")),
            None => unreachable!(),
        };
        // Only a row whose dependents name its faces can go alone: they stay and fail. A feature on
        // its body, a repeat of it or a sketch on its plane cannot stand without it.
        let alone = (!built_on.is_empty() && self.build_snapshot().delete_rows(ids, headings).is_ok())
            .then(|| format!("Delete {} only", list(&asked)));
        Ok(DeletePlan {
            selected: ids.to_vec(), rows, built_on, with, headings: headings.clone(), question, alone, revision: self.revision,
        })
    }

    /// Carry out a plan made on this revision of the document: every row it names goes, in one
    /// step that one Undo brings back. Anything else that comes later stays and is rebuilt.
    /// Returns the surviving stock to select and what was done.
    pub fn delete_planned(&mut self, plan: &DeletePlan) -> Result<(Vec<ItemId>, String), String> {
        let current = self.delete_plan(&plan.selected, &plan.headings)?;
        if current.rows != plan.rows {
            return Err("The document changed while Delete asked. Nothing was deleted; press Delete again".into());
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
        work.remember_removed_names(&gone);
        work.items.retain_mut(|item| {
            if gone.contains(&item.id) { return false; }
            if let Kind::Combine { inputs, .. } = &mut item.kind { inputs.retain(|id| !gone.contains(id)); }
            true
        });
        let names: Vec<_> = plan.rows.iter().map(|&id| self.item(id).unwrap().name.clone()).collect();
        let asked: Vec<_> = plan.selected.iter().filter_map(|&id| {
            let item = self.item(id)?;
            Some(if plan.headings.contains(&id) { self.part_name(id).unwrap_or_else(|| item.name.clone()) } else { item.name.clone() })
        }).collect();
        self.record();
        self.items = work.items;
        self.structure_changed();
        let count = names.len();
        self.name_last_edit(&format!("deletion of {} and what is built on it ({count} rows)", list(&asked)));
        survivors.retain(|&id| self.item(id).is_some());
        survivors.dedup();
        Ok((survivors, format!("Deleted {count} rows: {}", list(&names))))
    }
}
