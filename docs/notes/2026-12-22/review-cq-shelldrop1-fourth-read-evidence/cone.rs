#[test]fn guesses(){run_guarded(|k|{
 let (src,_open,shell,p,c)=chamfered_cylinder_bevel_bodies(k)?;
 let parent=Carrier::read(k,&src,p)?.unwrap();
 let SurfaceType::Cone{radius,slope}=parent.kind else{panic!()};
 let surf=src.face(p)?.surface.as_ref().unwrap();
 let SurfaceKind::SurfOfRevolution(rev)=surf.kind() else{panic!()};
 let side=rev.position().x_axis();
 let axis=parent.axis;
 let mat=if crate::tess::material_use(&shell,c)?.1{1.}else{-1.};
 let mid=face_point_normal(k,&shell,c,shell.face(c)?.uv_domain.mid(),mat)?.unwrap();
 for tilt in [1e-9,1e-8,1e-7,1e-6]{for shift in [1e-8,1e-6,1e-4,1e-3]{for dr in [0.,1e-8,0.8e-6,1.6e-6,1e-3]{
 eprintln!("BEGIN guess {tilt} {shift} {dr}");
 let fake=Carrier{axis:(axis+side*tilt).unitize()?,origin:parent.origin+side*shift,kind:SurfaceType::Cone{radius:radius+dr,slope},..parent};
 let pref=build_parent_ref(k,&src,p,Some(fake))?;
 let mut ok=false;let mut db=0.;let mut ab=0.;
 if let Some(r)=pref{ok=matches_parent_bounded(k,&shell,c,mid,r,2.)?;db=r.dist_bound;ab=r.ang_bound;}
 eprintln!("GUESS\t{tilt}\t{shift}\t{dr}\t{}\t{ok}\t{db}\t{ab}",pref.is_some());
 }}}
 Ok(())});}
