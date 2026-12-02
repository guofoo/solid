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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExtrusionEnd {
    #[default]
    Blind,
    ThroughAll,
    UpToFace,
    UpToNext,
}

impl ExtrusionEnd {
    pub fn label(self) -> &'static str {
        match self {
            Self::Blind => "Blind",
            Self::ThroughAll => "Through All",
            Self::UpToFace => "Up to Face",
            Self::UpToNext => "Up to Next",
        }
    }
}

/// Parameters displayed on the Boolean that owns a straight extrusion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtrusionSettings {
    pub mode: CombineMode,
    pub stock: ItemId,
    pub tool: ItemId,
    pub end: ExtrusionEnd,
    pub height: f64,
    pub both: bool,
    pub draft: f64,
}

impl Document {
    pub fn extrusion_settings(&self, id: ItemId) -> Option<ExtrusionSettings> {
        let Kind::Combine { mode: mode @ (CombineMode::Cut | CombineMode::Union), inputs, end } = &self.item(id)?.kind else {
            return None;
        };
        let &[stock, tool] = inputs.as_slice() else { return None };
        let Kind::Extrude { height, both, draft, .. } = self.item(tool)?.kind else { return None };
        Some(ExtrusionSettings { mode: *mode, stock, tool, end: *end, height, both, draft })
    }

    pub fn set_extrusion_end(&mut self, id: ItemId, end: ExtrusionEnd, face: Option<solid_engine::PickName>) -> Result<(), String> {
        let settings = self.extrusion_settings(id).ok_or("Select a Cut or Union made by Extrude.")?;
        if end == ExtrusionEnd::ThroughAll && settings.mode != CombineMode::Cut {
            return Err("Through All is available for cuts.".into());
        }
        if end != ExtrusionEnd::Blind && settings.draft != 0. {
            return Err("This End needs a straight extrusion without draft.".into());
        }
        if matches!(end, ExtrusionEnd::UpToFace | ExtrusionEnd::UpToNext) && settings.both {
            return Err("Choose one side for Up to Face or Up to Next.".into());
        }
        let picks = if end == ExtrusionEnd::UpToFace {
            let mut face = face.filter(|name| name.faces.len() == 1).ok_or("Pick a named flat face on the stock for Up to Face.")?;
            let mut owner = Some(face.faces[0].item);
            while owner.is_some() && owner != Some(settings.stock) {
                owner = owner.and_then(|id| self.parent_of(id));
            }
            if owner.is_none() {
                return Err("Pick a named flat face on the stock for Up to Face.".into());
            }
            self.describe_pick(&mut face);
            vec![Some(face)]
        } else {
            Vec::new()
        };
        self.change(id, |item| {
            if let Kind::Combine { end: current, .. } = &mut item.kind {
                *current = end;
                item.pick_names = picks;
            }
        });
        Ok(())
    }

    /// Entering a numeric depth makes the extrusion Blind in the same undo step.
    pub fn set_extrusion_depth(&mut self, id: ItemId, depth: f64) -> Result<(), String> {
        let settings = self.extrusion_settings(id).ok_or("Select a Cut or Union made by Extrude.")?;
        if !depth.is_finite() || depth == 0. || (settings.mode == CombineMode::Cut && depth < 0.) {
            return Err(if settings.mode == CombineMode::Cut { "Depth must be positive" } else { "Depth must be nonzero" }.into());
        }
        let height = if settings.mode == CombineMode::Cut { depth.copysign(settings.height) } else { depth };
        self.begin_group();
        let result = self.set_extrusion_end(id, ExtrusionEnd::Blind, None);
        if result.is_ok() {
            self.set_extrude(settings.tool, height, settings.both);
        }
        self.end_group();
        result
    }
}
