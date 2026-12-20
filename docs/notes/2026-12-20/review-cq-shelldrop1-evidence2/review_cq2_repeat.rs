fn repeat_case(k:&mut Kernel,kind:&str,parent:bool,deg:usize,height:f64,shift:f64,tilt:f64)->Result<(),BrepError>{
 let (mut src,open,mut out,p,c)=if kind=="closed"{closed_bevel(k,shift)?}else{chamfered_cylinder_bevel_bodies(k)?};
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
 let newo=if kind=="closed"{o}else{o+x*shift};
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
 if j==8 || j==24{
 let vv=if kind=="reverse"{peak.y}else{d.mid().y};
 let uv=Point2::new(u,vv);
 let s=if parent{&src}else{&out};let id=if parent{p}else{c};
 let plane=s.face(id)?.uv_domain;
 let p_uv=Point2::new(plane.min().x+(plane.max().x-plane.min().x)*j as f64/32.,if kind=="reverse"{peak.y}else{plane.mid().y});
 let material=if crate::tess::material_use(s,id)?.1{1.}else{-1.};
 let (point,normal)=face_point_normal(k,s,id,p_uv,material)?.unwrap();
 let rel=point-origin;let rv=rel-axis*rel.dot(axis);
 let expect=(rv.unitize()?-axis*slope)*(sign/slope.hypot(1.)*if parent{1.}else{-1.});
 let angle=normal.cross(expect).length().atan2(normal.dot(expect));
 let around=normal.dot(expect);
 let mut check=s.clone();let cls=face_classify_uv(k,&mut check,id,p_uv);
 eprintln!("AXIS\t{kind}\t{parent}\t{shift:e}\t{tilt:e}\t{j}\t{point:?}\t{normal:?}\t{expect:?}\t{around}\t{angle:e}\t{cls:?}\t{uv:?}\t{o:?}\t{origin:?}");
 }

 }
 }}
 let valid=face_classify_uv(k,if parent{&mut src}else{&mut out},f,uv(0.25,if kind=="reverse"{(lo+hi)/2.}else{0.5}));
 eprintln!("VALID {valid:?}");
 let old=verify_main(k,&mut src,&open,&mut out,2.)?.is_none();let ok=verify(k,&mut src,&open,&mut out,2.)?.is_none();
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
 for q in [0.5,0.9,1.,1.1]{
 let shift=q*DIST/(2.+1./2f64.sqrt());
 let turn=q*ANGLE/2.;
 for (mode,s,a) in [("shift_b",shift,0.),("tilt_b",0.,turn),("both_b",shift,turn)]{go(mode,false,4,0.,s,a);}
 }
 for parent in [false,true]{go("reverse",parent,4,0.,0.,0.);}
 for shift in [0.,1e-9,1e-8,2.5e-7,4.0e-7]{go("closed",false,4,0.,shift,0.);}
 Ok(())
 });
}
