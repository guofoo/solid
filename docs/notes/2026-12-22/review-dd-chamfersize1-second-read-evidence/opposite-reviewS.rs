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

#[test]fn opposite(){
 for st in [LOFT,LEAN,TAPER,STEEP,Stock{name:"Flare",w0:16.,d0:10.,w1:24.,d1:40.,x1:8.,h:24.},Stock{name:"Deep",w0:30.,d0:12.,w1:36.,d1:24.,x1:0.,h:10.}]{
 for pl in [PLACES[0],PLACES[1],Place{name:"far",at:[12000.,-30000.,40000.],turn:[0.;3],k:2.3}]{
 let mut doc=Document::new();let id=st.make(&mut doc,&pl);
 let f=doc.fillet(id,2.*pl.k,vec![pl.p([0.,0.,st.d0/2.])]).unwrap();let Ok(m)=built(&doc,f) else{println!("BASEFAIL {}",st.name);continue};
 let p=pl.p([0.,0.,-st.d0/2.]);let Some(ix)=m.edge_at(p)else{println!("MISSED {}",st.name);continue}; let pt=m.edge(ix).unwrap().middle;
 let b=(st.d1-st.d0)/(2.*st.h);let g=(st.w1-st.w0)/st.h;
 let lim=st.d0-2.*(b.hypot(1.)-b);
 for frac in [0.9,0.995,0.999,0.9999,0.99999,0.999999,1.]{
 let s=lim*frac;let dy=s/b.hypot(1.);let t=m.volume-pl.k.powi(3)*s*dy/2.*(st.w0+g*dy/3.);
 let mut d=Document::from_json(&doc.to_json()).unwrap();let c=d.chamfer(f,s*pl.k,vec![pt]).unwrap();
 let name=format!("opp-{}-{}-{frac}",st.name,pl.name);
 let r=built(&d,c);if !r.as_ref().is_ok_and(|m|m.exact&&(m.volume-t).abs()<0.001){save(&d,&name);}
 show(&name,r,t);
 }
 }}
}
