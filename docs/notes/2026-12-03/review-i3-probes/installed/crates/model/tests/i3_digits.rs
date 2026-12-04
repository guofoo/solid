#[path="support/temp_place.rs"] mod temp_place;
use solid_model::{Document,ShapeKind,Shape};
use solid_engine::{MeshEngine,FacePick};
use std::{f64::consts::PI,path::PathBuf,time::Duration};
fn mainbody(case:&str,mut d:Document,id:u64,truth:f64){
 let place=temp_place::TempPlace::new("i3-metrology");let file=place.join("body.solid");
 d.save(&file).unwrap();let dir=PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap());std::fs::copy(file,dir.join(format!("digit-{case}.solid"))).unwrap();
 let budget=Duration::from_secs(include!("../../../tools/gate/hang-seconds"));let result=MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(),budget);
 match result{Ok(m)=>{let bound=m.volume_error();println!("DIGIT {case} id={id} row={:?} truth={truth:.12} built={:.12} exact={} error={:.12} bound={bound:?} reason={:?}",d.item(id).unwrap().name,m.volume,m.exact,(m.volume-truth).abs(),m.approximation_reason());},Err(e)=>println!("DIGIT {case} REFUSAL {e:?}")}}
fn hole(d:&mut Document,base:u64,point:[f64;3],normal:[f64;3],r:f64)->u64{d.hole(base,2.*r,None,FacePick{point,normal}).unwrap()}
#[test]fn six(){
 let mut d=Document::new();let b=d.add(ShapeKind::Box);d.set_shape(b,Shape::Box{width:39.1234,height:12.0023,depth:2.4321});mainbody("block",d,b,39.1234*12.0023*2.4321);
 let mut d=Document::new();let b=d.add(ShapeKind::Cylinder);d.set_shape(b,Shape::Cylinder{radius:8.571,height:37.891});mainbody("cylinder",d,b,PI*8.571*8.571*37.891);
 let mut d=Document::new();let b=d.add(ShapeKind::Box);let h=hole(&mut d,b,[0.,10.,0.],[0.,1.,0.],3.2);mainbody("hole",d,h,24000.-20.*PI*3.2*3.2);
 for (name,r) in [("cross2",2.),("cross4",4.)]{let mut d=Document::new();let b=d.add(ShapeKind::Box);let h=hole(&mut d,b,[0.,10.,0.],[0.,1.,0.],r);let k=hole(&mut d,h,[20.,0.,0.],[1.,0.,0.],r);
 mainbody(name,d,k,24000.-60.*PI*r*r+16.*r*r*r/3.);}
 let mut d=Document::new();let b=d.add(ShapeKind::Box);let r=2.;let h=2.5_f64;
 let f=d.fillet(b,r,vec![[0.,10.,15.]]).unwrap();let k=hole(&mut d,f,[20.,8.,13.],[1.,0.,0.],h);
 let cap=h*h*(r/h).acos()-r*(h*h-r*r).sqrt();let cut=PI*h*h-(PI/4.)*(h*h-r*r)-cap;
 mainbody("drill-round",d,k,24000.-40.*((1.-PI/4.)*r*r+cut));
}
#[test]fn measure_crossings(){for (r,k) in [(2.,4.),(4.,4.),(4.,8.),(4.,16.),(6.,1.),(7.,1.),(8.,1.),(9.,1.),(3.,1.),(2.,10.),(4.,10.)]{
 let mut d=Document::new();let b=d.add(ShapeKind::Box);d.set_position(b,[0.;3]);d.set_shape(b,Shape::Box{width:40.*k,height:20.*k,depth:30.*k});
 let h=hole(&mut d,b,[0.,10.*k,0.],[0.,1.,0.],r*k);let t=hole(&mut d,h,[20.*k,0.,0.],[1.,0.,0.],r*k);
 mainbody(&format!("sweep-{r}-{k}"),d,t,(24000.-60.*PI*r*r+16.*r*r*r/3.)*k*k*k);}}
#[test]fn large_thin_flat(){for (i,w,h,z) in [(0,8765.4321,0.3211,7532.1854),(1,23456.7891,0.3211,14567.8912),(2,34567.8987,0.3211,30432.1689),(3,35000.0003,0.3211,30000.0007)]{let mut d=Document::new();let b=d.add(ShapeKind::Box);d.set_shape(b,Shape::Box{width:w,height:h,depth:z});mainbody(&format!("plate-{i}"),d,b,w*h*z);}}
