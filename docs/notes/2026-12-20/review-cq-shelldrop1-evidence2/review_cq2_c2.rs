#[test]fn review_cq2_c2(){
 run_guarded(|k|{
 for (r,h) in [(1e6,1e6),(1e7,1e7),(2.,1e7),(2.,1e8),(2.,1e9),(1.,1e8),(1.0000008,1e6),(1.0000008,1e5),(1.,10.)]{
 eprintln!("START rounding2 {r} {h}");
 let result=(||->Result<(),BrepError>{
 let body=prim::create_cone(k,Point3::ZERO,1.,r,h)?;
 for f in p1::faces(&body,None)?{
 let face=body.face(f)?;let sf=face.surface.as_ref().unwrap();
 let SurfaceKind::Cone(_)=sf.kind_with_nurb(k)? else{continue};
 for radius in [1.,(1.+r)*0.5,(1.+r)*0.5-0.75e-6,(1.+r)*0.5-1.001e-6]{
 let proof=nurb_bound_against_cylinder(k,&body,f,Point3::new(radius,0.,0.),Vec3::new(1.,0.,0.),Vec3::new(0.,0.,1.),1./radius,0.,DIST,ANGLE)?;
 eprintln!("ROUND2\t{r}\t{h}\t{radius}\t{}\t{proof:?}",(radius-1.).abs().max((r-radius).abs()));
 }
 }Ok(())})();
 if let Err(e)=result{eprintln!("ROUND2_ERR {e:?}");}
 }Ok(())});
}
