//! Common request and transaction for attaching extrusion tools to the displayed stock.
use super::*;
use solid_engine::{BuildError, Engine, Mesh, SketchFrame};
use std::sync::Arc;

pub const DEFAULT_EXTRUSION_DEPTH: f64 = 10.;

/// Immutable document inputs for validating a stocked extrusion off the UI thread.
pub struct DraftExtrusion {
    revision: u64,
    document: Document,
    stocks: Vec<ItemId>,
    sketch: ItemId,
    mode: CombineMode,
    depth: f64,
    /// A Revolve Cut: the sketch turned about this axis by this angle instead of extruded.
    turn: Option<(crate::RevolveAxis, f64)>,
    /// Parts the sketch refers to: among several parts the profile meets, the one of these
    /// that it meets is cut. They never choose a part the profile does not meet (N-093).
    preferred: Vec<ItemId>,
    omitted: HashSet<ItemId>,
}

/// A validated edit and its preview. Only the revision that supplied its inputs can commit it.
pub struct PreparedExtrusion {
    revision: u64,
    document: Document,
    result: (ItemId, ItemId),
    mesh: Arc<Mesh>,
}

impl PreparedExtrusion {
    pub fn mesh(&self) -> &Arc<Mesh> { &self.mesh }
}

fn error(message: impl Into<String>) -> BuildError {
    BuildError::new(message)
}

impl DraftExtrusion {
    /// Use the same failed-feature omissions as the body displayed for this command.
    pub fn with_history(mut self, omitted: HashSet<ItemId>) -> Self {
        self.omitted = omitted;
        self
    }

    pub fn with_depth(mut self, depth: f64) -> Result<Self, String> {
        if !valid_height(depth) || depth <= 0. { return Err("Depth must be positive.".into()); }
        self.depth = depth;
        Ok(self)
    }

    /// Revolve Cut: the same choice of part and the same checks as Extrude Cut, with the
    /// sketch turned about `axis` (decision N-093).
    pub fn with_turn(mut self, axis: crate::RevolveAxis, angle: f64) -> Result<Self, String> {
        if !valid_angle(angle) {
            return Err("The revolve angle must be greater than zero and at most 360 degrees.".into());
        }
        self.document.check_revolve_axis(self.sketch, axis)?;
        self.turn = Some((axis, angle));
        Ok(self)
    }

