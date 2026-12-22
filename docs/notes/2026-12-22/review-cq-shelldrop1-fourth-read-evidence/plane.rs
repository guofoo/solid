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
 let main=verify_main(k,&mut src,&open,&mut out,2.)?;
 let now=verify(k,&mut src,&open,&mut out,2.)?;
 eprintln!("PLANE\t{len}\t{dc}\t{tilt}\t{bend}\t{pt:?}\t{vad:?}\t{vad2:?}\t{}\t{}\t{pref:?}\t{main:?}\t{now:?}",proj.closest.distance,car.is_some());
} Ok(())
});
}
