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
fn old(n:&str)->Document{Document::from_json(&std::fs::read_to_string(format!("{}/{n}.solid.unchecked",std::env::var("P").unwrap())).unwrap()).unwrap()}
#[test]fn ends(){
 for (n,t) in [("saved",10806.085526),("curve10",40366.027248),("curve-10",9758.456636),("rail",50944.),("trial-Draft-0.6-false-0.5",11223.123*0.216),("swing-0.003-0-12",41984.),("swing-0.005-0.005-2",50948.266666)]{
 let d=old(n);let id=d.items().last().unwrap().id;show(n,built(&d,id),t);
 }
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);d.sketch_add(sk,Outline::Rect{center:[0.;2],size:[60.;2]}).unwrap();
 d.sketch_add(sk,Outline::Circle{center:[0.;2],radius:20.}).unwrap();
 let ex=d.extrude(sk,80.).unwrap();
 let c=d.chamfer(ex,2.,vec![[30.,30.,40.]]).unwrap();
 let s=d.tagged_solid_of(c).unwrap();let t=80.*(3598.-400.*std::f64::consts::PI);
 show("ready",built(&d,c),t);show("mesh-only",MeshEngine::mesh_only().build_within(&s,Duration::from_secs(120)),t);
 let sk=d.add_sketch_placed(Plane::Xy,[0.,0.,40.],[0.;3]).unwrap();
 d.sketch_add_path(sk,[-10.,3.],&[Segment::Line{to:[0.,7.]},Segment::Line{to:[10.,3.]}],&[]).unwrap();
 let kind=solid_model::Kind::Rib{source:c,sketch:sk,thickness:6.,flipped:false};
 let rib=d.commit_built_section(d.revision(),&kind).unwrap();
 let x=(2.8f64+(2.8f64.powi(2)+1.16*351.).sqrt())/1.16;
 let area=x*(400.-x*x).sqrt()+400.*(x/20.).asin()-14.*x+0.4*x*x;
 save(&d,"rib");show("curved-rib",built(&d,rib),t+6.*area);
 for (i,a) in [0f64,0.1,0.15].into_iter().enumerate(){
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);d.sketch_add(sk,Outline::Circle{center:[0.;2],radius:30.}).unwrap();
 let ex=d.extrude(sk,60.).unwrap();d.set_extrude_draft(ex,a.atan2(1f64).to_degrees()).unwrap();
 for s in [0.58,0.8,1.2,2.]{
 if i>0 && (s!=0.58||i!=1){continue}
 let mut doc=Document::from_json(&d.to_json()).unwrap();
 let c=doc.chamfer(ex,s,vec![[30.,0.,0.]]).unwrap();let sh=doc.shell(c,1.,Some(FacePick{point:[0.,0.,60.],normal:[0.,0.,1.]})).unwrap();
 show(&format!("shell {i} {s}"),built(&doc,sh),-1.);
 }}
}
