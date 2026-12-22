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
#[test]fn order(){
 for len in [1.,2.,4.]{
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);let h=len/2.;
 d.sketch_add(sk,Outline::Path{start:[-h,0.],segments:[[h,0.],[10.+h,10.],[10.+h,30.],[-10.-h,30.],[-10.-h,10.],[-h,0.]].map(|to|Segment::Line{to}).to_vec()}).unwrap();
 let x=d.extrude(sk,12.).unwrap();
 let pick=FacePick{point:[0.,20.,12.],normal:[0.,0.,1.]};
 let t=12.*(500.+30.*len);
 for s in [2.,3.,3.2,3.6,4.,4.4,4.9,5.,6.,6.5,7.,8.]{
 for order in 0..3{
 let mut doc=Document::from_json(&d.to_json()).unwrap();
 let base=if order==1{doc.hole(x,4.,None,pick).unwrap()}else{x};
 let m=built(&doc,base).unwrap();
 let pos=m.edge(m.edge_at([0.,0.,12.]).unwrap()).unwrap().middle;
 let c=doc.chamfer(base,s,vec![pos]).unwrap();
 let root=if order==2{doc.hole(c,4.,None,pick).unwrap()}else{c};
 let doc=Document::from_json(&doc.to_json()).unwrap();
 let name=format!("order-{order}-{len}-{s}");let b=built(&doc,root);
 if s==4.||s==5.||s==6.5{
 save(&doc,&name);
 if let Ok(ref m)=b{let mut xy=vec![];for p in &m.positions{if p[1]<9.&&!xy.contains(p){xy.push(*p);}}println!("VERT {name} {xy:?}");}
 }
 show(&name,b,t-0.5*s*s*(len+2.*s/3.)-if order==0{0.}else{48.*std::f64::consts::PI});
 }
 }}}
