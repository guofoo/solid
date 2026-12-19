use makepad_csg_brep_model::{ops,query,tess};
use makepad_csg_brep::{topology::brep::p1,surface::surface::SurfaceKind};
use makepad_csg_cad::{Sketch,Shape};
fn main(){std::thread::Builder::new().stack_size(1<<30).spawn(||{
for (n,scale) in [(2,false),(2,true),(3,false),(10,false)] {
 let path:Vec<_>=(0..n).map(|i|[0.,30.*i as f64/(n-1) as f64,0.]).collect();
 let mut k=ops::new_kernel();
 let s=Sketch::new(vec![Shape::Rect{center:[0.;2],size:[12.,6.],corner:0.,chamfer:0.}]);
 let mut b=match ops::sweep(&mut k,&s,&path,if scale {&[1.,2.]} else {&[]}){Ok(x)=>x,Err(e)=>{println!("{e:?}");continue}};
 let mut tally=[0;3];
 for f in p1::faces(&b,None).unwrap(){
 let raw=matches!(b.face(f).unwrap().surface.as_ref().unwrap().kind(),SurfaceKind::Plane(_));
 let classified=tess::face_kind(&k,&mut b,f).unwrap().1.is_some();
 tally[if raw{0}else if classified{1}else{2}]+=1;
 }
 println!("{n} {scale} {tally:?} {:?}",query::measure(&k,&mut b));
}
}).unwrap().join().unwrap()}
