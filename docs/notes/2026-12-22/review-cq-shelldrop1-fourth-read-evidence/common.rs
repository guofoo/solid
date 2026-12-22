use makepad_csg_brep::{curve::curve::Curve,nurbs::{b_spline_curve::BSplineCurve,knots::Side},primitive::api_primitives as prim};
fn install(b:&mut Body,f:FaceId,mut surf:Surface)->Result<(),BrepError>{
 let o=b.face(f)?.surface.as_ref().unwrap().owner();
 let _=surf.set_owner(o);
 surf.set_owner_zone_tol_3d(Some(b.face(f)?.tolerance));
 b.face_mut(f)?.surface=Some(surf);
 Ok(())
}