    /// The command's name, as the refusals say it.
    pub fn command(&self) -> &'static str {
        match (self.mode, self.turn.is_some()) {
            (CombineMode::Cut, true) => "Revolve Cut",
            (CombineMode::Cut, false) => "Extrude Cut",
            (_, true) => "Revolve",
            (_, false) => "Extrude",
        }
    }

    /// Whether the draft must have exact bodies to choose its part: a cut from a plane over
    /// several parts. Otherwise its check is the command's, and the exact body is the
    /// display worker's business (N-088).
    pub fn needs_exact(&self) -> bool {
        self.stocks.len() > 1
    }

    pub fn build(self, engine: &mut dyn Engine, stop: &dyn Fn() -> bool) -> Result<PreparedExtrusion, BuildError> {
        if let [stock] = self.stocks.as_slice() {
            return self.build_on(*stock, engine, stop, false)?
                .ok_or_else(|| error("The cut removes no material. Move the sketch onto the body."));
        }
        let mut matches = Vec::new();
        let mut unverified = Vec::new();
        for &stock in &self.stocks {
            if stop() { return Err(error("Build cancelled.")); }
            let name = || self.document.part_name(stock).unwrap_or_else(|| self.document.item(stock).unwrap().name.clone());
            match self.build_on(stock, engine, stop, true) {
                Ok(Some(cut)) if cut.mesh.exact => matches.push((stock, name(), cut)),
                Ok(None) => {}
                _ => unverified.push(name()),
            }
        }
        if stop() { return Err(error("Build cancelled.")); }
        if matches.len() > 1 && unverified.is_empty() {
            // A tie between parts the profile meets is broken by the one the sketch refers to.
            let named: Vec<_> = matches.iter().enumerate().filter(|(_, m)| self.preferred.contains(&m.0)).map(|(i, _)| i).collect();
            if let [only] = named[..] { return Ok(matches.swap_remove(only).2); }
        }
        if matches.len() > 1 {
            let names: Vec<_> = matches.iter().map(|m| m.1.as_str()).collect();
            return Err(error(format!("The cut meets {}. Shift-select the part to cut and press {} again.", names.join(", "), self.command())));
        }
        let prepared = matches.pop().map(|m| m.2);
        if !unverified.is_empty() {
            return Err(error(format!("Solid could not check whether the cut meets {}. Shift-select the part to cut and press {} again.", unverified.join(", "), self.command())));
        }
        if self.turn.is_some() {
            return prepared.ok_or_else(|| error("The cut meets no part, so it removes no material. Move the sketch onto the part."));
        }
        prepared.ok_or_else(|| error("The cut does not reach any part at its starting depth. Move the sketch closer to the part."))
    }

    fn build_on(&self, stock: ItemId, engine: &mut dyn Engine, stop: &dyn Fn() -> bool, automatic: bool) -> Result<Option<PreparedExtrusion>, BuildError> {
        let Self { revision, document, sketch, mode, omitted, .. } = self;
        let (revision, sketch, mode) = (*revision, *sketch, *mode);
        let depth = self.depth;
        let directions: &[f64] = if mode == CombineMode::Union || self.turn.is_some() {
            &[depth]
        } else if document.sketch_stock(sketch).is_some_and(|(id, _)| id == stock) {
            &[-depth]
        } else {
            match document.cut_material_sides(stock, sketch, omitted, engine, stop) {
                Some([true, false]) => &[-depth],
                Some([false, true]) => &[depth],
                _ => &[depth, -depth],
            }
        };
        let mut approximate = None;
        let mut failure = None;
        let mut built = false;
        for &height in directions {
            if stop() { return Err(error("Build cancelled.")); }
            let mut candidate = document.build_snapshot();
            let result = match self.turn {
                Some((axis, angle)) => candidate.revolve_on_body(mode, stock, sketch, axis, angle).map_err(error)?,
                None => candidate.extrude_on_body(mode, stock, sketch, height).map_err(error)?,
            };
            if mode == CombineMode::Cut && height < 0. && self.turn.is_none() {
                candidate.change(result.0, |item| {
                    if let Kind::Combine { negative_default, .. } = &mut item.kind {
                        *negative_default = true;
                    }
                });
            }
            let recipe = candidate.history_recipe(result.0, true, omitted).ok_or_else(|| error("Invalid extrusion recipe"))?;
            let mesh = match engine.build_cancellable(&recipe, stop) {
                Ok(mesh) => mesh,
                Err(err) => { failure = Some(err); continue; }
            };
            if mode == CombineMode::Union {
                return Ok(Some(PreparedExtrusion { revision, document: candidate, result, mesh }));
            }
            let report = mesh.combination.ok_or_else(|| error("The engine could not verify how much material the cut removes"))?;
            built = true;
            if report.unchanged_tool.is_none() {
                let cut = PreparedExtrusion { revision, document: candidate, result, mesh };
                if cut.mesh.exact { return Ok(Some(cut)); }
                if approximate.is_none() { approximate = Some(cut); }
            } else if automatic && !mesh.exact {
                failure = Some(error("Solid could not verify that the cut misses this part."));
            }
        }
        if stop() { return Err(error("Build cancelled.")); }
        if let Some(cut) = approximate { return Ok(Some(cut)); }
        if !built || automatic {
            if let Some(failure) = failure { return Err(failure); }
        }
        Ok(None)
    }
}

