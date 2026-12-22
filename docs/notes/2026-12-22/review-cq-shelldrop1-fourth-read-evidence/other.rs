mod prior{ use super::*;
use crate::{guard,new_kernel,ops,stack_size,CancelToken};
use makepad_csg_brep::primitive::api_primitives as prim;
fn long_cone(k:&mut Kernel,h:f64,sl:f64)->Result<(),BrepError>{
 let mut src=prim::create_cylinder(k,Point3::ZERO,12.,20.)?;
 let mut z=prim::create_cone(k,Point3::new(0.,0.,10.-h/2.),10.-sl*h/2.,10.+sl*h/2.,h)?;
 let mut b=ops::make_box(k,[40.,40.,16.])?;
 ops::place(k,&mut b,[0.,0.,10.],[0.;3])?;
 z=ops::boolean(k,ops::BoolMode::Intersection,z,b)?;
 let orig=ops::copy_body(k,&src,1)?;
 let mut out=ops::boolean(k,ops::BoolMode::Difference,orig,z)?;
 let mut facts=vec![];
 let mut slope=0.;let mut drift=0.;
 for f in p1::faces(&out,None)? {
 let face=out.face(f)?;
 let d=face.uv_domain;
 let s=face.surface.as_ref().unwrap();
 let m=s.evaluate_point(k,d.mid())?;
 if let SurfaceKind::Cone(c)=s.kind_with_nurb(k)?{
 if m.x.hypot(m.y)>11.{continue;}
 let n=c.rev().base().gw_nurb().unwrap();let v=n.v_knots();
 slope=c.semi_angle_deg().to_radians().tan();
 for y in [d.min().y,d.mid().y,d.max().y]{
 let a=s.evaluate_point(k,makepad_csg_brep::math::Point2::new(d.mid().x,y))?;
 drift=f64::max(drift,(a.x.hypot(a.y)-10.).abs());
 }
 facts.push(((v[v.len()-1]-v[0])/(d.max().y-d.min().y),c.base_radius(),slope,drift));
 }}
 let ok=verify(k,&mut src,&[],&mut out,2.)?;
 let v=crate::query::volume(k,&mut out,1e-9)?;
 eprintln!("LONG\t{h}\t{sl:e}\t{facts:?}\t{v}\t{}\t{ok:?}",std::f64::consts::PI*1280.);
 Ok(())
}
#[test] fn review_cq2_long(){
 std::thread::Builder::new().stack_size(stack_size()).spawn(move||{
 guard::guarded(stack_size(),&CancelToken::new(),None,||{
 let mut k=new_kernel();
 for h in [1e4,1e5,1e6]{for sl in [0.,2.5e-11,5e-11,9e-11,1.1e-10]{
 eprintln!("START long {h} {sl}");
 if let Err(e)=long_cone(&mut k,h,sl){eprintln!("LONG_ERR {e:?}");}
 }}
 Ok(())
 })
 }).unwrap().join().unwrap().unwrap();
}
#[test]
fn cq_many(){
 use crate::{guard,new_kernel,ops,stack_size,CancelToken,profile::Frame};
 use makepad_csg_cad::{Seg,Shape,Sketch};
 std::thread::Builder::new().stack_size(stack_size()).spawn(||{
 guard::guarded(stack_size(),&CancelToken::new(),None,||->Result<(),BrepError>{
 eprintln!("CASE 64-gon"); let k=&mut new_kernel();
 let n=64;
 let xy=|i:usize|{let (s,c)=(std::f64::consts::TAU*i as f64/n as f64).sin_cos();[100.*c,100.*s]};
 let profile=Sketch::new(vec![Shape::Path{start:xy(0),segs:(1..n).map(|i|Seg::Line(xy(i))).collect()}]);
 let mut src=ops::extrude(k,&profile,&Frame{origin:[0.;3],u:[1.,0.,0.],v:[0.,1.,0.]},[0.,0.,1.],30.)?;
 let mut shell=ops::shell(k,&src,2.,&[])?;
 eprintln!("MANY {:?} {:?}",p1::faces(&src,None)?.len(),p1::faces(&shell,None)?.len());
 ops::place(k,&mut shell,[0.003,0.007,0.011],[0.12,0.31,0.17])?;
 eprintln!("POLY {:?}",verify(k,&mut src,&[],&mut shell,2.)?);
 Ok(())
 }).unwrap();
 }).unwrap().join().unwrap();
}
}
