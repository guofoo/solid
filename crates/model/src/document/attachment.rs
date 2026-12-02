//! A sketch references a body without owning it. Only feature inputs determine the tree.
use super::*;
use solid_engine::{compose_placements, placement_from_matrix, FaceGrid, OnFace, PickName, Plane, SketchPlaneUse};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub struct SketchAttachment {
    pub target: ItemId,
    pub grid: FaceGrid,
    pub separate: bool,
}

#[derive(Default)]
pub(super) struct Sources {
    recipes: HashMap<ItemId, Arc<Solid>>,
    active: HashSet<ItemId>,
}

pub(super) type Pose = ([f64; 3], [f64; 3]);
pub(super) const IDENTITY: Pose = ([0.; 3], [0.; 3]);

pub(super) fn inverse(pose: Pose) -> Pose {
    let matrix = placement_matrix(pose.0, pose.1);
    placement_from_matrix(std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            if j == 3 {
                -(0..3).map(|k| matrix[k][i] * pose.0[k]).sum::<f64>()
            } else {
                matrix[j][i]
            }
        })
    }))
}

impl Document {
    pub fn sketch_attachment(&self, id: ItemId) -> Option<&SketchAttachment> {
        self.item(id)?.sketch()?.attachment.as_deref()
    }

    pub(super) fn world_pose(&self, mut id: ItemId) -> Pose {
        let mut pose = IDENTITY;
        while let Some(item) = self.item(id) {
            pose = compose_placements((item.position, item.rotation), pose);
            let Some(parent) = self.parent_of(id) else { break };
            id = parent;
        }
        pose
    }

    pub fn check_sketch_support(&self, sketch: ItemId, target: ItemId) -> Result<(), String> {
        self.check_reference(sketch, target, "A sketch cannot follow a face that depends on that sketch. Pick a face below its feature.")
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
                if let Some(attachment) = self.sketch_attachment(id) { todo.push(attachment.target); }
                if let Some(link) = item.plane_link { todo.push(link.plane); }
                if let Some(plane) = item.reference_plane() { todo.extend(plane.support.faces().iter().map(|f| f.target)); }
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
        self.check_sketch_support(id, target)?;
        if self.item(id).and_then(Item::sketch).is_none() || !self.item(target).is_some_and(Item::is_body) {
            return Err("Select a sketch and pick a flat face.".into());
        }
        let pose = compose_placements(self.source_pose_for_sketch(id, target), local);
        if !grid.is_valid() || name.faces.len() != 1 || !pose.0.iter().chain(&pose.1).all(|n| n.is_finite()) {
            return Err("The sketch placement is invalid".into());
        }
        let mut name = name;
        self.describe_pick(&mut name);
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
        self.change(id, |item| {
            let Kind::Sketch(sk) = &mut item.kind else {
                unreachable!()
            };
            let separate = sk.attachment.as_ref().is_some_and(|a| a.separate);
            sk.attachment = Some(Box::new(SketchAttachment { target, grid, separate }));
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
                if let Some(link) = &mut i.plane_link { link.separate = separate; }
            }
        })
    }

    fn source_pose_for_sketch(&self, sketch: ItemId, target: ItemId) -> Pose {
        let parent = self.parent_of(sketch).map_or(IDENTITY, |p| self.world_pose(p));
        compose_placements(inverse(parent), self.world_pose(target))
    }

    pub fn sketch_plane_query(&self, id: ItemId) -> Option<Solid> {
        self.on_sketch_support(id, SketchPlaneUse::Draw, &mut Sources::default())
    }

    pub(super) fn on_sketch_support(&self, id: ItemId, usage: SketchPlaneUse, sources: &mut Sources) -> Option<Solid> {
        if let Some(link) = self.item(id)?.plane_link {
            return self.on_reference_plane(link.plane, self.sketch_parent_inverse(id), usage, sources);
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
        Some(solid_engine::SketchSource::new(self.revision(), id, recipe))
    }

    pub(super) fn on_attached_face(&self, id: ItemId, usage: SketchPlaneUse, sources: &mut Sources) -> Option<Solid> {
        let item = self.item(id)?;
        let sketch = item.sketch()?;
        let a = sketch.attachment.as_ref()?;
        let mut name = item.pick_names.first()?.clone()?;
        self.describe_pick(&mut name);
        if !self.item(a.target).is_some_and(Item::is_body) {
            return Some(Solid::Invalid(format!("{}: {} is gone.", item.name, name.description)));
        }
        if sources.active.len() >= 32 || sources.active.contains(&a.target) {
            return Some(Solid::Invalid(format!("{}: sketch face references are circular or more than 32 deep.", item.name)));
        }
        let Some(source) = self.attachment_source(a.target, sources) else {
            return Some(Solid::Invalid(format!("{}: its support body could not be built.", item.name)));
        };
        Some(Solid::OnFace(Box::new(OnFace {
            source,
            name,
            grid: a.grid,
            plane: sketch.plane,
            source_placement: self.source_pose_for_sketch(id, a.target),
            id,
            sketch: item.name.clone(),
            references: match self.part_recipe(item) { Ok(r)=>r,Err(reason)=>return Some(Solid::Invalid(reason)) },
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
        for (index, &id) in sketches.iter().enumerate() {
            if self.sketch_has_support(id) {
                let usage = SketchPlaneUse::Section {
                    index,
                    feature: Box::new(feature),
                };
                feature = self
                    .on_sketch_support(id, usage, sources)
                    .unwrap_or_else(|| Solid::Invalid("The sketch has lost its support face.".into()));
            }
        }
        feature
    }

    fn sketches_on_stock_slot(&self, stock: ItemId) -> Vec<ItemId> {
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
            if self.sketch_attachment(id).is_some_and(|a| a.target == stock) {
                sketches.push(id);
            }
            if let Some(item) = self.item(id) {
                pending.extend(item.input_ids());
            }
        }
        sketches
    }

    fn check_wrap(&self, stock: ItemId, input: ItemId, new_extrusion: bool) -> Result<(), String> {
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
        self.begin_group();
        let result = self
            .extrude(sketch, height)
            .map(|tool| (self.wrap_body(mode, stock, tool), tool))
            .ok_or_else(|| "Select an unused sketch with a closed outline".into());
        self.end_group();
        result
    }

    /// Insert a combination around the displayed stock, retaining its place in the tree.
    pub fn combine_on_face(&mut self, mode: CombineMode, stock: ItemId, tool: ItemId) -> Option<ItemId> {
        if !self.item(tool)?.is_body() {
            return None;
        }
        self.check_wrap(stock, tool, false).ok()?;
        self.begin_group();
        let result = self.wrap_body(mode, stock, tool);
        self.end_group();
        Some(result)
    }

    fn wrap_body(&mut self, mode: CombineMode, stock: ItemId, tool: ItemId) -> ItemId {
        let parent = self.parent_of(stock);
        let followers = self.sketches_on_stock_slot(stock);
        let id = self.insert_combination(mode, &[stock, tool]).expect("validated stock");
        if let Some(parent) = parent {
            self.change(parent, |item| {
                *item
                    .input_ids_mut()
                    .find(|id| **id == stock)
                    .expect("stock in its parent") = id;
            });
        }
        for follower in followers {
            self.change(follower, |i| {
                if let Kind::Sketch(sk) = &mut i.kind {
                    sk.attachment.as_mut().expect("sketch on the old stock slot").target = id;
                }
            });
        }
        id
    }
}
