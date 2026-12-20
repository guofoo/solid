//! Evaluation after an ordinary build failed. All outcomes belong to this build alone.
use super::{CombineMode, Document, ExtrusionEnd, ItemId, Kind};
use solid_engine::{BuildError, Engine, Mesh};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Default)]
pub struct HistoryBuild {
    pub rows: HashMap<ItemId, HistoryRow>,
    pub omitted: HashSet<ItemId>,
    /// A failed sketch still has its support's selectable edges. These meshes belong
    /// to the editor. They are never stock for an extrusion or another solid operation.
    pub sketch_supports: HashMap<ItemId, Arc<Mesh>>,
}

impl HistoryBuild {
    /// Failed operations in tree document order, including a failed base of an omitted tool.
    pub fn failed_items<'a>(&'a self, doc: &'a Document) -> impl Iterator<Item = &'a super::Item> {
        doc.items().iter().filter(|i| {
            !i.suppressed && self.rows
                .get(&i.id)
                .is_some_and(|r| r.failure.is_some() && r.waiting_for.is_none())
        })
    }
}

pub struct HistoryRow {
    pub mesh: Option<Arc<Mesh>>,
    pub failure: Option<BuildError>,
    pub waiting_for: Option<ItemId>,
}

impl HistoryRow {
    fn failed(error: BuildError) -> Self {
        Self { mesh: None, failure: Some(error), waiting_for: None }
    }

    pub fn reason(&self) -> Option<&str> {
        self.failure.as_ref().map(|why| why.message.as_str())
    }
}

impl Document {
    fn waiting_reason(&self, item: &super::Item, id: ItemId, result: &HistoryBuild) -> BuildError {
        let cause = self.item(id).map_or("its input", |i| i.name.as_str());
        BuildError::waiting_for(&item.name, cause, result.rows[&id].failure.as_ref())
    }

    /// What this item stands on during evaluation: like `support_ids`, except
    /// each followed edge resolves through `projection_stock` to the stock its
    /// projection reads (Law V (a), (c), N-459/N-496).
    pub fn evaluated_support_ids(&self, id: ItemId, rolled: &HashSet<ItemId>) -> Vec<ItemId> {
        self.item(id).map(|item| self.history_support_ids(item, rolled)).unwrap_or_default()
    }

    /// Supports this item stands on in history evaluation: projected edges
    /// resolve to the walked-up stock the projection reads (Law V (a), N-459).
    fn history_support_ids(&self, item: &super::Item, rolled: &HashSet<ItemId>) -> Vec<ItemId> {
        item.supports()
            .into_iter()
            .map(|(kind, id)| match kind {
                super::Reference::Projection => {
                    self.projection_stock(item.id, id, rolled).map_or(id, |body| body.id)
                }
                _ => id,
            })
            .collect()
    }

