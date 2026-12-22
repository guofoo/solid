fn verify(k:&Kernel,src:&mut Body,open:&[FaceId],out:&mut Body,t:f64)->Result<Option<String>,BrepError>{
 let ans=super::verify(k,src,open,out,t);eprintln!("VERDICT\t{ans:?}");ans}
include!("reach.rs");include!("common.rs");include!("rev.rs");include!("wedge.rs");include!("A.rs");include!("cone.rs");include!("floors.rs");include!("gap2.rs");include!("controls.rs");mod min{use super::*;include!("minimum.rs");}mod soldsyn{use super::*;
use makepad_csg_brep::nurbs::{b_spline_surface::{BSplineSurface,CanonicalSurfaceData},b_spline_curve::BSplineCurve,math::CPoint};
use makepad_csg_brep::curve::curve::Curve;
fn test_floor(k:&mut Kernel,hole:bool,centre:f64,edge_mode:bool,parent:bool)->Result<(),BrepError>{
 let mut src=ops::make_box(k,[40.,40.,10.])?;
 if hole {
   let tool=makepad_csg_brep::primitive::api_primitives::create_cylinder(k,Point3::new(0.,0.,-7.),15.5,14.)?;
   src=ops::boolean(k,ops::BoolMode::Difference,src,tool)?;
 }
 let open=open_z_top(k,&mut src,5.)?;
 let mut out=ops::shell(k,&src,2.,&open)?;
 let before=verify(k,&mut src,&open,&mut out,2.)?;
 let b=if parent{&mut src}else{&mut out};
 let z=if parent{-5.}else{-3.};
 let mut id=None;
 for f in p1::faces(b,None)?{
    if (face_internal_point(k,b,f)?.z-z).abs()<1e-7{id=Some(f);}
 }
 let f=id.unwrap();
 let dom=b.face(f)?.uv_domain;
 let (lo,hi)=(dom.min(),dom.max());
 let uv=|x:f64,y:f64|Point2::new(lo.x+(hi.x-lo.x)*x,lo.y+(hi.y-lo.y)*y);
 let (origin,du,dv)=b.face(f)?.surface.as_ref().unwrap().evaluate_1st_derivatives(k,lo,false,false)?;
 let at=|u:f64,v:f64|origin+du*((hi.x-lo.x)*u)+dv*((hi.y-lo.y)*v);
 eprintln!("DOMAIN {:?} {:?} interior {:?} before {:?}",origin,at(1.,1.),face_internal_point(k,b,f)?,before);
 let xs=[0.,centre-0.025,centre+0.025,1.];
 let mult=[5,4,4,5];
 let mut params=vec![0.];
 for pair in xs.windows(2){for j in 1..=4{params.push(pair[0]+(pair[1]-pair[0])*(j as f64/4.));}}
 let mut cp=vec![];
 for (i,&u) in params.iter().enumerate(){for(j,&v)in params.iter().enumerate(){
   let mut p=at(u,v);
   if i==6 && (j==6 || edge_mode){p.z+=if edge_mode{0.08/0.375}else{0.08/(0.375*0.375)};}
   cp.push(p);
 }}
 let spline=BSplineSurface::create_canonical(&CanonicalSurfaceData{
 u_degree:4,v_degree:4,control_points:&cp,weights:None,u_knots:&xs.map(|x|uv(x,0.).x),v_knots:&xs.map(|y|uv(0.,y).y),u_multiplicities:&mult,v_multiplicities:&mult,form:Default::default(),knot_type:Default::default(),uv_domain:None})?;
 if edge_mode{
   let mut replaced=0;
   for e in face::p4::edges(b,f,None,false,None)?{
     let r=edge_parameter_range(b,e)?;
     let curve=edge::curve(b,e)?.unwrap();
     let a=curve.evaluate_point(k,r.min())?;
     let end=curve.evaluate_point(k,r.max())?;
     let dir=du.dot(end-a);
     if dir.abs()<1e-8{continue;}
     let mut pts=vec![];
     for (i,&u) in params.iter().enumerate(){
        let mut p=a+(end-a)*u;
        if i==6{p.z+=0.08/0.375;}
        pts.push(CPoint::new(p.x,p.y,p.z,1.));
     }
     let mut knots=vec![];
     for (i,&x) in xs.iter().enumerate(){
        let frac=if dir>0.{x}else{1.-xs[3-i]};
        knots.extend(std::iter::repeat_n(r.min()+(r.max()-r.min())*frac,mult[i]));
     }
     b.edge_mut(e)?.curve=Some(Curve::from(BSplineCurve::from_data(3,12,17,4,&pts,&knots)?));
     replaced+=1;
   }
   assert_eq!(replaced,2);
 }
 let owner=b.face(f)?.surface.as_ref().unwrap().owner().unwrap();
 let mut replace=Surface::from(spline);
 let _=replace.set_owner(Some(owner));
 replace.set_owner_zone_tol_3d(Some(b.face(f)?.tolerance));
 b.face_mut(f)?.surface=Some(replace);
 let peak=uv(centre,centre);
 let cls=face_classify_uv(k,b,f,peak)?;
 let point=face_point_normal(k,b,f,peak,1.)?.unwrap().0;
 let carrier=Carrier::read(k,b,f)?;
 
 
 let mut grid=0;
 for i in 0..=4{for j in 0..=4{if matches!(face_classify_uv(k,b,f,uv(i as f64/4.,j as f64/4.))?,PointClassType::Face|PointClassType::Edge|PointClassType::Vertex){grid+=1;}}}
 let ip=face_internal_point(k,b,f)?;
 eprintln!("INTERIOR {ip:?}");
 let verdict=verify(k,&mut src,&open,&mut out,2.)?;
 let v=crate::query::volume(k,&mut out,1e-9);
 eprintln!("INTEGRAL {v:?}");
 eprintln!("RESULT hole={hole} centre={centre} edge={edge_mode} parent={parent} carrier={carrier:?} peak={point:?} class={cls:?} grid={grid} verdict={verdict:?}");
 Ok(())
}
#[test]
fn cq_synthetic(){
 run_guarded(|k|{
 for (h,c,e,p) in [(false,0.125,false,false),(false,0.25,false,false),(true,0.125,false,false),(false,0.125,true,false),(false,0.25,true,false),(false,0.125,false,true)] {
 eprintln!("CASE {h} {c} {e} {p}");
 if let Err(err)=test_floor(k,h,c,e,p){panic!("SYNERR {err:?}");}
 }
 Ok(())
 });
}

}
mod ssecond{use super::*;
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
 let old=false;let ok=verify(k,&mut src,&open,&mut out,2.)?.is_none();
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

}
mod scyl{use super::*;
#[test]
    fn law_v_cylinder_class_refuses_hidden_bumps() {
        use makepad_csg_brep::{
            curve::curve::Curve,
            geom::extent2d::Extent2d,
            nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData},
            surface::surf_of_extrusion::SurfOfExtrusion,
        };

