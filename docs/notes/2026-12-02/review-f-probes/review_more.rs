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

#[test]fn scaled_turns(){for height in [40.,400.,1000.] {for angle in [360.,180.,90.]{
 let o=path(&[[2e-6,0.],[10.,0.],[10.,height],[2e-6,height]]);
 let r=final_m(Solid::Revolve{profile:Profile{outlines:vec![o]},plane:Plane::Xy,angle});
 if let Ok(m)=&r{println!("DETAIL bore angle={angle} height={height} area={} diameters={:?} ",m.area,(0..m.face_info.len()).filter_map(|i|m.round_face(i).map(|g|g.diameter)).collect::<Vec<_>>());}
 report(&format!("tall annulus h{height} a{angle}"),r,PI*(100.-4e-12)*height*angle/360.);}}}
#[test]fn long_arcs(){for a in [179.9999999999,-179.9999999999,0.,90.,359.9999999999]{for t in [-359.9_f64,359.9]{let p=|b|pt(b).map(|v|10.*v);
 let o=Outline::Path{start:p(a),segments:vec![Segment::Arc{through:p(a+t/2.),to:p(a+t)}]};
 report(&format!("r100 arc {a} {t}"),final_m(extr(vec![o])),20000.*(t.to_radians()-t.to_radians().sin()).abs());}}}
fn on(d:&mut Document,stock:ItemId,z:f64,profiles:Vec<Outline>)->ItemId{
 let s=d.add_sketch_placed(Plane::Xy,[0.,0.,z],[0.;3]).unwrap();
 for o in profiles{d.try_sketch_add(s,o).unwrap();}
 let (cut,_)=d.extrude_on_body(CombineMode::Cut,stock,s,1.).unwrap();
 d.set_extrusion_end(cut,solid_model::ExtrusionEnd::UpToNext,None).unwrap();cut}
fn disk(p:[f64;2],r:f64)->Outline{Outline::Circle{center:p,radius:r}}
#[test]fn cavity(){for(open,inside) in [(false,false),(true,false),(false,true)]{
 let mut d=Document::new();let b=rect(&mut d,[40.,40.,20.],[0.,0.,10.]);
 let void=rect(&mut d,if open{[45.,20.,10.]}else{[20.,20.,10.]},[if open{12.5}else{0.},0.,10.]);let stock=d.combine(CombineMode::Cut,&[b,void]).unwrap();
 let skz=if inside{2.}else{-3.};let cut=on(&mut d,stock,skz,vec![disk([0.;2],3.)]);for (depth,vsize) in [(20.,10.),(28.,10.)]{d.set_shape(b,Shape::Box{width:40.,height:40.,depth});let floor=10.-vsize/2.;let front=10.-depth/2.;let removed=PI*9.*(floor-front.max(skz));let base=depth*1600.-(if open{30.}else{20.})*20.*vsize;
 report(&format!("cavity open={open} inside={inside} resized={depth}"),body(&d,cut),base-removed);}
 }}
#[test]fn sphere(){let mut d=Document::new();let b=d.add(ShapeKind::Sphere);d.set_shape(b,Shape::Sphere{radius:25.});d.set_position(b,[0.;3]);let cut=on(&mut d,b,-30.,vec![disk([0.;2],5.)]);for radius in [25.,30.]{d.set_shape(b,Shape::Sphere{radius});report(&format!("sphere {radius} through"),body(&d,cut),4.*PI/3.*(radius*radius-25.).powf(1.5));}}
#[test]fn grazing(){for gap in [-0.02,-0.005,0.,0.005,0.02,0.1]{
 let mut d=Document::new();let plate=rect(&mut d,[100.,100.,2.],[0.,0.,1.]);let step=rect(&mut d,[10.,10.,34.],[-30.,0.,19.]);
 let ball=d.add(ShapeKind::Sphere);d.set_shape(ball,Shape::Sphere{radius:10.});let angle=13f64.to_radians();let dist=15.-gap;
 d.set_position(ball,[dist*angle.cos(),dist*angle.sin(),18.]);let stock=d.combine(CombineMode::Union,&[plate,step,ball]).unwrap();let cut=on(&mut d,stock,-3.,vec![disk([0.;2],5.),disk([-30.,0.],2.)]);
 report(&format!("sphere second wall penetration {gap}"),body(&d,cut),20000.+3400.+4000.*PI/3.-PI*(50.+144.));}}
