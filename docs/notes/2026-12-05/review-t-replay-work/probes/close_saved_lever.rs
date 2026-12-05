use solid_model::Document;
use solid_engine::Constraint::Coincident;
use std::path::PathBuf;
#[test]fn add_the_two_missing_coincidences_by_hand(){
 let o=PathBuf::from(std::env::var("REVIEW_OUT").unwrap());
 for reverse in [false,true]{
  let mut d=Document::open(&o.join("four-trim-replay-saved.solid")).unwrap();
  let pairs=if reverse{[(9,11),(7,10)]}else{[(7,10),(9,11)]};
  for (a,b) in pairs {
   let ans=d.sketch_constrain(1,Coincident(a,b));let s=d.sketch_state(1).unwrap();let get=|id|s.points.iter().find(|p|p.0==id).unwrap().1;
   let x=get(a);let y=get(b);eprintln!("Coincident {a} {b} {ans:?} remaining distance {} freedom {} redundant {:?}",(x[0]-y[0]).hypot(x[1]-y[1]),s.freedom,s.redundant);
  }
  d.save(&o.join(format!("four-trim-after-coincident-{reverse}.solid"))).unwrap();
  eprintln!("extrude after manual coincidences {:?}",d.extrude(1,10.));
 }
}

