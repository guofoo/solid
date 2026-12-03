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

fn on(d:&mut Document,stock:ItemId,z:f64,profiles:Vec<Outline>)->ItemId{
 let s=d.add_sketch_placed(Plane::Xy,[0.,0.,z],[0.;3]).unwrap();
 for o in profiles{d.try_sketch_add(s,o).unwrap();}
 let (cut,_)=d.extrude_on_body(CombineMode::Cut,stock,s,1.).unwrap();
 d.set_extrusion_end(cut,solid_model::ExtrusionEnd::UpToNext,None).unwrap();cut}
fn disk(p:[f64;2],r:f64)->Outline{Outline::Circle{center:p,radius:r}}

#[test]fn curved_reentry(){for delta in [-0.05,0.001,0.005,0.01,0.03,0.2]{
 let mut d=Document::new();let base=rect(&mut d,[100.,100.,2.],[0.,0.,1.]);let post=rect(&mut d,[10.,10.,34.],[-30.,0.,19.]);
 let sk=d.add_sketch(Plane::Xy);d.try_sketch_add(sk,Outline::Path{start:[0.,-10.],segments:vec![Segment::Arc{through:[10.,0.],to:[0.,10.]}]}).unwrap();
 let sphere=d.revolve(sk,360.).unwrap();let t=13_f64.to_radians();d.set_position(sphere,[(15.-delta)*t.cos(),(15.-delta)*t.sin(),18.]);let stock=d.combine(CombineMode::Union,&[base,post,sphere]).unwrap();let v=body(&d,stock).unwrap();println!("STOCK sphere {delta} exact={} volume={}",v.exact,v.volume);
 let cut=on(&mut d,stock,-3.,vec![disk([0.;2],5.),disk([-30.,0.],2.)]);report(&format!("revolved second wall overlap {delta}"),body(&d,cut),v.volume-PI*(50.+144.));}}
#[test]fn inside_pocket(){let mut d=Document::new();let stock=rect(&mut d,[40.,40.,10.],[0.,0.,5.]);let cavity=rect(&mut d,[4.,4.,6.],[0.,0.,9.]);let stock=d.combine(CombineMode::Cut,&[stock,cavity]).unwrap();let cut=on(&mut d,stock,-2.,vec![Outline::Rect{center:[0.;2],size:[10.,10.]}]);report("pocket wholly under tool exit",body(&d,cut),15000.);}
#[test]fn partly_inside_bore(){let mut d=Document::new();let stock=rect(&mut d,[50.,50.,10.],[0.;3]);let s=d.add_sketch_placed(Plane::Xy,[0.,0.,5.],[0.;3]).unwrap();d.sketch_add_point(s,[0.,0.],&[]).unwrap();let base=d.hole_at_sketch_points(stock,s,HoleSpec::default(),20.,None).unwrap();for r in [9.99,9.999,10.001]{for ang in [0.,3.]{let mut v=Document::from_json(&d.to_json()).unwrap();let s=v.add_sketch_placed(Plane::Xy,[0.,0.,5.],[0.;3]).unwrap();let a:f64=ang;let (sin,cos)=a.to_radians().sin_cos();v.sketch_add_point(s,[r*cos,r*sin],&[]).unwrap();let h=v.hole_at_sketch_points(base,s,HoleSpec::default(),3.,Some(2.)).unwrap();println!("CASE bore rim {r} angle {ang}: {:?}",body(&v,h).as_ref().map(|m|(m.exact,m.volume)));}}}
#[test]fn translated_sketch(){for x in [0_f64,10000.,50000.]{let mut d=Document::new();let a=rect(&mut d,[20.,10.,20.],[0.;3]);let b=rect(&mut d,[20.,10.,20.],[x.max(40.),0.,0.]);let stock=d.combine(CombineMode::Union,&[a,b]).unwrap();let actual=x.max(40.);for setback in [0.0001,0.001,0.003]{let mut v=Document::from_json(&d.to_json()).unwrap();let s=v.add_sketch_placed(Plane::Xz,[0.,5.,0.],[0.;3]).unwrap();v.sketch_add_point(s,[actual+10.+setback,0.],&[]).unwrap();let h=v.hole_at_sketch_points(stock,s,HoleSpec::default(),3.,Some(2.)).unwrap();println!("CASE beyond flat end x={actual} offset={setback} {:?}",body(&v,h).as_ref().map(|m|(m.exact,m.volume)));}}}
#[test]fn legacy_native(){let original=include_str!("../../../tools/gate/parts/enclosure.solid");let mut d=Document::from_json(original).unwrap();let root=d.roots().iter().find(|i|i.is_body()).unwrap().id;let orig=body(&d,root).unwrap().volume;d.rename(root,"test rename");assert!(d.undo()&&d.redo());let r=Document::from_json(&d.to_json()).unwrap();report("v29 enclosure renamed undo redo reopen",body(&r,root),orig);}

