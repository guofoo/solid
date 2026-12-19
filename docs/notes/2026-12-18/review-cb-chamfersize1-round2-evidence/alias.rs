// Review BY's probes (not part of the branch): printed rows, compared between the branch's
// facade and main's facade by the reviewer. Run with --nocapture --test-threads=1.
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
#[test]fn alias_rails(){run(||{
 for height in ["0.0005","0.001","0.003","0.01","0.1","0.5"]{
 let file_path=format!("{}/alias{height}.step",std::env::var("P").unwrap());
 let txt=std::fs::read_to_string(file_path).unwrap();
 let mut k=new_kernel();
 let file=super::part21::parse(&txt).unwrap();
 let id=super::solids(&file).next().unwrap();
 let root=super::placements::instances(&file).unwrap().bodies.into_iter().next().unwrap();
 let g=super::placements::geometry(&file,root.context).unwrap();
 let mut b=match super::topology::build(&mut k,&g,id,false){Ok((b,_))=>b,Err(e)=>{println!("build failed {height}: {e}");continue}};
 let e=long(&k,&b).into_iter().find(|&e|{let [x,_,z]=pt(&k,&b,e,0.5);x>9.&&z>9.}).unwrap();
 let a=angle_range(&k,&mut b,e,17)?.unwrap();
 let d=angle_range(&k,&mut b,e,8193)?.unwrap();
 println!("CB alias {height} 17 {:.10}..{:.10} dense {:.10}..{:.10} gap {:.3e}",a.0,a.1,d.0,d.1,d.3);
 let v0=vol(&k,&mut b);
 let r=ops::chamfer(&mut k,&mut b,&[e],2.);
 println!("CB {height} {r:?} {v0:.12} -> {:.12}",vol(&k,&mut b));
 if r.is_err(){continue}
 for rail in long(&k,&b){
 let [x,_,z]=pt(&k,&b,rail,0.5);if x<5.||z<5.{continue}
 let mut low=(999_f64,0.);let mut high=(0_f64,0.);
 for j in 0..=8192{let [x,y,z]=pt(&k,&b,rail,j as f64/8192.);
 let len=(x-10.).hypot(z-10.);if len<low.0{low=(len,y)}if len>high.0{high=(len,y)}}
 println!("CB rail mid {x:.8},{z:.8} min {low:?} max {high:?}");
 }
 }Ok(())})}
