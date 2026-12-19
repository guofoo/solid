use makepad_csg_brep::{surface::{surface::{Surface,StepSurface},surf_of_extrusion::SurfOfExtrusion,surf_of_revolution::SurfOfRevolution,offset_surface::OffsetSurface},curve::curve::Curve,nurbs::{b_spline_curve::BSplineCurve,crv_fit::p1::ParamMethod},math::Vec3};
fn interp(pts:&[Point3])->Curve{
 let ts:Vec<_>=(0..pts.len()).map(|i|i as f64/(pts.len()-1) as f64).collect();
 Curve::from(BSplineCurve::interpolate_points(pts,Some(&ts),3.min(pts.len()-1),None,None,false,ParamMethod::Centripetal).unwrap())
}
#[test]fn trim(){run(||{
 let k=new_kernel();
 for name in ["monotone","return","on","quarter"]{
 let f=|t:f64|match name{"return"=>0.5+(t-0.03125).powi(2)-0.0001,"on"=>0.5,_=>t};
 let curve=interp(&[0.,0.5,1.].map(|t|Point3::new(f(t),t,0.)));
 let knots=if name=="monotone"{vec![0.,0.49,1.]}else{vec![0.,0.5,1.]};let mut out=vec![];
 tess::collect_surface_knot_crossings(&k,&curve,&[0.,1.],&knots,&[],&mut out)?;
 println!("CB trim {name} crossing list {out:?} at 1/32 {:?} ",curve.evaluate_point(&k,0.03125)?)
 }Ok(())})}
#[test]fn profile(){run(||{
 let mut k=new_kernel();
 let pts:Vec<_>=(0..=128).map(|i|Point3::new(if i==59{10.2}else{10.},i as f64,0.)).collect();
 let crv=interp(&pts);
 let ck=crv.knots_with_status(&k,None)?.knots;
 let ex=Surface::from(SurfOfExtrusion::create_canonical(&k,crv.clone(),Vec3::new(0.,0.,20.))?);
 let rev=Surface::from(SurfOfRevolution::create_canonical(&k,crv,Point3::new(0.,0.,0.),Vec3::new(0.,1.,0.),false)?);
 let off=Surface::from(OffsetSurface::new(&k,0.01,ex.clone(),true,0)?);
 let mut cyl=ops::make_cylinder(&mut k,20.,40.)?;
 let side=brep::p1::faces(&cyl,None)?.into_iter().find(|&f| matches!(cyl.face(f).unwrap().surface.as_ref().unwrap().kind(),makepad_csg_brep::surface::surface::SurfaceKind::Cone(_))).unwrap();
 let simple=Surface::from(StepSurface::new(cyl.face(side)?.surface.as_ref().unwrap().clone(),true)?);
 let step=Surface::from(StepSurface::new(ex.clone(),true)?);
 for (kind,surf) in [("extrusion",ex),("revolution",rev),("offset",off),("simple-step",simple),("step-ex",step.clone()),("offset-step",Surface::from(OffsetSurface::new(&k,0.01,step,true,0)?))]{
 let pieces=tess::surface_uv_knots(&k,&surf);
 println!("CB {kind} profile {} -> {:?}",ck.len(),pieces.as_ref().map(|(u,v)|(u.len(),v.len(),u==&ck,v==&ck)));
 if let Some((u,v))=pieces{
 if u!=ck && v!=ck{continue}
 let along_u=u==ck;
 let ts=if along_u{&u}else{&v};
 let other=if along_u{&v}else{&u};let mid=(other[0]+other[other.len()-1])/2.;
 let mut angles=vec![];
 for span in ts.windows(2){for i in 0..=9{
 let t=span[0]+(span[1]-span[0])*(i as f64)/9.;
 let uv=if along_u{Point2::new(t,mid)}else{Point2::new(mid,t)};
 let (_,a,b)=surf.evaluate_1st_derivatives(&k,uv,false,false)?;
 let n=a.cross(b);angles.push(((n.y/n.length()).acos(),Some(true)))
 }}
 println!("CB {kind} samples {} verdict {:?}",angles.len(),ops::chamfer_radius_from_samples(&angles,2.));
 }}
 Ok(())})}
