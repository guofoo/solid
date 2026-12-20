use crate::{guard, new_kernel, ops, stack_size, CancelToken};
fn triald(k:&mut Kernel,r:f64,h:f64,depth:f64,opening:bool)->Result<(),BrepError>{
 let a=makepad_csg_brep::primitive::api_primitives::create_cone(k,Point3::ZERO,10.,r,h)?;
 let mut b=ops::make_box(k,[200.,200.,depth])?;
 ops::place_frame(k,&mut b,[0.,0.,h/2.],[1.,0.,0.],[0.,1.,0.])?;
 let mut src=ops::boolean(k,ops::BoolMode::Intersection,a,b)?;
 let mut open=vec![];
 let mut factor=0.;
 for id in p1::faces(&src,None)?{
 if opening && (face_internal_point(k,&mut src,id)?.z-h/2.-depth/2.).abs()<1e-5{open.push(id);}
 let face=src.face(id)?;let d=face.uv_domain;
 if let SurfaceKind::Cone(c)=face.surface.as_ref().unwrap().kind_with_nurb(k)?{
 let n=c.rev().base().gw_nurb().unwrap();let v=n.v_knots();
 factor=(v[v.len()-1]-v[0])/(d.max().y-d.min().y);
 }}
 let vol=match ops::shell(k,&src,1.,&open){Ok(mut out)=>Ok(crate::query::volume(k,&mut out,1e-9)?),Err(e)=>Err(e)};
 let slope=(r-10.)/h;
 let part=|t:f64|{
 let d=depth-if opening{t}else{2.*t};
 let a=(10.+r)/2.-slope*(depth/2.-t)-t*slope.hypot(1.);
 let b=a+d*slope;
 std::f64::consts::PI*d*(a*a+a*b+b*b)/3.
 };
 eprintln!("TRIM\t{r}\t{h}\t{depth}\t{opening}\t{factor}\t{}\t{vol:?}",part(0.)-part(1.));
 Ok(())
}
#[test] fn review_cq2_trim(){
 std::thread::Builder::new().stack_size(stack_size()).spawn(move||{
 guard::guarded(stack_size(),&CancelToken::new(),None,||{
 let mut k=new_kernel();
 for h in [100.,10000.,1e6]{for r in [10.,10.00001,30.] {for op in [false,true]{
 eprintln!("START trim {r} {h} {op}");
 if let Err(e)=triald(&mut k,r,h,10.,op){eprintln!("TRIM_ERR {e:?}");}
 }}}
 Ok(())
 })
 }).unwrap().join().unwrap().unwrap();
}
