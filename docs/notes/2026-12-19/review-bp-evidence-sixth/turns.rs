use solid_model::Document;
use solid_engine::{MeshEngine,Engine,placed_plane_axes};
use std::path::PathBuf;
#[test]
fn after_two_turns_keep_the_side_seen_at_removal() {
 let root=PathBuf::from(std::env::var_os("REVIEW").unwrap());
 let mut errors=vec![];
 for (lab,sign,side) in [("twice",1.0,"top"),("twicebottom",-1.0,"bottom")]{
  let mut doc=Document::open(&root.join(format!("{lab}-head/second.solid"))).unwrap();
  let mut engine=MeshEngine::new();
  let mesh=engine.build(&doc.sketch_plane_query(3).unwrap()).unwrap();
  let frame=mesh.sketch_frame.unwrap();
  let current=doc.world_matrix_with_sketch_frame(3,Some(&frame));
  let normal=placed_plane_axes(current,frame.plane).2;
  let stored=placed_plane_axes(doc.world_matrix(3),match &doc.item(3).unwrap().kind {solid_model::Kind::Sketch(s)=>s.plane,_=>unreachable!()}).2;
  assert!((normal[1]-sign).abs()<1e-8);
  println!("POSE {lab} normal={normal:?} stored={stored:?} y={}",current[1][3]);
  for stage in ["second","removed"] {
   if stage=="removed" {assert!(doc.release(2));}
   let n=doc.item(3).unwrap().pick_names[0].as_ref().unwrap();
   let h=doc.build_history(5,&mut engine,&||false).unwrap();
   let mut rows=h.rows.iter().map(|(i,v)|(*i,v.failure.is_some(),v.waiting_for,v.mesh.as_ref().map(|m|(m.exact,m.volume)))).collect::<Vec<_>>();
   rows.sort_by_key(|v|v.0);
   println!("BUILT {lab} {stage} {rows:?}");
   let label=format!("the {side} of Box 1, the copy of Mirror 1{}",if n.removed_repeats.is_empty(){""}else{" (removed)"});
   println!("DESCRIPTION {lab} {stage} {:?} expected {label:?}",n.description);
   if n.description!=label{ errors.push((lab,stage,n.description.clone(),label));}
  }
 }
 assert!(errors.is_empty(),"{errors:?}");
}
