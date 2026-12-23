#![allow(unused)]
use solid_engine::{Engine, MeshEngine,Solid, Mesh, Bounded,shown_step,FacePick,Plane,Plane3,Outline,Segment,BoolMode,Profile,PatternStep};
use solid_model::{Axis, CombineMode, Document, ItemId, Kind, PatternKind, Shape, ShapeKind,FixedFace};
use std::{fs,time::Duration,f64::consts::PI,sync::Arc};
fn env(s:&str)->String{std::env::var(s).unwrap()}
fn exact(s:&Solid)->Result<Arc<Mesh>,solid_engine::BuildError>{MeshEngine::new().build_within(s,Duration::from_secs(120))}
fn mesh(s:&Solid)->Result<Arc<Mesh>,solid_engine::BuildError>{MeshEngine::mesh_only().build(s)}
fn counts(m:&Mesh)->String{let f=m.face_info.iter().filter(|f|f.normal.is_some()).count();format!("{f}/{}/{}",m.face_info.len()-f,m.edge_info.len())}
fn written(b:Bounded,span:Option<f64>)->String{b.readable(span).map(|v|if v.abs()<solid_engine::SMALLEST_LENGTH{"0".into()}else if v.abs()<0.0005{format!("{v:.6}")}else{format!("{v:.3}")}).unwrap_or("NA".into())}
fn figures(m:&Mesh,miss:f64)->String{
let v=m.shown_volume(miss);let a=m.shown_area(miss);let(c,e)=m.shown_centre(miss);
let centre=[0,1,2].map(|i|{let mut axis=[0.;3];axis[i]=1.;written(Bounded{value:c[i],error:e},Some(m.shown_span(axis)))}).join(",");
format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{}",counts(m),m.exact,written(v,None),shown_step(v.error),written(a,None),shown_step(a.error),centre,shown_step(e),v.value-m.volume,v.error,m.volume,m.centre,m.approximation_reason().unwrap_or("-"))
}
fn poly(d:&mut Document,l:f64,p:&[[f64;2]])->u64{
let sk=d.add_sketch_placed(Plane::Xz,[0.,-l/2.,0.],[0.;3]).unwrap();
d.sketch_add(sk,Outline::Path{start:[p[0][0],-p[0][1]],segments:p[1..].iter().map(|q|Segment::Line{to:[q[0],-q[1]]}).collect()}).unwrap();
d.extrude(sk,l).unwrap()
}
fn bent(d:&mut Document,l:f64,deg:f64,k:f64)->u64{let x=80.-40.*deg.to_radians().tan();poly(d,l,&[[-80.,0.],[80.,0.],[x,40.],[x,62.],[-80.,62.]].map(|p|p.map(|a|a*k)))}
fn rib(d:&mut Document,b:u64)->u64{
let sk=d.add_sketch(Plane::Xz);
d.sketch_add_path(sk,[20.,-62.],&[[20.,-74.],[40.,-74.],[40.,-62.]].map(|to|Segment::Line{to}),&[]).unwrap();
d.commit_built_section(d.revision(),&Kind::Rib{source:b,sketch:sk,thickness:8.,flipped:false}).unwrap()}
fn bx(size:[f64;3])->Solid{Solid::Box{size}}
fn place(s:Solid,position:[f64;3],rotation:[f64;3])->Solid{Solid::Placed{solid:s.into(),position,rotation}}
fn boolean(a:Solid,mode:BoolMode,b:Solid)->Solid{Solid::Boolean{a:a.into(),mode,tools:vec![b]}}
use solid_engine::{ProfileSection,SketchFrame,SweepPath};
fn rect(w:f64,h:f64)->Profile{Profile{outlines:vec![Outline::Rect{center:[0.;2],size:[w,h]}]}}
fn section(x:f64,w:f64,h:f64)->ProfileSection{ProfileSection{frame:SketchFrame{plane:Plane::Yz,position:[x,0.,0.],rotation:[0.;3]},profile:rect(w,h)}}
fn rail(x:f64)->SweepPath{SweepPath{frame:SketchFrame{plane:Plane::Xy,position:[0.;3],rotation:[0.;3]},start:[0.;2],segments:vec![Segment::Line{to:[x,0.]}],closed:false}}
