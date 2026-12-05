use solid_model::{Document,Kind,DrawRelation};use solid_engine::{Constraint::*,Curve,Outline,Plane,Segment,P2};
use std::{fs,path::PathBuf};
fn out()->PathBuf{PathBuf::from(std::env::var("REPLAY_ROOT").unwrap())}
fn simple()->(Document,u64){let mut d=Document::new();let s=d.add_sketch(Plane::Xy);(d,s)}
fn l(d:&mut Document,s:u64,a:P2,b:P2)->u32{d.sketch_add_path(s,a,&[Segment::Line{to:b}],&[]).unwrap()[0]}
fn circ(d:&mut Document,s:u64,c:P2,r:f64)->u32{let k=d.try_sketch_add(s,Outline::Circle{center:c,radius:r}).unwrap();let Kind::Sketch(ref sk)=d.item(s).unwrap().kind else{panic!()};sk.outlines.iter().find(|x|x.0==k).unwrap().1[0]}
fn cv(d:&Document,s:u64,k:u32)->Curve{d.sketch_geometry(s).unwrap().curves.into_iter().find(|r|r.0==k).unwrap().1}
fn pt(d:&Document,s:u64,p:u32)->P2{d.sketch_state(s).unwrap().points.iter().find(|r|r.0==p).unwrap().1}
fn state(d:&Document,s:u64)->String{let g=d.sketch_geometry(s).unwrap();let t=d.sketch_state(s).unwrap();format!("DOF {} red {:?} points {:?} curves {:?} relations {:?}",t.freedom,t.redundant,t.points,g.curves,g.constraints)}
fn save(d:&mut Document,name:&str){d.save(&out().join(format!("{name}.solid"))).unwrap();}
