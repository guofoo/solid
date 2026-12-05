//! Selection deletion is transactional, including when two selected rows share a tree.
use super::{CombineMode, Document, ItemId, Kind};
use std::collections::HashSet;
use solid_engine::compose_placements;

/// A plane that something refers to is not deleted.
fn plane_refusal(name: &str, user: &str) -> String {
    format!("{name} was not deleted: {user} refers to it. Delete {user} first, or change what it refers to")
}

impl Document {
    /// Remove whole trees and use their visible headings in both the receipt and Undo.
    pub fn remove_parts(&mut self, ids: &[ItemId]) -> Vec<String> {
        let mut names = self.part_names();
        let roots: Vec<_> = ids.iter().copied().filter(|id| self.parent_of(*id).is_none()).collect();
        for &id in &roots {
            if let Some(item) = self.item(id) {
                names.entry(id).or_insert_with(|| item.name.clone());
            }
        }
        let before = self.items.len();
        let removed = self.remove(&roots);
        let labels: Vec<_> = removed.iter().filter_map(|id| names.remove(id)).collect();
        let count = before - self.items.len();
        let noun = if count == 1 { "item" } else { "items" };
        match labels.as_slice() {
            [] => {}
            [part] => self.name_last_edit(&format!("deletion of {part} ({count} {noun})")),
            parts => self.name_last_edit(&format!("deletion of {} parts ({count} items): {}", parts.len(), parts.join(", "))),
        }
        labels
    }

    /// Ordinary Delete returns the surviving inputs to select, and the change to report.
    pub fn delete_features(
        &mut self,
        ids: &[ItemId],
    ) -> Result<(Vec<ItemId>, String, bool), String> {
        self.delete_rows(ids,&Default::default())
    }

    /// Delete without a question, where nothing else is built on the rows: as before v0.34, and
    /// where that refuses (a row selected with its own sketch) every row the plan names goes.
    pub fn delete_unasked(&mut self, ids: &[ItemId], headings: &std::collections::HashSet<ItemId>)
        -> Result<(Vec<ItemId>, String, bool), String> {
        match self.delete_rows(ids, headings) {
            Ok(done) => Ok(done),
            Err(refusal) => {
                let plan = self.delete_plan(ids, headings)?;
                if plan.asks() { return Err(refusal); }
                self.delete_planned(&plan).map(|(selection, message)| (selection, message, true))
            }
        }
    }