#[test]fn unknown(){run(||{
 let mut k=new_kernel(); let mut b=prism(&mut k,128,&[(0.04,64.,3.)],false)?;
 let e=long(&k,&b)[0];
 for f in brep::p1::faces(&b,None)?{
 let s=b.face(f)?.surface.as_ref().unwrap().clone();
 if !tess::is_simple_surface(&k,&s){b.face_mut(f)?.surface=Some(Surface::from(StepSurface::new(s,true)?))}
 }
 assert!(matches!(tess::edge_dihedral_angle_samples(&k,&mut b,e)?,tess::EdgeAngle::Unknown));
 let ch=ops::chamfer(&mut k,&mut b,&[e],2.);
 println!("CB unknown {ch:?}");assert!(ch.is_err_and(|e|e.to_string().contains("angle stays the same")));
 Ok(())})}
#[test] fn large(){run(||{
 let mut k=new_kernel();
 let bumps:Vec<_>=(1..=64).map(|i|(0.04,16.*i as f64,3.)).collect();
 let mut b=prism(&mut k,1040,&bumps,false)?;
 let e=long(&k,&b)[0];
 let n=edge::curve(&b,e)?.unwrap().knots_with_status(&k,None)?.knots.len();
 let count=match tess::edge_dihedral_angle_samples(&k,&mut b,e)?{tess::EdgeAngle::Known(a)=>a.len(),_=>0};
 println!("CB large knots {n} samples {count} result {:?}",ops::chamfer(&mut k,&mut b,&[e],2.));Ok(())})}
#[test]fn near_knot(){
 let k=new_kernel();
 let crv=interp(&[0.,0.5,1.].map(|t|Point3::new(0.5+6e-12*(t-0.125),t,0.)));
 let mut out=vec![];
 println!("near knot {:?}",tess::collect_surface_knot_crossings(&k,&crv,&[0.,1.],&[0.,0.5,1.],&[],&mut out));
}
#[test] fn limits(){run(||{
 for (ty,tilt) in [("cylinder",0.000505_f64),("pole",30.),("cone",75.)]{
 let mut k=new_kernel();
 let mut base=match ty{"pole"=>ops::make_sphere(&mut k,20.)?,"cone"=>ops::make_cone(&mut k,20.,0.,40.)?,_=>ops::make_cylinder(&mut k,20.,40.)?};
 let mut cutter=ops::make_box(&mut k,[160.,100.,160.])?;
 let (s,c)=tilt.to_radians().sin_cos();
 let h=match ty{"pole"=>10.,"cone"=>20.*c,_=>0.};
 if ty=="cylinder"{ops::place(&mut k,&mut base,[0.;3],[0.,11.25,0.])?}
 let (n,rot)=if ty=="pole"{([0.,c,s],[tilt,0.,0.])}else{([s,c,0.],[0.,0.,-tilt])};
 ops::place(&mut k,&mut cutter,n.map(|v|v*(50.+h)),rot)?;
 let mut b=match ops::boolean(&mut k,BoolMode::Difference,base,cutter){Ok(b)=>b,Err(e)=>{println!("CB {ty} error {e}");continue}};
 let ids=pick_raw(&k,&b,|[x,y,z]|(x*n[0]+y*n[1]+z*n[2]-h).abs()<1e-5&&y> -19.);
 for &e in &ids{
 let v=match tess::edge_dihedral_angle_samples(&k,&mut b,e)?{tess::EdgeAngle::Known(a)=>format!("known {} {:?}",a.len(),ops::chamfer_radius_from_samples(&a,2.)),tess::EdgeAngle::Unknown=>"unknown".to_owned(),_=>"unclassified".to_owned()};
 let a=angle_range(&k,&mut b,e,17)?.unwrap();let d=angle_range(&k,&mut b,e,8193)?.unwrap();
 println!("CB {ty} {v} ends {:?} angles {:.10}..{:.10} 17 {:.10} dense {:.10}",raw_ends(&k,&b,e),a.0,a.1,a.1-a.0,d.1-d.0);
 }
 if !ids.is_empty(){let ch=ops::chamfer(&mut k,&mut b,&ids[..if ty=="cone"{1}else{ids.len()}],2.);
 println!("CB {ty} {ch:?} result {:.9}",vol(&k,&mut b));
 if ch.is_ok(){for e in brep::p1::edges(&b,None)?{println!("CB {ty} mid {:?}",raw_mid(&k,&b,e))}}}
 } Ok(())})}
