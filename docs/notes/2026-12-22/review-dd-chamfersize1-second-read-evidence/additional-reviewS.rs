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
#[test]fn short(){
 for len in [1.,2.]{
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);let h=len/2.;
 d.sketch_add(sk,Outline::Path{start:[-h,0.],segments:[[h,0.],[10.+h,10.],[10.+h,30.],[-10.-h,30.],[-10.-h,10.],[-h,0.]].map(|to|Segment::Line{to}).to_vec()}).unwrap();
 let x=d.extrude(sk,12.).unwrap();
 let pick=FacePick{point:[0.,20.,12.],normal:[0.,0.,1.]};
 let base=d.hole(x,4.,None,pick).unwrap();
 let t=12.*(500.+30.*len-4.*std::f64::consts::PI);
 for s in [0.04,1.,2.,3.,4.,6.]{
 let mut doc=Document::from_json(&d.to_json()).unwrap();let c=doc.chamfer(base,s,vec![[0.,0.,12.]]).unwrap();
 let name=format!("short-{len}-{s}");save(&doc,&name);
 show(&name,built(&doc,c),t-0.5*s*s*(len+2.*s/3.));
 }
 }}
#[test]fn small(){
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);d.sketch_add(sk,Outline::Rect{center:[0.;2],size:[20.;2]}).unwrap();let x=d.extrude(sk,20.).unwrap();
 let c=d.chamfer(x,1.,vec![[10.,10.,10.]]).unwrap();let v=7990.;
 for (i,r) in [0.02,0.04,0.06,0.1].into_iter().enumerate(){
 let mut doc=Document::from_json(&d.to_json()).unwrap();let h=doc.hole(c,2.*r,None,FacePick{point:[0.,0.,20.],normal:[0.,0.,1.]}).unwrap();
 let name=format!("tiny-hole-{i}");save(&doc,&name);show(&name,built(&doc,h),v-20.*std::f64::consts::PI*r*r);
 }
}
