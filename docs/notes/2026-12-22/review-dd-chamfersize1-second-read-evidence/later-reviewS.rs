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
use solid_engine::{Solid,Engine,BuildError};
struct E(MeshEngine);
impl Engine for E{
 fn build(&mut self,s:&Solid)->Result<Arc<Mesh>,BuildError>{self.0.build_within(s,Duration::from_secs(120))}
}
fn show(name:&str,out:Result<Arc<Mesh>,BuildError>,truth:f64){
 match out{Ok(m)=>{let v=m.shown_volume(0.);let why=m.approximation_reason().unwrap_or("-");
 let r=if m.exact{"exact"}else if why.contains("built as before"){"L3"}else if !m.finish_runs.is_empty(){"L2"}else{"L4"};
 println!("ROW {name} | {r} {truth:.10} {:.10} {:.10} {:.10} {:?} {why}",v.value,v.error,m.volume,v.readable(None));},
 Err(e)=>println!("ROW {name} | failed {truth:.10} {:?} {}",e.feature_refusal(),e.message)}
}
fn save(d:&Document,name:&str){std::fs::write(format!("{}/{}-{name}.solid.unchecked",std::env::var("D").unwrap(),if env!("CARGO_MANIFEST_DIR").contains("reviewSm"){"M"}else{"S"}),d.to_json()).unwrap();}
fn hist(d:&Document,id:ItemId,name:&str){
 let h=d.build_history(id,&mut E(MeshEngine::new()),&||false).unwrap();
 for item in d.items(){if let Some(row)=h.rows.get(&item.id){println!("HIST {name} {} {:?} {:?} {:?} omitted={}",item.name,row.mesh.as_ref().map(|m|(m.exact,m.volume)),row.reason(),row.waiting_for,h.omitted.contains(&item.id));}}
}
#[derive(Clone, Copy, Debug)]
struct Place {
    name: &'static str,
    at: P3,
    turn: P3,
    k: f64,
}

impl Place {
    fn p(&self, q: P3) -> P3 {
        let v = rotation::apply(&rotation::matrix_of(self.turn), q.map(|x| x * self.k));
        [v[0] + self.at[0], v[1] + self.at[1], v[2] + self.at[2]]
    }
}

/// At the origin, far from it, and turned about all three axes at another scale.
const PLACES: [Place; 3] = [
    Place { name: "origin", at: [0.; 3], turn: [0.; 3], k: 1. },
    Place { name: "away", at: [1000., -700., 2500.], turn: [0.; 3], k: 1. },
    Place { name: "turned", at: [-300., 150., 40.], turn: [20., 35., -15.], k: 0.37 },
];

/// A Loft of two rectangles in planes y = 0 and y = h: the first `w0` x `d0` about the origin,
/// the second `w1` x `d1` about (`x1`, h, 0). Its walls: x = +-w/2 and z = +-d/2, leaning.
#[derive(Clone, Copy, Debug)]
struct Stock {
    name: &'static str,
    w0: f64,
    d0: f64,
    w1: f64,
    d1: f64,
    x1: f64,
    h: f64,
}

const LOFT: Stock = Stock { name: "Loft", w0: 16., d0: 8., w1: 30., d1: 15., x1: 0., h: 40. };
const LEAN: Stock = Stock { name: "Lean", w0: 16., d0: 8., w1: 16., d1: 8., x1: 10., h: 40. };
const TAPER: Stock = Stock { name: "Taper", w0: 20., d0: 10., w1: 12., d1: 6., x1: 0., h: 30. };
const BOX: Stock = Stock { name: "BoxLoft", w0: 30., d0: 15., w1: 30., d1: 15., x1: 0., h: 40. };
/// Walls leaning out by 0.425 on both sides: the bottom face meets each at 113 degrees and the
/// lateral Fillet at up to 121, past the 109.5 where the run at Size removes more than twice
/// what the rolling ball does (decision N-640).
const STEEP: Stock = Stock { name: "Steep", w0: 16., d0: 8., w1: 50., d1: 42., x1: 0., h: 40. };

const RADIUS: f64 = 2.;

