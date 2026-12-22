use solid_engine::*;use solid_model::Kind;
use solid_model::{Document,Shape,ShapeKind};
fn measure(key:&str,s:Solid){
 let mut eng=MeshEngine::new();
 let m=match eng.build_within(&s,std::time::Duration::from_secs(120)){
 Ok(m)=>m,Err(e)=>{eprintln!("ERR\t{key}\t{}",e.message);return}
 };
 let v=m.shown_volume(0.);let a=m.shown_area(0.);let (c,ce)=m.shown_centre(0.);let dims=m.shown_size(0.);
 let mut values=vec![];
 for (i,b) in [v,a,Bounded{value:c[0],error:ce},Bounded{value:c[1],error:ce},Bounded{value:c[2],error:ce}].into_iter().enumerate(){
 let txt=match b.readable(if i<2{None}else{Some(dims[i-2].value)}){Some(v)=>format!("{v:.3}"),None=>"NA".into()};
 values.push(format!("{}\t{}",txt,shown_step(b.error)));
 }
 eprintln!("BUILT\t{key}\t{}\t{:.12}\t{:.12}\t{:?}\t{}\t{:?}\t{:?}",m.exact,m.volume,m.area,m.centre,values.join("\t"),m.approximation_reason(),dims.map(|d|d.value));
}
#[test]fn tracked(){
 for f in include_str!(concat!(env!("D"),"/parts")).lines(){
 let doc=Document::open(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(f).as_path()).unwrap();
 for it in doc.items().iter().filter(|it|matches!(it.kind,Kind::Shell{..})){
 let key=format!("part_{f}_{}",it.id);eprintln!("BEGIN {key}");measure(&key,doc.tagged_solid_of(it.id).unwrap());
 }
 }}
mod far {
include!(concat!(env!("D"),"/stocks.rs"));
#[test]fn far_rows(){
for s in STOCKS{for x in PLACES{
if matches!(s, Stock::Chamfer2|Stock::Chamfer2V|Stock::Turn2)&&matches!(x,3.52e7|3.6e7){continue}
super::measure(&format!("{s:?}_{x}"),part(s,x));
}}
}}