impl Document {
    /// Prefer material meeting the sketch over material farther away along the sweep.
    /// The selected direction still has to pass the actual Boolean's material check.
    fn cut_material_sides(&self, stock: ItemId, sketch: ItemId, omitted: &HashSet<ItemId>, engine: &mut dyn Engine, stop: &dyn Fn() -> bool) -> Option<[bool; 2]> {
        let profile = self.profile_of(sketch)?;
        let frame = if let Some(frame) = self.base_plane_sketch_frame(sketch) {
            frame
        } else if self.sketch_has_support(sketch) {
            engine.build_cancellable(&self.drawing_plane_in_history(sketch, omitted)?, stop).ok()?.sketch_frame?
        } else {
            let (position, rotation) = self.world_pose(sketch);
            SketchFrame { plane: self.item(sketch)?.sketch()?.plane, position, rotation }
        };
        let (position, rotation) = self.world_pose(stock);
        let matrix = solid_engine::placement_matrix(position, rotation);
        let (u, v, n) = frame.axes();
        let to_plane = [u, v, n].map(|axis| std::array::from_fn(|j| {
            (0..3).map(|i| axis[i] * if j == 3 { matrix[i][j] - frame.position[i] } else { matrix[i][j] }).sum()
        }));
        let mesh = engine.build_cancellable(&self.history_recipe(stock, false, omitted)?, stop).ok()?;
        solid_engine::material_sides(&mesh, to_plane, &profile)
    }

    /// Choose a stocked extrusion from an unused profile, an explicit body or its sketch support.
    /// A boss without either kind of stock is a separate extrusion.
    pub fn extrusion_inputs(&self, mode: CombineMode, selection: &[ItemId], rolled_stock: Option<ItemId>) -> Result<Option<(ItemId, ItemId)>, String> {
        let attached = match selection {
            [sketch] => self.sketch_stock(*sketch)
                .filter(|(_, separate)| mode == CombineMode::Cut || !separate)
                .map(|(stock, _)| (*sketch, stock)),
            _ => None,
        };
        let root_profile = |id| self.item(id).and_then(Item::sketch)
            .is_some_and(|s| s.has_closed_profile() && self.parent_of(id).is_none());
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
        let available_stock = rolled_stock.map_or_else(
            || attached.is_some() || self.parent_of(stock).is_none(),
            |shown| stock == shown,
        );
        if !root_profile(profile) || !available_stock || !self.item(stock).is_some_and(Item::is_body) {
            return Err(needs());
        }
        self.check_feature_inputs(&[stock])?;
        if self.remaining_item_ids() < 2 {
            return Err("There are not enough item ids for this edit".into());
        }
        Ok(Some((profile, stock)))
    }

    pub fn draft_extrusion(&self, mode: CombineMode, stock: ItemId, sketch: ItemId) -> Result<DraftExtrusion, String> {
        if !matches!(mode, CombineMode::Cut | CombineMode::Union) {
            return Err("A stocked extrusion must be a Cut or a Union.".into());
        }
        self.check_wrap(stock, sketch, true)?;
        if let Some(reason) = self.seed_insertion_refusal(stock) { return Err(reason); }
        Ok(DraftExtrusion {
            revision: self.revision(), document: self.build_snapshot(), stocks: vec![stock], sketch, mode, depth: DEFAULT_EXTRUSION_DEPTH, turn: None, preferred: Vec::new(), omitted: HashSet::new(),
        })
    }