    /// What failed under the face, plane, or followed edge this item stands on,
    /// answered from a history's rows and left-out set (Law V (h), N-524).
    /// A feature left out by the history is stepped through to its stock and never
    /// named; a feature whose history row kept a mesh is not waited for.
    /// `pending_failure` names a support that failed before its history arrived.
    pub fn failed_support_in<'a>(
        &self,
        id: ItemId,
        rolled: &HashSet<ItemId>,
        row_of: impl Fn(ItemId) -> Option<&'a HistoryRow>,
        is_omitted: impl Fn(ItemId) -> bool,
        pending_failure: impl Fn(ItemId) -> bool,
    ) -> Option<ItemId> {
        let item = self.item(id)?;
        let mut seen = HashSet::new();
        let mut supports: Vec<ItemId> = self.history_support_ids(item, rolled);
        let mut pending_plane = None;
        while let Some(id) = supports.pop() {
            if !seen.insert(id) { continue; }
            if let Some(row) = row_of(id) {
                if row.mesh.is_none() && row.failure.is_some() {
                    // A failed finish passes its body on (N-050): what stands on it stands on that
                    // body, as when the finish is deleted (v0.34.1, decision N-097).
                    if let Some(stock) = self.item(id).and_then(|i| i.stock_input())
                        .filter(|_| is_omitted(id)) {
                        supports.push(stock);
                        continue;
                    }
                    return Some(row.waiting_for.unwrap_or(id));
                }
            } else if let Some(support) = self.item(id).filter(|i| i.reference_plane().is_some()) {
                if pending_failure(id) { pending_plane.get_or_insert(id); }
                supports.extend(support.reference_ids());
                continue;
            } else if pending_failure(id) {
                return Some(id);
            }
            if let Some(support) = self.item(id).filter(|i| i.reference_plane().is_some()) {
                supports.extend(support.reference_ids());
            }
        }
        pending_plane
    }

    /// What failed under the face or plane this item stands on, through planes on planes:
    /// the failed row's own cause where it waits too.
    fn failed_support(&self, item: &super::Item, result: &HistoryBuild) -> Option<ItemId> {
        self.failed_support_in(
            item.id,
            &HashSet::new(),
            |id| result.rows.get(&id),
            |id| result.omitted.contains(&id),
            |_| false,
        )
    }

    fn history_inputs(&self, item: &super::Item) -> Vec<&super::Item> {
        let mut children = self.inputs_of(item.id);
        if item.suppressed { children.truncate(1); }
        children.retain(|i| i.is_body() || self.sketch_has_support(i.id));
        children
    }

    /// Recover in dependency order so every later operation uses the same surviving geometry.
    /// A base feature needs its sketch placement before it can make a body.
    pub fn build_history(
        &self,
        root: ItemId,
        engine: &mut dyn Engine,
        stop: &dyn Fn() -> bool,
    ) -> Option<HistoryBuild> {
        let mut result = HistoryBuild::default();
        if stop() { return None; }
        let Some(body) = self.item(root).filter(|i| i.is_body()) else {
            result.rows.insert(root, HistoryRow::failed(BuildError::new(format!("No body to build at item {root}"))));
            return Some(result);
        };
        // Ownership determines which rows this result publishes. Face and
        // plane references also determine which bodies must build first.
        let mut owned = HashSet::new();
        let mut tree = vec![body];
        while let Some(item) = tree.pop() {
            if stop() { return None; }
            owned.insert(item.id);
            tree.extend(self.history_inputs(item));
        }
        let mut seen = HashSet::new();
        let mut pending = vec![(body, false)];
        while let Some((item, ready)) = pending.pop() {
            if !ready {
                if stop() { return None; }
                if !seen.insert(item.id) { continue; }
                pending.push((item, true));
                pending.extend(self.history_inputs(item).into_iter().rev().map(|i| (i, false)));
                if !item.suppressed {
                    let empty = HashSet::new();
                    pending.extend(
                        self.history_support_ids(item, &empty)
                            .into_iter()
                            .filter_map(|id| self.item(id))
                            .map(|i| (i, false)),
                    );
                }
                continue;
            }
            // A plane's consumer evaluates it in the consumer's frame.
            if item.reference_plane().is_some() { continue; }
            if stop() {
                return None;
            }
            if !item.is_body() {
                // A sketch on a base datum already has its frame. Only a
                // face-backed sketch needs a drawing recipe evaluated here.
                if self.base_plane_sketch_frame(item.id).is_some() { continue; }
                // A sketch on a face or a plane whose part did not build waits for what
                // failed; it has not failed itself (review I, finding 7).
                if let Some(cause) = self.failed_support(item, &result) {
                    let reason = self.waiting_reason(item, cause, &result);
                    result.rows.insert(item.id, HistoryRow { mesh: None, failure: Some(reason), waiting_for: Some(cause) });
                    continue;
                }
                let Some(plane) = self.drawing_plane_in_history(item.id, &result.omitted) else {
                    result.rows.insert(item.id, HistoryRow::failed(BuildError::new(format!("{} has no support plane", item.name))));
                    continue;
                };
                let failure = match engine.build_cancellable(&plane, stop) {
                    Ok(mesh) => mesh.sketch_error.clone().inspect(|_| {
                        result.sketch_supports.insert(item.id, mesh);
                    }),
                    Err(error) => Some(error),
                };
                if let Some(error) = failure {
                    if stop() { return None; }
                    result.rows.insert(item.id, HistoryRow::failed(error));
                }
                continue;
            }
            let inputs = self.history_inputs(item);
            let stock = inputs.first().filter(|i| i.is_body());
            let unavailable = inputs.iter().find_map(|i| {
                let row = result.rows.get(&i.id)?;
                row.mesh
                    .is_none()
                    .then_some(row.waiting_for.unwrap_or(i.id))
            });
            // A Hole's or a Rib's sketch that failed: the feature fails with it and passes its
            // body on, so the part keeps the body its other rows make (v0.34.1, N-097).
            let failed_sketch = matches!(item.kind, Kind::Rib { .. } | Kind::Hole { sketch: Some(_), .. })
                .then(|| inputs.iter().skip(1).find(|i| result.rows.get(&i.id).is_some_and(|r| r.mesh.is_none())))
                .flatten()
                .filter(|_| stock.is_some_and(|s| result.rows.get(&s.id).is_some_and(|r| r.mesh.is_some())));
            let cut_or_union = matches!(
                item.kind,
                Kind::Combine {
                    mode: CombineMode::Cut | CombineMode::Union,
                    ..
                }
            );
            let bad_tool = cut_or_union
                .then(|| {
                    inputs.iter().skip(1).find(|i| {
                        result
                            .rows
                            .get(&i.id)
                            .is_some_and(|row| row.failure.is_some())
                    })
                })
                .flatten();
            let repeat = item.kind.whole_body() == Some(false);
            let missing_seed = stock.filter(|i| {
                !item.suppressed && repeat && result.omitted.contains(&i.id)
            });
            let build = |omitted: &HashSet<_>, engine: &mut dyn Engine| {
                let recipe = self
                    .history_recipe(item.id, true, omitted)
                    .ok_or_else(|| BuildError::new(format!("{} has no solid", item.name)))?;
                engine.build_cancellable(&recipe, stop)
            };
            let mut waiting_for = None;
            let attempt = if let Some(tool) =
                bad_tool.filter(|_| stock.is_some_and(|i| result.rows[&i.id].mesh.is_some()))
            {
                // A tool built from a sketch with a missing driver is waiting for that
                // sketch. The combination can pass on its good stock while it waits.
                waiting_for = result.rows[&tool.id].waiting_for.filter(|id|
                    self.item(*id).and_then(super::Item::sketch).is_some_and(|s| !s.part_curves.is_empty()));
                if let Some(id) = waiting_for {
                    Err(self.waiting_reason(item, id, &result))
                } else {
                    Err(BuildError::about_feature(&item.name, format_args!("its tool {} failed", tool.name)))
                }
            } else if let Some(sketch) = failed_sketch {
                // Where to press, built from the repairs the sketch offers (delete4, ruling 2).
                let lost = result.rows.get(&sketch.id).and_then(|r| r.failure.as_ref()).is_some_and(BuildError::is_lost_curve);
                Err(BuildError::about_feature(&item.name, if lost {
                    format!("its sketch {} failed. Select {}, press Edit Sketch, {}", sketch.name, sketch.name, self.lost_curve_order(sketch.id))
                } else {
                    format!("its sketch {} failed. Select {} to see why", sketch.name, sketch.name)
                }))
            } else if let Some(id) = unavailable {
                waiting_for = Some(id);
                Err(self.waiting_reason(item, id, &result))
            } else if let Some(seed) = missing_seed {
                Err(BuildError::about_feature(&item.name, format_args!(
                    "{} failed, so there is no feature to repeat", seed.name
                )))
            } else {
                build(&result.omitted, engine)
            };
            let (mesh, failure) = match attempt {
                Ok(mesh) => (Some(mesh), None),
                Err(mut reason) => {
                    if stop() {
                        return None;
                    }
                    if matches!(item.kind, Kind::Fillet { .. } | Kind::Chamfer { .. }) {
                        if let Some(input) = stock.and_then(|i| result.rows[&i.id].mesh.as_deref()) {
                            super::FinishEdges::name_beside(&mut reason, input);
                        }
                    }
                    let can_pass = matches!(
                        item.kind,
                        Kind::Fillet { .. }
                            | Kind::Chamfer { .. }
                            | Kind::Shell { .. }
                            | Kind::Hole { .. }
                            | Kind::Pattern { .. }
                            | Kind::Mirror { keep: true, .. }
                            | Kind::Rib { .. }
                    ) || repeat
                        || bad_tool.is_some()
                        || matches!(item.kind, Kind::Combine { end, .. } if end != ExtrusionEnd::Blind);
                    let can_pass_stock = can_pass && stock.is_some_and(|i| result.rows[&i.id].mesh.is_some());
                    let mesh = if can_pass_stock && (waiting_for.is_none() || bad_tool.is_some()) {
                        // Recompile with the stock placement, including translated and rotated inputs.
                        result.omitted.insert(item.id);
                        let mesh = build(&result.omitted, engine).ok();
                        if mesh.is_none() {
                            result.omitted.remove(&item.id);
                        }
                        mesh
                    } else {
                        None
                    };
                    for pick in item.pick_names.iter().flatten() {
                        let mut names: Vec<_> = pick
                            .faces
                            .iter()
                            .chain(pick.ends.iter().flatten())
                            .collect();
                        while let Some(face) = names.pop() {
                            if result.omitted.contains(&face.item) {
                                reason = BuildError::about_feature(&item.name, format_args!(
                                    "{} is not there because {} failed", pick.description, self.item(face.item).map_or("its input", |i| i.name.as_str())
                                ));
                                break;
                            }
                            names.extend(&face.parents);
                        }
                    }
                    (mesh, Some(reason))
                }
            };
            result.rows.insert(
                item.id,
                HistoryRow {
                    mesh,
                    failure,
                    waiting_for,
                },
            );
        }
        result.rows.retain(|id, _| owned.contains(id));
        result.sketch_supports.retain(|id, _| owned.contains(id));
        (!stop()).then_some(result)
    }
}

