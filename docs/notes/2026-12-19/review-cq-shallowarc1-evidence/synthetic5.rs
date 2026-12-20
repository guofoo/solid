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
 let ss=face_samples(k,b,f)?;
 let err=ss.iter().map(|(p,_)|(p.z-z).abs()).fold(0.,f64::max);
 let mut grid=0;
 for i in 0..=4{for j in 0..=4{if matches!(face_classify_uv(k,b,f,uv(i as f64/4.,j as f64/4.))?,PointClassType::Face|PointClassType::Edge|PointClassType::Vertex){grid+=1;}}}
 let ip=face_internal_point(k,b,f)?;
 eprintln!("INTERIOR {ip:?}");
 let verdict=verify(k,&mut src,&open,&mut out,2.)?;
 let v=crate::query::volume(k,&mut out,1e-9);
 eprintln!("INTEGRAL {v:?}");
 eprintln!("RESULT hole={hole} centre={centre} edge={edge_mode} parent={parent} carrier={carrier:?} peak={point:?} class={cls:?} grid={grid} samples={} max_err={err:e} verdict={verdict:?}",ss.len());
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