    /// The one rule that chooses what a cut from a sketch acts on, for Extrude Cut and Revolve
    /// Cut alike (decision N-093): a part selected with the sketch; the part the sketch belongs
    /// to (a face, a plane made from the part, a fixed sketch's part); the part or parts whose
    /// edges the sketch refers to; else every part, and the one the cut meets. The refusals name
    /// the command and say what to do next.
    pub fn draft_cut(&self, command: &str, selection: &[ItemId], rolled_stock: Option<ItemId>) -> Result<DraftExtrusion, String> {
        let named = |reason: String| if command == "Extrude Cut" { reason } else {
            reason.replace("an Extrude Cut", &format!("a {command}")).replace("Extrude Cut", command)
        };
        let profile = match selection {
            &[sketch] => Some(sketch),
            _ => None,
        }.filter(|&id| self.item(id).and_then(Item::sketch).is_some_and(|s| s.has_closed_profile()) && self.parent_of(id).is_none());
        let draft = match profile {
            Some(sketch) if self.sketch_stock(sketch).is_none() => {
                // The part the profile meets; what the sketch refers to only breaks a tie.
                let parts = self.referenced_parts(sketch);
                self.draft_automatic_cut(sketch, rolled_stock).map(|mut draft| { draft.preferred = parts; draft })
            }
            _ => match self.extrusion_inputs(CombineMode::Cut, selection, rolled_stock)? {
                Some((sketch, stock)) => self.draft_extrusion(CombineMode::Cut, stock, sketch),
                None => Err("For Extrude Cut, select an unused sketch with a closed outline".into()),
            },
        };
        draft.map_err(named)
    }

    /// The parts whose edges or faces a sketch on its own plane refers to, oldest first.
    fn referenced_parts(&self, sketch: ItemId) -> Vec<ItemId> {
        let Some(s) = self.item(sketch).and_then(Item::sketch) else { return Vec::new() };
        let mut parts = Vec::new();
        for owner in s.projected_sources.values().flatten() {
            let root = self.root_and_pose(*owner).0;
            if self.item(root).is_some_and(Item::is_body) && !parts.contains(&root) { parts.push(root); }
        }
        parts
    }

    pub fn draft_automatic_cut(&self, sketch: ItemId, rolled_stock: Option<ItemId>) -> Result<DraftExtrusion, String> {
        let stocks: Vec<_> = if let Some(stock) = rolled_stock {
            vec![stock]
        } else {
            self.roots().into_iter().filter(|item| item.is_body()).map(|item| item.id).collect()
        };
        match stocks.as_slice() {
            [] => return Err("Add a part before making an Extrude Cut.".into()),
            [stock] => return self.draft_extrusion(CombineMode::Cut, *stock, sketch),
            _ => {}
        }
        Ok(DraftExtrusion {
            revision: self.revision(), document: self.build_snapshot(), stocks, sketch,
            mode: CombineMode::Cut, depth: DEFAULT_EXTRUSION_DEPTH, turn: None, preferred: Vec::new(), omitted: HashSet::new(),
        })
    }

    /// Commit the already validated edit as one undo step without reconstructing the recipe.
    pub fn commit_extrusion(&mut self, edit: PreparedExtrusion) -> Result<(ItemId, ItemId), String> {
        if self.revision() != edit.revision {
            return Err("Extrusion inputs changed before the result was ready".into());
        }
        self.adopt_staged(edit.document);
        Ok(edit.result)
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
    negative_default: bool,
}

impl Document {
    pub fn extrusion_settings(&self, id: ItemId) -> Option<ExtrusionSettings> {
        let Kind::Combine { mode: mode @ (CombineMode::Cut | CombineMode::Union), inputs, end, negative_default } = &self.item(id)?.kind else {
            return None;
        };
        let &[stock, tool] = inputs.as_slice() else { return None };
        let Kind::Extrude { height, both, draft, .. } = self.item(tool)?.kind else { return None };
        Some(ExtrusionSettings { mode: *mode, stock, tool, end: *end, height, both, draft, negative_default: *negative_default })
    }

    pub fn set_extrusion_end(&mut self, id: ItemId, end: ExtrusionEnd, face: Option<solid_engine::PickName>) -> Result<(), String> {
        self.change_extrusion_end(id, end, None, face)
    }

