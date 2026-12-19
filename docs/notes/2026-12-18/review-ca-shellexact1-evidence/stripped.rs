use makepad_csg_brep_model::{ops,query,profile::Frame,Body};
use makepad_csg_brep::{kernel::Kernel,topology::{edge,EdgeId,FaceId,brep::p1},math::Point3,surface::surface::SurfaceKind};
use makepad_csg_cad::{Sketch,Shape};
fn main(){std::thread::Builder::new().stack_size(1<<30).spawn(||{
 ops::set_promote_loft_planes(false);
 for (w,d,u,v,h,t,closed) in [(16.,8.,30.,15.,40.,2.,false),(32.,16.,60.,30.,80.,4.,false),(80.,40.,150.,75.,200.,20.,false),(32.,16.,60.,30.,80.,1.,false),(32.,16.,60.,30.,80.,4.,true),(20.,10.,80.,20.,60.,3.,false),(32.,32.,60.,60.,80.,4.,false),(26.,14.,70.,42.,95.,2.5,false)]{
 let mut k=ops::new_kernel();
 let sec=|y,w,d|(Sketch::new(vec![Shape::Rect{center:[0.;2],size:[w,d],corner:0.,chamfer:0.}]),Frame{origin:[0.,y,0.],u:[1.,0.,0.],v:[0.,0.,1.]});
 let body=ops::loft(&mut k,&[sec(0.,w,d),sec(h,u,v)],1).unwrap();
 let top=query::faces(&k,&mut body.clone()).unwrap().into_iter().find(|f|f.normal.is_some_and(|n|n[1]>0.99)).unwrap().id;
 let mut sh=ops::shell(&mut k,&body,t,&if closed{vec![]}else{vec![top]}).unwrap();
 let mut b=ops::copy_body(&mut k,&sh,1).unwrap();
 let uses:Vec<_>=b.edgeuses().iter().map(|(id,_)|id).collect();
 for id in uses{b.edgeuse_mut(id).unwrap().uv_trim_curve=None;}
 let mut count=0;let mut before=0;let mut after=0;let mut coarse=0f64;let mut dense=0f64;let mut worst=0f64;
 for f in p1::faces(&b,None).unwrap(){
 if matches!(b.face(f).unwrap().surface.as_ref().unwrap().kind(),SurfaceKind::Plane(_)){continue}
 let edges:Vec<_>=p1::edges(&b,None).unwrap().into_iter().filter(|&e|b.edge(e).unwrap().edgeuses.iter().any(|&eu|makepad_csg_brep::topology::edgeuse::p1::faceuse(&b,eu).unwrap().is_some_and(|fu|b.faceuse(fu).unwrap().face==Some(f)))).collect();
 for &e in &edges{before+=trim_gap(&k,&b,e,f).is_some() as usize;}
 makepad_csg_brep::mass::integrator::properties::face_area(&k,&mut b,f,1e-6).unwrap();
 for e in edges{
 count+=1;
 if let Some(a)=trim_gap(&k,&b,e,f){let z=audit_line(&k,&b,e,f).unwrap();coarse=coarse.max(a);dense=dense.max(z);worst=worst.max(z-a);after+=1}
 }
 }
 println!("raw {w}x{d} t{t} c{closed} {:.9} {count} {before} {after} {coarse:.9e} {dense:.9e} {worst:.9e}",0_f64);
 }
}).unwrap().join().unwrap()}
pub(crate) fn trim_gap(k: &Kernel, b: &Body, e: EdgeId, f: FaceId) -> Option<f64> {
    use makepad_csg_brep::math::Point2;
    use makepad_csg_brep::topology::edgeuse::p1 as eu1;

    let c3 = edge::curve(b, e).ok()??;
    let ivl3 = edge::interval(b, e).ok()?;
    let surf = b.face(f).ok()?.surface.as_ref()?;
    let (lo3, hi3) = (ivl3.min(), ivl3.max());
    if !(lo3.is_finite() && hi3.is_finite() && hi3 > lo3) {
        return None;
    }

    let p0 = c3.evaluate_point(k, lo3).ok()?;
    let p1 = c3.evaluate_point(k, hi3).ok()?;
    let ab = p1 - p0;
    let len2 = ab.dot(ab);
    let straight = len2 > 1e-24
        && (1..8).all(|i| {
            let t = lo3 + (hi3 - lo3) * i as f64 / 8.0;
            c3.evaluate_point(k, t).is_ok_and(|q| {
                let s = ((q - p0).dot(ab) / len2).clamp(0.0, 1.0);
                q.distance(p0 + ab * s) < 1e-12
            })
        });

    const N: usize = 64;
    let samples_3d: Vec<Point3> = if straight {
        Vec::new()
    } else {
        (0..=N)
            .map(|i| c3.evaluate_point(k, lo3 + (hi3 - lo3) * i as f64 / N as f64))
            .collect::<Result<Vec<_>, _>>()
            .ok()?
    };

    let dist_to_c3 = |ps: Point3| -> Option<f64> {
        if straight {
            let s = ((ps - p0).dot(ab) / len2).clamp(0.0, 1.0);
            return Some(ps.distance(p0 + ab * s));
        }
        let (best_i, _) = samples_3d
            .iter()
            .enumerate()
            .map(|(i, q)| (i, ps.distance(*q)))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let at = |j: usize| lo3 + (hi3 - lo3) * j as f64 / N as f64;
        let mut a = at(best_i.saturating_sub(1));
        let mut c = at((best_i + 1).min(N));
        for _ in 0..80 {
            if c - a <= 1e-14 * (1.0 + a.abs().max(c.abs())) {
                break;
            }
            let m1 = a + (c - a) * 0.381_966_011_250_105_1;
            let m2 = c - (c - a) * 0.381_966_011_250_105_1;
            let d1 = ps.distance(c3.evaluate_point(k, m1).ok()?);
            let d2 = ps.distance(c3.evaluate_point(k, m2).ok()?);
            if d1 <= d2 {
                c = m2;
            } else {
                a = m1;
            }
        }
        Some(ps.distance(c3.evaluate_point(k, 0.5 * (a + c)).ok()?))
    };

    let mut max_gap: Option<f64> = None;
    for &eu in &b.edge(e).ok()?.edgeuses {
        let Ok(Some(fu)) = eu1::faceuse(b, eu) else { continue };
        if b.faceuse(fu).ok()?.face != Some(f) {
            continue;
        }
        let Some(uvc) = b.edgeuse(eu).ok()?.uv_trim_curve.as_ref() else { continue };
        let uivl = uvc.natural_interval();
        let knots = uvc
            .knots(k, Some(&uivl))
            .map(|(ks, _)| ks)
            .ok()
            .filter(|ks| ks.len() >= 2)
            .unwrap_or_else(|| vec![uivl.min(), uivl.max()]);
        for pair in knots.windows(2) {
            let (a, b_end) = (pair[0], pair[1]);
            if !(b_end > a) {
                continue;
            }
            for frac in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let tu = a + (b_end - a) * frac;
                let uv = uvc.evaluate_point(k, tu).ok()?;
                let ps = surf.evaluate_point(k, Point2::new(uv.x, uv.y)).ok()?;
                let d = dist_to_c3(ps)?;
                if !d.is_finite() {
                    return None;
                }
                max_gap = Some(max_gap.map_or(d, |g| g.max(d)));
            }
        }
    }
    max_gap
}
pub fn audit_line(k:&Kernel,b:&Body,e:EdgeId,f:FaceId)->Option<f64>{
 use makepad_csg_brep::{topology::edgeuse::p1,math::Point2};
 let iv=edge::interval(b,e).unwrap();
 let c=edge::curve(b,e).unwrap().unwrap();
 let at=|u:f64|c.evaluate_point(k,iv.min()+(iv.max()-iv.min())*u).unwrap();
 let start=at(0.);
 let axis=at(1.)-start;
 let res=|q:Point3|{let w=q-start; q.distance(start+axis*(w.dot(axis)/axis.dot(axis)).clamp(0.,1.))};
 if (0..=512).any(|j|res(at(j as f64/512.))>1e-11){return None}
 let mut d:f64=-1.;
 for &eu in &b.edge(e).unwrap().edgeuses{
  let Some(fu)=p1::faceuse(b,eu).unwrap() else {continue};
  if b.faceuse(fu).unwrap().face!=Some(f){continue}
  let Some(t)=&b.edgeuse(eu).unwrap().uv_trim_curve else {continue};
  let domain=t.natural_interval();
  let (breaks,_)=t.knots(k,Some(&domain)).unwrap();
  for span in breaks.windows(2).filter(|p|p[0]<p[1]){
   for i in 0..=1024{
    let v=t.evaluate_point(k,span[0]+(span[1]-span[0])*i as f64/1024.).unwrap();
    let q=b.face(f).unwrap().surface.as_ref().unwrap().evaluate_point(k,Point2::new(v.x,v.y)).unwrap();
    d=d.max(res(q));
   }
  }
 }
 (d>=0.).then_some(d)
}