impl Document {
    /// Rows removed from view by a rollback: the suffix of the main history
    /// and every tool owned by that suffix. The stock keeps all its inputs.
    pub fn rolled_back_rows(&self, anchor: ItemId) -> HashSet<ItemId> {
        let mut excluded = HashSet::new();
        let mut tools = Vec::new();
        let mut next = Some(anchor);
        while let Some(id) = next {
            excluded.insert(id);
            tools.extend(self.inputs_of(id).into_iter().skip(1));
            next = self.parent_of(id);
        }
        while let Some(tool) = tools.pop() {
            excluded.insert(tool.id);
            tools.extend(self.inputs_of(tool.id));
        }
        excluded
    }

    /// Stock immediately before a main-line feature. The other inputs of a Boolean are tools.
    pub fn history_input(&self, id: ItemId) -> Result<ItemId, String> {
        let item = self
            .item(id)
            .ok_or("Select a feature in the tree to roll back")?;
        let mut child = id;
        while let Some(parent) = self.parent_of(child) {
            if self.inputs_of(parent).first().map(|i| i.id) != Some(child) {
                return Err(format!(
                    "{} is inside a tool. Select a feature on the part’s main history",
                    item.name
                ));
            }
            child = parent;
        }
        self.inputs_of(id)
            .first()
            .filter(|i| i.is_body())
            .map(|i| i.id)
            .ok_or_else(|| {
                format!(
                    "There is no body before {}. Select a later feature",
                    item.name
                )
            })
    }

