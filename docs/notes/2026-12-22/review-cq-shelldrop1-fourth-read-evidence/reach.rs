#[test]fn reach(){
run_guarded(|k|{
for kind in ["disc","D","slot"]{for r in [5400.,11800.,22000.] {for tilt in [0.,3.9e-11,9.99e-11]{
eprintln!("BEGIN {kind} {r} {tilt}");
let result=(||->Result<(),BrepError>{
let shape=match kind{
"disc"=>Shape::Circle{center:[0.,0.],r},
"D"=>Shape::Path{start:[0.,-r],segs:vec![Seg::ArcThrough{through:[r,0.],to:[0.,r]},Seg::Line([-r,r]),Seg::Line([-r,-r])]},
_=>Shape::Path{start:[-r,-r],segs:vec![Seg::Line([r,-r]),Seg::ArcThrough{through:[2.*r,0.],to:[r,r]},Seg::Line([-r,r]),Seg::ArcThrough{through:[-2.*r,0.],to:[-r,-r]}]},
};
let mut floor=ops::extrude(k,&Sketch::new(vec![shape]),&xy_frame(),[0.,0.,1.],10.)?;
let f=open_z_top(k,&mut floor,10.)?[0];
ops::place_frame(k,&mut floor,[0.,0.,-13.+0.22e-6],[1.,0.,tilt],[0.,1.,0.])?;
let src=ops::make_box(k,[5.*r,5.*r,10.])?;
let mut src=src;let p=open_z_top(k,&mut src,-5.)?[0];
let par=Carrier::read(k,&src,p)?.unwrap();let cand=Carrier::read(k,&floor,f)?.unwrap();
let reach=face_reach(k,&floor,f,cand.origin)?.unwrap();
let fast=par.matches(cand,2.,reach);
let bound=matches_parent_bounded(k,&floor,f,(cand.origin,cand.axis),build_parent_ref(k,&src,p,Some(par))?.unwrap(),2.)?;
let bb=face_bounding_box(k,&floor,f,false)?;
let mut max=0f64;let mut maxd=0f64;let mut escaped=0;let mut count=0;
for e in face::p4::edges(&floor,f,None,false,None)?{
let range=edge_parameter_range(&floor,e)?;
for i in 0..=2048{
let pt=edge::curve(&floor,e)?.unwrap().evaluate_point(k,range.min()+(range.max()-range.min())*i as f64/2048.)?;
max=max.max((pt-cand.origin).length());maxd=maxd.max((pt.z+3.).abs());count+=1;
for (j,val) in [pt.x,pt.y,pt.z].into_iter().enumerate(){if val<bb.min_at(j)||val>bb.max_at(j){escaped+=1;}}
}}
eprintln!("REACH\t{kind}\t{r}\t{tilt:e}\t{}\t{reach}\t{max}\t{maxd:e}\t{count}\t{escaped}\t{fast}\t{bound}",cand.axis.cross(par.axis).length());
Ok(())})();
if let Err(e)=result{eprintln!("ERR {kind} {r} {tilt} {e:?}");}
}}}Ok(())});}
