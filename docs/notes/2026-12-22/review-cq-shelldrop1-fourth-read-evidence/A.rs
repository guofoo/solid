#[test] fn shallow_floor(){
use makepad_csg_brep::nurbs::b_spline_surface::{BSplineSurface,CanonicalSurfaceData};
run_guarded(|k|{
for (top,fall) in [(0.970e-6,3.8e-9),(1.002e-6,3.8e-9),(1.003e-6,4.4e-9),(1.015e-6,4.4e-9)] {
 eprintln!("BEGIN shallow {top} {fall}");
 let mut src=ops::make_box(k,[800.,800.,10.])?;
 let open=open_z_top(k,&mut src,5.)?;
 let mut out=ops::shell(k,&src,2.,&open)?;
 let id=open_z_top(k,&mut out,-3.)?[0];
 let d=out.face(id)?.uv_domain;
 let (lo,hi)=(d.min(),d.max());
 let (o,u,v)=out.face(id)?.surface.as_ref().unwrap().evaluate_1st_derivatives(k,lo,false,false)?;
 let mut cp=vec![];
 for i in 0..3{for j in 0..2{
 let mut p=o+u*((hi.x-lo.x)*i as f64/2.)+v*((hi.y-lo.y)*j as f64);
 p.z+=top-if i==1{2.*fall}else{0.};
 cp.push(p);
 }}
 let surface=BSplineSurface::create_canonical(&CanonicalSurfaceData{
 u_degree:2,v_degree:1,control_points:&cp,weights:None,u_knots:&[lo.x,hi.x],v_knots:&[lo.y,hi.y],u_multiplicities:&[3,3],v_multiplicities:&[2,2],form:Default::default(),knot_type:Default::default(),uv_domain:None})?;
 install(&mut out,id,Surface::from(surface))?;
 let car=Carrier::read(k,&out,id)?;
 let s=out.face(id)?.surface.as_ref().unwrap();
 let mid=s.evaluate_point(k,d.mid())?.z+3.;
 let edge=s.evaluate_point(k,Point2::new(lo.x+0.01*(hi.x-lo.x),d.mid().y))?.z+3.;
 let ok=verify(k,&mut src,&open,&mut out,2.)?.is_none();
 eprintln!("FLAT\t{top:e}\t{fall:e}\t{mid:e}\t{edge:e}\t{:?}\t{ok}",car.map(|q|q.kind));
}Ok(())});}
