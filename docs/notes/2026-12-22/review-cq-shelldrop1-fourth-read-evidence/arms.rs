fn arm(k:&mut Kernel,kind:&str,sh:f64,dr:f64)->Result<(),BrepError>{
 let origin=Point3::ZERO;
 let mut src=match kind{
 "sphere"=>prim::create_sphere(k,origin,12.)?,
 "torus"=>prim::create_torus(k,origin,30.,12.)?,
 _=>prim::create_cone(k,origin,12.,14.,20.)?
 };
 let o=Point3::new(sh,0.,0.);
 let hyp=1.01f64.sqrt();
 let tool=match kind{
 "sphere"=>prim::create_sphere(k,o,10.-dr)?,
 "torus"=>prim::create_torus(k,o,30.,10.-dr)?,
 _=>prim::create_cone(k,Point3::new(sh,0.,2.),12.2-(2.+dr)*hyp,13.8-(2.+dr)*hyp,16.)?
 };
 let copy=ops::copy_body(k,&src,1)?;
 let mut out=ops::boolean(k,ops::BoolMode::Difference,copy,tool)?;
 let mut worst_d=0f64;let mut worst_a=0f64;let mut count=0;
 for f in p1::faces(&out,None)?{
 let Some(c)=Carrier::read(k,&out,f)? else{continue};
 if c.sign>0.||matches!(c.kind,SurfaceType::Plane){continue;}
 let mut hit=false;
 for id in p1::faces(&src,None)?{
 if let Some(par)=Carrier::read(k,&src,id)?{hit|=par.matches(c,2.,0.);}
 }
 if !hit{continue;}
 let d=out.face(f)?.uv_domain;
 let sign=if crate::tess::material_use(&out,f)?.1{1.}else{-1.};
 for i in 0..=64{for j in 0..=32{
 let uv=Point2::new(d.min().x+(d.max().x-d.min().x)*i as f64/64.,d.min().y+(d.max().y-d.min().y)*j as f64/32.);
 let Some((pt,n))=face_point_normal(k,&out,f,uv,sign)? else{continue};
 let rho=pt.x.hypot(pt.y);let radial=Vec3::new(pt.x,pt.y,0.)*(1./rho.max(1e-20));
 let (err,normal)=match kind{
 "sphere"=>(pt.length()-10.,pt.unitize()?),
 "torus"=>{let rel=pt-radial*30.;(rel.length()-10.,rel.unitize()?)},
 _=>((rho-12.-0.1*pt.z)/hyp+2.,(radial-Vec3::new(0.,0.,0.1))*(1./hyp))
 };
 worst_d=worst_d.max(err.abs());worst_a=worst_a.max(n.cross(normal).length().atan2(-n.dot(normal)));count+=1;
 }}
 }
 let ok=verify(k,&mut src,&[],&mut out,2.)?;
 eprintln!("ARM\t{kind}\t{sh:e}\t{dr:e}\t{count}\t{worst_d:e}\t{worst_a:e}\t{ok:?}");
 Ok(())
}
#[test]fn arms(){
run_guarded(|k|{for kind in ["cone","sphere","torus"]{for (sh,dr) in [(0.,0.),(8e-7,0.),(8e-7,8e-7)]{
eprintln!("BEGIN {kind} {sh} {dr}");
if let Err(e)=arm(k,kind,sh,dr){eprintln!("ARM_ERR {e:?}");}
}}Ok(())});}