#[test]fn extra(){run(||{
 use makepad_csg_brep::nurbs::b_spline_curve::CanonicalData;
 let k=new_kernel();
 let knots=[0.,0.5,0.50002,0.50004,0.50006,0.50008,1.];
 let full=[0.,0.,0.,0.,0.5,0.50002,0.50004,0.50006,0.50008,1.,1.,1.,1.];
 let pts:Vec<_>=(0..9).map(|i|Point3::new(if i==4{10.0005}else{10.},full[i+1..i+4].iter().sum::<f64>()*100./3.,0.)).collect();
 let crv=Curve::from(BSplineCurve::create_canonical(&CanonicalData{dim:3,degree:3,control_points:&pts,weights:None,knots:&knots,knot_multiplicities:&[4,1,1,1,1,1,4],form:Default::default(),knot_type:Default::default(),trim:None})?);
 let ex=Surface::from(SurfOfExtrusion::create_canonical(&k,crv,Vec3::new(0.,0.,20.))?);
 let trim=interp(&[0.,0.5,1.].map(|t:f64|Point3::new(0.5+0.4*(t-0.03125).powi(2),t,0.)));
 let (u,v)=tess::surface_uv_knots(&k,&ex).unwrap();
 let mut out=vec![];
 tess::collect_surface_knot_crossings(&k,&trim,&[0.,1.],&u,&v,&mut out)?;
 println!("CB return U {u:?} V {v:?} crossings {out:?}");
 for n in [16,8192]{
 let (mut lo,mut hi)=(180_f64,0_f64);
 for i in 0..=n{
 let pt=trim.evaluate_point(&k,i as f64/n as f64)?;
 let (_,a,b)=ex.evaluate_1st_derivatives(&k,Point2::new(pt.x,pt.y),false,false)?;
 let v=a.cross(b);let angle=(v.y/v.length()).acos().to_degrees();lo=lo.min(angle);hi=hi.max(angle);
 }println!("CB return {n} {lo:.8}..{hi:.8}")}
 for w in [31_f64,40.,46.]{
 let pts=[Point3::new(0.,0.,0.),Point3::new(1./3.,0.,0.),Point3::new(2./3.,0.000015,0.),Point3::new(1.,0.000015,0.)];
 let Ok(raw)=BSplineCurve::create_canonical(&CanonicalData{dim:3,degree:3,control_points:&pts,weights:Some(&[0.001,0.001*w,0.001*w*w,0.001*w*w*w]),knots:&[0.,1.],knot_multiplicities:&[4,4],form:Default::default(),knot_type:Default::default(),trim:None}) else{println!("CB weight {w} unsupported");continue};let crv=Curve::from(raw);
 for n in [16,8192]{
 let mut hi=0_f64;
 for i in 0..=n{let a=crv.evaluate(&k,i as f64/n as f64,1,false,true)?[1];hi=hi.max(a.y.atan2(a.x).abs().to_degrees())}
 println!("CB weight {w} {n} max {hi:.10}")
 }}
 Ok(())})}
