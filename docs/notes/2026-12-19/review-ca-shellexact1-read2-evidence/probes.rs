use makepad_csg_brep_model::{ops,Body,tess};
use makepad_csg_brep::{kernel::Kernel,math::{Point2,Point3,Vec3},topology::{edge,EdgeId,FaceId,brep::{p1,p2},edgeuse::p1 as eu},nurbs::{b_spline_curve::{BSplineCurve,CanonicalData},b_spline_surface::{BSplineSurface,CanonicalSurfaceData}},curve::curve::Curve,surface::surface::{Surface,SurfaceKind},geom::{attribute::ObjectKey,object::ObjectRef,axis2_placement::Axis2Placement}};
use std::f64::consts::PI;
thread_local!{static CALLS:std::cell::Cell<usize>=std::cell::Cell::new(0);}
include!("oldgap.rs");
include!("newgap.rs");
fn num()->usize{CALLS.with(|x|x.replace(0))}
fn curve(dim:u64,deg:usize,cp:&[Point3],knots:&[f64],weights:Option<&[f64]>)->Curve{
 let mut mult=vec![deg;knots.len()]; mult[0]+=1;*mult.last_mut().unwrap()+=1;
 Curve::from(BSplineCurve::create_canonical(&CanonicalData{dim,degree:deg,control_points:cp,knots,knot_multiplicities:&mult,weights,form:Default::default(),knot_type:Default::default(),trim:None}).unwrap())
}
fn uv(q:Point3)->Point3{Point3::new((q.y+41.)/82.,(q.z+21.)/42.,0.)}
fn pair(b:&mut Body,e:EdgeId,f:FaceId,c:Curve,t:Curve){
 let edge=b.edge_mut(e).unwrap();edge.interval=c.natural_interval();edge.curve=Some(c);
 for id in b.edge(e).unwrap().edgeuses.clone(){if eu::faceuse(b,id).unwrap().is_some_and(|fu|b.faceuse(fu).unwrap().face==Some(f)){b.edgeuse_mut(id).unwrap().uv_trim_curve=Some(t.clone())}}
}
fn read(k:&Kernel,b:&Body,e:EdgeId,f:FaceId,label:&str,dist:impl Fn(Point3)->f64){
 num();let old=oldgap(k,b,e,f);let c1=num();let new=newgap(k,b,e,f);let c2=num();
 let mut mx=0f64;let mut at5=0f64;let mut n=0;let mut invalid=0;
 let sf=b.face(f).unwrap().surface.as_ref().unwrap();
 for &id in &b.edge(e).unwrap().edgeuses{
 if !eu::faceuse(b,id).unwrap().is_some_and(|fu|b.faceuse(fu).unwrap().face==Some(f)){continue}
 let Some(tr)=b.edgeuse(id).unwrap().uv_trim_curve.as_ref() else {continue};
 let dom=tr.natural_interval();let (knots,_)=tr.knots(k,Some(&dom)).unwrap();
 for v in knots.windows(2).filter(|p|p[0]<p[1]){n+=1;
 for i in 0..=2048{
 let u=tr.evaluate_point(k,v[0]+(v[1]-v[0])*(i as f64/2048.)).unwrap();
 let Ok(pt)=sf.evaluate_point(k,Point2::new(u.x,u.y)) else {invalid+=1;continue};
 let d=dist(pt);mx=mx.max(d);if i%512==0{at5=at5.max(d);}
 }}
 }
 let c=edge::curve(b,e).unwrap().unwrap();let r=edge::interval(b,e).unwrap();
 let chord=c.evaluate_point(k,r.min()).unwrap().distance(c.evaluate_point(k,r.max()).unwrap());
 println!("{label} ends={chord:.7e} old={old:?} new={new:?} at5={at5:.8e} dense={mx:.8e} spans={n} invalid={invalid} counts={c1}/{c2}");
}
fn work(){
 let mut k=ops::new_kernel();
 let stock=ops::make_box(&mut k,[40.,80.,40.]).unwrap();
 let mut b=ops::hole(&mut k,stock,makepad_csg_graph::HoleKind::Simple,4.,Some(5.),&[[20.,0.,0.]],[-1.,0.,0.]).unwrap();
 let f=p1::faces(&b,None).unwrap().into_iter().find(|&f|tess::face_kind(&k,&mut b,f).unwrap().1.is_some_and(|n|n[0]>0.99)).unwrap();
 let s=BSplineSurface::create_canonical(&CanonicalSurfaceData{u_degree:1,v_degree:1,control_points:&[Point3::new(20.,-41.,-21.),Point3::new(20.,-41.,21.),Point3::new(20.,41.,-21.),Point3::new(20.,41.,21.)],weights:None,u_knots:&[0.,1.],v_knots:&[0.,1.],u_multiplicities:&[2,2],v_multiplicities:&[2,2],form:Default::default(),knot_type:Default::default(),uv_domain:None}).unwrap();
 let mut state=p2::ArenaNotifyState::new(&b);
 p2::replace_surface(&k,&mut b,&mut state.env(None),f,Surface::from(s),ObjectRef{type_code:0,key:ObjectKey(0)},p2::OldSurface::Delete,true).unwrap();
 let e=p1::edges(&b,None).unwrap().into_iter().find(|&e|{let c=edge::curve(&b,e).unwrap().unwrap();let r=edge::interval(&b,e).unwrap();let a=c.evaluate_point(&k,r.min()).unwrap();(a.x-20.).abs()<1e-8&&a.distance(c.evaluate_point(&k,r.max()).unwrap())<1e-8}).unwrap();
 makepad_csg_brep_model::query::volume_area(&k,&mut b,1e-9).unwrap();
 let orig=b.edge(e).unwrap().curve.clone().unwrap();
 let circle=|p:Point3|(p.x-20.).hypot(p.y.hypot(p.z)-2.);
 for deg in [0f64,17.,90.,179.,271.]{
 let mut c=orig.clone();let t=deg.to_radians();let mut m=Axis2Placement::default();
 m.set_canonical(Vec3::new(0.,0.,0.),Vec3::new(1.,0.,0.),Vec3::new(0.,-t.sin(),t.cos())).unwrap();
 c.transform(&k,&m,None).unwrap();b.edge_mut(e).unwrap().curve=Some(c);
 read(&k,&b,e,f,&format!("phase{deg}"),circle);
 }
 for (label,start,total,rz) in [("half1",0.,PI,2.),("half2",PI,PI,2.),("nano",0.,2.*PI-2.*(1e-9_f64/4.).asin(),2.),("micro",0.,2.*PI-2.*(1e-6_f64/4.).asin(),2.),("milli",0.,2.*PI-2.*(1e-3_f64/4.).asin(),2.),("ellipse",0.,2.*PI,3.)]{
 let mut cp=vec![];let mut w=vec![];let mut knots=vec![0.];
 let ps=|a:f64,w:f64|Point3::new(20.,2.*a.cos()/w,rz*a.sin()/w);
 cp.push(ps(start,1.));w.push(1.);
 for i in 0..5{let end=if i==4{total}else{(total-0.035)*(i+1) as f64/4.};
 let a=*knots.last().unwrap();let wt=((end-a)/2.).cos();
 cp.extend([ps(start+(a+end)/2.,wt),ps(start+end,1.)]);w.extend([wt,1.]);knots.push(end);}
 let tr:Vec<_>=cp.iter().copied().map(uv).collect();pair(&mut b,e,f,curve(3,2,&cp,&knots,Some(&w)),curve(2,2,&tr,&knots,Some(&w)));
 let reference=|p:Point3|{
 let mut a=(p.z/rz).atan2(p.y/2.);
 for _ in 0..5{let (sn,cs)=a.sin_cos();let d=ps(a,1.)-p;let tan=Vec3::new(0.,-2.*sn,rz*cs);a-=d.dot(tan)/(tan.dot(tan)-2.*cs*d.y-rz*sn*d.z);}
 let near=p.distance(cp[0]).min(p.distance(*cp.last().unwrap()));
 if (a-start).rem_euclid(2.*PI)<=total {near.min(p.distance(ps(a,1.)))}else{near}};
 read(&k,&b,e,f,label,reference);
 if label=="milli"{
 let offset=Vec3::new(1e-6*0.19_f64.cos()/82.,1e-6*0.19_f64.sin()/42.,0.);
 let tr:Vec<_>=tr.into_iter().map(|u|u+offset).collect();
 pair(&mut b,e,f,curve(3,2,&cp,&knots,Some(&w)),curve(2,2,&tr,&knots,Some(&w)));
 read(&k,&b,e,f,"milli-plus",reference);
 let mut tr:Vec<_>=cp.iter().copied().map(uv).collect();
 tr[1]+=offset*2.;
 pair(&mut b,e,f,curve(3,2,&cp,&knots,Some(&w)),curve(2,2,&tr,&knots,Some(&w)));
 read(&k,&b,e,f,"milli-lobe",reference);
 }
 }
 extra(&mut k,&mut b,e,f);
}
fn main(){std::thread::Builder::new().stack_size(1<<30).spawn(work).unwrap().join().unwrap()}
fn extra(k:&mut Kernel,b:&mut Body,e:EdgeId,f:FaceId){
 let dist=|q:Point3,pts:&[Point3]|pts.windows(2).map(|p|{let d=p[1]-p[0];q.distance(p[0]+d*((q-p[0]).dot(d)/d.dot(d)).clamp(0.,1.))}).fold(f64::INFINITY,f64::min);
 let line=|y,z|Point3::new(20.,y,z);
 let cp=[line(-10.,0.),line(10.,0.),line(10.,0.001),line(-10.,0.001)];
 let knots=[0.,0.35,0.374,1.];
 let tr:Vec<_>=cp.iter().copied().map(uv).collect();
 pair(b,e,f,curve(3,1,&cp,&knots,None),curve(2,1,&tr,&knots,None));
 read(k,b,e,f,"return",|q|dist(q,&cp));
 let knots=[0.,0.43,0.49,0.51,0.57,1.];
 let cp=[line(-8.,0.),line(-1.12,0.),line(-0.16,0.00001),line(0.16,0.),line(1.12,0.),line(8.,0.)];
 pair(b,e,f,curve(3,1,&cp,&knots,None),curve(2,1,&[uv(cp[0]),uv(cp[5])],&[0.,1.],None));
 read(k,b,e,f,"between",|q|dist(q,&cp));
 let cp=[line(0.,0.),line(0.0000625,0.000001),line(0.000125,0.),line(0.001,0.)];
 let uvcp=[uv(cp[0]),uv(line(0.0000625,0.)),uv(cp[3])];
 pair(b,e,f,curve(3,1,&cp,&[0.,0.0625,0.125,1.],None),curve(2,1,&uvcp,&[0.,0.0625,1.],None));
 read(k,b,e,f,"straight-test",|q|dist(q,&cp));
 let mut cyl=ops::make_cylinder(k,10.,20.).unwrap();
 makepad_csg_brep_model::query::volume_area(k,&mut cyl,1e-9).unwrap();
 let f=p1::faces(&cyl,None).unwrap().into_iter().find(|&f|!matches!(cyl.face(f).unwrap().surface.as_ref().unwrap().kind(),SurfaceKind::Plane(_))).unwrap();
 let dom=cyl.face(f).unwrap().uv_domain;
 for e in p1::edges(&cyl,None).unwrap(){
 let c=edge::curve(&cyl,e).unwrap().unwrap();let r=edge::interval(&cyl,e).unwrap();
 let a=c.evaluate_point(k,r.min()).unwrap();if a.distance(c.evaluate_point(k,r.max()).unwrap())>1e-7{continue}
 let Some(id)=cyl.edge(e).unwrap().edgeuses.iter().copied().find(|&id|eu::faceuse(&cyl,id).unwrap().is_some_and(|fu|cyl.faceuse(fu).unwrap().face==Some(f)))else{continue};
 let Some(tr)=cyl.edgeuse(id).unwrap().uv_trim_curve.as_ref() else {continue};
 let iv=tr.natural_interval();let mut p=tr.evaluate_point(k,iv.min()).unwrap();let mut q=tr.evaluate_point(k,iv.max()).unwrap();
 println!("periodic uv {p:?} {q:?} domain {dom:?}");
 let d=q-p;p+=d*0.125;q+=d*0.125;
 cyl.edgeuse_mut(id).unwrap().uv_trim_curve=Some(curve(2,1,&[p,q],&[0.,1.],None));
 read(k,&cyl,e,f,"seam",|p|(p.y-a.y).hypot(p.x.hypot(p.z)-10.));
 }
}
