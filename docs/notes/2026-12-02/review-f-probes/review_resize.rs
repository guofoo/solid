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

#[test]fn slopes_entered(){for fillet in [false,true]{let mut d=Document::new();let b=rect(&mut d,[30.,30.,10.],[0.;3]);let m=body(&d,b).unwrap();let i=m.edge_info.iter().position(|e|(e.middle[0]-15.).abs()<1e-4&&(e.middle[2]+5.).abs()<1e-4).unwrap();let e=m.edge_info[i].middle;let f=if fillet{d.fillet(b,3.,vec![e])}else{d.chamfer(b,3.,vec![e])}.unwrap();d.set_pick_names(f,vec![m.edge_name(i)]);let cut=on(&mut d,f,-12.,vec![Outline::Rect{center:[14.,0.],size:[2.,4.]}]);for depth in [10.,16.]{d.set_shape(b,Shape::Box{width:30.,height:30.,depth});let base=body(&d,f).unwrap().volume;let missing=if fillet{let integral=|x:f64|0.5*(x*(9.-x*x).max(0.).sqrt()+9.*(x/3.).asin());6.-(integral(3.)-integral(1.))}else{4.};report(&format!("enter {} depth{depth}",if fillet{"fillet"}else{"chamfer"}),body(&d,cut),base-depth*8.+4.*missing);}}}
#[test]fn overhang_and_pocket_resize(){for pocket in [false,true]{let mut d=Document::new();let b=rect(&mut d,[40.,40.,10.],[0.,0.,5.]);let f=if pocket{let p=rect(&mut d,[4.,4.,6.],[0.,0.,9.]);d.combine(CombineMode::Cut,&[b,p]).unwrap()}else{b};let cut=on(&mut d,f,-12.,if pocket{vec![Outline::Rect{center:[0.;2],size:[10.,10.]}]}else{vec![Outline::Rect{center:[20.,0.],size:[8.,6.]},disk([-6.,0.],3.)]});for depth in [10.,16.]{d.set_shape(b,Shape::Box{width:40.,height:40.,depth});let vol=if pocket{1500.*depth}else{depth*(1600.-24.-9.*PI)};report(&format!("resize {} depth{depth}",if pocket{"pocket"}else{"overhang and second outline"}),body(&d,cut),vol);}}}
