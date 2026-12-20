use solid_engine::*;
use solid_model::{Document,Kind};
use std::{io::Write,fs};
#[path="CASES"]
mod cases;
fn main(){
 let mut file=fs::File::create("controls.tsv").unwrap();
 writeln!(file,"source\tstate\tV\tA\tC\tsize\traw\tVe\tAe\tCe\tspan").unwrap();
 let mut check=|name:String,s:Solid,u:f64|{
 match MeshEngine::mesh_only().build(&s){
 Ok(m)=>{assert!(!m.exact);let v=m.shown_volume(u);let a=m.shown_area(u);let (c,e)=m.shown_centre(u);let size=m.shown_size(u);
 writeln!(file,"{name}\tbuilt\t{:.3}\t{:.3}\t{:.3?}\t{:.3?}\t{}\t{}\t{}\t{e}\t{:?}",v.shown(),a.shown(),c.map(|x|rounded_within(x,e)),size.map(|x|x.shown()),m.volume,v.error,a.error,size.map(|x|x.error)).unwrap()},
 Err(e)=>writeln!(file,"{name}\t{}",e.message).unwrap()
 }
 };
 for (name,s,_) in cases::every(){if matches!(s,Solid::Fillet{..}|Solid::Chamfer{..}) {check(name,s,0.);}}
 for name in ["bracket","clamp-built","clamp"]{
 let path=format!("{}/docs/notes/2026-12-03/by-hand-8/parts/{name}.solid",std::env::var("W").unwrap());
 let doc=Document::from_json(&fs::read_to_string(path).unwrap()).unwrap();
 for item in doc.items(){if matches!(item.kind,Kind::Fillet{..}|Kind::Chamfer{..}){
 check(format!("{name}#{}",item.id),doc.tagged_solid_of(item.id).unwrap(),doc.sketch_miss(item.id));
 }}
 }
}
