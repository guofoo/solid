use solid_model::Document;
use solid_engine::{Engine,MeshEngine};
use std::{io::BufRead,collections::HashMap,time::Duration};
fn main(){std::thread::Builder::new().stack_size(128<<20).spawn(scan).unwrap().join().unwrap();}
fn scan(){
let limit=Duration::from_secs(std::fs::read_to_string("tools/gate/hang-seconds").unwrap().trim().parse().unwrap());
let mut cache=HashMap::new();
for l in std::io::stdin().lock().lines(){
 let l=l.unwrap();let (f,id)=l.split_once('\t').unwrap();let id=id.parse().unwrap();
 let d=match Document::from_json(&std::fs::read_to_string(f).unwrap()){Ok(d)=>d,Err(e)=>{println!("{l}\tNO\t{e}");continue}};
 let Some(s)=d.tagged_solid_of(id) else{println!("{l}\tNONE");continue};
 let miss=d.sketch_miss(id);
 for mesh in [false,true]{
 let k=format!("{s:?}/{miss}/{mesh}");
 let result=cache.entry(k).or_insert_with(||{
 let outcome=if mesh{MeshEngine::mesh_only().build(&s)}else{MeshEngine::new().build_within(&s,limit)};
 match outcome{
 Err(e)=>format!("ERR\t{}",e.message),
 Ok(m)=>{
 let v=m.shown_volume(miss);let a=m.shown_area(miss);let c=m.shown_centre(miss);
 let size=m.shown_size(miss).map(|x|x.value);
 let err=m.shown_size(miss).map(|x|x.error);
 format!("{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{}\t{:?}\t{:?}\t{:?}\t{}",if m.exact{"E"}else{"A"},m.volume,v.value,v.error,a.value,a.error,c.0,c.1,size,err,m.approximation_reason(),m.indices.len()/3)
 }}});
 println!("{l}\t{mesh}\t{result}");
 }
}}
