//! A sketch references a body without owning it. Only feature inputs determine the tree.
use super::*;
use solid_engine::{compose_placements, placement_from_matrix, FaceGrid, OnFace, PickName, Plane};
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

type Pose = ([f64;3],[f64;3]);
const IDENTITY: Pose = ([0.;3],[0.;3]);

fn inverse(pose: Pose) -> Pose {
    let matrix = placement_matrix(pose.0,pose.1);
    placement_from_matrix(std::array::from_fn(|i| std::array::from_fn(|j| {
        if j == 3 { -(0..3).map(|k| matrix[k][i]*pose.0[k]).sum::<f64>() } else { matrix[j][i] }
    })))
}

impl Document {
    pub fn sketch_attachment(&self, id: ItemId) -> Option<&SketchAttachment> {
        self.item(id)?.sketch()?.attachment.as_deref()
    }

    fn world_pose(&self, mut id: ItemId) -> Pose {
        let mut pose = IDENTITY;
        while let Some(item) = self.item(id) {
            pose = compose_placements((item.position,item.rotation),pose);
            let Some(parent) = self.parent_of(id) else { break };
            id = parent;
        }
        pose
    }

    pub fn check_sketch_support(&self, sketch:ItemId, target:ItemId) -> Result<(),String> {
        let mut todo = vec![target];
        let mut seen = HashSet::new();
        while let Some(id)=todo.pop() {
            if id==sketch { return Err("A sketch cannot follow a face that depends on that sketch. Pick a face below its feature.".into()); }
            if !seen.insert(id) { continue; }
            if let Some(item)=self.item(id) {
                todo.extend(item.input_ids().copied());
                if let Some(attachment)=self.sketch_attachment(id) { todo.push(attachment.target); }
            }
        }
        Ok(())
    }

    pub fn attach_sketch(&mut self, id:ItemId, target:ItemId, name:PickName, grid:FaceGrid, plane:Plane, local:Pose) -> Result<String,String> {
        self.check_sketch_support(id,target)?;
        if self.item(id).and_then(Item::sketch).is_none() || !self.item(target).is_some_and(Item::is_body) {
            return Err("Select a sketch and pick a flat face.".into());
        }
        let pose = compose_placements(self.source_pose_for_sketch(id,target),local);
        let mut name=name;
        self.describe_pick(&mut name);
        let text=format!("Updated {}. It is now on {}.",self.item(id).unwrap().name,name.description);
        self.change(id, |item| {
            let Kind::Sketch(sk)=&mut item.kind else { unreachable!() };
            let separate=sk.attachment.as_ref().is_some_and(|a|a.separate);
            sk.attachment=Some(Box::new(SketchAttachment {target,grid,separate}));
            sk.plane=plane;
            item.position=pose.0; item.rotation=pose.1;
            item.pick_names=vec![Some(name)];
        });
        Ok(text)
    }

    pub fn set_separate_body(&mut self, sketch:ItemId, separate:bool) -> bool {
        self.change(sketch,|i| if let Kind::Sketch(sk)=&mut i.kind {
            if let Some(a)=&mut sk.attachment { a.separate=separate; }
        })
    }

    fn source_pose_for_sketch(&self, sketch:ItemId,target:ItemId) -> Pose {
        let parent = self.parent_of(sketch).map_or(IDENTITY,|p|self.world_pose(p));
        compose_placements(inverse(parent),self.world_pose(target))
    }

    pub fn sketch_plane_query(&self,id:ItemId) -> Option<Solid> {
        self.on_attached_face(id,None,&mut Sources::default())
    }

    pub(super) fn on_attached_face(&self,id:ItemId, feature:Option<Box<Solid>>,sources:&mut Sources) -> Option<Solid> {
        let item=self.item(id)?;
        let sketch=item.sketch()?;
        let a=sketch.attachment.as_ref()?;
        let mut name=item.pick_names.first()?.clone()?;
        self.describe_pick(&mut name);
        if !self.item(a.target).is_some_and(Item::is_body) {
            return Some(Solid::Invalid(format!("{}: {} is gone.",item.name,name.description)));
        }
        let source=if let Some(r)=sources.recipes.get(&a.target) {r.clone()} else {
            // The solid history itself is iterative. Bound nested, cross-tree reference expansion too.
            if sources.active.len() >= 32 || !sources.active.insert(a.target) {
                return Some(Solid::Invalid(format!("{}: sketch face references are circular or more than 32 deep.",item.name)));
            }
            let result=self.recipe_using(a.target,true,sources);
            sources.active.remove(&a.target);
            let r=Arc::new(result?);
            sources.recipes.insert(a.target,r.clone()); r
        };
        Some(Solid::OnFace(Box::new(OnFace {source,name,grid:a.grid,plane:sketch.plane,
            source_placement:self.source_pose_for_sketch(id,a.target), id,sketch:item.name.clone(),feature})))
    }

    /// Insert a combination around the displayed stock, retaining its place in the tree.
    pub fn combine_on_face(&mut self, mode:CombineMode, stock:ItemId, tool:ItemId) -> Option<ItemId> {
        let Some(parent)=self.parent_of(stock) else { return self.combine(mode,&[stock,tool]); };
        if self.parent_of(tool).is_some() || !self.item(tool)?.is_body() || self.check_sketch_support(tool,stock).is_err() { return None; }
        self.check_feature_inputs(&[stock,tool]).ok()?;
        self.begin_group();
        let id=self.insert_combination(mode,&[stock,tool])?;
        self.change(parent,|item| {
            if let Some(input)=item.input_ids_mut().find(|id|**id==stock) { *input=id; }
        });
        self.end_group();
        Some(id)
    }
}