    pub fn seed_insertion_refusal(&self, stock: ItemId) -> Option<String> {
        let pattern = self.repeated_by(stock)?;
        Some(format!("{} repeats this feature. Insert before its seed or after {}", pattern.name, pattern.name))
    }

    /// Combine the displayed stock with independent tools, keeping each tool
    /// in its world placement when it moves into a nested stock slot.
    pub fn combine_at(&mut self, mode: CombineMode, inputs: &[ItemId]) -> Result<ItemId, String> {
        let message = "Select two or more bodies: the first one selected is the base";
        let (&stock, tools) = inputs.split_first().ok_or(message)?;
        if tools.is_empty() { return Err(message.into()); }
        self.check_feature_inputs(inputs)?;
        if let Some(reason) = self.seed_insertion_refusal(stock) { return Err(reason); }
        for &tool in tools {
            if !self.item(tool).is_some_and(super::Item::is_body) { return Err(message.into()); }
            self.check_wrap(stock, tool, false)?;
        }
        let parent = self.parent_of(stock).map(|id| super::attachment::inverse(self.world_pose(id)));
        self.wrap_body(stock, |doc| {
            if let Some(parent) = parent {
                for &id in tools {
                    let item = doc.item(id)?;
                    let (position, rotation) = solid_engine::compose_placements(parent, (item.position, item.rotation));
                    if !position.iter().chain(&rotation).all(|n| n.is_finite()) { return None; }
                    doc.set_position(id, position);
                    doc.set_rotation(id, rotation);
                }
            }
            doc.combine(mode, inputs)
        }).ok_or_else(|| message.into())
    }

