fn bubble(k:&mut Kernel,body:&mut Body,bump:f64)->Result<FaceId,BrepError>{
 use makepad_csg_brep::nurbs::b_spline_surface::{BSplineSurface, CanonicalSurfaceData};
 let id=open_z_top(k,body,-5.)?[0];
 let dom=body.face(id)?.uv_domain;
 let (lo,hi)=(dom.min(),dom.max());
 let (o,u,v)=body.face(id)?.surface.as_ref().unwrap().evaluate_1st_derivatives(k,lo,false,false)?;
 let mut cp=vec![];
 for i in 0..3{for j in 0..3{
 let mut p=o+u*((hi.x-lo.x)*i as f64/2.)+v*((hi.y-lo.y)*j as f64/2.);
 if i==1&&j==1{p.z-=4.*bump;}
 cp.push(p);
 }}
 let surface=BSplineSurface::create_canonical(&CanonicalSurfaceData{
 u_degree:2,v_degree:2,control_points:&cp,weights:None,u_knots:&[lo.x,hi.x],v_knots:&[lo.y,hi.y],u_multiplicities:&[3,3],v_multiplicities:&[3,3],form:Default::default(),knot_type:Default::default(),uv_domain:None})?;
 install(body,id,Surface::from(surface))?;
 Ok(id)
}
fn wedge(k:&mut Kernel,len:f64,dc:f64,tilt:f64,b:f64,other:bool,far:f64)->Result<(),BrepError>{
 let mut src=ops::make_box(k,[len,len,10.])?;
 let open=open_z_top(k,&mut src,5.)?;
 let w=len/2.-2.;
 let sk=Sketch::new(vec![Shape::Path{start:[-w,-3.+dc-tilt],segs:vec![Seg::Line([w,-3.+dc+tilt]),Seg::Line([w,8.]),Seg::Line([-w,8.])]}]);
 let cut=ops::extrude(k,&sk,&Frame{origin:[-w,0.,0.],u:[0.,1.,0.],v:[0.,0.,1.]},[1.,0.,0.],2.*w)?;
 let base=ops::copy_body(k,&src,1)?;
 let mut out=ops::boolean(k,ops::BoolMode::Difference,base,cut)?;
 let id=bubble(k,&mut src,b)?;
 bubble(k,&mut out,b)?;
 let floor=open_z_top(k,&mut out,-3.)?[0];
 for body in [&mut src,&mut out]{ops::place_frame(k,body,[far;3],if other{[0.,1.,0.]}else{[1.,0.,0.]},if other{[-1.,0.,0.]}else{[0.,1.,0.]})?;}
 let plane=matches!(out.face(floor)?.surface.as_ref().unwrap().kind(),SurfaceKind::Plane(_));
 let car=Carrier::read(k,&src,id)?;
 let pref=build_parent_ref(k,&src,id,car)?;
 let source=src.face(id)?;
 let d=source.uv_domain;
 let mut gap=0.;let mut loc=Point3::ZERO;
 for f in [0.05,0.95]{
 let uv=Point2::new(d.min().x+f*(d.max().x-d.min().x),d.mid().y);
 let pt=src.face(id)?.surface.as_ref().unwrap().evaluate_point(k,uv)?;
 let proj=surface_closest_point(k,out.face(floor)?.surface.as_ref().unwrap(),pt)?;
 eprintln!("CHECK {pt:?} {}",proj.closest.distance);let valid1=face_classify_uv(k,&mut src,id,uv)?;
 let valid2=face_classify_uv(k,&mut out,floor,proj.uvs[0])?;
 assert!(valid1==PointClassType::Face && valid2==PointClassType::Face);
 if proj.closest.distance>gap{gap=proj.closest.distance;loc=pt;}
 }
 let main=(other,far);
 let now=verify(k,&mut src,&open,&mut out,2.)?;
 let vol=crate::query::volume(k,&mut out,1e-9)?;
 let total=len*len*(10.+4.*b/9.);
 let frac=2.*w/len;
 let hand=total-4.*w*w*(8.+b*(1.-frac*frac/3.).powi(2));
 let actual=total-4.*w*w*(8.-dc);
 eprintln!("WEDGE\t{len}\t{dc:e}\t{tilt:e}\t{b:e}\t{plane}\t{}\t{loc:?}\t{gap}\t{main:?}\t{now:?}\t{vol}\t{actual}\t{hand}\t{pref:?}",car.is_some());
 Ok(())
}
#[test] fn review_cq3_wedge(){
 run_guarded(|k|{
 for other in [false,true]{for far in [0.,1e5,1e7]{for (tilt,b) in [(0.7,0.04),(0.,0.04),(0.7,0.)]{
 eprintln!("BEGIN wedge {other} {far} {tilt} {b}");
 if let Err(e)=wedge(k,40000.,0.62e-6,tilt*1e-6,b*1e-6,other,far){eprintln!("WEDGE_ERR {e:?}");}
 }}}
 Ok(())});
}
