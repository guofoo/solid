fn closed_bevel(k:&mut Kernel,shift:f64)->Result<(Body,Vec<FaceId>,Body,FaceId,FaceId),BrepError>{
 let (src,_,_,p,_)=chamfered_cylinder_bevel_bodies(k)?;
 let mut cut=prim::create_cylinder(k,Point3::ZERO,10.,16.)?;
 let e=p1::edges(&cut,None)?.into_iter().find(|&e|crate::query::sampled(k,&cut,e,4).ok().flatten().is_some_and(|pts|pts.iter().all(|p|(p[2]-16.).abs()<1e-4))).unwrap();
 ops::chamfer(k,&mut cut,&[e],1.5-2.*(2.-2f64.sqrt()))?;
 ops::place(k,&mut cut,[shift,0.,2.],[0.;3])?;
 let copy=ops::copy_body(k,&src,1)?;let mut out=ops::boolean(k,ops::BoolMode::Difference,copy,cut)?;
 let c=p1::faces(&out,None)?.into_iter().find(|&f|matches!(out.face(f).unwrap().surface.as_ref().unwrap().kind(),SurfaceKind::SurfOfRevolution(_))&&face_internal_point(k,&mut out,f).map(|p|p.z<18.2).unwrap_or(false)).unwrap();
 Ok((src,vec![],out,p,c))
}