impl Stock {
    fn make(self, d: &mut Document, pl: &Place) -> ItemId {
        let mut rect = |y: f64, x: f64, w: f64, depth: f64| {
            let id = d.add_sketch_placed(Plane::Xz, pl.p([x, y, 0.]), pl.turn).unwrap();
            d.sketch_add(id, Outline::Rect { center: [0.; 2], size: [w * pl.k, depth * pl.k] }).unwrap();
            id
        };
        let a = rect(0., 0., self.w0, self.d0);
        let b = rect(self.h, self.x1, self.w1, self.d1);
        d.loft(&[a, b]).unwrap()
    }
    /// The +X wall x = X0 + ax y, the -X wall x = -X0 + axm y, the +Z wall z = Z0 + bz y.
    fn walls(self) -> (f64, f64, f64, f64, f64, f64) {
        let (x0, z0) = (self.w0 / 2., self.d0 / 2.);
        let ax = (self.x1 + self.w1 / 2. - x0) / self.h;
        let axm = (self.x1 - self.w1 / 2. + x0) / self.h;
        let bz = (self.d1 / 2. - z0) / self.h;
        (x0, z0, self.h, ax, axm, bz)
    }
}

/// Which edge the Fillet rounds: the bottom +Z edge (the run on the +X wall: the lateral
/// +X+Z edge, the Fillet's arc, the bottom +X edge) or the lateral +X+Z edge (the run on the
/// bottom face: the bottom +X edge, the arc, the bottom +Z edge).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fillet {
    Bottom,
    Lateral,
}

