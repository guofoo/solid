thread_local!{static CALLS:std::cell::Cell<usize>=std::cell::Cell::new(0);}
pub(crate) fn costs(k:&Kernel,b:&Body,e:EdgeId,f:FaceId,real:Option<f64>){
 use makepad_csg_brep::math::Point2;
 use makepad_csg_brep::topology::edgeuse::p1 as eu;
 let reset=||CALLS.with(|x|x.replace(0));
 reset();let x=oldgap(k,b,e,f);let a=reset();let y=newgap(k,b,e,f);let z=reset();
 assert_eq!(y,real);
 eprintln!("COST {} {} {a} {z} {x:?} {y:?}",e.index(),f.index());
 let c=edge::curve(b,e).unwrap().unwrap();let r=edge::interval(b,e).unwrap();
 let at=|u:f64|c.evaluate_point(k,r.min()+(r.max()-r.min())*u).unwrap();
 let split=std::env::var("CASE").ok().as_deref()==Some("split");
 let closed=at(0.).distance(at(1.))<=1e-7;
 if !closed && (!split || (at(0.).distance(at(1.))-4.).abs()>1e-6){return}
 let bound=|t:f64| if closed { t.rem_euclid(1.) }else{ t.clamp(0.,1.) };
 let points:Vec<_>=(0..256).map(|j|at(j as f64/256.)).collect();
 let sf=b.face(f).unwrap().surface.as_ref().unwrap();
 let mut dense=0f64;let mut at5=0f64;let mut spans=0;
 for &id in &b.edge(e).unwrap().edgeuses{
 if !eu::faceuse(b,id).unwrap().is_some_and(|fu|b.faceuse(fu).unwrap().face==Some(f)){continue}
 let Some(tr)=b.edgeuse(id).unwrap().uv_trim_curve.as_ref() else {continue};
 let dom=tr.natural_interval();let (knots,_)=tr.knots(k,Some(&dom)).unwrap();
 for v in knots.windows(2).filter(|p|p[0]<p[1]){spans+=1;
 for i in 0..=2048{
 let u=tr.evaluate_point(k,v[0]+(v[1]-v[0])*(i as f64/2048.)).unwrap();
 let p=sf.evaluate_point(k,Point2::new(u.x,u.y)).unwrap();
 let j=points.iter().enumerate().min_by(|(_,s),(_,t)|p.distance(**s).total_cmp(&p.distance(**t))).unwrap().0;
 let mut t=j as f64/256.;let mut d=p.distance(at(0.)).min(p.distance(at(1.)));
 for _ in 0..6 {
 let q=at(t);d=d.min(p.distance(q));let h=1e-6;
 let tang=(at(bound(t+h))-at(bound(t-h)))*(0.5/h);
 let step=(p-q).dot(tang)/tang.dot(tang);
 t=bound(t+step);if step.abs()<1e-16{break}
 }
 dense=dense.max(d);if i%512==0{at5=at5.max(d);}
 }}
 }
 eprintln!("DENSE {} {} {spans} {at5:e} {dense:e}",e.index(),f.index());
}
