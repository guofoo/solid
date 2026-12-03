#![allow(dead_code,unused_imports)]
use solid_engine::{Engine,MeshEngine,Mesh,Outline,Segment,Solid,Profile,Plane,Plane3,DisplayWorker,Job};
use solid_model::{Document,ShapeKind,Shape,CombineMode,ItemId,HoleSpec,PatternKind,Axis};
use std::{sync::{Arc,mpsc},f64::consts::PI,time::{Duration,Instant}};
fn final_m(s:Solid)->Result<Arc<Mesh>,String>{
 let (tx,rx)=mpsc::channel(); let w=DisplayWorker::new(move||{let _=tx.send(());}); w.submit(Job{revision:1,bodies:vec![(1,s)]});
 let end=Instant::now()+Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
 loop{while let Some((b,last))=w.poll(){if last{return b.bodies[0].1.clone().map_err(|e|e.message)}}
 rx.recv_timeout(end.saturating_duration_since(Instant::now())).expect("waiting for final mesh");}
}
fn report(label:&str,res:Result<Arc<Mesh>,String>,want:f64){
 match res{Ok(m)=>println!("CASE {label}: exact={} volume={:.12} expected={:.12} delta={:.12} faces={} edges={} flags={:?} reason={:?}",m.exact,m.volume,want,m.volume-want,m.face_info.len(),m.edge_info.len(),m.combination,m.approximation_reason()),Err(e)=>println!("CASE {label}: ERROR {e} expected={want:.8}")}}
fn body(d:&Document,id:ItemId)->Result<Arc<Mesh>,String>{final_m(d.tagged_solid_of(id).unwrap())}
fn rect(d:&mut Document,size:[f64;3],at:[f64;3])->ItemId{let b=d.add(ShapeKind::Box);d.set_shape(b,Shape::Box{width:size[0],height:size[1],depth:size[2]});d.set_position(b,at);b}
fn extr(o:Vec<Outline>)->Solid{Solid::Extrude{profile:Profile{outlines:o},height:4.,both:false,plane:Plane::Xy}}
fn path(pts:&[[f64;2]])->Outline{Outline::Path{start:pts[0],segments:pts[1..].iter().map(|&to|Segment::Line{to}).collect()}}
fn pt(deg:f64)->[f64;2]{let (s,c)=deg.to_radians().sin_cos();[10.*c,10.*s]}
fn make(pts:&[[f64;2]],z:f64,diam:f64,depth:Option<f64>)->(Document,ItemId,ItemId,ItemId){
 let mut d=Document::new();let b=rect(&mut d,[100.,60.,10.],[0.;3]);let s=d.add_sketch_placed(Plane::Xy,[0.,0.,z],[0.;3]).unwrap();for &p in pts{d.sketch_add_point(s,p,&[]).unwrap();}
 let h=d.hole_at_sketch_points(b,s,HoleSpec::default(),diam,depth).unwrap(); (d,b,s,h)}
fn grid(n:usize)->Vec<[f64;2]>{(0..n).map(|i|[-40.+(i%10) as f64*8.,-24.+(i/10) as f64*7.]).collect()}


#[test]fn translated_holes(){for x in [40.,50000.,1000000.,10000000.]{let mut d=Document::new();let a=rect(&mut d,[20.,10.,20.],[0.;3]);let b=rect(&mut d,[20.,10.,20.],[x,0.,0.]);let stock=d.combine(CombineMode::Union,&[a,b]).unwrap(); for (label,dist) in [("single",0.),("pair",0.8e-9*x)]{
let mut v=Document::from_json(&d.to_json()).unwrap();let s=v.add_sketch_placed(Plane::Xz,[0.,5.,0.],[0.;3]).unwrap();v.sketch_add_point(s,[x,0.],&[]).unwrap();if dist!=0.{v.sketch_add_point(s,[x+dist,0.],&[]).unwrap();}
let h=v.hole_at_sketch_points(stock,s,HoleSpec::default(),3.,Some(2.)).unwrap();let area=PI*4.5-(4.5*(dist/3.).acos()-dist/2.*(9.-dist*dist).sqrt()); println!("CASE translated {label} x{x} spacing={dist} points={} {:?}",v.sketch_hole_points(s).len(),v.hole_positions_text(h)); report(&format!("translated {label} at {x}"),body(&v,h),8000.-2.*area);
}}}
#[test]fn step_volume(){let folder=std::path::PathBuf::from(std::env::var_os("REVIEW_AREA").unwrap());let (d,notes)=Document::from_step(&std::fs::read_to_string(folder.join("sixteen.step")).unwrap()).unwrap();println!("CASE STEP reimport notes {notes:?}");for i in d.roots().iter().filter(|i|i.is_body()){report("saved 16-flute STEP reimport",body(&d,i.id),21124.2146);}}
#[test]fn history(){let folder=std::path::PathBuf::from(std::env::var_os("REVIEW_AREA").unwrap());for (label,pts,z,cb) in [("overlap",vec![[0.,0.],[0.5,0.]],5.,false),("tangent",vec![[0.,0.],[4.,0.]],5.,false),("edge",vec![[50.,0.]],5.,false),("broken seat",vec![[46.,0.]],5.,true),("above",vec![[0.,0.]],10.,false),("below",vec![[0.,0.]],-10.,false)]{
let mut d=Document::new();let b=rect(&mut d,[100.,60.,10.],[0.;3]);let s=d.add_sketch_placed(Plane::Xy,[0.,0.,z],[0.;3]).unwrap();for p in pts {d.sketch_add_point(s,p,&[]).unwrap();} let before=d.items().to_vec();let (spec,diam)=if cb{solid_model::HoleSpec::preset(solid_model::HoleKind::Counterbore,solid_model::Metric::named("M5").unwrap())}else{(HoleSpec::default(),4.)};let h=d.hole_at_sketch_points(b,s,spec,diam,None).unwrap();
let saved=d.items().to_vec();let rev=d.revision();let result=body(&d,h).as_ref().map(|m|(m.volume,m.exact)).map_err(Clone::clone);assert_eq!(rev,d.revision());assert_eq!(saved,d.items());assert!(d.undo());assert_eq!(d.items(),before);assert!(d.redo());assert_eq!(d.items(),saved);let dest=folder.join(format!("history-{label}.solid"));d.save(&dest).unwrap();let new=Document::open(&dest).unwrap();let result2=body(&new,h).as_ref().map(|m|(m.volume,m.exact)).map_err(Clone::clone);assert_eq!(result,result2);println!("CASE {label} Undo Redo native reopen identical {result2:?}");}
let(mut d,_b,s,h)=make(&[[3.,4.],[9.,2.]],5.,4.,Some(3.));let ids=d.sketch_hole_points(s);let row=d.pattern(h,PatternKind::Linear{axis:Axis::Y,spacing:10.,count:2}).unwrap();let mirror=d.mirror_with_mode(row,Plane3::Yz,0.,true,false).unwrap();for id in [mirror,row,h,s]{let pre=d.items().to_vec();d.delete_features(&[id]).unwrap();let post=d.items().to_vec();assert!(d.undo());assert_eq!(pre,d.items());assert!(d.redo());assert_eq!(post,d.items());println!("CASE delete feature {id} Undo+Redo identical");}
let(mut d,_,s,_)=make(&[[3.,4.],[9.,2.]],5.,4.,Some(3.));let a=d.sketch_point_label(s,ids[1].0);d.sketch_remove_points(s,&[ids[0].0]).unwrap();let b=d.sketch_point_label(s,ids[1].0);println!("CASE survivor {} display {a:?} -> {b:?}",ids[1].0);
}
