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
#[test] fn arcs(){
 for a in [179.9999999999,-179.9999999999,0.,90.,359.9999999999]{
 for sign in [-1.,1.]{
 for span in [10.,180.,180.-1e-12,180.+1e-12,359.9]{
 let t:f64=sign*span;let o=Outline::Path{start:pt(a),segments:vec![Segment::Arc{through:pt(a+t/2.),to:pt(a+t)}]};
 report(&format!("arc {a} {t}"),final_m(extr(vec![o])),200.*(t.to_radians()-t.to_radians().sin()).abs());}
 let o=Outline::Path{start:pt(a),segments:vec![Segment::Arc{through:pt(a+90.*sign),to:pt(a+180.*sign)},Segment::Arc{through:pt(a+270.*sign),to:pt(a)}]};
 report(&format!("2 half arcs {a} sign {sign}"),final_m(extr(vec![o])),400.*PI);}
 }}
#[test]fn turns(){for angle in [360.,180.,90.]{
 for h in [1e-6,-1e-6,1e-7,-1e-7,1e-5,-1e-5,2e-6]{
 let o=path(&[[h,0.],[10.,0.],[10.,4.],[h,4.]]);
 let r=final_m(Solid::Revolve{profile:Profile{outlines:vec![o]},plane:Plane::Xy,angle});
 if let Ok(m)=&r{let diam:Vec<_>=(0..m.face_info.len()).filter_map(|i|m.round_face(i).map(|f|f.diameter)).collect();println!("BORE h={h} angle={angle} diameters={diam:?}");}
 report(&format!("axis {angle} {h}"),r,4.*PI*(100.-h*h)*angle/360.);}
 for (label,o,vol) in [("torus",Outline::Circle{center:[8.,0.],radius:2.},2.*PI*PI*8.*4.),("two contacts",path(&[[0.,0.],[10.,0.],[10.,4.],[0.,4.],[2.,2.]]),PI*(400.-16./3.))]{report(&format!("{label} {angle}"),final_m(Solid::Revolve{profile:Profile{outlines:vec![o]},plane:Plane::Xy,angle}),vol*angle/360.);}
 }}
fn make(pts:&[[f64;2]],z:f64,diam:f64,depth:Option<f64>)->(Document,ItemId,ItemId,ItemId){
 let mut d=Document::new();let b=rect(&mut d,[100.,60.,10.],[0.;3]);let s=d.add_sketch_placed(Plane::Xy,[0.,0.,z],[0.;3]).unwrap();for &p in pts{d.sketch_add_point(s,p,&[]).unwrap();}
 let h=d.hole_at_sketch_points(b,s,HoleSpec::default(),diam,depth).unwrap(); (d,b,s,h)}
fn grid(n:usize)->Vec<[f64;2]>{(0..n).map(|i|[-40.+(i%10) as f64*8.,-24.+(i/10) as f64*7.]).collect()}
#[test]fn holes(){for n in [1,2,33,65]{let(mut d,_,_,h)=make(&grid(n),5.,3.,None);let expected=60000.-n as f64*22.5*PI;
 let j=d.to_json();assert!(d.undo()&&d.redo());assert_eq!(j,d.to_json());report(&format!("{n} holes roundtrip undo redo"),body(&Document::from_json(&j).unwrap(),h),expected);}
 for dist in [0.5_f64,4.]{let(d,_,_,h)=make(&[[0.,0.],[dist,0.]],5.,4.,None);let area=8.*PI-(8.*(dist/4.).acos()-dist/2.*(16.-dist*dist).sqrt());report(&format!("two holes spacing {dist}"),body(&d,h),60000.-area*10.);}
 for z in [10.,-10.,0.,-5.]{let(d,_,_,h)=make(&[[3.,4.]],z,4.,None);report(&format!("plane z {z}"),body(&d,h),60000.-40.*PI);}
}
#[test]fn pattern(){for (mode,label,y) in [(CombineMode::Cut,"cut",4.),(CombineMode::Union,"boss",6.)]{
 let mut d=Document::new();let stock=rect(&mut d,[40.,10.,20.],[0.;3]);let tool=rect(&mut d,[6.,2.,4.],[-10.,y,0.]);let f=d.combine(mode,&[stock,tool]).unwrap();
 let sign=if mode==CombineMode::Cut{-1.}else{1.};
 for (pitch,added) in [(3.,96.),(20.,if label=="boss"{144.}else{96.})]{let row=d.pattern(f,PatternKind::Linear{axis:Axis::X,spacing:pitch,count:3}).unwrap();d.set_whole_body(row,false);report(&format!("{label} row {pitch}"),body(&d,row),8000.+sign*added);
 let mir=d.mirror_with_mode(row,Plane3::Xy,4.,true,false).unwrap();report(&format!("{label} row {pitch} mirrored"),body(&d,mir),8000.+sign*2.*added);
 assert!(d.undo());while d.item(row).is_some(){assert!(d.undo());}}
 for offset in [5.,5.+1e-7,5.-1e-7]{let mir=d.mirror_with_mode(f,Plane3::Xz,offset,true,false).unwrap();report(&format!("{label} face mirror {offset}"),body(&d,mir),8000.+sign*48.);assert!(d.undo());}
 }}
#[test]fn outlines(){let o=(0..257).map(|i|Outline::Rect{center:[(i%20) as f64*4.,(i/20) as f64*4.],size:[2.,2.]}).collect();report("257 outlines",final_m(extr(o)),257.*16.);}

