#[test] fn review_cq2_c(){
 run_guarded(|k|{
 for (r,h) in [(1e6,1e6),(1e7,1e7),(2.,1e7),(2.,1e8),(2.,1e9),(1.,1e8)]{
 eprintln!("START rounding {r} {h}");
 let result=(||->Result<(),BrepError>{
 let body=prim::create_cone(k,Point3::ZERO,1.,r,h)?;
 for f in p1::faces(&body,None)?{
 let face=body.face(f)?;let sf=face.surface.as_ref().unwrap();
 let SurfaceKind::Cone(c)=sf.kind_with_nurb(k)? else{continue};
 let base=c.base_radius();let o=c.rev().position().origin();
 let budget=16.*UNIT_ROUND*(base.abs()+o.length());
 let d=face.uv_domain;let nurb=face_nurb(k,&body,f)?.unwrap();
 let mut dif=0f64;let mut normal=0f64;let mut err=0f64;
 let slope:f64=(r-1.)/h;
 let res=|p:Point3|(p.x.hypot(p.y)-1.-slope*p.z)/slope.hypot(1.);
 for i in 0..=89{for j in 0..=47{
 let u=d.min().x+(d.max().x-d.min().x)*i as f64/89.;
 let v=d.min().y+(d.max().y-d.min().y)*j as f64/47.;
 let pt=sf.evaluate_point(k,Point2::new(u,v))?;
 let pn=nurb.eval(u,v,Side::Right,Side::Right)?;
 dif=dif.max((pt-pn).length());
 normal=normal.max((res(pt)-res(pn)).abs());
 err=err.max(res(pt).abs());
 }}
 let mut proof=vec![];
 for off in [0.,0.99e-6,1.001e-6,2e-6]{
 let mut yes=false;
 for sign in [-1.,1.]{
 let ok=rev_bound_against_cone(k,&body,f,c.rev(),Point3::ZERO,Vec3::new(0.,0.,1.),1.+off*slope.hypot(1.),slope,sign,0.,DIST,ANGLE)?;
 yes|=ok.is_some();
 }
 proof.push(yes);
 }
 eprintln!("ROUND\t{r}\t{h}\t{base}\t{o:?}\t{budget:e}\t{dif:e}\t{normal:e}\t{err:e}\t{proof:?}");
 }Ok(())})();
 if let Err(e)=result{eprintln!("ROUND_ERR {e:?}");}
 }Ok(())});
}
