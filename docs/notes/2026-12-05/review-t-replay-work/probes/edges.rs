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
#[test]fn collinear_independent_neighbor(){
 let(mut d,s)=simple();let a=l(&mut d,s,[0.,0.],[10.,0.]);let b=l(&mut d,s,[10.,0.],[17.,0.]);let p=cv(&d,s,b).ends().unwrap().0;
 d.sketch_constrain(s,Horizontal(a)).unwrap();d.sketch_constrain(s,PointOn(p,a)).unwrap();
 save(&mut d,"independent-before");eprintln!("BEFORE {}",state(&d,s));let res=d.sketch_trim(s,a,[5.,0.]);eprintln!("TRIM {res:?} AFTER {}",state(&d,s));save(&mut d,"independent-after");
}
#[test]fn release_one_contact(){
 let(mut d,s)=simple();let c=circ(&mut d,s,[0.,0.],10.);let line=l(&mut d,s,[10.,-6.],[10.,6.]);let p=d.sketch_add_point(s,[10.,0.],&[]).unwrap();
 let ids=d.sketch_constrain_many(s,&[Fix(1),Diameter(c,20.),PointOn(p,c),PointOn(p,line),TangentAt(c,line,p)]).unwrap();save(&mut d,"explicit-intact");
 assert!(d.sketch_unconstrain(s,ids[3]));let (a,b)=cv(&d,s,line).ends().unwrap();
 let drag=d.sketch_move_point(s,a,[18.,-6.]);let u=pt(&d,s,a);let v=pt(&d,s,b);let cen=pt(&d,s,1);
 let dr=((v[0]-u[0])*(cen[1]-u[1])-(v[1]-u[1])*(cen[0]-u[0])).abs()/(v[0]-u[0]).hypot(v[1]-u[1]);
 eprintln!("DRAG {drag:?} radius 10 centre_line {dr} gap {} {}",dr-10.,state(&d,s));save(&mut d,"explicit-released");
 let re=Document::open(&out().join("explicit-released.solid")).unwrap();eprintln!("REOPEN {:?} {}",re.open_notes(),state(&re,s));
}
fn history(d:&mut Document,s:u64,c:u32,click:P2,label:&str){
 let old=d.to_json();let res=d.sketch_trim(s,c,click);eprintln!("HISTORY {label} {res:?}");let after=d.to_json();
 let stage=|d:&mut Document,k:&str,expected:&str|{let path=out().join(format!("history-{label}-{k}.solid"));d.save(&path).unwrap();let read=Document::open(&path).unwrap();assert_eq!(read.to_json(),d.to_json());assert_eq!(fs::read_to_string(path).unwrap(),d.to_json());eprintln!("BYTE {label} {k} equals pre/post snapshot {}",d.to_json()==expected);eprintln!("STAGE {label} {k} {} {:?}",read.sketch_state(s).unwrap().freedom,read.sketch_state(s).unwrap().redundant);};
 assert!(res.is_ok());stage(d,"trim",&after);assert!(d.undo());stage(d,"undo",&old);assert!(d.redo());stage(d,"redo",&after);assert!(d.undo());stage(d,"undo2",&old);
}
#[test]fn saved_forms_history(){
 let mut d=Document::open(&out().parent().unwrap().join("blank-before.solid")).unwrap();history(&mut d,1,1,[15.,0.],"shared");
 let(mut d,s)=simple();let c=circ(&mut d,s,[0.,0.],10.);let a=l(&mut d,s,[-17.,10.],[17.,10.]);let b=l(&mut d,s,[-17.,-10.],[17.,-10.]);
 d.sketch_constrain(s,Tangent(a,c)).unwrap();d.sketch_constrain(s,Tangent(b,c)).unwrap();history(&mut d,s,c,[10.,0.],"explicit");
}
#[test]fn centres_at_three_distances(){
 for (name,delta) in [("zero",0.),("tiny",1e-12),("micro",1e-6)]{
 for explicit in [true,false]{
  let(mut d,s)=simple();let c=circ(&mut d,s,[delta,0.],10.-delta);
  let a=d.sketch_add_path(s,[10.,0.],&[Segment::Arc{through:[6.,8.],to:[0.,10.]}],&[]).unwrap()[0];let p=cv(&d,s,a).ends().unwrap().0;
  let tie=if explicit {d.sketch_constrain_many(s,&[PointOn(p,c),TangentAt(a,c,p)])}else{d.sketch_constrain_many(s,&[Tangent(a,c)])};
  let g=d.sketch_geometry(s).unwrap();let cent=|k|pt(&d,s,cv(&d,s,k).center().unwrap());let (p0,p1)=(cent(c),cent(a));
  let measured=(p0[0]-p1[0]).hypot(p0[1]-p1[1]);let cross=l(&mut d,s,[-5.,-20.],[-5.,20.]);
  let before=d.to_json();let ans=d.sketch_trim(s,c,[0.,-10.]);let after=d.to_json();let re=Document::from_json(&after);
  eprintln!("CENTRES {name} explicit {explicit} sep {measured:e} tie {tie:?} trim {ans:?} curves_before {} cutter_whole {:?} changed {} reopen {} {}",g.curves.len(),cv(&d,s,cross),before!=after,re.is_ok(),state(&d,s));save(&mut d,&format!("centres-{name}-{explicit}"));
 }}
}
#[test]fn cutter_then_cutter(){
 let(mut d,s)=simple();let a=l(&mut d,s,[-10.,0.],[10.,0.]);let k=l(&mut d,s,[3.,-7.],[3.,7.]);let end=cv(&d,s,k).ends().unwrap();
 let size=d.sketch_constrain(s,Length(k,14.)).unwrap();let before=cv(&d,s,k);
 let t1=d.sketch_trim(s,a,[6.,0.]);eprintln!("CUT1 {t1:?} {:?}",cv(&d,s,k));assert_eq!(before,cv(&d,s,k));assert!(d.sketch_geometry(s).unwrap().constraints.contains(&(size,Length(k,14.))));
 let t2=d.sketch_trim(s,k,[3.,4.]);eprintln!("CUT2 {t2:?} {end:?} {}",state(&d,s));let arc=d.sketch_geometry(s).unwrap();assert!(!arc.constraints.iter().any(|q|q.0==size));save(&mut d,"cutter-cut-second");
}

