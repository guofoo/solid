//! Common request and transaction for attaching extrusion tools to the displayed stock.
use super::*;
use solid_engine::{BuildError, Engine, Mesh};
use std::sync::Arc;

pub const DEFAULT_EXTRUSION_DEPTH: f64 = 10.;

/// Immutable document inputs for validating a cut off the UI thread.
pub struct DraftCut {
    revision: u64,
    document: Document,
    stock: ItemId,
    sketch: ItemId,
}

/// A validated edit and its preview. Only the revision that supplied its inputs can commit it.
pub struct PreparedCut {
    revision: u64,
    document: Document,
    result: (ItemId, ItemId),
    mesh: Arc<Mesh>,
}

impl PreparedCut {
    pub fn mesh(&self) -> &Arc<Mesh> { &self.mesh }
}

fn error(message: impl Into<String>) -> BuildError {
    BuildError { message: message.into() }
}

impl DraftCut {
    pub fn build(self, engine: &mut dyn Engine, stop: &dyn Fn() -> bool) -> Result<PreparedCut, BuildError> {
        let Self { revision, document, stock, sketch } = self;
        let inward = document.sketch_stock(sketch).is_some_and(|(id, _)| id == stock);
        let depth = DEFAULT_EXTRUSION_DEPTH;
        let directions: &[f64] = if inward { &[-depth] } else { &[depth, -depth] };
        let mut approximate = None;
        let mut failure = None;
        let mut built = false;
        for &height in directions {
            if stop() { return Err(error("Build cancelled.")); }
            let mut candidate = document.build_snapshot();
            let result = candidate.extrude_on_body(CombineMode::Cut, stock, sketch, height).map_err(error)?;
            let recipe = candidate.solid_of(result.0).ok_or_else(|| error("Invalid cut recipe"))?;
            let mesh = match engine.build_cancellable(&recipe, stop) {
                Ok(mesh) => mesh,
                Err(err) => { failure = Some(err); continue; }
            };
            let report = mesh.combination.ok_or_else(|| error("The engine could not verify how much material the cut removes"))?;
            built = true;
            if report.unchanged_tool.is_none() {
                let cut = PreparedCut { revision, document: candidate, result, mesh };
                if cut.mesh.exact { return Ok(cut); }
                if approximate.is_none() { approximate = Some(cut); }
            }
        }
        if let Some(cut) = approximate { return Ok(cut); }
        if !built {
            if let Some(failure) = failure { return Err(failure); }
        }
        Err(error("The cut removes no material. Move the sketch onto the body."))
    }
}

impl Document {
    /// Choose a stocked extrusion from an unused profile, an explicit body or its sketch support.
    /// A boss without either kind of stock is a separate extrusion.
    pub fn extrusion_inputs(&self, mode: CombineMode, selection: &[ItemId]) -> Result<Option<(ItemId, ItemId)>, String> {
        let attached = match selection {
            [sketch] => self.sketch_stock(*sketch)
                .filter(|(_, separate)| mode == CombineMode::Cut || !separate)
                .map(|(stock, _)| (*sketch, stock)),
            _ => None,
        };
        let root_profile = |id| self.item(id).and_then(Item::sketch)
            .is_some_and(|s| !s.outlines.is_empty() && self.parent_of(id).is_none());
        let pair = match selection {
            &[a, b] if root_profile(a) => Some((a, b)),
            &[a, b] => Some((b, a)),
            _ => attached,
        };
        if mode == CombineMode::Union && selection.len() != 2 && attached.is_none() {
            return Ok(None);
        }
        let needs = || format!("For {}, select an unused sketch with a closed outline and a part of its own",
            if mode == CombineMode::Cut { "Extrude Cut" } else { "Extrude" });
        let (profile, stock) = pair.ok_or_else(needs)?;
        if !root_profile(profile)
            || (attached.is_none() && self.parent_of(stock).is_some())
            || !self.item(stock).is_some_and(Item::is_body)
        {
            return Err(needs());
        }
        self.check_feature_inputs(&[stock])?;
        if self.remaining_item_ids() < 2 {
            return Err("There are not enough item ids for this edit".into());
        }
        Ok(Some((profile, stock)))
    }

    pub fn draft_cut(&self, stock: ItemId, sketch: ItemId) -> Result<DraftCut, String> {
        self.check_wrap(stock, sketch, true)?;
        Ok(DraftCut { revision: self.revision(), document: self.build_snapshot(), stock, sketch })
    }

    /// Commit the already validated edit as one undo step without reconstructing the recipe.
    pub fn commit_cut(&mut self, cut: PreparedCut) -> Result<(ItemId, ItemId), String> {
        if self.revision() != cut.revision {
            return Err("Extrude Cut inputs changed before the result was ready".into());
        }
        self.record();
        self.items = cut.document.items;
        self.next_id = cut.document.next_id;
        self.changed();
        Ok(cut.result)
    }
}