type V = [f64; 3];
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: V, s: f64) -> V { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit(a: V) -> V { mul(a, 1. / dot(a, a).sqrt()) }

/// A piece of a run: its point and the other face's normal at a parameter in [0, 1].
type Piece = Box<dyn Fn(f64) -> (V, V)>;

/// A run in local millimetres (k = 1): the face every piece lies on (its outward normal), the
/// three pieces in order, the planes the run ends on (their normals; the run's two end points
/// lie on them) and a point near the middle of each piece, for its pick.
struct Run {
    face: V,
    pieces: Vec<(&'static str, Piece)>,
    ends: [V; 2],
}

fn run(stock: Stock, fillet: Fillet) -> Run {
    let (x0, z0, h, ax, axm, bz) = stock.walls();
    let n_x = unit([1., -ax, 0.]);
    let n_z = unit([0., -bz, 1.]);
    let r = RADIUS;
    match fillet {
        Fillet::Bottom => {
            // The Fillet's axis runs along x at y = r; in the plane x = const it is a circle of
            // radius r tangent to the bottom (y = 0) and to the +Z wall.
            let zc = z0 + bz * r - r * (1. + bz * bz).sqrt();
            let top_phi = 1f64.atan2(bz);
            let arc = move |t: f64| {
                let phi = top_phi * (1. - t);
                let y = r - r * phi.cos();
                ([x0 + ax * y, y, zc + r * phi.sin()], [0., -phi.cos(), phi.sin()])
            };
            let tangent = arc(0.).0;
            let top = [x0 + ax * h, h, z0 + bz * h];
            let (b0, b1) = ([x0, 0., zc], [x0, 0., -z0]);
            Run {
                face: n_x,
                pieces: vec![
                    ("lateral", Box::new(move |t| (add(top, mul(sub(tangent, top), t)), n_z))),
                    ("arc", Box::new(arc)),
                    ("bottomX", Box::new(move |t| (add(b0, mul(sub(b1, b0), t)), [0., -1., 0.]))),
                ],
                // The top face, and the -Z wall z = -z0 - bz y.
                ends: [[0., 1., 0.], [0., bz, 1.]],
            }
        }
        Fillet::Lateral => {
            // The Fillet's axis runs along the lateral edge, at r from both walls.
            let along = [ax, 1., bz];
            let interior = std::f64::consts::PI - dot(n_x, n_z).acos();
            let inward = unit(mul(add(n_x, n_z), -1.));
            let c0 = add([x0, 0., z0], mul(inward, r / (interior / 2.).sin()));
            let turn = dot(n_x, n_z).acos();
            let across = unit(sub(n_z, mul(n_x, dot(n_x, n_z))));
            let arc = move |t: f64| {
                let n = add(mul(n_x, (turn * t).cos()), mul(across, (turn * t).sin()));
                let s = -(c0[1] + r * n[1]) / along[1];
                (add(add(c0, mul(along, s)), mul(n, r)), n)
            };
            let (a0, a1) = (arc(0.).0, arc(1.).0);
            let (e0, e1) = ([x0, 0., -z0], [-x0, 0., z0]);
            Run {
                face: [0., -1., 0.],
                pieces: vec![
                    ("bottomX", Box::new(move |t| (add(e0, mul(sub(a0, e0), t)), n_x))),
                    ("arc", Box::new(arc)),
                    ("bottomZ", Box::new(move |t| (add(a1, mul(sub(e1, a1), t)), n_z))),
                ],
                // The -Z wall z = -z0 - bz y, and the -X wall x = -x0 + axm y.
                ends: [[0., bz, 1.], [1., -axm, 0.]],
            }
        }
    }
}

/// The bevel's cross-section normal to the edge at `p` (edge direction `e`): Size `d` along
/// each face, between the edge and the two rails. Its area and its centroid from `p`.
fn section(e: V, n1: V, n2: V, d: f64) -> (f64, V) {
    let mut t1 = unit(cross(n1, e));
    if dot(t1, n2) > 0. { t1 = mul(t1, -1.); }
    let mut t2 = unit(cross(n2, e));
    if dot(t2, n1) > 0. { t2 = mul(t2, -1.); }
    let alpha = dot(t1, t2).clamp(-1., 1.).acos();
    (0.5 * d * d * alpha.sin(), mul(add(t1, t2), d / 3.))
}

/// What the run cut whole at Size `d` along each face removes (mm3, k = 1). A section that
/// stays in the edge's normal plane sweeps dV = A (1 - kappa c . N) ds on a plane curve
/// (kappa N its curvature vector, c the section's centroid from the edge); where the run
/// ends on a face that is not normal to it, the bevel runs on to that face: A s(c), with
/// s(c) = -(c . m) / (e . m) the centroid's run along the edge to the end plane of normal m.
/// Simpson's rule on 400 intervals a piece. Each face is taken flat across the bevel (the
/// Fillet's tangent plane on the arc), as the triangle tool cuts it.
fn hand(run: &Run, d: f64) -> f64 {
    const N: usize = 400;
    let h = 1e-5;
    let mut total = 0.;
    for (_, piece) in &run.pieces {
        for i in 0..=N {
            let t = i as f64 / N as f64;
            let w = if i == 0 || i == N { 1. } else if i % 2 == 1 { 4. } else { 2. } / (3. * N as f64);
            let (tm, tp) = ((t - h).max(0.), (t + h).min(1.));
            let (pm, pp) = (piece(tm).0, piece(tp).0);
            let d1 = mul(sub(pp, pm), 1. / (tp - tm));
            // The second difference about the middle of the three (one-sided at the ends,
            // where a line has none and the arc's is the same to first order).
            let mid = piece((tm + tp) / 2.).0;
            let d2 = mul(add(sub(pp, mul(mid, 2.)), pm), 4. / ((tp - tm) * (tp - tm)));
            let speed = dot(d1, d1).sqrt();
            let e = mul(d1, 1. / speed);
            let kappa = mul(sub(d2, mul(e, dot(d2, e))), 1. / (speed * speed));
            let (area, c) = section(e, run.face, piece(t).1, d);
            total += w * speed * area * (1. - dot(kappa, c));
        }
    }
    for (end, m) in [(0usize, run.ends[0]), (1, run.ends[1])] {
        let piece = &run.pieces[if end == 0 { 0 } else { run.pieces.len() - 1 }].1;
        let (t0, t1) = if end == 0 { (0., 1e-6) } else { (1. - 1e-6, 1.) };
        let e = unit(sub(piece(t1).0, piece(t0).0));
        let (area, c) = section(e, run.face, piece(if end == 0 { 0. } else { 1. }).1, d);
        let s = -dot(c, m) / dot(e, m);
        total += if end == 0 { -area * s } else { area * s };
    }
    total
}
fn audit(name:&str,m:&Mesh){
 let mut edges=std::collections::BTreeMap::new();let mut zero=0;
 for tri in m.indices.chunks_exact(3){
 let p=[0,1,2].map(|j|m.positions[tri[j] as usize].map(f64::from));
 let q=cross(sub(p[1],p[0]),sub(p[2],p[0]));
 if dot(q,q)==0.{zero+=1;}
 for j in 0..3{
 let a=p[j].map(|x|if x==0.{0}else{x.to_bits()});let b=p[(j+1)%3].map(|x|if x==0.{0}else{x.to_bits()});
 let e=edges.entry((a.min(b),a.max(b))).or_insert((0i32,0i32));e.0+=1;e.1+=if a<b{1}else{-1};
 }}
 println!("SURF {name} {} {zero} {} {} {}",m.indices.len()/3,edges.values().filter(|v|v.0==1).count(),edges.values().filter(|v|v.0>2).count(),edges.values().filter(|v|v.1!=0).count());
}
fn check(d:&Document,id:ItemId,name:&str,t:f64,n:usize){
 save(d,name);let mut engine=MeshEngine::new();let s=d.tagged_solid_of(id).unwrap();
 for i in 0..n{engine.begin_batch();println!("BEGIN {name} {i}");
 let b=engine.build_within(&s,Duration::from_secs(120));
 if let Ok(m)=&b{audit(name,m);}
 show(&format!("{name} {i}"),b,t);}
}
#[test]fn later(){
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);d.sketch_add(sk,Outline::Rect{center:[0.;2],size:[20.,14.]}).unwrap();
 let ex=d.extrude(sk,26.).unwrap();d.set_extrude_draft(ex,-0.15f64.atan().to_degrees()).unwrap();
 let v=280.*26.+5.1*26f64.powi(2)+0.03*26f64.powi(3);
 let c=d.chamfer(ex,1.,vec![[0.,7.,0.]]).unwrap();let h=1./0.15f64.hypot(1.);
 check(&d,c,"draft",v-0.5*h*(20.+0.1*h),1);
 for far in [true,false]{
 let orig=std::fs::read_to_string(format!("{}/main-Circle-1-{far}-0.9999.solid.unchecked",std::env::var("D").unwrap())).unwrap();
 let mut d=Document::from_json(&orig).unwrap();let c=d.items().last().unwrap().id;
 let p=if far{[237.,-145.,119.]}else{[0.;3]};let s=5.9994;
 let v=std::f64::consts::PI*(672.-0.8*s*s*(6.-0.4*s/3.));
 let hole=d.hole(c,2.,Some(3.),FacePick{point:p,normal:[0.,0.,-1.]}).unwrap();
 check(&d,hole,&format!("blind-{far}"),v-3.*std::f64::consts::PI,1);
 let mut d=Document::from_json(&orig).unwrap();
 let pat=d.pattern(c,PatternKind::Linear{axis:Axis::X,spacing:400.,count:2}).unwrap();
 check(&d,pat,&format!("circle-pattern-{far}"),v*2.,1);
 }
}
fn stock(st:Stock,s:f64)->(Document,ItemId,f64){
 let mut d=Document::new();let id=st.make(&mut d,&PLACES[0]);let f=d.fillet(id,2.,vec![[0.,0.,4.]]).unwrap();let r=run(st,Fillet::Bottom);
 let m=built(&d,f).unwrap();let p=m.edge(m.edge_at((r.pieces[1].1)(0.5).0).unwrap()).unwrap().middle;
 let c=d.chamfer(f,s,vec![p]).unwrap();(d,c,m.volume-hand(&r,s))
}
#[test]fn copies(){
 for s in [1.,1.99]{
 let (d,c,t)=stock(LOFT,s);check(&d,c,&format!("single-{s}"),t,1);
 for spacing in [60.,100000.,10000000.]{
 let mut doc=Document::from_json(&d.to_json()).unwrap();let p=doc.pattern(c,PatternKind::Linear{axis:Axis::X,spacing,count:2}).unwrap();
 check(&doc,p,&format!("loft-pattern-{s}-{spacing}"),2.*t,1);
 }}
}
#[test]fn shells(){
 for s in [1.,1.99]{
 let (d,c,t)=stock(LEAN,s);check(&d,c,&format!("lean-{s}"),t,1);
 for wall in [2.]{
 for open in [false,true]{
 let mut doc=Document::from_json(&d.to_json()).unwrap();let sh=doc.shell(c,wall,open.then_some(FacePick{point:[10.,40.,0.],normal:[0.,1.,0.]})).unwrap();
 let inner=(16.-2.*wall*0.25f64.hypot(1.))*(8.-2.*wall)*(40.-if open{wall}else{2.*wall});
 check(&doc,sh,&format!("lean-shell-{s}-{wall}-{open}"),t-inner,2);
 }}}
}
