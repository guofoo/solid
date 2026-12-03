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


#[test]fn rim(){
 let mut d=Document::new();let b=d.add(ShapeKind::Cylinder);d.set_shape(b,Shape::Cylinder{radius:50.,height:10.});d.set_position(b,[0.;3]);
 for a in [0.,1.,2.5,5.,13.]{for r in [49.98,49.999,50.001]{
 let ang:f64=a;let (sin,cos)=ang.to_radians().sin_cos();let xy=[r*cos,r*sin];let mut v=Document::from_json(&d.to_json()).unwrap();let s=v.add_sketch_placed(Plane::Xz,[0.,5.,0.],[0.;3]).unwrap();v.sketch_add_point(s,xy,&[]).unwrap();let h=v.hole_at_sketch_points(b,s,HoleSpec::default(),3.,Some(2.)).unwrap();
 println!("CASE rim {a} r{r} {:?}",body(&v,h).as_ref().map(|m|(m.exact,m.volume)));
 }}}
#[test]fn next_feature(){
 let mut d=Document::from_json(include_str!("fixtures/bracket-slots.solid")).unwrap();let cut=d.items().iter().find(|i|i.name=="Cut 1").unwrap().id;
 let ring=d.mirror_with_mode(cut,Plane3::Xz,0.,true,false).unwrap();let v=body(&d,ring).unwrap().volume;
 for source in [cut,ring]{let mut d=Document::from_json(&d.to_json()).unwrap();if source==cut{d.delete_features(&[ring]).unwrap();}
 let hole=d.hole(source,3.,Some(2.),solid_engine::FacePick{point:[30.,0.,0.],normal:[0.,-1.,0.]}).unwrap();
 report(&format!("blind hole on bracket source {source}"),body(&d,hole),v-4.5*PI);
 }
 let tool=rect(&mut d,[3.,2.,3.],[0.,1.,0.]);let f=d.combine(CombineMode::Cut,&[ring,tool]).unwrap();report("cut after accepted mirror",body(&d,f),v-18.);
}
#[test]fn copy_names(){
 let (mut d,b,s,h)=make(&[[-18.,0.],[-8.,0.]],5.,3.,Some(3.));let row=d.pattern(h,PatternKind::Linear{axis:Axis::Y,spacing:8.,count:3}).unwrap();
 let mir=d.mirror_with_mode(row,Plane3::Yz,0.,true,false).unwrap();let expected=60000.-12.*6.75*PI;
 report("mirror of three rows of two point blind holes",body(&d,mir),expected);
 let j=d.to_json();assert!(d.undo()&&d.redo());assert_eq!(j,d.to_json());let mut d=Document::from_json(&j).unwrap();
 let before=body(&d,mir).unwrap();let pick=before.edge_info.iter().enumerate().find_map(|(i,_)|{let g=before.round_edge(i)?;((g.center[0]-8.).abs()<1e-5&&(g.center[1]-16.).abs()<1e-5&&(g.center[2]-2.).abs()<1e-5).then(||before.edge_name(i)).flatten()});println!("CASE repeated bore has name {:?}",pick.as_ref().map(|n|&n.description));
 let ids=d.sketch_hole_points(s);if let Some(n)=pick{for (label,index) in [("unrelated",0),("own",1)]{d.sketch_remove_points(s,&[ids[index].0]).unwrap();let m=body(&d,mir).unwrap();println!("CASE repeat after {label} delete {:?}",m.named_edge_index(&n).map(|i|m.round_edge(i).map(|r|r.center)));assert!(d.undo()&&d.redo()&&d.undo());}}
}
#[test]fn identity32(){let pts:Vec<_>=(0..64).map(|i|[-39.+(i%8)as f64*9.,-25.+(i/8)as f64*6.]).collect();let(mut d,_,s,h)=make(&pts,5.,3.,None);
 let m=body(&d,h).unwrap();let mut refs=vec![];for(i,_) in m.edge_info.iter().enumerate(){let Some(g)=m.round_edge(i)else{continue};if (g.center[2]-5.).abs()>1e-5{continue;}if let Some(n)=m.edge_name(i){refs.push((n,g.center));}}
 d.sketch_remove_points(s,&[d.sketch_hole_points(s)[0].0]).unwrap();let m=body(&d,h).unwrap();let mut ok=0;let mut bad=0;let mut missing=0;
 for(n,p)in &refs{let now=m.named_edge_index(n).ok().and_then(|i|m.round_edge(i));match now{Some(g)if (g.center[0]-p[0]).abs()<1e-5&&(g.center[1]-p[1]).abs()<1e-5=>ok+=1,Some(g)=>{println!("BAD {:?} now {:?}",p,g.center);bad+=1},None=>missing+=1}}
 println!("CASE 64 grouped names: initial named={}; after deleting first correct={ok} alias={bad} missing={missing}",refs.len());}
#[test]fn bracket_retry(){for kind in [false,true]{let mut d=Document::new();let stock=rect(&mut d,[40.,10.,40.],[0.;3]);let cutter=rect(&mut d,[6.,10.,6.],[8.,0.,0.]);let cut=d.combine(CombineMode::Cut,&[stock,cutter]).unwrap();
 let mir=d.mirror_with_mode(cut,Plane3::Xz,-5.,true,false).unwrap();report("plate mirror",body(&d,mir),15640.);
 let orig=if kind{d.delete_features(&[mir]).unwrap();cut}else{mir};let cutter=rect(&mut d,[3.,3.,3.],[-8.,5.,0.]);let f=d.combine(CombineMode::Cut,&[orig,cutter]).unwrap();report(&format!("second cut on mirror control={kind}"),body(&d,f),15626.5);}}