    /// Wrap the supplied body in its original input slot, keeping its successors and recording one edit.
    /// Creation uses the same commands as at a root. A refused nested edit leaves no partial tool.
    pub fn wrap_body(
        &mut self,
        body: ItemId,
        create: impl FnOnce(&mut Self) -> Option<ItemId>,
    ) -> Option<ItemId> {
        if !self.item(body)?.is_body() {
            return None;
        }
        let parent = self.parent_of(body);
        if self.repeated_by(body).is_some() {
            return None;
        }
        let mut staged = self.build_snapshot();
        staged.insertion_body = Some(body);
        staged.begin_group();
        let wrapper = create(&mut staged)?;
        if wrapper < self.next_id || staged.inputs_of(wrapper).first()?.id != body {
            return None;
        }
        if let Some(parent) = parent {
            *staged
                .items
                .iter_mut()
                .find(|i| i.id == parent)?
                .input_ids_mut()
                .find(|id| **id == body)? = wrapper;
            staged.reindex();
        }
        for follower in self.sketches_on_stock_slot(body) {
            staged.check_sketch_support(follower, wrapper).ok()?;
            staged.change(follower, |item| {
                if let Kind::Sketch(sk) = &mut item.kind {
                    if let Some(a) = &mut sk.attachment { a.target = wrapper; }
                    if let Some((stock, _)) = &mut sk.fixed_stock { *stock = wrapper; }
                }
            });
        }
        staged.qualify_picks_for_inserted_repeat(body, wrapper);
        let indices = staged
            .items
            .iter()
            .enumerate()
            .map(|(n, i)| (i.id, n))
            .collect();
        let mut children = HashSet::new();
        if staged
            .items
            .iter()
            .flat_map(super::Item::input_ids)
            .any(|id| !children.insert(*id))
        {
            return None;
        }
        let roots = staged.items.iter().filter(|i| !children.contains(&i.id));
        crate::file::validate_depth(&staged.items, &indices, roots).ok()?;
        staged.check_duplicate_copies(&[]).ok()?;
        self.adopt_staged(staged);
        Some(wrapper)
    }

    /// Give the newly inserted repeat's `instance 0` to every saved pick of every later row
    /// that sees `wrapper` (decisions N-472 R(a), N-502 R(e3), N-525 R(f1)). Runs inside
    /// `wrap_body`'s staged group so the whole insert stays one Undo step and builds no geometry.
    fn qualify_picks_for_inserted_repeat(&mut self, body: ItemId, wrapper: ItemId) {
        let Some(wrapper_item) = self.item(wrapper) else {
            return;
        };
        let Some(whole_body) = wrapper_item.kind.whole_body() else {
            return;
        };
        let repeated = self.repeated_items_for_insert(body, whole_body);
        if repeated.is_empty() {
            return;
        }
        for (id, slots_to_qualify) in self.pick_slots_seeing_wrapper(wrapper) {
            let needs_change = self.item(id).is_some_and(|item| {
                slots_to_qualify.iter().any(|&slot| {
                    item.pick_names
                        .get(slot)
                        .and_then(Option::as_ref)
                        .is_some_and(|pick| {
                            let mut probe = pick.clone();
                            probe.qualify_for_inserted_repeat(wrapper, &repeated)
                        })
                })
            });
            if needs_change {
                self.change(id, |item| {
                    for &slot in &slots_to_qualify {
                        if let Some(Some(pick)) = item.pick_names.get_mut(slot) {
                            pick.qualify_for_inserted_repeat(wrapper, &repeated);
                        }
                    }
                });
            }
        }
    }