#[test]fn edge_finishes(){for fillet in [false,true]{
 let mut d=Document::new();let b=rect(&mut d,[30.,30.,10.],[0.;3]);let m=body(&d,b).unwrap();let e=m.edge_info.iter().find(|e|(e.middle[0]-15.).abs()<1e-4&&(e.middle[2]-5.).abs()<1e-4).unwrap().middle;
 let stock=if fillet{d.fillet(b,3.,vec![e])}else{d.chamfer(b,3.,vec![e])}.unwrap();
 let before=body(&d,stock).unwrap().volume;
 let o=Outline::Rect{center:[14.,0.],size:[2.,4.]};let cut=on(&mut d,stock,-6.,vec![o]);
 // Integrate the rounded/chamfered missing upper corner x=13..15.
 let missing=if fillet{let f=|x:f64|0.5*(x*(9.-x*x).max(0.).sqrt()+9.*(x/3.).asin());6.-(f(3.)-f(1.))}else{4.};
 report(&format!("first wall exit {} edge",if fillet{"fillet"}else{"chamfer"}),body(&d,cut),before-80.+4.*missing);
 }}
#[test]fn point_names(){
 for n in [3,32,33,64,65]{
 let pts:Vec<_>=(0..n).map(|i|[-39.+(i%8)as f64*9.,-25.+(i/8)as f64*6.]).collect();
 let (mut d,_b,s,h)=make(&pts,5.,3.,None);
 let m=body(&d,h).unwrap();let p=pts[n-1];
 let rim=m.edge_info.iter().enumerate().find_map(|(i,e)|{let c=m.round_edge(i)?; ((c.center[0]-p[0]).abs()<1e-4&&(c.center[1]-p[1]).abs()<1e-4&&(c.center[2]-5.).abs()<1e-4).then_some((i,e.middle))}).unwrap();
 let Some(nm)=m.edge_name(rim.0) else{println!("CASE {n} last edge has no name");continue};
 let fil=d.fillet(h,0.35,vec![rim.1]).unwrap();d.set_pick_names(fil,vec![Some(nm.clone())]);
 let before=body(&d,fil);println!("CASE {n} Fillet initial {:?}",before.as_ref().map(|m|(m.volume,m.exact)));
 let ids=d.sketch_hole_points(s);
 for (label,id) in [("other",ids[0].0),("own",ids[n-1].0)]{
 d.sketch_remove_points(s,&[id]).unwrap();let rebuilt=body(&d,h).unwrap();let loc=rebuilt.named_edge_index(&nm);
 println!("CASE {n} {label} deletion name {:?} fillet {:?}",loc.as_ref().map(|&i|rebuilt.round_edge(i).map(|r|r.center)),body(&d,fil).as_ref().map(|m|(m.volume,m.exact)));assert!(d.undo()&&d.redo()&&d.undo());}
 }}
#[test]fn net_pieces(){let mut d=Document::new();let a=rect(&mut d,[4.,4.,4.],[0.;3]);let b=rect(&mut d,[4.,4.,4.],[10.,0.,0.]);let c=rect(&mut d,[4.,4.,4.],[20.,0.,0.]);let stock=d.combine(CombineMode::Union,&[a,b,c]).unwrap();
 let bridge=rect(&mut d,[6.,2.,2.],[5.,0.,0.]);let seed=d.combine(CombineMode::Union,&[stock,bridge]).unwrap();let row=d.pattern(seed,PatternKind::Linear{axis:Axis::X,spacing:10.,count:4}).unwrap();d.set_whole_body(row,false);
 report("two bridge plus loose repeats",body(&d,row),192.+96.);
}

