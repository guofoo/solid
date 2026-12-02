//! Evaluation after an ordinary build failed. All outcomes belong to this build alone.
use super::{CombineMode, Document, ItemId, Kind};
use solid_engine::{Engine, Mesh};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Default)]
pub struct HistoryBuild {
    pub rows: HashMap<ItemId, HistoryRow>,
    pub omitted: HashSet<ItemId>,
}

pub struct HistoryRow {
    pub mesh: Option<Arc<Mesh>>,
    pub reason: Option<String>,
    pub waiting_for: Option<ItemId>,
}

impl Document {
    /// Recover in dependency order so every later operation uses the same surviving geometry.
    /// Sketch inputs are evaluated by their owning base feature.
    pub fn build_history(&self, root: ItemId, engine: &mut dyn Engine, stop: &dyn Fn() -> bool) -> Option<HistoryBuild> {
        let mut result = HistoryBuild::default();
        let mut pending = vec![self.item(root)?];
        let mut order = Vec::new();
        while let Some(item) = pending.pop() {
            if stop() { return None; }
            order.push(item);
            let mut children = self.inputs_of(item.id);
            if item.suppressed { children.truncate(1); }
            pending.extend(children.into_iter().filter(|i| i.is_body()));
        }
        for item in order.into_iter().rev() {
            if stop() { return None; }
            let mut inputs = self.inputs_of(item.id);
            if item.suppressed { inputs.truncate(1); }
            let stock = inputs.first().filter(|i| i.is_body());
            let unavailable = inputs.iter().find_map(|i| {
                let row = result.rows.get(&i.id)?;
                row.mesh.is_none().then_some(row.waiting_for.unwrap_or(i.id))
            });
            let cut_or_union = matches!(item.kind, Kind::Combine {mode: CombineMode::Cut | CombineMode::Union,..});
            let bad_tool = cut_or_union.then(|| inputs.iter().skip(1).find(|i|
                result.rows.get(&i.id).is_some_and(|row| row.reason.is_some()))).flatten();
            let repeat = item.kind.whole_body() == Some(false);
            let missing_seed = repeat && stock.is_some_and(|i| result.omitted.contains(&i.id));
            let build = |omitted: &HashSet<_>, engine: &mut dyn Engine| {
                let recipe = self.history_recipe(item.id, true, omitted).ok_or_else(|| format!("{} has no solid", item.name))?;
                engine.build_cancellable(&recipe, stop).map_err(|e| e.message)
            };
            let mut waiting_for = None;
            let attempt = if let Some(tool) = bad_tool.filter(|_| stock.is_some_and(|i| result.rows[&i.id].mesh.is_some())) {
                Err(format!("{}: its tool {} failed", item.name, tool.name))
            } else if let Some(id) = unavailable {
                waiting_for = Some(id);
                Err(format!("{} waits for {}, which failed", item.name, self.item(id)?.name))
            } else if missing_seed {
                Err(format!("{}: {} failed, so there is no feature to repeat", item.name, stock?.name))
            } else { build(&result.omitted, engine) };
            let (mesh, reason) = match attempt {
                Ok(mesh) => (Some(mesh), None),
                Err(mut reason) => {
                    if stop() { return None; }
                    let can_pass = matches!(item.kind, Kind::Fillet{..}|Kind::Chamfer{..}|Kind::Shell{..}|Kind::Hole{..})
                        || repeat || bad_tool.is_some();
                    let mesh = if waiting_for.is_none() && can_pass && stock.is_some() {
                        // Recompile with the stock placement, including translated and rotated inputs.
                        result.omitted.insert(item.id);
                        let mesh = build(&result.omitted, engine).ok();
                        if mesh.is_none() { result.omitted.remove(&item.id); }
                        mesh
                    } else { None };
                    for pick in item.pick_names.iter().flatten() {
                        let mut names: Vec<_> = pick.faces.iter().chain(pick.ends.iter().flatten()).collect();
                        while let Some(face) = names.pop() {
                            if result.omitted.contains(&face.item) {
                                reason = format!("{}: {} is not there because {} failed", item.name, pick.description, self.item(face.item)?.name);
                                break;
                            }
                            names.extend(&face.parents);
                        }
                    }
                    (mesh, Some(reason))
                }
            };
            result.rows.insert(item.id, HistoryRow { mesh, reason, waiting_for });
        }
        (!stop()).then_some(result)
    }
}

impl Document {
    /// Stock immediately before a main-line feature. The other inputs of a Boolean are tools.
    pub fn history_input(&self, id: ItemId) -> Result<ItemId, String> {
        let item = self.item(id).ok_or("Select a feature in the tree to roll back")?;
        let mut child = id;
        while let Some(parent) = self.parent_of(child) {
            if self.inputs_of(parent).first().map(|i| i.id) != Some(child) {
                return Err(format!("{} is inside a tool. Select a feature on the part’s main history", item.name));
            }
            child = parent;
        }
        self.inputs_of(id).first().filter(|i| i.is_body()).map(|i| i.id)
            .ok_or_else(|| format!("There is no body before {}. Select a later feature", item.name))
    }

    /// Insert a wrapper in a main-line stock slot, keeping its successors and recording one edit.
    /// Creation uses the same commands as at a root. A refused nested edit leaves no partial tool.
    pub fn wrap_body(&mut self, body: ItemId, create: impl FnOnce(&mut Self) -> Option<ItemId>) -> Option<ItemId> {
        let Some(parent) = self.parent_of(body) else { return create(self); };
        if self.history_input(parent).ok()? != body || self.repeated_by(body).is_some() { return None; }
        let mut staged = self.build_snapshot();
        staged.insertion_body = Some(body);
        let wrapper = create(&mut staged)?;
        if wrapper < self.next_id || staged.inputs_of(wrapper).first()?.id != body { return None; }
        *staged.items.iter_mut().find(|i| i.id == parent)?.input_ids_mut().next()? = wrapper;
        if staged.items.len() > crate::file::MAX_FEATURE_DEPTH {
            let indices = staged.items.iter().enumerate().map(|(n,i)| (i.id,n)).collect();
            crate::file::validate_depth(&staged.items, &indices, staged.roots().into_iter()).ok()?;
        }
        staged.check_duplicate_copies(&[]).ok()?;
        self.record();
        self.items = staged.items;
        self.next_id = staged.next_id;
        self.changed();
        Some(wrapper)
    }
}