    /// Re-apply the repeat's reach delta on every later pick that sees `wrapper` when
    /// `Whole body` changes (decision N-502 R(e1)). Only surfaces whose repeat reach actually
    /// changed (`added` / `removed`) are edited, and any pick carrying a copy mark
    /// (`instance k`, k >= 1) of `wrapper` is never touched.
    pub(super) fn rewrite_picks_for_whole_body_toggle(
        &mut self,
        wrapper: ItemId,
        body: ItemId,
        old_whole: bool,
        new_whole: bool,
    ) {
        let old_rep = self.repeated_items_for_insert(body, old_whole);
        let new_rep = self.repeated_items_for_insert(body, new_whole);
        let added: HashSet<ItemId> = new_rep.difference(&old_rep).copied().collect();
        let removed: HashSet<ItemId> = old_rep.difference(&new_rep).copied().collect();
        if added.is_empty() && removed.is_empty() {
            return;
        }
        for (id, slots) in self.pick_slots_seeing_wrapper(wrapper) {
            let needs_change = self.item(id).is_some_and(|item| {
                slots.iter().any(|&slot| {
                    item.pick_names
                        .get(slot)
                        .and_then(Option::as_ref)
                        .filter(|pick| !pick_has_copy_of(pick, wrapper))
                        .is_some_and(|pick| {
                            let mut probe = pick.clone();
                            let mut changed = false;
                            if !removed.is_empty() {
                                changed |= strip_original_for_repeat(&mut probe, wrapper, &removed);
                            }
                            if !added.is_empty() {
                                changed |= probe.qualify_for_inserted_repeat(wrapper, &added);
                            }
                            changed
                        })
                })
            });
            if needs_change {
                self.change(id, |item| {
                    for &slot in &slots {
                        if let Some(Some(pick)) = item.pick_names.get_mut(slot) {
                            if pick_has_copy_of(pick, wrapper) {
                                continue;
                            }
                            if !removed.is_empty() {
                                strip_original_for_repeat(pick, wrapper, &removed);
                            }
                            if !added.is_empty() {
                                pick.qualify_for_inserted_repeat(wrapper, &added);
                            }
                        }
                    }
                });
            }
        }
    }

    fn pick_slots_seeing_wrapper(&self, wrapper: ItemId) -> Vec<(ItemId, Vec<usize>)> {
        let mut above = HashSet::new();
        let mut cur = self.parent_of(wrapper);
        while let Some(id) = cur {
            if !above.insert(id) {
                break;
            }
            cur = self.parent_of(id);
        }
        let sees = |t: ItemId| t == wrapper || above.contains(&t);
        let mut out = Vec::new();
        for item in &self.items {
            if item.pick_names.is_empty() {
                continue;
            }
            let slots: Vec<usize> = if above.contains(&item.id) {
                (0..item.pick_names.len()).collect()
            } else {
                match &item.kind {
                    Kind::Sketch(sk) => {
                        let support = sk
                            .attachment
                            .as_ref()
                            .map(|a| a.target)
                            .or_else(|| sk.fixed_stock.map(|(s, _)| s));
                        let mut slots = Vec::new();
                        if support.is_some_and(&sees) {
                            slots.push(0);
                        }
                        for (idx, &(curve_id, _)) in sk.part_curves.iter().enumerate() {
                            let target = sk
                                .projected_sources
                                .get(&curve_id)
                                .copied()
                                .flatten()
                                .or(support);
                            if target.is_some_and(&sees) {
                                slots.push(idx + 1);
                            }
                        }
                        slots
                    }
                    Kind::Plane(plane) => plane
                        .support
                        .faces()
                        .iter()
                        .enumerate()
                        .filter_map(|(slot, face)| sees(face.target).then_some(slot))
                        .collect(),
                    _ => Vec::new(),
                }
            };
            if !slots.is_empty() {
                out.push((item.id, slots));
            }
        }
        out
    }