        run_guarded(|k| {
            let cases = [
                ("mid_40_1e-3", 40.0, 20.0, 10.0, 0.001, 2.0),
                ("shallowest_40_1e-5", 40.0, 20.0, 10.0, 1e-5, 2.0),
            ];
            let sides = [("candidate", false), ("parent", true)];
            let elevs = [("native_deg", 0_usize), ("deg4",2),("cap",6),("past",7)];
            let heights = [0.0_f64, 2e-6, 1e-5, 1e-3, 0.08];

            let mut bumped_tested = 0usize;
            let mut control_tested = 0usize;

            for &(case_name, w, h, d, sag, t) in &cases {
                for &(side_name, on_parent) in &sides {
                    for &(deg_name, elev) in &elevs {
                        for &height in &heights {
                            eprintln!("START {case_name} {side_name} {deg_name} {height}"); let mut src = shallow_arc_stock(k, w, h, d, sag)?;
                            let open = open_z_top(k, &mut src, d)?;
                            let mut out = ops::shell(k, &src, t, &open)?;

                            let body = if on_parent { &mut src } else { &mut out };
                            let fid = p1::faces(body, None)?
                                .into_iter()
                                .find(|&f| {
                                    let face = body.face(f).unwrap();
                                    let s = face.surface.as_ref().unwrap();
                                    if matches!(s.kind(), SurfaceKind::Plane(_)) {
                                        return false;
                                    }
                                    let pt = s.evaluate_point(k, face.uv_domain.mid()).unwrap();
                                    if on_parent { pt.y > h - 0.5 } else { pt.y < h - 0.5 }
                                })
                                .expect("target curved shallow-arc face");

                            let dom = body.face(fid)?.uv_domain;
                            let (u0, u1) = (dom.min().x, dom.max().x);
                            let (v0, v1) = (dom.min().y, dom.max().y);
                            let orig_surf = body.face(fid)?.surface.as_ref().unwrap().clone();
                            let orig_nurb = face_nurb(k, body, fid)?.expect("nurb");
                            let (p0, q0) = orig_nurb.degrees();
                            let rat = orig_nurb.is_rational();
                            let uk = orig_nurb.u_knots();
                            let vk = orig_nurb.v_knots();
                            let (n_idx, m_idx, _, _) = orig_nurb.array_sizes();
                            let (u_lo, u_hi) = (uk[p0], uk[n_idx + 1]);
                            let (v_lo, v_hi) = (vk[q0], vk[m_idx + 1]);
                            let su0 = ((u0 - u_lo) / (u_hi - u_lo)).clamp(0.0, 1.0);
                            let su1 = ((u1 - u_lo) / (u_hi - u_lo)).clamp(0.0, 1.0);
                            let sv0 = ((v0 - v_lo) / (v_hi - v_lo)).clamp(0.0, 1.0);
                            let sv1 = ((v1 - v_lo) / (v_hi - v_lo)).clamp(0.0, 1.0);

                            // Peak UV sits inside span [0.10, 0.15] (between 0 and 0.25).
                            let (a, b) = (0.317,0.347);
                            let peak_uv = Point2::new(
                                u0 + (u1 - u0) * (0.5 * (a + b)),
                                v0 + (v1 - v0) * 0.5,
                            );
                            let mat_sign = if crate::tess::material_use(body, fid)?.1 {
                                1.0
                            } else {
                                -1.0
                            };
                            let (orig_peak_pt, orig_peak_n) =
                                face_point_normal(k, body, fid, peak_uv, mat_sign)?
                                    .expect("peak point normal");
                            let owner = orig_surf.owner().or_else(|| {
                                p1::faces(body, None)
                                    .ok()?
                                    .into_iter()
                                    .find_map(|f| body.face(f).ok()?.surface.as_ref()?.owner())
                            });
                            let tol = body.face(fid)?.tolerance;

                            let mut repl = if on_parent {
                                // Rebuild SurfOfExtrusion with 3-span bumped generator curve.
                                let SurfaceKind::SurfOfExtrusion(ext) = orig_surf.kind() else {
                                    panic!("expected SurfOfExtrusion parent");
                                };
                                let ev = ext.extrusion_vector();
                                let mut pts_u = Vec::with_capacity(p0 + 1);
                                let mut ws_u = Vec::with_capacity(p0 + 1);
                                for i in 0..=p0 {
                                    let cp = orig_nurb.cpt(i, 0)?;
                                    let wi = if rat && cp.w != NOW { cp.w } else { 1.0 };
                                    pts_u.push(cp.to_euclid());
                                    ws_u.push(wi);
                                }
                                // Clip original 1D U curve to [su0, su1], then build 3-span curve on [u0, u1].
                                let hx = bern1_clip(&pts_u.iter().zip(&ws_u).map(|(p, &w)| p.x * w).collect::<Vec<_>>(), su0, su1);
                                let hy = bern1_clip(&pts_u.iter().zip(&ws_u).map(|(p, &w)| p.y * w).collect::<Vec<_>>(), su0, su1);
                                let hz = bern1_clip(&pts_u.iter().zip(&ws_u).map(|(p, &w)| p.z * w).collect::<Vec<_>>(), su0, su1);
                                let hw = bern1_clip(&ws_u, su0, su1);
                                let clip_pts: Vec<Vec3> = (0..hw.len())
                                    .map(|i| Vec3::new(hx[i] / hw[i], hy[i] / hw[i], hz[i] / hw[i]))
                                    .collect();
                                let gen = make_3span_bumped_curve(
                                    u0,
                                    u1,
                                    &clip_pts,
                                    &hw,
                                    rat,
                                    a,
                                    b,
                                    elev,
                                    orig_peak_n,
                                    height,
                                )?;
                                let anal_dom = Extent2d::from_bounds(u0, v0, u1, v1);
                                let mut new_ext = SurfOfExtrusion::new(
                                    k,
                                    Curve::from(gen),
                                    ext.origin(),
                                    ev,
                                    anal_dom,
                                    false,
                                )?;
                                new_ext.make_nurb(k)?;
                                Surface::from(new_ext)
                            } else {
                                // Rebuild candidate as 3-span U BSplineSurface clipped to [su0..su1] x [sv0..sv1].
                                let count = (p0 + 1) * (q0 + 1);
                                let mut wc = Vec::with_capacity(count);
                                let mut xc = Vec::with_capacity(count);
                                let mut yc = Vec::with_capacity(count);
                                let mut zc = Vec::with_capacity(count);
                                for i in 0..=p0 {
                                    for j in 0..=q0 {
                                        let cp = orig_nurb.cpt(i, j)?;
                                        let wi = if rat && cp.w != NOW { cp.w } else { 1.0 };
                                        let pt = cp.to_euclid();
                                        wc.push(wi);
                                        xc.push(pt.x * wi);
                                        yc.push(pt.y * wi);
                                        zc.push(pt.z * wi);
                                    }
                                }
                                let wb = Bern2::new(p0, q0, wc).clip(su0, su1, sv0, sv1);
                                let xb = Bern2::new(p0, q0, xc).clip(su0, su1, sv0, sv1);
                                let yb = Bern2::new(p0, q0, yc).clip(su0, su1, sv0, sv1);
                                let zb = Bern2::new(p0, q0, zc).clip(su0, su1, sv0, sv1);
                                // For each V column j, build the 3-span bumped U curve.
                                let mut col_curves = Vec::with_capacity(q0 + 1);
                                for j in 0..=q0 {
                                    let pts_u: Vec<Vec3> = (0..=p0)
                                        .map(|i| {
                                            let w = wb.get(i, j);
                                            Vec3::new(xb.get(i, j) / w, yb.get(i, j) / w, zb.get(i, j) / w)
                                        })
                                        .collect();
                                    let ws_u: Vec<f64> = (0..=p0).map(|i| wb.get(i, j)).collect();
                                    col_curves.push(make_3span_bumped_curve(
                                        u0,
                                        u1,
                                        &pts_u,
                                        &ws_u,
                                        rat,
                                        a,
                                        b,
                                        elev,
                                        orig_peak_n,
                                        height,
                                    )?);
                                }
                                let new_p = p0 + elev;
                                let nu = 3 * new_p + 1;
                                let mut cpts = Vec::with_capacity(nu * (q0 + 1));
                                let mut ws = Vec::with_capacity(nu * (q0 + 1));
                                for i in 0..nu {
                                    for j in 0..=q0 {
                                        let cp = col_curves[j].gw_nurb().unwrap().cpts()[i];
                                        let wi = if rat && cp.w != NOW { cp.w } else { 1.0 };
                                        cpts.push(cp.to_euclid());
                                        ws.push(wi);
                                    }
                                }
                                let uk_new = [u0, u0 + (u1 - u0) * a, u0 + (u1 - u0) * b, u1];
                                let mult_u = [new_p + 1, new_p, new_p, new_p + 1];
                                let surf = BSplineSurface::create_canonical(&CanonicalSurfaceData {
                                    u_degree: new_p,
                                    v_degree: q0,
                                    control_points: &cpts,
                                    weights: if rat { Some(&ws) } else { None },
                                    u_knots: &uk_new,
                                    v_knots: &[v0, v1],
                                    u_multiplicities: &mult_u,
                                    v_multiplicities: &[q0 + 1, q0 + 1],
                                    form: Default::default(),
                                    knot_type: Default::default(),
                                    uv_domain: None,
                                })?;
                                Surface::from(surf)
                            };
                            if let Some(o) = owner {
                                let _ = repl.set_owner(Some(o));
                            }
                            repl.set_owner_zone_tol_3d(Some(tol));
                            body.face_mut(fid)?.surface = Some(repl);

                            let cls = face_classify_uv(k, body, fid, peak_uv)?;
                            assert_eq!(
                                cls,
                                PointClassType::Face,
                                "{case_name} {side_name} {deg_name} h={height:e}: peak must be on Face"
                            );
                            let new_peak = body
                                .face(fid)?
                                .surface
                                .as_ref()
                                .unwrap()
                                .evaluate_point(k, peak_uv)?;
                            let measured_h = (new_peak - orig_peak_pt).dot(orig_peak_n);
                            assert!(
                                (measured_h - height).abs() <= 1e-8,
                                "{case_name} {side_name} {deg_name}: expected bump {height:e}, measured {measured_h:e}"
                            );

                            let verdict = verify(k, &mut src, &open, &mut out, t)?;
eprintln!("CYL\t{case_name}\t{side_name}\t{}\t{height:e}\t{measured_h:e}\t{}",p0+elev,verdict.is_none());
 }}}} Ok(()) }); }
