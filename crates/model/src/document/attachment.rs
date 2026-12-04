//! A sketch references a body without owning it. Only feature inputs determine the tree.
use super::*;
use solid_engine::{
    compose_placement_matrices, compose_placements, inverse_placement_matrix, placement_from_matrix,
    FaceGrid, OnFace, PickName, PlacementMatrix, Plane, SketchFrame, SketchPlaneUse, IDENTITY_PLACEMENT,
};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub struct SketchAttachment {
    pub target: ItemId,
    pub grid: FaceGrid,
    pub separate: bool,
}

#[derive(Default)]
pub(super) struct Sources<'a> {
    pub(super) omitted: Option<&'a HashSet<ItemId>>,
    omitted_key: Option<Arc<[ItemId]>>,
    recipes: HashMap<ItemId, Arc<Solid>>,
    active: HashSet<ItemId>,
}

impl<'a> Sources<'a> {
    pub(super) fn with_omissions(omitted: &'a HashSet<ItemId>) -> Self {
        if omitted.is_empty() { return Self::default(); }
        let mut ids: Vec<_> = omitted.iter().copied().collect();
        ids.sort_unstable();
        Self { omitted: Some(omitted), omitted_key: Some(ids.into()), ..Self::default() }
    }
}

pub(super) type Pose = ([f64; 3], [f64; 3]);
pub(super) const IDENTITY: Pose = ([0.; 3], [0.; 3]);

pub(super) fn inverse(pose: Pose) -> Pose {
    placement_from_matrix(inverse_placement_matrix(placement_matrix(pose.0, pose.1)))
}

impl Item {
    /// What this item stands on besides its inputs, by kind: one list for what it waits for when
    /// one of them fails (`Document::support_ids`, the history) and for what Delete reads
    /// (`Document::references_of`, N-097).
    pub(super) fn supports(&self) -> Vec<(super::Reference, ItemId)> {
        use super::Reference;
        let mut out = Vec::new();
        if let Some(sketch) = self.sketch() {
            if let Some(a) = &sketch.attachment { out.push((Reference::Attachment, a.target)); }
            out.extend(sketch.projected_sources.values().flatten().map(|&t| (Reference::Projection, t)));
            if let Some((stock, _)) = sketch.fixed_stock { out.push((Reference::FixedStock, stock)); }
        }
        if let Some(link) = self.plane_link { out.push((Reference::PlaneLink, link.plane)); }
        if let Some(plane) = self.reference_plane() {
            out.extend(plane.support.faces().iter().map(|f| (Reference::PlaneSupport, f.target)));
        }
        out
    }

    /// Re-point each support where `to` answers, given its kind, its target and the name in
    /// `pick_names` of the face or edge it stands on (an attachment and a "(fixed)" stock: slot 0;
    /// a projected edge: the slot after the face's, in the order of the part curves; a plane's
    /// faces: theirs). One walk for a finish or an Intersect taken out of its part
    /// (`splice_source`) and for Delete's plan and its carrying out (delete6).
    pub(super) fn repoint_supports(&mut self, mut to: impl FnMut(super::Reference, ItemId, Option<&PickName>) -> Option<ItemId>) {
        use super::Reference;
        let names = self.pick_names.clone();
        let name = |slot: usize| names.get(slot).and_then(Option::as_ref);
        match &mut self.kind {
            Kind::Sketch(sk) => {
                if let Some((stock, _)) = &mut sk.fixed_stock {
                    if let Some(n) = to(Reference::FixedStock, *stock, name(0)) { *stock = n; }
                }
                let slots: Vec<_> = sk.part_curves.iter().map(|r| r.0).collect();
                for (curve, target) in sk.projected_sources.iter_mut() {
                    let slot = slots.iter().position(|c| c == curve).map_or(usize::MAX, |i| i + 1);
                    if let Some(t) = target.as_mut() {
                        if let Some(n) = to(Reference::Projection, *t, name(slot)) { *t = n; }
                    }
                }
                if let Some(a) = sk.attachment.as_mut() {
                    if let Some(n) = to(Reference::Attachment, a.target, name(0)) { a.target = n; }
                }
            }
            Kind::Plane(plane) => {
                for (slot, face) in plane.support.faces_mut().iter_mut().enumerate() {
                    if let Some(n) = to(Reference::PlaneSupport, face.target, name(slot)) { face.target = n; }
                }
            }
            _ => {}
        }
    }