    /// Set the selected End and one-sided or mid-plane extent in one undo step.
    pub fn set_extrusion_end_and_sides(
        &mut self, id: ItemId, end: ExtrusionEnd, both: bool, face: Option<solid_engine::PickName>,
    ) -> Result<(), String> {
        if let Some(Kind::Extrude { height, .. }) = self.item(id).map(|item| &item.kind) {
            if end != ExtrusionEnd::Blind {
                return Err("Choose Blind or Mid Plane for this extrusion.".into());
            }
            if !self.set_extrude(id, *height, both) && both
                && self.parent_of(id).and_then(|parent| self.extrusion_settings(parent))
                    .is_some_and(|s| s.tool == id && matches!(s.end, ExtrusionEnd::UpToFace | ExtrusionEnd::UpToNext))
            {
                return Err("Change the End on the Cut or Union before using Mid Plane.".into());
            }
            return Ok(());
        }
        self.change_extrusion_end(id, end, Some(both), face)
    }

    fn change_extrusion_end(
        &mut self, id: ItemId, end: ExtrusionEnd, both: Option<bool>, face: Option<solid_engine::PickName>,
    ) -> Result<(), String> {
        let settings = self.extrusion_settings(id).ok_or("Select a Cut or Union made by Extrude.")?;
        if end == ExtrusionEnd::ThroughAll && settings.mode != CombineMode::Cut {
            return Err("Through All is available for cuts.".into());
        }
        if end != ExtrusionEnd::Blind && settings.draft != 0. {
            return Err("This End needs a straight extrusion without draft.".into());
        }
        if matches!(end, ExtrusionEnd::UpToFace | ExtrusionEnd::UpToNext) && both.unwrap_or(settings.both) {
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
        if both.is_some() { self.begin_group(); }
        self.change(id, |item| {
            if let Kind::Combine { end: current, .. } = &mut item.kind {
                *current = end;
                item.pick_names = picks;
            }
        });
        if let Some(both) = both {
            self.set_extrude(settings.tool, settings.height, both);
            self.end_group();
        }
        Ok(())
    }

    /// The result row and its tool share the direction chosen when the command built them.
    fn extrusion_direction(&self, id: ItemId) -> Option<(ItemId, f64, bool, bool)> {
        let result = self.extrusion_settings(id).or_else(|| {
            let settings = self.extrusion_settings(self.parent_of(id)?)?;
            (settings.tool == id).then_some(settings)
        });
        if let Some(settings) = result {
            return Some((settings.tool, settings.height, settings.both, settings.negative_default));
        }
        let Kind::Extrude { height, both, .. } = self.item(id)?.kind else { return None };
        Some((id, height, both, false))
    }

    /// Whether this extrusion goes the opposite way to its command's default.
    pub fn extrusion_reversed(&self, id: ItemId) -> Option<bool> {
        let (_, height, _, negative_default) = self.extrusion_direction(id)?;
        Some(height.is_sign_negative() != negative_default)
    }

    /// Change sides while retaining the depth, Both sides, and the result's End.
    pub fn set_extrusion_reversed(&mut self, id: ItemId, reversed: bool) -> bool {
        let Some((tool, height, both, negative_default)) = self.extrusion_direction(id) else {
            return false;
        };
        let sign = if reversed != negative_default { -1. } else { 1. };
        self.set_extrude(tool, height.abs().copysign(sign), both)
    }

    /// Edit the magnitude without changing sides. A numeric depth on a result sets Blind.
    pub fn set_extrusion_depth(&mut self, id: ItemId, depth: f64) -> Result<(), String> {
        if depth < 0. {
            return Err("Depth must be positive. Use Reverse Direction to change sides.".into());
        }
        if !valid_height(depth) {
            return Err("Depth must be positive".into());
        }
        let result = self.extrusion_settings(id);
        let tool = result.map_or(id, |settings| settings.tool);
        let Some(&Kind::Extrude { height, both, .. }) = self.item(tool).map(|item| &item.kind) else {
            return Err("Select an extrusion to change its depth.".into());
        };
        let height = depth.copysign(height);
        let Some(result) = result else {
            self.set_extrude(tool, height, both);
            return Ok(());
        };
        self.begin_group();
        let end = self.set_extrusion_end(id, ExtrusionEnd::Blind, None);
        if end.is_ok() {
            self.set_extrude(result.tool, height, both);
        }
        self.end_group();
        end
    }
}
