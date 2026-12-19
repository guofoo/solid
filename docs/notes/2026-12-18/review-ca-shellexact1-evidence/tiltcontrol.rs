use makepad_csg_brep_model::{ops,profile::Frame,query};
use makepad_csg_cad::{Sketch,Shape};
use solid_engine::{Plane,SketchFrame};
fn main(){std::thread::Builder::new().stack_size(1<<30).spawn(||{
 for on in [true,false] {
 ops::set_promote_loft_planes(on);
 for t in [0.,5e-8,-5e-8]{
 let sec=|x,y,t:f64,w:f64|{
 let (u,v,_)=SketchFrame{plane:Plane::Xz,position:[x,y,0.],rotation:[0.,0.,t]}.axes();
 println!("axes {u:?} {v:?}");
 (Sketch::new(vec![Shape::Rect{center:[0.;2],size:[w,w/2.],corner:0.,chamfer:0.}]),Frame{origin:[x,y,0.],u,v})};
 let mut k=ops::new_kernel();
 let mut b=ops::loft(&mut k,&[sec(0.,0.,0.,320.),sec(100.,800.,t,600.)],1).unwrap();
 println!("control {on} {t} {:?}",query::measure(&k,&mut b));}
 }
}).unwrap().join().unwrap()}
