//! Review BY's probes (not part of the branch): printed rows, compared between the branch's
//! facade and main's facade by the reviewer. Run with --nocapture --test-threads=1.
use makepad_csg_brep::math::{Point2, Point3};
use makepad_csg_brep::nurbs::b_spline_surface_n_lib::p2::OrientType;
use makepad_csg_brep::topology::edgeuse::p1 as eu;
use makepad_csg_brep::topology::edgeuse::p3 as eu3;
use makepad_csg_brep::topology::{brep, edge, EdgeId, FaceId};
use makepad_csg_brep_model::ops::{self, Body, BoolMode};
use makepad_csg_brep_model::profile::Frame;
use makepad_csg_brep_model::{guarded, new_kernel, query, stack_size, tess, BrepError, CancelToken};
use makepad_csg_cad::{Shape, Sketch};
use makepad_csg_brep::kernel::Kernel;

fn run(f: impl FnOnce() -> Result<(), BrepError> + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(stack_size())
        .spawn(move || guarded(stack_size(), &CancelToken::new(), None, f).unwrap())
        .unwrap()
        .join()
        .unwrap();
}

fn row(name: &str, val: String) {
    println!("ROW\t{name}\t{val}");
}

fn vol(k: &Kernel, b: &mut Body) -> f64 {
    query::volume_area(k, b, 1e-9).map(|v| v.0).unwrap_or(f64::NAN)
}

/// Edge midpoint from the raw curve (no trim curves made).
fn raw_mid(k: &Kernel, b: &Body, e: EdgeId) -> Option<[f64; 3]> {
    let ivl = b.edge(e).ok()?.interval;
    let c = edge::curve(b, e).ok()??;
    let p = c.evaluate_point(k, ivl.mid()).ok()?;
    Some([p.x, p.y, p.z])
}
fn raw_ends(k: &Kernel, b: &Body, e: EdgeId) -> Option<([f64; 3], [f64; 3])> {
    let ivl = b.edge(e).ok()?.interval;
    let c = edge::curve(b, e).ok()??;
    let p = c.evaluate_point(k, ivl.min()).ok()?;
    let q = c.evaluate_point(k, ivl.max()).ok()?;
    Some(([p.x, p.y, p.z], [q.x, q.y, q.z]))
}

fn pick_raw(k: &Kernel, b: &Body, pred: impl Fn([f64; 3]) -> bool) -> Vec<EdgeId> {
    brep::p1::edges(b, None)
        .unwrap()
        .into_iter()
        .filter(|&e| raw_mid(k, b, e).map_or(false, |m| pred(m)))
        .collect()
}

