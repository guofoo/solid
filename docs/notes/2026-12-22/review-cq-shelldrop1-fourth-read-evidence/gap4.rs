use makepad_csg_brep::{geom::{extent2d::Extent2d,vector2d::Vec2},surface::plane::Plane};
#[test]fn gap(){run_guarded(|k|{
 for j in 1..=40{
 eprintln!("BEGIN rotate {j}");
 let mut raw=ops::make_box(k,[40.,40.,10.])?;let open:Vec<FaceId>=vec![];
 let base=open_z_top(k,&mut raw,-5.)?[0];
 let cut=ops::make_box(k,[36.,36.,6.])?;let copy=ops::copy_body(k,&raw,1)?;let mut hollow=ops::boolean(k,ops::BoolMode::Difference,copy,cut)?;let floor=open_z_top(k,&mut hollow,-3.)?[0];
 biquadratic_floor(k,&mut hollow,floor,0.999990e-6,0.)?;
 let mut src=raw;let mut out=hollow;
 let a=(j as f64*17.34531).to_radians();
 for b in [&mut src,&mut out]{ops::place(k,b,[0.;3],[0.,-a.to_degrees(),0.])?;}
 let d=src.face(base)?.uv_domain;let s=src.face(base)?.surface.as_ref().unwrap();
 let (p,u,v)=s.evaluate_1st_derivatives(k,d.mid(),false,false)?;
 let u=u.unitize()?;let v=v.unitize()?;
 eprintln!("TURN {j} {p:?} {u:?} {v:?}");
 for x in [0.,1e4,5e4,6e4,7e4,8e4,9e4,1e5,1.2e5,1.4e5,1.6e5,1.8e5,2e5,5e5,1e6,1e7,1e8,5e8]{
 eprintln!("BEGIN gap {x} {j}");
 let (i,h)=if u.y.abs()<0.5{(x,0.)}else{(0.,x)};
 let dom=Extent2d::from_bounds(i-20.,h-20.,i+20.,h+20.);
 let o=p-u*i-v*h;
 let pl=Plane::new(o,u,v,Vec2::new(1.,1.),&dom);
 let xx=pl.position().x_axis();let yy=pl.position().y_axis();
 install(&mut src,base,Surface::from(pl))?;src.face_mut(base)?.uv_domain=dom;
 face::p1::remove_uv_trim_curves(&mut src,base)?;
 if let Err(e)=face::p3::create_uv_trim_curves(k,&mut src,base,false,None){eprintln!("TRIMERR {x} {j} {e:?}");continue;}
 let pc=Carrier::read(k,&src,base)?.unwrap();
 let q=out.face(floor)?.surface.as_ref().unwrap().evaluate_point(k,out.face(floor)?.uv_domain.mid())?;
 let pref=build_parent_ref(k,&src,base,Some(pc))?.unwrap();
 let mid=face_point_normal(k,&out,floor,out.face(floor)?.uv_domain.mid(),if crate::tess::material_use(&out,floor)?.1{1.}else{-1.})?.unwrap();
 let direct=matches_parent_bounded(k,&out,floor,mid,pref,2.)?;
 let class=face_classify_uv(k,&mut src,base,dom.mid());
 let mut maxerr=0f64;
 let mut peak=None;
 for ti in -20..=20{
    let xx=ti as f64*0.831221;
    let pos=q+v*xx;
    let foot=src.face(base)?.surface.as_ref().unwrap().evaluate_point(k,Point2::new(i,h+xx))?;
    let e=(pos-foot).dot(pc.axis).abs()-2.;
    if e>maxerr{maxerr=e;peak=Some((ti,pos,foot));}
 }
 eprintln!("SAMPLE\t{x}\t{j}\t{class:?}\t{maxerr:e}\t{peak:?}");
 let res=verify(k,&mut src,&open,&mut out,2.);
 let mut r=vec![];for b in [o,xx,yy,q,pc.origin]{r.extend([b.x,b.y,b.z]);}
 eprintln!("GAP\t{x}\t{j}\t{r:?}\t{direct}\t{res:?}");
 }}Ok(())});}
