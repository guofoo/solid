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


#[test]fn separate(){for x in [1000000.,10000000.,100000000.,1000000000.]{let mut d=Document::new();let a=rect(&mut d,[256.,40.,40.],[0.;3]);let b=rect(&mut d,[256.,40.,40.],[x,0.,0.]);let stock=d.combine(CombineMode::Union,&[a,b]).unwrap();let spacing=0.8e-9*x;let diam=spacing/2.;for (label,n,space) in [("one",1,spacing),("two dropped",2,spacing),("two accepted",2,spacing*2.)]{
let mut v=Document::from_json(&d.to_json()).unwrap();let s=v.add_sketch_placed(Plane::Yz,[x+128.,0.,0.],[0.;3]).unwrap();for i in 0..n{v.sketch_add_point(s,[space*i as f64,0.],&[]).unwrap();}let h=v.hole_at_sketch_points(stock,s,HoleSpec::default(),diam,Some(128.)).unwrap();report(&format!("translated normal-X {label} x{x} spacing{space} D{diam}"),body(&v,h),819200.-(n as f64)*PI*diam*diam*32.);
}}}