fn near(a: [f64; 3], b: [f64; 3], tol: f64) -> bool {
    (a[0] - b[0]).abs() < tol && (a[1] - b[1]).abs() < tol && (a[2] - b[2]).abs() < tol
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// A copy of the branch's sampler with a free number of samples; also returns the largest gap
/// between the edge's own point at t and the two faces' points through their trims.
fn angle_range(k: &Kernel, b: &mut Body, e: EdgeId, samples: usize) -> Result<Option<(f64, f64, bool, f64, Vec<[f64; 3]>)>, BrepError> {
    let uses = edge::edgeuses(b, e, None, None)?;
    let mut loop_uses = Vec::new();
    for u in uses {
        if !eu::is_loop_edgeuse(b, u)? {
            continue;
        }
        let Some(f) = eu::face(b, u)? else { continue };
        if eu::faceuse(b, u)? == Some(tess::material_use(b, f)?.0) && !loop_uses.iter().any(|&(_, p): &(_, FaceId)| p == f) {
            loop_uses.push((u, f));
        }
    }
    if loop_uses.len() != 2 {
        return Ok(None);
    }
    let interval = b.edge(e)?.interval;
    let Some(curve) = edge::curve(b, e)?.cloned() else { return Ok(None) };
    let mut trims = Vec::new();
    for &(u, f) in &loop_uses {
        eu3::get_or_create_uv_trim_curve(k, b, u, false, false, true)?;
        let Some(trim) = eu::uv_trim_curve(b, u)?.0.cloned() else { return Ok(None) };
        let same = !matches!(eu::orientation(b, u)?, OrientType::Opposite);
        trims.push((f, trim, same));
    }
    let (f1, trim1, same1) = (trims[0].0, trims[0].1.clone(), trims[0].2);
    let (f2, trim2) = (trims[1].0, trims[1].1.clone());
    let (mut lo, mut hi, mut first, mut mixed, mut gap) = (f64::INFINITY, f64::NEG_INFINITY, None, false, 0.0f64);
    let mut pts = Vec::new();
    for i in 0..samples {
        let t = interval.min() + (interval.max() - interval.min()) * i as f64 / (samples - 1) as f64;
        let q1 = trim1.evaluate_point(k, trim1.natural_interval().clamp_value(t))?;
        let q2 = trim2.evaluate_point(k, trim2.natural_interval().clamp_value(t))?;
        let s1 = b.face(f1)?.surface.as_ref().unwrap().evaluate_1st_derivatives(k, Point2::new(q1.x, q1.y), false, false)?.0;
        let s2 = b.face(f2)?.surface.as_ref().unwrap().evaluate_1st_derivatives(k, Point2::new(q2.x, q2.y), false, false)?.0;
        let c: Point3 = curve.evaluate_point(k, t)?;
        gap = gap.max(s1.distance(c)).max(s2.distance(c));
        pts.push([c.x, c.y, c.z]);
        let n1 = tess::oriented_normal(k, b, f1, Point2::new(q1.x, q1.y))?;
        let n2 = tess::oriented_normal(k, b, f2, Point2::new(q2.x, q2.y))?;
        let cos = (n1.dot(n2) / (n1.length() * n2.length())).clamp(-1.0, 1.0);
        let ext = cos.acos();
        let a = std::f64::consts::PI - ext;
        lo = lo.min(a);
        hi = hi.max(a);
        if ext > 1e-6 {
            let ev = curve.evaluate(k, t, 1, false, true)?;
            if let Some(&tg) = ev.get(1) {
                let dir = if same1 { tg } else { -tg };
                let convex = dir.cross(n1).dot(n2) < 0.0;
                if let Some(p) = first {
                    if p != convex {
                        mixed = true;
                    }
                } else {
                    first = Some(convex);
                }
            }
        }
    }
    Ok(Some((lo.to_degrees(), hi.to_degrees(), mixed, gap, pts)))
}
fn prism(k:&mut Kernel, n:usize, bumps:&[(f64,f64,f64)], single:bool)->Result<Body,BrepError>{
 let path:Vec<_>=(0..=n).map(|i|[0.,i as f64,0.]).collect();
 let l=if single{0.}else{-10.};
 let sk=Sketch::new(vec![Shape::Polygon{points:vec![[l,-10.],[l+20.,-10.],[l+20.,10.],[l,10.]],fillet:0.}]);
 let scale:Vec<_>= (0..=n).map(|i|1.+bumps.iter().map(|&(h,c,w)|{
 let t=((i as f64-c)/(w+1.)).abs().min(1.);
 h*(std::f64::consts::FRAC_PI_2*t).cos().powi(2)
 }).sum::<f64>()).collect();
 if single{
 let sections:Vec<_>=scale.iter().enumerate().map(|(i,&scale)| (sk.scaled(scale),Frame{origin:[0.,i as f64,0.],u:[1.,0.,0.],v:[0.,0.,-1.]})).collect();
 return ops::loft(k,&sections,3)
 }
 ops::sweep(k,&sk,&path,if bumps.is_empty(){&[]}else{&scale})
}
fn pt(k:&Kernel,b:&Body,e:EdgeId,t:f64)->[f64;3]{
 let iv=b.edge(e).unwrap().interval;
 let p=edge::curve(b,e).unwrap().unwrap().evaluate_point(k,iv.min()+t*(iv.max()-iv.min())).unwrap();
 [p.x,p.y,p.z]
}
fn long(k:&Kernel,b:&Body)->Vec<EdgeId>{
 brep::p1::edges(b,None).unwrap().into_iter().filter(|&e|(pt(k,b,e,0.)[1]-pt(k,b,e,1.)[1]).abs()>100.).collect()
}
fn probe(k:&mut Kernel,mut b:Body,one:bool)->Result<(),BrepError>{
 let e=long(k,&b).into_iter().find(|&e|!one||pt(k,&b,e,0.)[0].abs().min(pt(k,&b,e,0.)[2].abs())<1e-6).unwrap();
 let v=vol(k,&mut b);
 let a=angle_range(k,&mut b,e,8193)?.unwrap();
 let c=edge::curve(&b,e)?.unwrap().clone(); let iv=b.edge(e)?.interval;
 let p=|k:&Kernel,t:f64|{let q=c.evaluate_point(k,iv.min()+t*(iv.max()-iv.min())).unwrap();[q.x,q.y,q.z]};
 let mut len=0.; let mut prev=p(k,0.);
 for i in 1..=65536{let q=p(k,i as f64/65536.);len+=dist(q,prev);prev=q;}
 print!(" angle {:.9}..{:.9} gap {:.3e} L {:.9} ",a.0,a.1,a.3,len);
 if let Err(err)=ops::chamfer(k,&mut b,&[e],2.){println!("REFUSE {err}");return Ok(())}
 print!("OK dV {:.9} 2L {:.9} ",v-vol(k,&mut b),2.*len);
 for r in long(k,&b){
 let mut low=1e10_f64;let mut high=0_f64;
 for i in 0..=4096{
 let q=pt(k,&b,r,i as f64/4096.);
 let mut u=0.;let mut w=1.;
 for _ in 0..64{let x=(2.*u+w)/3.;let y=(u+2.*w)/3.;if dist(q,p(k,x))<dist(q,p(k,y)){w=y}else{u=x}}
 let d=dist(q,p(k,(w+u)/2.));low=low.min(d);high=high.max(d);
 }
 if low<5.{print!("rail {low:.9}..{high:.9} ")}
 }
 println!(); Ok(())
}
#[test]fn sweeps(){run(||{
 for (h,c,w,one,double) in [(0.,64.,3.,false,false),(0.01,64.,3.,false,false),(0.04,64.,3.,false,false),(0.1,64.,3.,false,false),(0.04,64.,6.,false,false),(0.04,68.,3.,false,false),
 (0.025,31.,2.,false,false),(-0.05,90.,5.,false,false),(0.08,22.,7.,false,true),(0.003,55.,1.,false,false),(0.02,15.,4.,false,false),(0.04,71.,3.,true,false),(0.01,73.,6.,true,false),(0.065,101.,2.,false,true)]{
 let mut k=new_kernel();let mut bumps=vec![];if h!=0.{bumps.push((h,c,w))}if double{bumps.push((0.03,47.,3.))}
 print!("CB {bumps:?} one={one}");
 match prism(&mut k,128,&bumps,one).and_then(|b|probe(&mut k,b,one)){Ok(_)=>(),Err(e)=>println!("error {e}")}
 } Ok(())})}