#[test] fn review_cq2_depth(){
 use makepad_csg_brep::nurbs::b_spline_surface::{BSplineSurface,CanonicalSurfaceData};
 run_guarded(|k|{ for f in [0.99,0.994,0.998,1.002] {eprintln!("START depth {f}");
             let mut bsrc = ops::make_box(k, [1000., 1000., 10.])?;
            let bopen = open_z_top(k, &mut bsrc, 5.)?;
            let mut bout = ops::shell(k, &bsrc, 2., &bopen)?;
            let floor_id = p1::faces(&bout, None)?
                .into_iter()
                .find(|&fid| {
                    face_internal_point(k, &mut bout, fid)
                        .map(|p| (p.z + 3.).abs() < 1e-6)
                        .unwrap_or(false)
                })
                .expect("cavity floor");
            let dom = bout.face(floor_id)?.uv_domain;
            let (lo, hi) = (dom.min(), dom.max());
            let (origin, du, dv) = bout
                .face(floor_id)?
                .surface
                .as_ref()
                .unwrap()
                .evaluate_1st_derivatives(k, lo, false, false)?;
            let u_len = (du * (hi.x - lo.x)).length();
            let alpha = f*1e-10 * u_len;
            // Cubic f(s) = s - 0.75*(s - 1/3)^3 - 1/36 = 0.75*s + 0.75*s^2 - 0.75*s^3,
            // so f'(s) = 1 - 2.25*(s - 1/3)^2 <= 1 with peak 1 at s = 1/3.
            // In degree-3 Bernstein form on [0, 1]: [0, 0.25, 0.75, 0.75].
            let b_u = [0.0, 0.25, 0.75, 0.75];
            let mut cp = Vec::with_capacity(8);
            for i in 0..=3 {
                let su = i as f64 / 3.0;
                for j in 0..=1 {
                    let tv = j as f64;
                    let mut p = origin + du * ((hi.x - lo.x) * su) + dv * ((hi.y - lo.y) * tv);
                    p.z += alpha * b_u[i];
                    cp.push(p);
                }
            }
            let wave = BSplineSurface::create_canonical(&CanonicalSurfaceData {
                u_degree: 3,
                v_degree: 1,
                control_points: &cp,
                weights: None,
                u_knots: &[lo.x, hi.x],
                v_knots: &[lo.y, hi.y],
                u_multiplicities: &[4, 4],
                v_multiplicities: &[2, 2],
                form: Default::default(),
                knot_type: Default::default(),
                uv_domain: None,
            })?;
            let owner = bout.face(floor_id)?.surface.as_ref().unwrap().owner().unwrap();
            let mut repl = Surface::from(wave);
            let _ = repl.set_owner(Some(owner));
            repl.set_owner_zone_tol_3d(Some(bout.face(floor_id)?.tolerance));
            bout.face_mut(floor_id)?.surface = Some(repl);
let h=bout.face(floor_id)?.surface.as_ref().unwrap().evaluate_point(k,hi)?.z+3.;
 let ok=verify(k,&mut bsrc,&bopen,&mut bout,2.)?.is_none();
 for depth in 3..=6 {            let proven_d5 = nurb_bound_against_cylinder_with_depth(
                k,
                &bout,
                floor_id,
                Point3::new(0., 0., -5.),
                Vec3::new(0., 0., -1.),
                Vec3::ZERO,
                0.0,
                2.0,
                DIST,
                ANGLE,
                depth,
            )?;
eprintln!("DEPTH\t{f}\t{h:e}\t{depth}\t{}\t{ok}",proven_d5.is_some());}} Ok(()) }); }

}
mod sext{use super::*;
#[test]
    fn review_cq2_extruded() {
        use makepad_csg_brep::{
            curve::curve::Curve,
            geom::extent2d::Extent2d,
            nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData},
            surface::surf_of_extrusion::SurfOfExtrusion,
        };