    fn repeated_items_for_insert(&self, body: ItemId, whole_body: bool) -> HashSet<ItemId> {
        fn collect_body_subtree(doc: &Document, id: ItemId, out: &mut HashSet<ItemId>) {
            let Some(item) = doc.item(id) else {
                return;
            };
            if !item.is_body() || !out.insert(id) {
                return;
            }
            for inp in doc.inputs_of(id) {
                collect_body_subtree(doc, inp.id, out);
            }
        }
        let mut out = HashSet::new();
        if whole_body {
            collect_body_subtree(self, body, &mut out);
            return out;
        }
        let mut cur = body;
        loop {
            let Some(item) = self.item(cur) else {
                return out;
            };
            if item.kind.whole_body() == Some(false) {
                let Some(inp) = self.inputs_of(cur).first().map(|i| i.id) else {
                    return out;
                };
                cur = inp;
                continue;
            }
            match &item.kind {
                Kind::Combine {
                    mode: CombineMode::Union | CombineMode::Cut,
                    inputs,
                    ..
                } => {
                    for &tool in inputs.iter().skip(1) {
                        collect_body_subtree(self, tool, &mut out);
                    }
                }
                Kind::Hole { .. } | Kind::Rib { .. } => {
                    out.insert(item.id);
                }
                _ => {}
            }
            return out;
        }
    }
}

fn surf_has_copy_of(surface: &solid_engine::SurfaceName, repeat_id: u64) -> bool {
    if surface.item == repeat_id
        && surface
            .role
            .strip_prefix("instance ")
            .and_then(|n| n.parse::<u32>().ok())
            .is_some_and(|slot| slot >= 1)
    {
        return true;
    }
    surface.parents.iter().any(|p| surf_has_copy_of(p, repeat_id))
}

fn pick_has_copy_of(pick: &solid_engine::PickName, repeat_id: u64) -> bool {
    pick.faces.iter().any(|f| surf_has_copy_of(f, repeat_id))
        || pick.ends.iter().flatten().any(|f| surf_has_copy_of(f, repeat_id))
}

fn surf_strip_original_for_repeat(
    surface: &mut solid_engine::SurfaceName,
    repeat_id: u64,
    removed: &HashSet<ItemId>,
) -> bool {
    if surface.role.starts_with("instance ")
        || surface.role.starts_with("outline ")
        || surface.role == "section"
    {
        return false;
    }
    let mut changed = false;
    if removed.contains(&surface.item) {
        let before = surface.parents.len();
        surface
            .parents
            .retain(|p| !(p.item == repeat_id && p.is_original_instance()));
        if surface.parents.len() != before {
            changed = true;
        }
    }
    for parent in &mut surface.parents {
        changed |= surf_strip_original_for_repeat(parent, repeat_id, removed);
    }
    if changed {
        surface.parents.sort();
    }
    changed
}

fn strip_original_for_repeat(
    pick: &mut solid_engine::PickName,
    repeat_id: u64,
    removed: &HashSet<ItemId>,
) -> bool {
    let mut changed = false;
    for face in &mut pick.faces {
        changed |= surf_strip_original_for_repeat(face, repeat_id, removed);
    }
    let mut ends_changed = false;
    for (slot, end) in pick.ends.iter_mut().enumerate() {
        let beside = (slot == 0 && pick.faces.len() == 1)
            .then(|| {
                pick.piece_beside.and_then(|i| end.get(i)).map(|f| {
                    let mut c = f.clone();
                    surf_strip_original_for_repeat(&mut c, repeat_id, removed);
                    c
                })
            })
            .flatten();
        let mut this_end = false;
        for face in end.iter_mut() {
            this_end |= surf_strip_original_for_repeat(face, repeat_id, removed);
        }
        if this_end {
            end.sort();
            end.dedup();
            if let Some(target) = beside {
                pick.piece_beside = end.iter().position(|f| f == &target);
            }
            ends_changed = true;
        }
    }
    changed |= ends_changed;
    if !changed {
        return false;
    }
    if pick.faces.len() == 2 && pick.faces[0] > pick.faces[1] {
        pick.faces.swap(0, 1);
        if pick.curve_labels.len() == 2 {
            pick.curve_labels.swap(0, 1);
        }
        if let Some(first) = pick.corner_first() {
            let ends0 = pick.ends[0].clone();
            pick.set_corner(!first, ends0);
        }
    }
    if pick.faces.len() == 2 && pick.corner_first().is_none() {
        pick.ends.sort();
    }
    true
}