    /// Heading targets remove their entire tree. Feature rows retain ordinary Delete semantics.
    pub fn delete_rows(&mut self, ids:&[ItemId], headings:&std::collections::HashSet<ItemId>)
        -> Result<(Vec<ItemId>,String,bool),String> {
        let mut order = Vec::new();
        let mut refusals = Vec::new();
        for &id in ids {
            let Some(item) = self.item(id) else {
                return Err("The selected item no longer exists".into());
            };
            let mut depth = 0;
            let mut owner = id;
            while let Some(p) = self.parent_of(owner) {
                depth += 1;
                owner = p;
            }
            if headings.contains(&owner) && ids.contains(&owner) {
                if owner != id { continue; }
                if !item.is_body() { return Err("Select a part heading".into()); }
            } else if let Some(user) = self.plane_dependent(id).filter(|user| !ids.contains(&user.id)) {
                refusals.push(plane_refusal(&item.name, &user.name));
            } else if let Some(reason) = self.repeated_feature_refusal(id, false) {
                refusals.push(reason);
            } else if let Some(p) = self.parent_of(id).and_then(|p| self.item(p)) {
                if !item.kind.is_modifier() && !matches!(item.kind, Kind::Combine { .. }) {
                    // Nothing is deleted: say so first, then why, then what would delete it (N-088).
                    let action = if p.kind.is_modifier() && self.repeated_by(p.id).is_none() {
                        format!("Delete {} first, or press Shift+Delete to delete the whole part", p.name)
                    } else if self.parent_of(p.id).is_none()
                        && !matches!(p.kind, Kind::Combine { .. })
                    {
                        format!("Delete {} to delete both", p.name)
                    } else {
                        "Press Shift+Delete to delete the whole part".into()
                    };
                    refusals.push(format!("{} was not deleted: {} is built on it. {action}", item.name, p.name));
                }
            }
            if !order.iter().any(|&(_, i)| i == id) {
                order.push((depth, id));
            }
        }
        if !refusals.is_empty() {
            return Err(refusals.join(". "));
        }
        // A selected Plane can be removed once the other selected edits remove its users.
        order.sort_by_key(|&(depth, id)| (
            self.item(id).is_some_and(|item| item.reference_plane().is_some()),
            std::cmp::Reverse(depth),
        ));
        let mut work = self.build_snapshot();
        work.begin_group();
        let mut survivors = Vec::new();
        let mut messages = Vec::new();
        let mut objects = Vec::new();
        for (_, id) in order {
            let item = work.item(id).unwrap();
            let name = item.name.clone();
            if headings.contains(&id) && work.parent_of(id).is_none() {
                let part = self.part_name(id).unwrap_or(name);
                if work.remove(&[id]).is_empty() { return Err(format!("{part} could not be deleted")); }
                objects.push(part);
                continue;
            }
            if !item.kind.is_modifier() && !matches!(item.kind, Kind::Combine { .. }) {
                if item.reference_plane().is_some() {
                    if let Some(user) = work.plane_dependent(id) {
                        return Err(plane_refusal(&name, &user.name));
                    }
                }
                // A row's own sketches go with it, and the receipt names each (v0.34.1, N-097):
                // "Deleted Loft 1 with Sketch 1 and Sketch 2".
                let mut under = Vec::new();
                let mut tree: Vec<_> = work.inputs_of(id).into_iter().map(|i| i.id).collect();
                while let Some(row) = tree.pop() {
                    if let Some(i) = work.item(row) { under.push(i.name.clone()); }
                    tree.extend(work.inputs_of(row).into_iter().map(|i| i.id));
                }
                under.sort();
                // A part's first and only feature takes its part with it: the receipt names the
                // part too (delete4, ruling 4): "Deleted Part 2 (Loft 1 with Sketch 3 and Sketch 4)".
                let part = (item.is_body() && work.parent_of(id).is_none()).then(|| self.part_name(id)).flatten()
                    .filter(|part| *part != name);
                work.remove(&[id]);
                let rows = match under.as_slice() {
                    [] => name,
                    [one] => format!("{name} with {one}"),
                    [rest @ .., last] => format!("{name} with {} and {last}", rest.join(", ")),
                };
                objects.push(match part { Some(part) => format!("{part} ({rows})"), None => rows });
                continue;
            }
            let erase_tools = matches!(
                item.kind,
                Kind::Combine {
                    mode: CombineMode::Cut | CombineMode::Union,
                    ..
                }
            );
            let inputs = work.inputs_of(id);
            let base = inputs[0].id;
            let tools: Vec<_> = inputs[1..].iter().map(|i| (i.id, i.name.clone())).collect();
            // Additional inputs of an Intersect become independent roots, even if
            // the Intersect itself was placed inside another feature.
            let rib = matches!(item.kind, Kind::Rib { .. } | Kind::Hole { sketch: Some(_), .. });
            if !erase_tools && !rib && !tools.is_empty() {
                let mut placement = (item.position, item.rotation);
                let mut parent = work.parent_of(id);
                while let Some(p) = parent.and_then(|p| work.item(p)) {
                    placement = compose_placements((p.position, p.rotation), placement);
                    parent = work.parent_of(p.id);
                }
                for &(tool, _) in &tools {
                    let t = work.items.iter_mut().find(|i| i.id == tool).unwrap();
                    (t.position, t.rotation) =
                        compose_placements(placement, (t.position, t.rotation));
                    if !t.position.iter().chain(&t.rotation).all(|v| v.is_finite()) {
                        return Err(format!("{name} could not be removed"));
                    }
                    t.visible = true;
                }
            }
            if !work.splice_source(id) {
                return Err(format!("{name} could not be removed"));
            }
            survivors.push(base);
            if erase_tools {
                // Every row under a tool goes with it, and the receipt names each (N-097).
                let mut under = Vec::new();
                let mut tree: Vec<_> = tools.iter().map(|t| t.0).collect();
                while let Some(row) = tree.pop() {
                    if let Some(i) = work.item(row) { under.push(i.name.clone()); }
                    tree.extend(work.inputs_of(row).into_iter().map(|i| i.id));
                }
                work.remove(&tools.iter().map(|t| t.0).collect::<Vec<_>>());
                let names = under.join(", ");
                // What went and what it took, and nothing else (delete4, ruling 4): the row it was
                // built on was never at risk and is not named.
                messages.push(format!(
                    "Removed {name} with its tool{} {names}",
                    if tools.len() == 1 { "" } else { "s" }
                ));
            } else if !tools.is_empty() {
                survivors.extend(tools.iter().map(|t| t.0));
                // A Rib's or a Hole's own sketch was at risk and stays, loose where it is.
                messages.push(if rib { format!("Removed {name}. Its sketch {} stays", tools[0].1) }
                    else { format!("Removed {name}. Its inputs stay as separate bodies") });
            } else {
                messages.push(format!("Removed {name}"));
            }
        }
        let feature = !messages.is_empty();
        if !objects.is_empty() {
            messages.push(format!("Deleted {}", objects.join(", ")));
        }
        // Nothing keeps a row that went as its owner: a "(fixed)" sketch whose stock went stays
        // fixed where it is, on no part (v0.34.1, N-097). An edge projected from a body that went
        // keeps its source, and its sketch says the edge is gone, to be released or replaced.
        let left: HashSet<_> = work.items.iter().map(|i| i.id).collect();
        for item in &mut work.items {
            if let Kind::Sketch(sk) = &mut item.kind {
                if sk.fixed_stock.is_some_and(|(stock, _)| !left.contains(&stock)) { sk.fixed_stock = None; }
            }
        }
        if self.items != work.items {
            // The rows and every allocator together (adopt_staged), then the notes about names that
            // came back into view, which the staged copy collected.
            let mut notes = std::mem::take(&mut work.name_notes);
            self.adopt_staged(work);
            self.name_notes.append(&mut notes);
        }
        survivors.retain(|&id| self.item(id).is_some());
        survivors.dedup();
        Ok((survivors, messages.join(". "), feature))
    }
}