    pub(super) fn reference_ids(&self) -> impl Iterator<Item = ItemId> + '_ {
        self.supports().into_iter().map(|(_, id)| id)
    }
}

impl Document {
    /// What this item stands on besides its inputs: a sketch's face or plane, a plane's faces.
    /// What it waits for when one of them did not build (review I, finding 7).
    pub fn support_ids(&self, id: ItemId) -> Vec<ItemId> {
        self.item(id).map(|item| item.reference_ids().collect()).unwrap_or_default()
    }

    pub fn sketch_attachment(&self, id: ItemId) -> Option<&SketchAttachment> {
        self.item(id)?.sketch()?.attachment.as_deref()
    }

    pub(super) fn world_pose(&self, id: ItemId) -> Pose {
        self.root_and_pose(id).1
    }

    pub(super) fn ancestor_ids(&self, id: ItemId) -> impl Iterator<Item = ItemId> + '_ {
        std::iter::successors(Some(id), |&id| self.item(id).and_then(|_| self.parent_of(id)))
    }

    pub(super) fn root_and_pose(&self, id: ItemId) -> (ItemId, Pose) {
        self.ancestor_ids(id).fold((id, IDENTITY), |(_, pose), ancestor| {
            let pose = self.item(ancestor).map_or(pose, |item| {
                compose_placements((item.position, item.rotation), pose)
            });
            (ancestor, pose)
        })
    }

    /// Compose an item's local and parent transforms without rounding intermediate angles.
    pub fn world_matrix(&self, id: ItemId) -> PlacementMatrix {
        self.world_matrix_with_sketch_frame(id, None)
    }

    /// Use the resolved support for the sketch's own frame and the same document ancestors.
    pub fn world_matrix_with_sketch_frame(&self, id: ItemId, mut frame: Option<&SketchFrame>) -> PlacementMatrix {
        self.ancestor_ids(id).filter_map(|id| self.item(id)).fold(IDENTITY_PLACEMENT, |world, item| {
            let (position, rotation) = frame.take().map_or((item.position, item.rotation), |f| (f.position, f.rotation));
            compose_placement_matrices(placement_matrix(position, rotation), world)
        })
    }

    /// Placement for an already world-placed tool under this stock's current parent.
    pub fn world_in_parent(&self, body: ItemId) -> Option<Pose> {
        let parent = self.parent_of(body)?;
        Some(placement_from_matrix(inverse_placement_matrix(self.world_matrix(parent))))
    }

    /// Whether position fields are expressed in the part's frame through identity ancestors.
    pub fn shares_part_position_frame(&self, id: ItemId, root: ItemId) -> bool {
        self.ancestor_ids(id).skip(1).take_while(|&ancestor| ancestor != root)
            .filter_map(|ancestor| self.item(ancestor))
            .all(|item| item.position == [0.; 3] && item.rotation == [0.; 3])
    }

    pub fn check_sketch_support(&self, sketch: ItemId, target: ItemId) -> Result<(), String> {
        self.check_reference(sketch, target, "A sketch cannot follow a face that depends on that sketch. Pick a face below its feature.")
    }

    /// The part an item belongs to: the top of the history that holds it (N-089: the window
    /// asks this and never works it out). `None` for an item the document does not have.
    pub fn part_of(&self, item: ItemId) -> Option<ItemId> {
        self.item(item)?;
        self.ancestor_ids(item).last()
    }

    /// The body a sketch's feature works on, as it stands where the feature is in the
    /// history, with the feature and the words for how (review I2, finding 6). Going up from
    /// the sketch, the first item that applies its branch to another body decides:
    /// - a boss, a cut or an intersection (a Combine whose base is not the sketch's branch):
    ///   the Combine's base, its first input;
    /// - a Hole at the sketch's points or a Rib: the Hole's or the Rib's source.
    /// A later Union, Cut or Intersect of that result with another body, either operand,
    /// does not widen it. `None` for a sketch with nothing built from it, or whose feature
    /// is a body of its own: a separate body, or the first feature of a part.
    pub fn sketch_feature_stock(&self, sketch: ItemId) -> Option<(ItemId, ItemId, &'static str)> {
        let feature = self.parent_of(sketch)?;
        let mut child = sketch;
        for id in self.ancestor_ids(feature) {
            let held = match &self.item(id)?.kind {
                Kind::Combine { mode, inputs, .. } if inputs.first() != Some(&child) => inputs.first().map(|&base| (base, match mode {
                    CombineMode::Union => "a boss of",
                    CombineMode::Cut => "a cut in",
                    CombineMode::Intersect => "an intersection with",
                })),
                Kind::Hole { source, sketch: Some(s), .. } if *s == child => Some((*source, "a hole in")),
                Kind::Rib { source, sketch: s, .. } if *s == child => Some((*source, "a rib of")),
                _ => None,
            };
            if let Some((stock, how)) = held { return Some((stock, feature, how)); }
            child = id;
        }
        None
    }

    fn part_words(&self, part: ItemId) -> String {
        self.part_name(part).or_else(|| self.item(part).map(|i| i.name.clone())).unwrap_or_default()
    }

    /// Whether Replace Reference may move this sketch onto a face of `target`: never onto a
    /// face that depends on the sketch, and, while its feature works on a body, only onto a
    /// face of that body ([`Document::sketch_feature_stock`]) or of an item inside it. Every
    /// door into Replace Reference asks this before it changes anything, and
    /// [`Document::attach_sketch`] asks it again.
    pub fn check_sketch_move(&self, sketch: ItemId, target: ItemId) -> Result<(), String> {
        self.check_sketch_support(sketch, target)?;
        let Some((stock, feature, how)) = self.sketch_feature_stock(sketch) else { return Ok(()) };
        if self.item(target).is_some() && self.ancestor_ids(target).any(|id| id == stock) { return Ok(()); }
        let body = self.item(stock).map(|i| i.name.as_str()).unwrap_or_default();
        let part = self.part_of(stock).map(|p| self.part_words(p)).unwrap_or_default();
        let feature = self.item(feature).map(|i| i.name.as_str()).unwrap_or_default();
        Err(format!("{feature} is {how} {body}, in {part}. Pick a flat face of {body}."))
    }

    pub(crate) fn check_reference(&self, user: ItemId, target: ItemId, reason: &str) -> Result<(), String> {
        let mut todo = vec![target];
        let mut seen = HashSet::new();
        while let Some(id) = todo.pop() {
            if id == user { return Err(reason.into()); }
            if !seen.insert(id) {
                continue;
            }
            if let Some(item) = self.item(id) {
                todo.extend(item.input_ids().copied());
                todo.extend(item.reference_ids());
            }
        }
        Ok(())
    }

    pub fn attach_sketch(
        &mut self,
        id: ItemId,
        target: ItemId,
        name: PickName,
        grid: FaceGrid,
        plane: Plane,
        local: Pose,
    ) -> Result<String, String> {
        self.check_sketch_move(id, target)?;
        if self.has_projected_part_references(id) {
            return Err("Release the projected part edges before moving this sketch onto a face.".into());
        }
        if self.item(id).and_then(Item::sketch).is_none() || !self.item(target).is_some_and(Item::is_body) {
            return Err("Select a sketch and pick a flat face.".into());
        }
        // Version 37 recorded a fixed plane but no part. Its standalone boss
        // can join the explicitly picked stock now, in the same undo step.
        let legacy_boss = self.item(id).and_then(Item::sketch)
            .filter(|s| s.fixed_face.is_some() && s.fixed_stock.is_none())
            .and_then(|_| self.parent_of(id)).filter(|&tool| self.parent_of(tool).is_none()
                && matches!(self.item(tool).map(|i| &i.kind), Some(Kind::Extrude {..} | Kind::Revolve {..})));
        if let Some(tool) = legacy_boss {
            self.check_wrap(target, tool, false)?;
            if let Some(reason) = self.seed_insertion_refusal(target) { return Err(reason); }
            let mut reply = Err("The feature could not join the selected part.".to_owned());
            let parent = self.world_in_parent(target);
            let wrapper = self.wrap_body(target, |staged| {
                if let Some(parent) = parent {
                    let item = staged.item(tool)?;
                    let (p,r) = compose_placements(parent, (item.position,item.rotation));
                    staged.set_position(tool,p);
                    staged.set_rotation(tool,r);
                }
                let result = staged.combine(CombineMode::Union, &[target, tool])?;
                reply = staged.attach_sketch(id, target, name, grid, plane, local);
                reply.as_ref().ok()?;
                Some(result)
            });
            let message = reply?;
            let joined = wrapper.and_then(|id| self.item(id)).ok_or("The feature could not join the selected part.")?;
            return Ok(format!("{message} Joined the feature to the part as {}.", joined.name));
        }
        let pose = compose_placements(self.source_pose_for_sketch(id, target), local);
        if !grid.is_valid() || name.faces.len() != 1 || !pose.0.iter().chain(&pose.1).all(|n| n.is_finite()) {
            return Err("The sketch placement is invalid".into());
        }
        let mut name = name;
        let world = compose_placements(self.world_pose(target), local);
        let frame = solid_engine::SketchFrame { plane, position: world.0, rotation: world.1 };
        name.description = self.pick_description_on_face(&name, frame.axes().2);
        let item = self.item(id).unwrap();
        let mut text = format!("Updated {}", item.name);
        if let Some(old) = item.pick_names.first().and_then(Option::as_ref) {
            if old.faces != name.faces {
                let mut old = old.clone();
                self.describe_pick(&mut old);
                text.push_str(&format!(". It moved from {} to {}.", old.description, name.description));
            }
        } else {
            text.push_str(&format!(". It is now on {}.", name.description));
        }
        // Onto another part (check_sketch_move allowed it): say what the sketch is now.
        let new_part = self.part_of(target).filter(|&part| {
            self.sketch_stock(id).and_then(|(stock, _)| self.part_of(stock)) != Some(part)
        });
        let mut own_body = false;
        if let Some(part) = new_part {
            let part = self.part_words(part);
            let separate = self.sketch_stock(id).is_some_and(|(_, separate)| separate);
            match (self.parent_of(id), self.sketch_feature_stock(id)) {
                (None, _) if separate => text.push_str(&format!(" A feature made from it is a separate body on {part}.")),
                (None, _) => text.push_str(&format!(" It now belongs to {part}: a boss, a cut or a Hole made from it goes into {part}.")),
                (Some(feature), None) => {
                    own_body = true;
                    match self.part_of(feature).filter(|&own| own != feature) {
                        // The first feature of a part: the whole part goes along.
                        Some(own) => text.push_str(&format!(" {} stays a part of its own, now on {part}.", self.part_words(own))),
                        None => text.push_str(&format!(" {} stays a separate body, now on {part}.", self.item(feature).unwrap().name)),
                    }
                }
                (Some(_), Some(_)) => {}
            }
        }
        self.change(id, |item| {
            let Kind::Sketch(sk) = &mut item.kind else {
                unreachable!()
            };
            let separate = own_body || sk.attachment.as_ref().map(|a| a.separate)
                .or_else(|| sk.fixed_stock.map(|(_, separate)| separate))
                .or_else(|| item.plane_link.map(|link| link.separate)).unwrap_or(false);
            sk.attachment = Some(Box::new(SketchAttachment { target, grid, separate }));
            sk.fixed_face = None;
            sk.fixed_stock = None;
            sk.plane = plane;
            item.position = pose.0;
            item.rotation = pose.1;
            if item.pick_names.is_empty() {item.pick_names.push(Some(name));} else {item.pick_names[0]=Some(name);}
            item.plane_link = None;
        });
        Ok(text)
    }

    pub fn set_separate_body(&mut self, sketch: ItemId, separate: bool) -> bool {
        self.change(sketch, |i| {
            if let Kind::Sketch(sk) = &mut i.kind {
                if let Some(a) = &mut sk.attachment { a.separate = separate; }
                if let Some((_, value)) = &mut sk.fixed_stock { *value = separate; }
                if let Some(link) = &mut i.plane_link { link.separate = separate; }
            }
        })
    }

    fn source_pose_for_sketch(&self, sketch: ItemId, target: ItemId) -> Pose {
        self.support_pose(self.parent_of(sketch), target)
    }

    /// Inside one part the support already includes the part placement. An external
    /// support supplies the starting frame, to which the part adds its own placement.
    pub(super) fn support_pose(&self, owner: Option<ItemId>, target: ItemId) -> Pose {
        let (target_root, pose) = self.root_and_pose(target);
        if let Some((root, parent)) = owner.map(|id| self.root_and_pose(id)) {
            if root == target_root { return compose_placements(inverse(parent), pose); }
        }
        pose
    }

    pub fn sketch_plane_query(&self, id: ItemId) -> Option<Solid> {
        let rolled = HashSet::new();
        let bodies = self.projection_bodies(id, &rolled);
        if !bodies.is_empty() {
            return self.sketch_projection_query(id, &bodies, &rolled, &HashSet::new());
        }
        self.on_sketch_support(id, SketchPlaneUse::Draw, &mut Sources::default())
    }

    pub(super) fn on_sketch_support(&self, id: ItemId, usage: SketchPlaneUse, sources: &mut Sources) -> Option<Solid> {
        if self.has_projected_part_references(id) {
            return self.on_sketch_projection(id, &[], &HashSet::new(), usage, sources);
        }
        if let Some(link) = self.item(id)?.plane_link {
            return self.on_reference_plane(link.plane, self.parent_of(id), usage, sources);
        }
        self.on_attached_face(id, usage, sources)
    }

    pub(super) fn attachment_source(&self, id: ItemId, sources: &mut Sources) -> Option<solid_engine::SketchSource> {
        let recipe = if let Some(r) = sources.recipes.get(&id) { r.clone() } else {
            if sources.active.len() >= 32 || !sources.active.insert(id) { return None; }
            let result = self.recipe_using(id, true, sources);
            sources.active.remove(&id);
            let recipe = Arc::new(result?);
            sources.recipes.insert(id, recipe.clone());
            recipe
        };
        let source = solid_engine::SketchSource::new(self.revision(), id, recipe);
        Some(match &sources.omitted_key {
            Some(ids) => source.omitting(ids.clone()),
            None => source,
        })
    }

    pub fn drawing_plane_in_history(&self, id: ItemId, omitted: &HashSet<ItemId>) -> Option<Solid> {
        let mut sources = Sources::with_omissions(omitted);
        if self.item(id)?.reference_plane().is_some() {
            self.on_reference_plane(id, None, SketchPlaneUse::Draw, &mut sources)
        } else {
            self.on_sketch_support(id, SketchPlaneUse::Draw, &mut sources)
        }
    }

    pub(super) fn on_attached_face(&self, id: ItemId, usage: SketchPlaneUse, sources: &mut Sources) -> Option<Solid> {
        let item = self.item(id)?;
        let sketch = item.sketch()?;
        let a = sketch.attachment.as_ref()?;
        let mut name = item.pick_names.first()?.clone()?;
        self.describe_pick(&mut name);
        if !self.item(a.target).is_some_and(Item::is_body) {
            return Some(Solid::Invalid(format!("{}: {} is gone. Pick a flat face and press Use Pick.", item.name, name.description)));
        }
        if sources.active.len() >= 32 || sources.active.contains(&a.target) {
            return Some(Solid::Invalid(format!("{}: sketch face references are circular or more than 32 deep.", item.name)));
        }
        let Some(source) = self.attachment_source(a.target, sources) else {
            return Some(Solid::Invalid(format!("{}: its support body could not be built.", item.name)));
        };
        Some(Solid::OnFace(Box::new(OnFace {
            source,
            outline_bounds: if name.ends.is_empty() || !sketch.part_curves.is_empty() {
                None
            } else {
                sketch.free_points().into_iter().map(|(_,p)| [p,p]).chain(sketch.profile().outline_bounds())
                    .reduce(|[lo, hi], [a, b]| [std::array::from_fn(|i| lo[i].min(a[i])), std::array::from_fn(|i| hi[i].max(b[i]))])
            },
            name,
            grid: a.grid,
            plane: sketch.plane,
            source_placement: self.source_pose_for_sketch(id, a.target),
            id,
            sketch: item.name.clone(),
            references: self.part_recipe(item, matches!(&usage, SketchPlaneUse::Section { feature, .. } if matches!(feature.as_ref(), Solid::Rib { .. }))),
            usage,
        })))
    }

    /// Apply the same sketch placement to command candidates and saved feature recipes.
    pub fn placed_sketch_feature(&self, sketch: ItemId, feature: Solid) -> Option<Solid> {
        if self.sketch_has_support(sketch) {
            self.on_sketch_support(
                sketch,
                SketchPlaneUse::Place(Box::new(feature)),
                &mut Sources::default(),
            )
        } else {
            Some(self.item(sketch)?.place(feature))
        }
    }

    pub fn section_candidate(&self, sketches: &[ItemId], feature: Solid) -> Solid {
        self.attach_sections(sketches, feature, &mut Sources::default())
    }

    pub(super) fn attach_sections(&self, sketches: &[ItemId], mut feature: Solid, sources: &mut Sources) -> Solid {
        // Known datum frames go directly into the Loft/Sweep slots. Face frames are
        // resolved by the worker, so their recipes must wrap the populated feature.
        let mut deferred = Vec::new();
        for (index, &id) in sketches.iter().enumerate() {
            if let Some(frame) = self.base_plane_sketch_frame(id).filter(|_| !self.has_projected_part_references(id)) {
                feature = match frame.place_feature(SketchPlaneUse::Section { index, feature: Box::new(feature) }) {
                    Ok(placed) => placed,
                    Err(error) => return Solid::Invalid(error.message),
                };
            } else if self.sketch_has_support(id) {
                deferred.push((index, id));
            }
        }
        for (index, id) in deferred {
            let usage = SketchPlaneUse::Section { index, feature: Box::new(feature) };
            feature = self.on_sketch_support(id, usage, sources)
                .unwrap_or_else(|| Solid::Invalid("The sketch has lost its support face.".into()));
        }
        feature
    }

    pub(super) fn sketches_on_stock_slot(&self, stock: ItemId) -> Vec<ItemId> {
        let Some(Kind::Combine { inputs, .. }) = self.parent_of(stock).and_then(|id| self.item(id)).map(|i| &i.kind)
        else {
            return vec![];
        };
        if inputs.first() != Some(&stock) {
            return vec![];
        }
        let mut pending = inputs[1..].to_vec();
        let mut sketches = Vec::new();
        while let Some(id) = pending.pop() {
            if self.sketch_attachment(id).is_some_and(|a| a.target == stock)
                || self.item(id).and_then(Item::sketch).and_then(|s| s.fixed_stock).is_some_and(|(id, _)| id == stock) {
                sketches.push(id);
            }
            if let Some(item) = self.item(id) {
                pending.extend(item.input_ids());
            }
        }
        sketches
    }

    pub(super) fn check_wrap(&self, stock: ItemId, input: ItemId, new_extrusion: bool) -> Result<(), String> {
        if !self.item(stock).is_some_and(Item::is_body) || self.parent_of(input).is_some() || stock == input {
            return Err("Choose an unused tool and its support body.".into());
        }
        let allocations = if new_extrusion { 2 } else { 1 };
        if self.remaining_item_ids() < allocations {
            return Err("There are not enough item ids for this edit".into());
        }
        let mut level = 1;
        if let Some(parent) = self.parent_of(stock) {
            self.check_sketch_support(parent, input)?;
            for follower in self.sketches_on_stock_slot(stock) {
                self.check_sketch_support(follower, input)?;
            }
            let mut ancestor = Some(parent);
            while let Some(id) = ancestor {
                level += 1;
                ancestor = self.parent_of(id);
            }
        }
        self.check_depth_at(&[stock], level)?;
        self.check_depth_at(&[input], level + usize::from(new_extrusion))
    }

    /// Validate both edits before recording either, even when the displayed stock is nested.
    pub fn extrude_on_body(
        &mut self,
        mode: CombineMode,
        stock: ItemId,
        sketch: ItemId,
        height: f64,
    ) -> Result<(ItemId, ItemId), String> {
        self.check_wrap(stock, sketch, true)?;
        if let Some(reason) = self.seed_insertion_refusal(stock) { return Err(reason); }
        let parent = self.parent_of(stock).map(|id| inverse(self.world_pose(id)));
        let id = self.wrap_body(stock, |doc| {
            let tool = doc.extrude(sketch, height)?;
            if let Some((pos, rot)) = parent {
                doc.set_position(tool, pos);
                doc.set_rotation(tool, rot);
            }
            doc.combine(mode, &[stock, tool])
        }).ok_or("Select an unused sketch with a closed outline")?;
        Ok((id, self.inputs_of(id)[1].id))
    }

    /// A Revolve Cut: the sketch turned about `axis` and combined with the displayed stock,
    /// as [`Document::extrude_on_body`] does for an extrusion (decision N-093). The Revolve
    /// keeps its own row under the Cut, as an Extrude does.
    pub fn revolve_on_body(
        &mut self,
        mode: CombineMode,
        stock: ItemId,
        sketch: ItemId,
        axis: crate::RevolveAxis,
        angle: f64,
    ) -> Result<(ItemId, ItemId), String> {
        self.check_wrap(stock, sketch, true)?;
        if let Some(reason) = self.seed_insertion_refusal(stock) { return Err(reason); }
        self.check_revolve_axis(sketch, axis)?;
        let parent = self.parent_of(stock).map(|id| inverse(self.world_pose(id)));
        let mut refusal = None;
        let id = self.wrap_body(stock, |doc| {
            let tool = doc.revolve_on(sketch, axis, angle).map_err(|reason| refusal = Some(reason)).ok()?;
            if let Some((pos, rot)) = parent {
                doc.set_position(tool, pos);
                doc.set_rotation(tool, rot);
            }
            doc.combine(mode, &[stock, tool])
        });
        let id = id.ok_or_else(|| refusal.unwrap_or_else(|| "Select an unused sketch with a closed outline".into()))?;
        Ok((id, self.inputs_of(id)[1].id))
    }

    /// The Revolve under a Cut or Union made by Revolve Cut or by a Revolve that joined its
    /// part, with the stock it acts on: `(stock, revolve)`.
    pub fn revolve_feature_inputs(&self, id: ItemId) -> Option<(ItemId, ItemId)> {
        let Kind::Combine { mode: CombineMode::Cut | CombineMode::Union, inputs, .. } = &self.item(id)?.kind else { return None };
        let &[stock, tool] = inputs.as_slice() else { return None };
        matches!(self.item(tool)?.kind, Kind::Revolve { .. }).then_some((stock, tool))
    }

    pub fn revolve_from_sketch(&mut self, sketch: ItemId, axis: crate::RevolveAxis, angle: f64) -> Result<ItemId, String> {
        let Some((stock, false)) = self.sketch_stock(sketch) else {
            return self.revolve_on(sketch, axis, angle);
        };
        self.check_wrap(stock, sketch, true)?;
        if let Some(reason) = self.seed_insertion_refusal(stock) { return Err(reason); }
        let parent = self.world_in_parent(stock);
        let mut refusal = None;
        self.wrap_body(stock, |doc| {
            let tool = doc.revolve_on(sketch, axis, angle).map_err(|why| refusal = Some(why)).ok()?;
            if let Some((pos, rot)) = parent {
                doc.set_position(tool, pos);
                doc.set_rotation(tool, rot);
            }
            doc.combine(CombineMode::Union, &[stock, tool])
        }).ok_or_else(|| refusal.unwrap_or_else(|| "The revolve could not be joined to its support body.".into()))
    }

    /// Insert a combination around the displayed stock, retaining its place in the tree.
    pub fn combine_on_face(&mut self, mode: CombineMode, stock: ItemId, tool: ItemId) -> Option<ItemId> {
        self.combine_at(mode, &[stock, tool]).ok()
    }
}
