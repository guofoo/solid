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
#[test]fn widths(){
 for a in [60f64,100.,120.,150.,170.]{
 for curved in [false,true]{
 let b=(180.-a).to_radians();let (x,y)=(20.+1.5*b.cos(),1.5*b.sin());
 let mut seg=vec![Segment::Line{to:[20.,0.]},Segment::Line{to:[x,y]}];
 if curved{seg.push(Segment::Arc{through:[x-5.+5./2f64.sqrt(),y+5./2f64.sqrt()],to:[x-5.,y+5.]});}
 seg.extend([Segment::Line{to:if curved{[x-5.,10.]}else{[x,10.]}},Segment::Line{to:[0.,10.]},Segment::Line{to:[0.,0.]}]);
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);d.sketch_add(sk,Outline::Path{start:[0.;2],segments:seg}).unwrap();let ex=d.extrude(sk,10.).unwrap();
 let stock=10.*(10.*x-(x-20.)*y/2.-if curved{5.*(10.-y)-25.*std::f64::consts::PI/4.}else{0.});
 show(&format!("stock {a} {curved}"),built(&d,ex),stock);
 for s in [1.,1.49,1.49999,1.5,1.50001,1.6,2.]{
 let mut doc=Document::from_json(&d.to_json()).unwrap();
 let c=doc.chamfer(ex,s,vec![[20.,0.,5.]]).unwrap();
 let name=format!("{a} {curved} {s}");
 let truth=if s<=1.5{stock-5.*s*s*b.sin()}else{-1.};
 show(&name,built(&doc,c),truth);
 if s==1.5||s==1.6{save(&doc,&format!("width-{a}-{curved}-{s}"));}
 if s==1.6{
 let id=doc.hole(c,2.,None,FacePick{point:[5.,5.,10.],normal:[0.,0.,1.]}).unwrap();
 hist(&doc,id,&name);save(&doc,&format!("later-{a}-{curved}"));
 }
 }
 }}
}
