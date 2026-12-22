//! Review CU, third read (scratch; copied into crates/model/tests for one run, then removed).
use solid_engine::{rotation, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Segment, P3};
use solid_model::{Axis, Document, ItemId, PatternKind};
use std::{io::Write, sync::Arc, time::Duration};

fn budget() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}
fn built(d: &Document, id: ItemId) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(), Duration::from_secs(120))
}
fn flush() { std::io::stdout().flush().unwrap(); }

type V = [f64; 3];
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: V, s: f64) -> V { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit(a: V) -> V { mul(a, 1. / dot(a, a).sqrt()) }

#[derive(Clone, Copy)]
struct Place { name: &'static str, at: V, turn: V, k: f64 }
impl Place {
    fn p(&self, q: V) -> V { add(rotation::apply(&rotation::matrix_of(self.turn), mul(q, self.k)), self.at) }
    fn v(&self, q: V) -> V { rotation::apply(&rotation::matrix_of(self.turn), q) }
}
const ORIGIN: Place = Place { name: "origin", at: [0.; 3], turn: [0.; 3], k: 1. };
const MINE: Place = Place { name: "mine", at: [-4000., 3000., 750.], turn: [-40., 10., 70.], k: 2.3 };

/// Ray parity, three skew directions, majority.
fn inside(tris: &[[V; 3]], p: V) -> bool {
    let dirs = [unit([0.5773, 0.6123, 0.5401]), unit([-0.3127, 0.8411, -0.4413]), unit([0.7071, -0.1093, -0.6987])];
    let mut votes = 0;
    for d in dirs {
        let mut n = 0;
        for t in tris {
            let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
            let h = cross(d, e2);
            let a = dot(e1, h);
            if a.abs() < 1e-14 { continue; }
            let f = 1. / a;
            let s = sub(p, t[0]);
            let u = f * dot(s, h);
            if !(0. ..=1.).contains(&u) { continue; }
            let q = cross(s, e1);
            let v = f * dot(d, q);
            if v < 0. || u + v > 1. { continue; }
            if f * dot(e2, q) > 0. { n += 1; }
        }
        if n % 2 == 1 { votes += 1; }
    }
    votes >= 2
}

/// Squared distance from p to triangle abc (closest point by barycentric clamping, brute).
fn dist2(p: V, a: V, b: V, c: V) -> f64 {
    let n = cross(sub(b, a), sub(c, a));
    let nn = dot(n, n);
    let mut best = f64::MAX;
    if nn > 0. {
        let t = dot(sub(p, a), n) / nn;
        let q = sub(p, mul(n, t));
        let inside_e = |x: V, y: V| dot(cross(sub(y, x), sub(q, x)), n) >= 0.;
        if inside_e(a, b) && inside_e(b, c) && inside_e(c, a) { return dot(sub(p, q), sub(p, q)); }
    }
    for (x, y) in [(a, b), (b, c), (c, a)] {
        let e = sub(y, x);
        let l = dot(e, e);
        let t = if l > 0. { (dot(sub(p, x), e) / l).clamp(0., 1.) } else { 0. };
        let q = add(x, mul(e, t));
        best = best.min(dot(sub(p, q), sub(p, q)));
    }
    best
}

/// Points of the stock's edge (9 per segment, 0.3 Size from its ends) still on the result's
/// surface within 0.1 Size.
fn kept(stock: &Mesh, edge: u32, result: &Mesh, size: f64) -> (usize, usize) {
    let mut pts = vec![];
    for (s, _) in stock.edges.iter().zip(&stock.edge_of).filter(|(_, &id)| id == edge) {
        let [a, b] = s.map(|p| p.map(f64::from));
        pts.extend((0..=8).map(|i| add(a, mul(sub(b, a), i as f64 / 8.))));
    }
    if pts.is_empty() { return (0, 0); }
    let far = |a: V, b: V| dot(sub(a, b), sub(a, b)).sqrt();
    let mut ends = (pts[0], pts[0], -1.);
    for a in &pts { for b in &pts { if far(*a, *b) > ends.2 { ends = (*a, *b, far(*a, *b)); } } }
    let margin = (0.3 * size).min(0.45 * ends.2);
    let samples: Vec<V> = pts.into_iter().filter(|p| far(*p, ends.0) >= margin && far(*p, ends.1) >= margin).collect();
    let tris: Vec<[V; 3]> = result.face_triangles().map(|(_, t)| t).collect();
    let near = (0.0005 * size).powi(2);
    (samples.iter().filter(|p| tris.iter().any(|t| dist2(**p, t[0], t[1], t[2]) <= near)).count(), samples.len())
}

fn row(name:&str,k:f64,far:bool,a:f64,h:f64,l:f64,w:f64,frac:&[f64]){
 let mut d=Document::new();
 let at=if far{[237.,-145.,119.]}else{[0.;3]};
 let p=|q|add(at,mul(q,k));let sketch=|d:&mut Document,pl|d.add_sketch_placed(pl,at,[0.;3]).unwrap();
 let mut fit=2.;
 let (f,pts)=if name=="Revolve" {
  let sk=sketch(&mut d,Plane::Xy);
  d.sketch_add(sk,Outline::Path{start:[0.,0.],segments:[[14.,0.],[14.,4.],[11.,8.],[0.,8.]].map(|q|Segment::Line{to:q.map(|x|x*k)}).to_vec()}).unwrap();
  fit=4.;
  (d.revolve(sk,360.).unwrap(),vec![p([0.,4.,-14.])])
 }else if name=="Circle" {
 let sk=sketch(&mut d,Plane::Xy);d.sketch_add(sk,Outline::Circle{center:[0.;2],radius:12.*k}).unwrap();
 let ex=d.extrude(sk,8.*k).unwrap();d.set_extrude_draft(ex,0.75f64.atan().to_degrees()).unwrap();fit=6.;
 (ex,vec![p([0.,6.,8.])])
 }else if name=="Wall"{
 let mut ids=vec![];
 for y in [0.,h]{
 let sk=d.add_sketch_placed(Plane::Xz,p([0.,y,0.]),[0.;3]).unwrap();d.sketch_add(sk,Outline::Rect{center:[0.;2],size:[(w+2.*a*y)*k,(l+2.*a*y)*k]}).unwrap();ids.push(sk);}
 let ex=d.loft(&ids).unwrap();let f=d.fillet(ex,2.*k,vec![p([0.,0.,l/2.])]).unwrap();
 let y=2.-2f64.sqrt();
 (f,vec![p([w/2.+a*h/2.,h/2.,l/2.+a*h/2.]),p([w/2.+a*y,y,l/2.+2.*(a-a.hypot(1.))+2f64.sqrt()]),p([w/2.,0.,0.])])
 }else if name=="Draft"{
  let sk=sketch(&mut d,Plane::Xy);d.sketch_add(sk,Outline::Rect{center:[0.;2],size:[w*k,l*k]}).unwrap();
  let ex=d.extrude(sk,h*k).unwrap();d.set_extrude_draft(ex,-a.atan().to_degrees()).unwrap();
  let f=d.fillet(ex,2.*k,vec![p([0.,l/2.,0.])]).unwrap();
  let y=2.-2f64.sqrt();
  (f,vec![p([w/2.+a*h/2.,l/2.+a*h/2.,h/2.]),p([w/2.+a*y,l/2.+2.*(a-a.hypot(1.))+2f64.sqrt(),y]),p([w/2.,0.,0.])])
 }else{
  let sk=sketch(&mut d,Plane::Yz);
  let b=w/2.+a*h;
  d.sketch_add(sk,Outline::Path{start:[-w*k/2.,0.],segments:[[w/2.,0.],[b,h],[-b,h],[-w/2.,0.]].map(|q|Segment::Line{to:q.map(|x|x*k)}).to_vec()}).unwrap();
  let path=sketch(&mut d,Plane::Xy);d.sketch_add_path(path,[0.;2],&[Segment::Line{to:[l*k,0.]}],&[]).unwrap();
  let sw=d.sweep(sk,path).unwrap();
  let f=d.fillet(sw,2.*k,vec![p([l,0.,0.])]).unwrap();
  let y=2.-2f64.sqrt();
  (f,vec![p([(l-2.)/2.,0.,w/2.]),p([l-y,y,w/2.+a*y]),p([l,h/2.+1.,w/2.+a*(h/2.+1.)])])
 };
 let lab=format!("{name} {k} {far}");
 let st=match built(&d,f){Ok(m)=>m,Err(e)=>{println!("BAD {lab} {e:?}");return}};
 let ids:Vec<_>=pts.iter().filter_map(|&v|st.edge_at(v)).collect();
 println!("BASE {lab} {} {} {ids:?}",st.exact,st.volume/k.powi(3));
 if ids.len()!=pts.len(){println!("BAD {lab} {pts:?}");return}
 for &r in frac {
 let mut doc=Document::from_json(&d.to_json()).unwrap();let s=fit*k*r;
 let c=doc.chamfer(f,s,vec![st.edge(ids[0]).unwrap().middle]).unwrap();
 let label=format!("DD {lab} {r}");
 match built(&doc,c){
 Err(e)=>println!("{label} fail - - - - {:?}",e.message),
 Ok(m)=>{
 let v=m.shown_volume(0.);let why=m.approximation_reason().unwrap_or("-");
 let route=if m.exact{"exact"}else if why.contains("built as before"){"L3"}else if !m.finish_runs.is_empty(){"L2"}else{"L4"};
 let kept:Vec<_>=ids.iter().map(|&i|kept(&st,i,&m,s)).collect();
 println!("{label} {route} {} {} {} {} {kept:?} {why}",v.value,v.error,solid_engine::rounded_within(v.value,v.error),solid_engine::shown_step(v.error));
 if true {std::fs::write(format!("{}/{}-{name}-{k}-{far}-{r}.solid.unchecked",std::env::var("D").unwrap(),if env!("CARGO_MANIFEST_DIR").contains("reviewSm"){"main"}else{"trial"}),doc.to_json()).unwrap();}
 }}
 }
}
#[test]fn dd(){
 for k in [0.6,1.,3.2] {for far in [false,true] {
 row("Circle",k,far,0.,0.,0.,0.,&[0.997,0.999,0.9995,0.9998,0.9999,0.99999]);
 }}
 for k in [0.6,1.,3.2] {
 let file=format!("{}/main-Circle-{k}-true-0.9999.solid.unchecked",std::env::var("P").unwrap());
 let d=Document::from_json(&std::fs::read_to_string(file).unwrap()).unwrap();
 let id=d.items().last().unwrap().id;
 println!("REOPEN {k} {:?}",built(&d,id).map(|m|(m.exact,m.volume)));
 }
}
