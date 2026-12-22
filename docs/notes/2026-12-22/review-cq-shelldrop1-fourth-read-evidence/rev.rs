fn closed_bevel(k:&mut Kernel,shift:f64,dy:f64,rad:f64)->Result<(Body,Vec<FaceId>,Body,FaceId,FaceId),BrepError>{
 let mut src=prim::create_cylinder(k,Point3::ZERO,rad,20.)?;
 let top=p1::edges(&src,None)?.into_iter().find(|&e|crate::query::sampled(k,&src,e,4).ok().flatten().is_some_and(|pts|pts.iter().all(|p|(p[2]-20.).abs()<1e-4))).unwrap();
 ops::chamfer(k,&mut src,&[top],1.5)?;
 let p=p1::faces(&src,None)?.into_iter().find(|&f|matches!(src.face(f).unwrap().surface.as_ref().unwrap().kind(),SurfaceKind::SurfOfRevolution(_))).unwrap();
 let mut cut=prim::create_cylinder(k,Point3::ZERO,rad-2.,16.)?;
 let e=p1::edges(&cut,None)?.into_iter().find(|&e|crate::query::sampled(k,&cut,e,4).ok().flatten().is_some_and(|pts|pts.iter().all(|p|(p[2]-16.).abs()<1e-4))).unwrap();
 ops::chamfer(k,&mut cut,&[e],1.5-2.*(2.-2f64.sqrt()))?;
 ops::place(k,&mut cut,[shift,dy,2.],[0.;3])?;
 let copy=ops::copy_body(k,&src,1)?;let mut out=ops::boolean(k,ops::BoolMode::Difference,copy,cut)?;
 let c=p1::faces(&out,None)?.into_iter().find(|&f|matches!(out.face(f).unwrap().surface.as_ref().unwrap().kind(),SurfaceKind::SurfOfRevolution(_))&&face_internal_point(k,&mut out,f).map(|p|p.z<18.2).unwrap_or(false)).unwrap();
 Ok((src,vec![],out,p,c))
}
fn repeat_case(k:&mut Kernel,kind:&str,parent:bool,deg:usize,height:f64,shift:f64,tilt:f64)->Result<(),BrepError>{
 let (mut src,open,mut out,p,c)=if kind.starts_with("closed"){closed_bevel(k,if kind.ends_with('Y'){0.}else{shift},if kind.ends_with('Y'){shift}else{0.},height)?}else{chamfered_cylinder_bevel_bodies(k)?};
 let (body,f)=if parent{(&mut src,p)}else{(&mut out,c)};
 let dom=body.face(f)?.uv_domain;
 let orig=body.face(f)?.surface.as_ref().unwrap().clone();
 let SurfaceKind::SurfOfRevolution(rev)=orig.kind() else{panic!()};
 let pos=rev.position();
 let o=pos.origin();let z=pos.z_axis();
 let swap=rev.swap_uv();
 let (g0,g1)=if swap{(dom.min().x,dom.max().x)}else{(dom.min().y,dom.max().y)};
 let gen0=rev.gen_curve().unwrap();
 let a0=gen0.evaluate_point(k,g0)?;let a1=gen0.evaluate_point(k,g1)?;
 let x=((a0-o)-z*(a0-o).dot(z)).unitize()?;
 let y=z.cross(x);
 let rot=|v:Vec3|v+(x*(tilt.cos()-1.)-z*tilt.sin())*v.dot(x)+(z*(tilt.cos()-1.)+x*tilt.sin())*v.dot(z);
 let tang=(a1-a0).unitize()?;
 let n=(x-tang*x.dot(tang)).unitize()?;
 let newo=if kind.starts_with("closed"){o}else{o+x*shift};
 let (lo,hi)=match kind{"middle"=>(0.41,0.59),"fold"=>(0.35,0.65),_=>(0.317,0.347)};
 let mut cp=vec![];let mut knots=vec![];
 let mut factor=1.;
 for j in 0..deg/2{factor*=(deg-j) as f64/(j+1) as f64;}
 factor*=0.5_f64.powi(deg as i32);
 for (i,(a,b)) in [(0.,lo),(lo,hi),(hi,1.)].into_iter().enumerate(){
  for j in 0..=deg{
   if i!=0 && j==0{continue;}
   let s=a+(b-a)*j as f64/deg as f64;
   let s=if kind=="reverse"{let r=[0.,0.42,0.30,1.];r[i]+(r[i+1]-r[i])*j as f64/deg as f64}else{s}; let s=if kind=="stop" && i==1 && j==1{lo}else{s};let mut v=a0+(a1-a0)*s;
   if kind=="level" {v=v-z*((a1-a0).dot(z)-0.5e-6)*s;}
   if kind=="fold" && i==1 && j==deg/2{v=v-x*(24./factor);}
   
   let v=if kind=="tip"{v}else{newo+rot(v-o)};
   cp.push(CPoint::new(v.x,v.y,v.z,NOW));
  }
 }
 for (u,m) in [(0.,deg+1),(lo,deg),(hi,deg),(1.,deg+1)] {knots.extend(std::iter::repeat_n(g0+(g1-g0)*u,m));}
 let curve=BSplineCurve::from_data(3,cp.len()-1,knots.len()-1,deg,&cp,&knots)?;
 let mut new=SurfOfRevolution::new(k,Curve::from(curve),newo,rot(pos.x_axis()),rot(pos.y_axis()),rev.step_uv_domain(),swap)?;
 new.make_nurb(k)?;
 install(body,f,Surface::from(new))?;
 if kind=="tip" {body.face_mut(f)?.uv_domain=makepad_csg_brep::geom::extent2d::Extent2d::from_bounds(dom.min().x,dom.min().y,dom.min().x+0.52*(dom.max().x-dom.min().x),dom.max().y);}
 let uv=|u:f64,v:f64|{let u=dom.min().x+u*(dom.max().x-dom.min().x);let v=dom.min().y+v*(dom.max().y-dom.min().y);Point2::new(u,v)};
 let peak=uv(0.5,(lo+hi)/2.);
 let at=body.face(f)?.surface.as_ref().unwrap().evaluate_point(k,peak)?;
 let delta=(at-orig.evaluate_point(k,peak)?).length();
 let carrier=Carrier::read(k,body,f)?;
 let pref=build_parent_ref(k,&src,p,Carrier::read(k,&src,p)?)?;
 let mut direct=None;let mut ang=0f64;let mut dist=0f64;let mut missed=0;
 if let Some(r)=pref{
 if let RefSurface::Cone{origin,axis,radius,slope,sign}=r.surface{
 let sf=out.face(c)?.surface.as_ref().unwrap();
 let SurfaceKind::SurfOfRevolution(rr)=sf.kind() else{panic!()};
 direct=rev_bound_against_cone(k,&out,c,rr,origin,axis,radius,slope,sign,2.,DIST-r.dist_bound,ANGLE-r.ang_bound)?;
 let mat=if crate::tess::material_use(&out,c)?.1{1.}else{-1.};
 let d=out.face(c)?.uv_domain;
 for j in 0..=64{
 let u=d.min().x+(d.max().x-d.min().x)*j as f64/64.;
 let (pt,nn)=face_point_normal(k,&out,c,Point2::new(u,if kind=="reverse"{peak.y}else{d.mid().y}),mat)?.unwrap();
 let dv=pt-origin;let h=dv.dot(axis);let radial=dv-axis*h;
 ang=ang.max(nn.cross((radial.unitize()?-axis*slope)*(sign/slope.hypot(1.))).length());
 dist=dist.max(((radial.length()-radius-slope*h)/slope.hypot(1.)+sign*2.).abs());
 if !r.surface.point_within(pt,nn,2.){missed+=1;}
 if kind=="tip" && (j==32||j==62){eprintln!("TIP {tilt} {j} {}",nn.cross((radial.unitize()?-axis*slope)*(sign/slope.hypot(1.))).length());}
 }
 }}
 let old=height;let result=verify(k,&mut src,&open,&mut out,2.)?;let ok=result.is_none();eprintln!("DETAIL {kind} {parent} {height} {shift} {tilt} {result:?}");
 let vol=if ok{crate::query::volume(k,&mut out,1e-9).unwrap_or(-1.)}else{0.};
 eprintln!("REV\t{kind}\t{parent}\t{deg}\t{height:e}\t{delta:e}\t{shift:e}\t{tilt:e}\t{}\t{}\t{direct:?}\t{ang:e}\t{dist:e}\t{missed}\t{ok}\t{vol}\t{old}",carrier.is_some(),pref.is_some());
 Ok(())
}
#[test]
fn review_cq2_repeat(){
 run_guarded(|k|{
 let mut go=|kind:&str,parent:bool,deg:usize,h:f64,sh:f64,a:f64|{
 eprintln!("START {kind} parent={parent} degree={deg} height={h} shift={sh} tilt={a}");
 if let Err(e)=repeat_case(k,kind,parent,deg,h,sh,a){eprintln!("ERR {e:?}");}
 };
 for parent in [false,true]{for mode in ["reverse","stop","straight"]{go(mode,parent,4,0.,0.,0.);}}
 for r in [12.,4.,2.6]{for mode in ["closedX","closedY"]{for shift in [0.,1e-8,2.5e-7]{go(mode,false,4,r,shift,0.);}}}
 for shift in [1.5e-10,3.3e-10,4.9e-10]{go("closedX",false,4,12.,shift,0.);}
 for a in [0.,1e-9,1e-8,1e-7,1e-6]{for sh in [0.,1e-8,1e-6,1e-3]{go("actual",true,4,0.,sh,a);}}
 for a in [0.,2e-11,5.25e-11,6e-11,7e-11,8e-11,9e-11]{go("tip",false,4,0.,0.,a);}
 Ok(())});
}