        run_guarded(|k| {
            let cases = [
                ("mid_40_1e-3", 40.0, 20.0, 10.0, 0.001, 2.0),
                ("shallowest_40_1e-5", 40.0, 20.0, 10.0, 1e-5, 2.0),
            ];
            let sides = [("candidate", false), ("parent", true)];
            let elevs = [("native_deg", 0_usize), ("deg4",2),("cap",6),("past",7)];
            let heights = [0.0_f64, 2e-6, 1e-5, 1e-3, 0.08];

            let mut bumped_tested = 0usize;
            let mut control_tested = 0usize;

            for &(case_name, w, h, d, sag, t) in &cases {
                for &(side_name, on_parent) in &sides {
                    for &(deg_name, elev) in &elevs {
                        for &height in &heights {
                            eprintln!("START {case_name} {side_name} {deg_name} {height}"); let mut src = shallow_arc_stock(k, w, h, d, sag)?;
                            let open = open_z_top(k, &mut src, d)?;
                            let mut out = ops::shell(k, &src, t, &open)?;

                            let body = if on_parent { &mut src } else { &mut out };
                            let fid = p1::faces(body, None)?
                                .into_iter()
                                .find(|&f| {
                                    let face = body.face(f).unwrap();
                                    let s = face.surface.as_ref().unwrap();
                                    if matches!(s.kind(), SurfaceKind::Plane(_)) {
                                        return false;
                                    }
                                    let pt = s.evaluate_point(k, face.uv_domain.mid()).unwrap();
                                    if on_parent { pt.y > h - 0.5 } else { pt.y < h - 0.5 }
                                })
                                .expect("target curved shallow-arc face");

                            let dom = body.face(fid)?.uv_domain;
                            let (u0, u1) = (dom.min().x, dom.max().x);
                            let (v0, v1) = (dom.min().y, dom.max().y);
                            let orig_surf = body.face(fid)?.surface.as_ref().unwrap().clone();
                            let orig_nurb = face_nurb(k, body, fid)?.expect("nurb");
                            let (p0, q0) = orig_nurb.degrees();
                            let rat = orig_nurb.is_rational();
                            let uk = orig_nurb.u_knots();
                            let vk = orig_nurb.v_knots();
                            let (n_idx, m_idx, _, _) = orig_nurb.array_sizes();
                            let (u_lo, u_hi) = (uk[p0], uk[n_idx + 1]);
                            let (v_lo, v_hi) = (vk[q0], vk[m_idx + 1]);
                            let su0 = ((u0 - u_lo) / (u_hi - u_lo)).clamp(0.0, 1.0);
                            let su1 = ((u1 - u_lo) / (u_hi - u_lo)).clamp(0.0, 1.0);
                            let sv0 = ((v0 - v_lo) / (v_hi - v_lo)).clamp(0.0, 1.0);
                            let sv1 = ((v1 - v_lo) / (v_hi - v_lo)).clamp(0.0, 1.0);

                            // Peak UV sits inside span [0.10, 0.15] (between 0 and 0.25).
                            let (a, b) = (0.317,0.347);
                            let peak_uv = Point2::new(
                                u0 + (u1 - u0) * (0.5 * (a + b)),
                                v0 + (v1 - v0) * 0.5,
                            );
                            let mat_sign = if crate::tess::material_use(body, fid)?.1 {
                                1.0
                            } else {
                                -1.0
                            };
                            let (orig_peak_pt, orig_peak_n) =
                                face_point_normal(k, body, fid, peak_uv, mat_sign)?
                                    .expect("peak point normal");
                            let owner = orig_surf.owner().or_else(|| {
                                p1::faces(body, None)
                                    .ok()?
                                    .into_iter()
                                    .find_map(|f| body.face(f).ok()?.surface.as_ref()?.owner())
                            });
                            let tol = body.face(fid)?.tolerance;

                            let mut repl = if !on_parent {
                                // Rebuild SurfOfExtrusion with 3-span bumped generator curve.
                                let base=orig_nurb.cpt(0,0)?.to_euclid();
 let ev=(orig_nurb.cpt(0,1)?.to_euclid()-base)*(1./(v_hi-v_lo));
 let mut pts_u = Vec::with_capacity(p0 + 1);
                                let mut ws_u = Vec::with_capacity(p0 + 1);
                                for i in 0..=p0 {
                                    let cp = orig_nurb.cpt(i, 0)?;
                                    let wi = if rat && cp.w != NOW { cp.w } else { 1.0 };
                                    pts_u.push(cp.to_euclid()-ev*v_lo);
                                    ws_u.push(wi);
                                }
                                // Clip original 1D U curve to [su0, su1], then build 3-span curve on [u0, u1].
                                let hx = bern1_clip(&pts_u.iter().zip(&ws_u).map(|(p, &w)| p.x * w).collect::<Vec<_>>(), su0, su1);
                                let hy = bern1_clip(&pts_u.iter().zip(&ws_u).map(|(p, &w)| p.y * w).collect::<Vec<_>>(), su0, su1);
                                let hz = bern1_clip(&pts_u.iter().zip(&ws_u).map(|(p, &w)| p.z * w).collect::<Vec<_>>(), su0, su1);
                                let hw = bern1_clip(&ws_u, su0, su1);
                                let clip_pts: Vec<Vec3> = (0..hw.len())
                                    .map(|i| Vec3::new(hx[i] / hw[i], hy[i] / hw[i], hz[i] / hw[i]))
                                    .collect();
                                let gen = make_3span_bumped_curve(
                                    u0,
                                    u1,
                                    &clip_pts,
                                    &hw,
                                    rat,
                                    a,
                                    b,
                                    elev,
                                    orig_peak_n,
                                    height,
                                )?;
                                let anal_dom = Extent2d::from_bounds(u0, v0, u1, v1);
                                let mut new_ext = SurfOfExtrusion::new(
                                    k,
                                    Curve::from(gen),
                                    base-ev*v_lo,
                                    ev,
                                    anal_dom,
                                    false,
                                )?;
                                new_ext.make_nurb(k)?;
                                Surface::from(new_ext)
                            } else {
                                // Rebuild candidate as 3-span U BSplineSurface clipped to [su0..su1] x [sv0..sv1].
                                let count = (p0 + 1) * (q0 + 1);
                                let mut wc = Vec::with_capacity(count);
                                let mut xc = Vec::with_capacity(count);
                                let mut yc = Vec::with_capacity(count);
                                let mut zc = Vec::with_capacity(count);
                                for i in 0..=p0 {
                                    for j in 0..=q0 {
                                        let cp = orig_nurb.cpt(i, j)?;
                                        let wi = if rat && cp.w != NOW { cp.w } else { 1.0 };
                                        let pt = cp.to_euclid();
                                        wc.push(wi);
                                        xc.push(pt.x * wi);
                                        yc.push(pt.y * wi);
                                        zc.push(pt.z * wi);
                                    }
                                }
                                let wb = Bern2::new(p0, q0, wc).clip(su0, su1, sv0, sv1);
                                let xb = Bern2::new(p0, q0, xc).clip(su0, su1, sv0, sv1);
                                let yb = Bern2::new(p0, q0, yc).clip(su0, su1, sv0, sv1);
                                let zb = Bern2::new(p0, q0, zc).clip(su0, su1, sv0, sv1);
                                // For each V column j, build the 3-span bumped U curve.
                                let mut col_curves = Vec::with_capacity(q0 + 1);
                                for j in 0..=q0 {
                                    let pts_u: Vec<Vec3> = (0..=p0)
                                        .map(|i| {
                                            let w = wb.get(i, j);
                                            Vec3::new(xb.get(i, j) / w, yb.get(i, j) / w, zb.get(i, j) / w)
                                        })
                                        .collect();
                                    let ws_u: Vec<f64> = (0..=p0).map(|i| wb.get(i, j)).collect();
                                    col_curves.push(make_3span_bumped_curve(
                                        u0,
                                        u1,
                                        &pts_u,
                                        &ws_u,
                                        rat,
                                        a,
                                        b,
                                        elev,
                                        orig_peak_n,
                                        height,
                                    )?);
                                }
                                let new_p = p0 + elev;
                                let nu = 3 * new_p + 1;
                                let mut cpts = Vec::with_capacity(nu * (q0 + 1));
                                let mut ws = Vec::with_capacity(nu * (q0 + 1));
                                for i in 0..nu {
                                    for j in 0..=q0 {
                                        let cp = col_curves[j].gw_nurb().unwrap().cpts()[i];
                                        let wi = if rat && cp.w != NOW { cp.w } else { 1.0 };
                                        cpts.push(cp.to_euclid());
                                        ws.push(wi);
                                    }
                                }
                                let uk_new = [u0, u0 + (u1 - u0) * a, u0 + (u1 - u0) * b, u1];
                                let mult_u = [new_p + 1, new_p, new_p, new_p + 1];
                                let surf = BSplineSurface::create_canonical(&CanonicalSurfaceData {
                                    u_degree: new_p,
                                    v_degree: q0,
                                    control_points: &cpts,
                                    weights: if rat { Some(&ws) } else { None },
                                    u_knots: &uk_new,
                                    v_knots: &[v0, v1],
                                    u_multiplicities: &mult_u,
                                    v_multiplicities: &[q0 + 1, q0 + 1],
                                    form: Default::default(),
                                    knot_type: Default::default(),
                                    uv_domain: None,
                                })?;
                                Surface::from(surf)
                            };
                            if let Some(o) = owner {
                                let _ = repl.set_owner(Some(o));
                            }
                            repl.set_owner_zone_tol_3d(Some(tol));
                            body.face_mut(fid)?.surface = Some(repl);

                            let cls = face_classify_uv(k, body, fid, peak_uv)?;
                            assert_eq!(
                                cls,
                                PointClassType::Face,
                                "{case_name} {side_name} {deg_name} h={height:e}: peak must be on Face"
                            );
                            let new_peak = body
                                .face(fid)?
                                .surface
                                .as_ref()
                                .unwrap()
                                .evaluate_point(k, peak_uv)?;
                            let measured_h = (new_peak - orig_peak_pt).dot(orig_peak_n); assert!(((new_peak-orig_peak_pt).length()-height).abs() < 1e-8, "peak mismatch {new_peak:?} {orig_peak_pt:?}");
                            assert!(
                                (measured_h - height).abs() <= 1e-8,
                                "{case_name} {side_name} {deg_name}: expected bump {height:e}, measured {measured_h:e}"
                            );

                            let verdict = verify(k, &mut src, &open, &mut out, t)?;
eprintln!("EXT\t{case_name}\t{side_name}\t{}\t{height:e}\t{measured_h:e}\t{}",p0+elev,verdict.is_none());
 }}}} Ok(()) }); }

}
mod sd{use super::*;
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

}
mod splane{use super::*;
#[test]fn review_cq2_plane(){
use makepad_csg_brep::nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData};
run_guarded(|k|{
for (len,dc,tilt,bend) in [(40000.,0.65,0.65,0.1),(40000.,0.65,0.,0.1),(100000.,0.6,0.9,0.18),(40000.,0.4,0.9,0.12),(40000.,0.65,0.65,0.)]{
 eprintln!("START plane {len} {dc} {tilt} {bend}");
 let mut src=ops::make_box(k,[len,len,10.])?;
 let open=open_z_top(k,&mut src,5.)?;
 let mut out=ops::shell(k,&src,2.,&open)?;
 let id=open_z_top(k,&mut src,-5.)?[0];
 let dom=src.face(id)?.uv_domain;
 let (lo,hi)=(dom.min(),dom.max());
 let (o,u,v)=src.face(id)?.surface.as_ref().unwrap().evaluate_1st_derivatives(k,lo,false,false)?;
 let mut cp=vec![];
 for i in 0..3{for j in 0..2{
 let mut p=o+u*((hi.x-lo.x)*i as f64/2.)+v*((hi.y-lo.y)*j as f64);
 p.z+=1e-6*(-dc+(i as f64-1.)*tilt-[1.,-1.,1.][i]*bend);
 cp.push(p);
 }}
 let surface=BSplineSurface::create_canonical(&CanonicalSurfaceData{
 u_degree:2,v_degree:1,control_points:&cp,weights:None,u_knots:&[lo.x,hi.x],v_knots:&[lo.y,hi.y],u_multiplicities:&[3,3],v_multiplicities:&[2,2],form:Default::default(),knot_type:Default::default(),uv_domain:None})?;
 install(&mut src,id,Surface::from(surface))?;
 let car=Carrier::read(k,&src,id)?;
 let pref=build_parent_ref(k,&src,id,car)?;
 let uv=Point2::new(lo.x+(hi.x-lo.x)*0.05,dom.mid().y);
 let pt=src.face(id)?.surface.as_ref().unwrap().evaluate_point(k,uv)?;
 let vad=face_classify_uv(k,&mut src,id,uv)?;
 let floor=open_z_top(k,&mut out,-3.)?[0];
 let proj=surface_closest_point(k,out.face(floor)?.surface.as_ref().unwrap(),pt)?;
 let vad2=face_classify_uv(k,&mut out,floor,proj.uvs[0])?;
 let main=false;
 let now=verify(k,&mut src,&open,&mut out,2.)?;
 eprintln!("PLANE\t{len}\t{dc}\t{tilt}\t{bend}\t{pt:?}\t{vad:?}\t{vad2:?}\t{}\t{}\t{pref:?}\t{main:?}\t{now:?}",proj.closest.distance,car.is_some());
} Ok(())
});
}

}
mod sfeet{use super::*;
#[test] fn review_cq2_feet(){
 run_guarded(|k|{
 for dx in [-0.1,0.,0.1]{
 eprintln!("START foot {dx}");
 let mut src=ops::make_box(k,[80.,60.,40.])?;
 let mut top=open_z_top(k,&mut src,20.)?;
 let id=top.pop().unwrap();
 let mut test=ops::make_box(k,[4.,4.,4.])?;
 ops::place(k,&mut test,[42.+dx,0.,17.],[0.;3])?;
 let id2=open_z_top(k,&mut test,19.)?[0];
 let parents=[(id,Carrier::read(k,&src,id)?)];
 let reason=wall_too_thin(k,&mut src,&[],&parents,&mut test,&HashSet::from([id2]),2.)?;
 eprintln!("FOOT\t{dx}\t{reason:?}");
 }
 for count in [1,2,3]{
 eprintln!("START open {count}");
 let mut src=ops::make_box(k,[80.,60.,40.])?;
 let mut parents=vec![];let mut open=vec![];
 for f in p1::faces(&src,None)?{
 let p=face_internal_point(k,&mut src,f)?;
 if p.z>19.99 || count>=2 && p.z< -19.99 || count==3 && p.x< -39.99 {open.push(f);}
 parents.push((f,Carrier::read(k,&src,f)?));
 }
 let mut out=ops::shell(k,&src,2.,&open)?;
 let mut inner=HashSet::new();
 for f in p1::faces(&out,None)?{
 let p=face_internal_point(k,&mut out,f)?;
 if p.y.abs()<29. && p.x.abs()<39. && p.z.abs()<19.{inner.insert(f);}
 }
 let real=wall_too_thin(k,&mut src,&open,&parents,&mut out,&inner,2.)?;
 let fake=wall_too_thin(k,&mut src,&[],&parents,&mut out,&inner,2.)?;
 eprintln!("LIP\t{count}\t{}\t{real:?}\t{fake:?}",inner.len());
 }
 Ok(())
 });
}

}
mod sarms{use super::*;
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

}
