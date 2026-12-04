#[path="support/temp_place.rs"] mod temp_place;
use solid_model::{Document,CombineMode,Shape,ShapeKind};
use solid_engine::{Engine,MeshEngine,PickName,SurfaceName,Plane,Constraint,Outline,Segment};
use std::collections::HashSet;
fn snapshot(d:&Document)->Vec<(u64,String)>{d.items().iter().map(|i|(i.id,i.name.clone())).collect()}
fn test_delete(d:&mut Document,ids:&[u64],desc:&str,post:impl FnOnce(&Document)){
    let temp=temp_place::TempPlace::new("review-i2-more");let path=temp.join("scene.solid");
    d.save(&path).unwrap();let b=std::fs::read(&path).unwrap();
    let q=d.delete_plan(ids,&HashSet::new()).unwrap();println!("{desc} asks={} bar={} listed={:?} only={:?}",q.asks(),q.question(),q.rows,q.alone_label());
    let m=if q.asks(){d.delete_planned(&q).map(|(_,m)|m)}else{d.delete_rows(ids,&Default::default()).map(|(_,m,_)|m)};
    println!("{desc} {m:?} kept={:?}",snapshot(d));assert!(m.is_ok());d.save(&path).unwrap();
    println!("{desc} reopen={:?}",Document::open(&path).map(|d|snapshot(&d)));post(d);
    assert!(d.undo());d.save(&path).unwrap();assert_eq!(std::fs::read(path).unwrap(),b);println!("{desc} undo identical");
}
#[test] fn tool_stock_survives_cascade(){
 for mode in [0,1,2,3]{
  let mut d=Document::new();let block=d.add(ShapeKind::Box);d.set_position(block,[0.;3]);
  let cutter=d.add(ShapeKind::Box);d.set_shape(cutter,Shape::Box{width:10.,height:10.,depth:40.});d.set_position(cutter,[0.,10.,0.]);
  let f=d.fillet(cutter,1.,vec![[5.,0.,20.]]).unwrap();
  let cut=d.combine(CombineMode::Cut,&[block,f]).unwrap();
  let last=d.chamfer(cut,0.5,vec![[5.,10.,0.]]).unwrap();
  let mesh=MeshEngine::new().build(&d.tagged_solid_of(cut).unwrap()).unwrap();
  println!("cut mesh exact={} positions={:?}",mesh.exact,mesh.edge_info.iter().map(|e|e.middle).collect::<Vec<_>>());let edge=mesh.edge_at([5.,10.,0.]).unwrap();let tag=mesh.edge_name(edge as usize).unwrap();
  println!("tag {mode} {:?}",tag);
  d.set_pick_names(last,vec![Some(tag)]);
  if mode==2{let extra=d.hole(cut,2.,Some(2.),solid_engine::FacePick{point:[-10.,10.,0.],normal:[0.,1.,0.]});println!("extra={extra:?}");}
  if mode==3{let sk=d.add_sketch(Plane::Xz);let i=mesh.face_at([5.,8.,0.],[-1.,0.,0.]).unwrap();let (n,g,p)=mesh.sketch_support(i as usize).unwrap();
    let frame=mesh.resolve_sketch_plane(&n,&g,p).unwrap();d.attach_sketch(sk,cut,n,g,p,(frame.position,frame.rotation)).unwrap();}
  let id=if mode==1{block}else{cut};test_delete(&mut d,&[id],&format!("TOOL{mode}"),|d|{println!("root volumes {:?}",d.roots().iter().filter(|i|i.is_body()).map(|i|(&i.name,MeshEngine::new().build(&d.tagged_solid_of(i.id).unwrap()).map(|m|m.volume))).collect::<Vec<_>>());});
 }
}
#[test] fn tied_curve_sketch_and_hole(){
 let mut d=Document::new();let b=d.add(ShapeKind::Box);let sk=d.add_sketch(Plane::Xz);
 let id=d.sketch_add_path(sk,[-10.,0.],&[Segment::Line{to:[10.,0.]}],&[]).unwrap();let _=id;
 let line=d.sketch_geometry(sk).unwrap().curves[0].0;let point=d.sketch_add_point(sk,[2.,0.],&[]).unwrap();d.sketch_constrain(sk,Constraint::PointOn(point,line)).unwrap();
 let h=d.hole_at_sketch_points(b,sk,solid_model::HoleSpec::default(),2.,Some(3.)).unwrap();test_delete(&mut d,&[sk],"TIE",|d|{assert!(d.item(h).is_none()&&d.item(b).is_some());});
}