fn cut(kind:&str,h:f64,tilt:f64,size:f64)->Result<(),BrepError>{
 let mut k=new_kernel();
 let base=match kind{"cone"=>ops::make_cone(&mut k,20.,0.,40.)?,"torus"=>ops::make_torus(&mut k,30.,10.)?,_=>ops::make_sphere(&mut k,20.)?};
 let (s,c)=tilt.to_radians().sin_cos();let mut cutter=ops::make_box(&mut k,[160.,100.,160.])?;
 ops::place(&mut k,&mut cutter,[(50.+h)*s,(50.+h)*c,0.],[0.,0.,-tilt])?;
 let mut b=ops::boolean(&mut k,BoolMode::Difference,base,cutter)?;
 let mut ids=vec![];
 for e in brep::p1::edges(&b,None)?{
 let on=|t|{let [x,y,_]=pt(&k,&b,e,t);(x*s+y*c-h).abs()<1e-5};
 if on(0.)&&on(0.5)&&on(1.){
 let a=angle_range(&k,&mut b,e,17)?;let d=angle_range(&k,&mut b,e,8193)?;
 println!("input {:?} mid {:?} 17={:?} dense={:?}",raw_ends(&k,&b,e),raw_mid(&k,&b,e),a.map(|a|(a.0,a.1,a.3)),d.map(|a|(a.0,a.1,a.3)));
 ids.push(e)
 }}
 if ids.is_empty(){println!("no cut");return Ok(())}
 if kind=="cone"{ids.truncate(1)}
 let v0=vol(&k,&mut b);
 let r=ops::chamfer(&mut k,&mut b,&ids,size);
 println!("ch {r:?} V0={v0:.9} V1={:.9}",vol(&k,&mut b));
 if r.is_ok(){for e in brep::p1::edges(&b,None)?{
 let [x,y,z]=pt(&k,&b,e,0.5);let axial=s*x+c*y;let radial=(x*c-y*s).hypot(z);
 println!("out {x:.8} {y:.8} {z:.8} axial={axial:.9} radial={radial:.9} flat={:.9} arc={:.9}",(400.-h*h).sqrt()-radial,20.*((h/20.).asin()-(axial/20.).asin()));
 }}
 Ok(())
}
#[test]fn curved(){run(||{
 for (kind,h,t) in [("sphere",10.,0.),("sphere",-10.,0.),("sphere",0.,0.),("sphere",10.,30.),("cone",20.*75_f64.to_radians().cos(),75.),("cone",20.*80_f64.to_radians().cos(),80.),("torus",9.8,0.3),("torus",9.,1.8),("torus",5.,0.)]{
 println!("CB {kind} h={h} tilt={t}"); if let Err(e)=cut(kind,h,t,2.){println!("error {e}")}
 }Ok(())})}
#[test] fn cylinders(){run(||{
for h in [10.,-10.,0.]{
 let mut k=new_kernel(); let cyl=ops::make_cylinder(&mut k,20.,40.)?;
 let mut cutter=ops::make_box(&mut k,[160.,100.,160.])?;
 ops::place(&mut k,&mut cutter,[80.+h,0.,0.],[0.;3])?;
 let mut b=ops::boolean(&mut k,BoolMode::Difference,cyl,cutter)?;
 let es=pick_raw(&k,&b,|[x,y,z]|(x-h).abs()<1e-6&&y.abs()<1e-6&&z>0.);
 let a=angle_range(&k,&mut b,es[0],8193)?.unwrap();
 let v0=vol(&k,&mut b);
 let res=ops::chamfer(&mut k,&mut b,&es,2.);
 println!("CB cylinder h={h} {:.9}..{:.9} {res:?} {v0:.9} -> {:.9}",a.0,a.1,vol(&k,&mut b));
 for e in pick_raw(&k,&b,|[_,y,z]|y.abs()<1e-6&&z>0.){
 let [x,_,z]=pt(&k,&b,e,0.5);let r=(400.-h*h).sqrt();
 println!("rail x={x:.9}, z={z:.9}, along {:.9}",if (x-h).abs()<1e-6{r-z}else{20.*((h/20.).asin()-(x/20.).asin())});
 }
} Ok(())})}
