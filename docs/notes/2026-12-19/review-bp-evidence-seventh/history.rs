use solid_model::Document;
use solid_engine::MeshEngine;
use std::path::PathBuf;
#[test]
fn copy_keeps_picked_side_when_hole_itself_fails() {
 let mut wrong = 0;
 for (dir,side,y) in [("cause","top",50.),("repeat-low","bottom",-50.)]{
  let file=PathBuf::from(std::env::var_os("REVIEW").unwrap()).join(format!("{dir}-head/before.solid"));
  let mut d=Document::open(&file).unwrap();
  let first=d.item(4).unwrap().pick_names[0].clone().unwrap();
  let at=match &d.item(4).unwrap().kind{solid_model::Kind::Chamfer{edges,..}=>edges[0],_=>unreachable!()};
  assert!((at[1]-y).abs()<1e-6);
  assert!(first.description.contains(&format!("Mirror 1 {side} /")));
  assert!(d.release(3));
  assert!(d.set_hole(2,100.,None));
  let pick=d.item(4).unwrap().pick_names[0].as_ref().unwrap();
  assert_eq!(pick.description,first.description);
  assert_eq!(pick.faces,first.faces);
  let h=d.build_history(4,&mut MeshEngine::new(),&||false).unwrap();
  let reason=h.rows[&4].reason().unwrap();
  let got=reason.replace(" (removed)","");
  let expected=format!("Chamfer 1: edge at Box 1, the copy of Mirror 1 {side} / Hole 1, the copy of Mirror 1 wall is not there because Hole 1 failed");
  println!("Y={y} {reason:?} expected {side}");
  if got.trim_end_matches('.')!=expected {wrong+=1;}
 }
 assert_eq!(wrong,0,"wrong sides of two picked rims");
}
