fn output(d:&Document, name:&str){
 let f=std::path::PathBuf::from(std::env::var("REVIEW").unwrap()).join("drawings").join(format!("{name}.solid"));
 let a=d.to_json();
 let b=Document::from_json(&a).unwrap();
 if a!=b.to_json(){println!("RESAVE CHANGED {name}");}
 println!("DRAW {name} {}",notices(&b));
 std::fs::write(f,a).unwrap();
}
#[test]
fn review_bp_extra_holders(){
 for holder in Holder::ALL.iter().copied(){
  let (mut d,row,id)=made(Repeat::Grid,holder,Saved::RenamedSince);
  output(&d,&format!("{holder:?}-before"));
  if matches!(holder,Holder::Sketch|Holder::Plane){
   let mut part=Document::from_json(&d.to_json()).unwrap();
   leave(&mut part,Way::DeletePart,row).unwrap();output(&part,&format!("{holder:?}-all"));
  }
  assert!(d.release(row));output(&d,&format!("{holder:?}-gone"));
  println!("HELD {holder:?} {:?}",shown(&d,id));
  d.rename_row(2,"Ports").unwrap();output(&d,&format!("{holder:?}-renamed"));
 }
}
#[test]
fn review_bp_extra_group(){
 let root=std::path::PathBuf::from(std::env::var("REVIEW").unwrap());
 for order in ["both","reversed","group","re-remove","reuse","duplicate","partial","conflict"]{
  let mut d=Document::from_json(&std::fs::read_to_string(root.join("side-double/before.solid")).unwrap()).unwrap();
  let before=d.to_json();
  match order{
   "both"|"reversed"=>{
    let ids=if order=="both"{[4,5]}else{[5,4]};
    let plan=d.delete_plan(&ids,&HashSet::new());println!("PLAN {order} {:?}",plan.as_ref().map(|p|p.question()));
    let tried=d.delete_rows(&ids,&HashSet::new());println!("BOTH {order} {tried:?}");
    if tried.is_err(){assert_eq!(before,d.to_json()); if let Ok(p)=plan {println!("DELETE {:?}",d.delete_planned(&p));} }
   },
   "group"=>{d.begin_group();assert!(d.release(5));d.rename_row(4,"Lugs").unwrap();assert!(d.release(4));d.end_group();},
   "re-remove"=>{assert!(d.release(5));assert!(d.undo());d.rename_row(5,"Second").unwrap();assert!(!d.redo());assert!(d.release(5));},
   "reuse"=>{assert!(d.release(5));d.rename_row(1,"Mirror 1").unwrap();},
   "duplicate"=>{assert!(d.release(5));let copies=d.duplicate(&[6]);println!("DUP {copies:?}");},
   "partial"=>{assert!(d.release(5));d=Document::from_json(&d.to_json()).unwrap();d.rename_row(4,"Lugs").unwrap();assert!(d.release(4));},
   _=>{assert!(d.release(5));assert!(d.undo());println!("CONFLICT {}",d.release(4));println!("REDO {}",d.redo());}
  }
  output(&d,order);
  if before!=d.to_json(){let after=d.to_json();if d.undo(){assert!(d.redo());assert_eq!(after,d.to_json());}}
 }
}
use solid_model::{Shape,ShapeKind};
#[test]
fn review_bp_extra_ends(){
 let mut d=Document::new();
 let s=d.add_sketch(Plane::Xy);
 d.sketch_add(s,Outline::Rect{center:[0.,0.],size:[100.,40.]}).unwrap();
 let base=d.extrude(s,20.).unwrap();
 let cyl=d.add(ShapeKind::Cylinder);d.set_shape(cyl,Shape::Cylinder{radius:5.,height:40.});d.set_position(cyl,[0.,-20.,20.]);
 let row=d.pattern(cyl,PatternKind::Linear{axis:Axis::X,spacing:24.,count:2}).unwrap();
 let cut=d.combine(CombineMode::Cut,&[base,row]).unwrap();
 let stock=MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap();
 let at=[12.,-20.,20.];
 let n=stock.edge_name(stock.edge_at(at).unwrap() as usize).unwrap();
 println!("END before {n:?}");
 let f=d.fillet(cut,2.,vec![at]).unwrap();d.set_pick_names(f,vec![Some(n)]);
 output(&d,"end-before");d.rename_row(row,"Grooves").unwrap();assert!(d.release(row));output(&d,"end-after");
 println!("END after {:?}",d.item(f).unwrap().pick_names);
}
#[test]
fn review_bp_extra_ordinary(){
 let mut b=block(&[[-30.,-20.,20.]]);
 b.d.set_shape(b.box2,Shape::Box {width:57.,height:60.,depth:30.});
 b.d.set_position(b.box2,[-31.5,0.,15.]);
 output(&b.d,"ordinary");
}
#[test]
fn review_bp_extra_failed(){
 let mut d=Document::new();
 let stock=d.add(ShapeKind::Box);
 d.set_shape(stock,Shape::Box{width:80.,height:10.,depth:60.});
 let h=d.hole(stock,10.,None,FacePick{point:[6.,5.,0.],normal:[0.,1.,0.]}).unwrap();
 let row=d.pattern(h,PatternKind::Linear{axis:Axis::X,spacing:16.,count:2}).unwrap();
 let m=MeshEngine::new().build(&d.tagged_solid_of(row).unwrap()).unwrap();
 let at=[17.,d.item(h).unwrap().position[1]+5.,0.]; let pick=m.edge_name(m.edge_at(at).unwrap() as usize).unwrap();
 let c=d.chamfer(row,1.,vec![at]).unwrap();d.set_pick_names(c,vec![Some(pick)]);
 d.rename_row(row,"Locating lugs").unwrap();assert!(d.release(row));d.rename_row(h,"Ports").unwrap();
 for (n,w,th) in [("lower",80.,8.),("shrink",4.,10.)]{
   d.set_shape(stock,Shape::Box{width:w,height:th,depth:60.});output(&d,n);
 }
}
#[test]
fn review_bp_extra_stray(){
 for holder in [Holder::Plane, Holder::Sketch] {
  let (mut d,row,id)=made(Repeat::Grid,holder,Saved::RenamedSince);
  let mut picks=d.item(id).unwrap().pick_names.clone();
  let n=picks[0].as_mut().unwrap();
  n.removed_owners.insert(2,"Extrude 1".into());
  n.removed_repeats.insert(2,solid_engine::RepeatName{label:"Extrude 1".into(),kind:solid_engine::RepeatKind::Mirror});
  d.set_pick_names(id,picks);
  let mut d=Document::from_json(&d.to_json()).unwrap();
  output(&d,&format!("{holder:?}-extra"));
  d.rename_row(2,"Raised").unwrap();
  leave(&mut d,Way::DeletePart,row).unwrap();
  let a=d.to_json();
  let p=std::path::PathBuf::from(std::env::var("REVIEW").unwrap()).join("drawings").join(format!("{holder:?}-extra-out.solid"));
  std::fs::write(p,&a).unwrap();
  println!("EXTRA {holder:?} {:?}",Document::from_json(&a).map(|d| d.item(id).unwrap().pick_names.len()));
 }
}
