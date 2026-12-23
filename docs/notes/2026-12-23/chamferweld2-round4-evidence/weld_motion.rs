//! Only separated copies add. The shared face of touching copies
//! disappears, even when the volumes still add.
use super::*;
use makepad_csg_cad::{Shape,Sketch};
use makepad_csg_graph::Plane;

fn stock()->Vec<BrepStep>{
let points=vec![[0.,0.],[30.,0.],[30.,6.],[15.,2.],[0.,6.]];
let sketch=Sketch::new(vec![Shape::Polygon{points,fillet:0.}]);
vec![
BrepStep{key:[1;32],op:BrepOp::Extrude{sketch,plane:Plane::Xy,height:20.,both:false},inputs:vec![]},
BrepStep{key:[2;32],op:BrepOp::Chamfer{size:1.999955,edges:EdgeSel{any:vec![EdgeFilter{near:Some([15.,0.,0.]),..Default::default()}],named:vec![]}},inputs:vec![[1;32]]}]
}

#[test]
fn touching_copies_do_not_add_their_skins(){
let engine=Engine::default();
let mut id=3u8;
let mut leaks=vec![];
for apart in [true,false]{
for mirror in [true,false]{
let mut steps=stock();
let shift=if apart{5.}else{0.};
let (op,inputs)=if mirror{
(BrepOp::Mirror{plane:MirrorPlane::Yz,center:[-shift,0.,0.],keep:true},vec![[2;32]])
}else{
steps.push(BrepStep{key:[id;32],op:BrepOp::Place{at:[30.+shift,0.,0.],rotate:[0.;3],scale:[1.;3]},inputs:vec![[2;32]]});
id+=1;
(BrepOp::Boolean{mode:BoolMode::Union},vec![[2;32],[id-1;32]])
};
steps.push(BrepStep{key:[id;32],op,inputs});id+=1;
let props=engine.display_properties(steps,&||false).unwrap();
let weld=props.chamfer_weld;
assert!(weld.distance>0.);
if weld.local.is_some()!=apart { leaks.push((mirror,apart)); }
}
}
assert!(leaks.is_empty(),"incorrect integral sum (mirror, apart) {leaks:?}");
}

#[test]
fn scale_changes_the_integrals_with_their_dimension(){
let engine=Engine::default();
let original=engine.display_properties(stock(),&||false).unwrap().chamfer_weld.local.unwrap();
for (i,scale) in [[2.;3],[-2.,2.,2.],[2.,1.,1.]].into_iter().enumerate(){
let mut steps=stock();
steps.push(BrepStep{key:[3+i as u8;32],op:BrepOp::Place{at:[0.;3],rotate:[0.;3],scale},inputs:vec![[2;32]]});
let answer=engine.display_properties(steps,&||false);
if scale[1]==1.{
assert!(answer.is_err());
continue;
}
let scaled=answer.unwrap().chamfer_weld.local.unwrap();
assert!(!scaled.needs_skin);
assert_eq!(scaled.volume,8.*original.volume);
assert_eq!(scaled.area,4.*original.area);
assert_eq!(scaled.moment,std::array::from_fn(|k|8.*scale[k]*original.moment[k]));
}
}
