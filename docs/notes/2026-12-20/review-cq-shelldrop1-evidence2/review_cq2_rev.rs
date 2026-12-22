use makepad_csg_brep::{curve::curve::Curve,nurbs::{b_spline_curve::BSplineCurve,knots::Side},primitive::api_primitives as prim};
fn install(b:&mut Body,f:FaceId,mut surf:Surface)->Result<(),BrepError>{
 let o=b.face(f)?.surface.as_ref().unwrap().owner();
 let _=surf.set_owner(o);
 surf.set_owner_zone_tol_3d(Some(b.face(f)?.tolerance));
 b.face_mut(f)?.surface=Some(surf);
 Ok(())
}
fn revolve_case(k:&mut Kernel,kind:&str,parent:bool,deg:usize,height:f64,shift:f64,tilt:f64)->Result<(),BrepError>{
 let (mut src,open,mut out,p,c)=chamfered_cylinder_bevel_bodies(k)?;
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
 let newo=o+x*shift;
 let (lo,hi)=match kind{"middle"=>(0.41,0.59),"fold"=>(0.35,0.65),_=>(0.317,0.347)};
 let mut cp=vec![];let mut knots=vec![];
 let mut factor=1.;
 for j in 0..deg/2{factor*=(deg-j) as f64/(j+1) as f64;}
 factor*=0.5_f64.powi(deg as i32);
 for (i,(a,b)) in [(0.,lo),(lo,hi),(hi,1.)].into_iter().enumerate(){
  for j in 0..=deg{
   if i!=0 && j==0{continue;}
   let s=a+(b-a)*j as f64/deg as f64;
   let s=if kind=="reverse"{let r=[0.,0.42,0.30,1.];r[i]+(r[i+1]-r[i])*j as f64/deg as f64}else{s}; let mut v=a0+(a1-a0)*s;
   if kind=="level" {v=v-z*((a1-a0).dot(z)-0.5e-6)*s;}
   if kind=="fold" && i==1 && j==deg/2{v=v-x*(24./factor);}
   if i==1 && j==deg/2{v=v+n*(height/factor);}
   let v=newo+rot(v-o);
   cp.push(CPoint::new(v.x,v.y,v.z,NOW));
  }
 }
 for (u,m) in [(0.,deg+1),(lo,deg),(hi,deg),(1.,deg+1)] {knots.extend(std::iter::repeat_n(g0+(g1-g0)*u,m));}
 let curve=BSplineCurve::from_data(3,cp.len()-1,knots.len()-1,deg,&cp,&knots)?;
 let mut new=SurfOfRevolution::new(k,Curve::from(curve),newo,rot(pos.x_axis()),rot(pos.y_axis()),rev.step_uv_domain(),swap)?;
 new.make_nurb(k)?;
 install(body,f,Surface::from(new))?;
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
 for j in 0..=32{
 let u=d.min().x+(d.max().x-d.min().x)*j as f64/32.;
 let (pt,nn)=face_point_normal(k,&out,c,Point2::new(u,if kind=="reverse"{peak.y}else{d.mid().y}),mat)?.unwrap();
 let dv=pt-origin;let h=dv.dot(axis);let radial=dv-axis*h;
 ang=ang.max(nn.cross((radial.unitize()?-axis*slope)*(sign/slope.hypot(1.))).length());
 dist=dist.max(((radial.length()-radius-slope*h)/slope.hypot(1.)+sign*2.).abs());
 if !r.surface.point_within(pt,nn,2.){missed+=1;}
 }
 }}
 let old=verify_main(k,&mut src,&open,&mut out,2.)?.is_none();let ok=verify(k,&mut src,&open,&mut out,2.)?.is_none();
 let vol=if ok{crate::query::volume(k,&mut out,1e-9).unwrap_or(-1.)}else{0.};
 eprintln!("REV\t{kind}\t{parent}\t{deg}\t{height:e}\t{delta:e}\t{shift:e}\t{tilt:e}\t{}\t{}\t{direct:?}\t{ang:e}\t{dist:e}\t{missed}\t{ok}\t{vol}\t{old}",carrier.is_some(),pref.is_some());
 Ok(())
}
#[test]
fn review_cq2_rev(){
 run_guarded(|k|{
 let mut go=|kind:&str,parent:bool,deg:usize,h:f64,sh:f64,a:f64|{
 eprintln!("START {kind} parent={parent} degree={deg} height={h} shift={sh} tilt={a}");
 if let Err(e)=revolve_case(k,kind,parent,deg,h,sh,a){eprintln!("ERR {e:?}");}
 };
 for q in [0.5,0.9,1.,1.1]{
 for (mode,s,a) in [("shift",q*DIST/2.,0.),("tilt",0.,q*ANGLE),("both",q*DIST/2.,q*ANGLE)]{go(mode,false,4,0.,s,a);}
 }
 go("reverse",false,4,0.,0.,0.);for name in ["reverse","level","middle","fold"]{go(name,true,4,if name=="middle"{0.01}else{0.},0.,0.);}
 for parent in [false,true]{for deg in [2,4,8,9]{for h in [0.,2e-6,1e-5,0.001,0.08]{go(if deg==2{"cone"}else{"curved_rev"},parent,deg,h,0.,0.);}}}
 Ok(())
 });
}
