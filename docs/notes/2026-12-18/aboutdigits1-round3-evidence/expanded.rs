use solid_engine::{shown_step, MeshEngine, Bounded};
use solid_model::Document;
use std::{io::BufRead,time::Duration};
fn main(){std::thread::Builder::new().stack_size(128<<20).spawn(scan).unwrap().join().unwrap();}
fn scan(){
 let budget=Duration::from_secs(std::fs::read_to_string("tools/gate/hang-seconds").unwrap().trim().parse().unwrap());
 for l in std::io::stdin().lock().lines(){
 let l=l.unwrap();let (file,id)=l.split_once('\t').unwrap();let id=id.parse().unwrap();
 let name=std::path::Path::new(file).file_stem().unwrap().to_str().unwrap();
 let d=Document::from_json(&std::fs::read_to_string(file).unwrap()).unwrap();
 let world=d.world_matrix(id);let miss=d.sketch_miss(id);
 for mesh in [false,true]{
 let mut e=if mesh{MeshEngine::mesh_only()}else{MeshEngine::new()};
 match e.build_within(&d.tagged_solid_of(id).unwrap(),budget){
 Err(e)=>println!("{name}\t{mesh}\tERR\t{}",e.message),
 Ok(m)=>{
 let v=m.shown_volume(miss);let a=m.shown_area(miss);let (mut c,error)=m.shown_centre(miss);
 let span=m.shown_size(miss).map(|x|x.value);
 for i in 0..3{assert_eq!(world[i][i],1.);c[i]+=world[i][3]}
 print!("{name}\t{mesh}\t{}",if m.exact{"E"}else{"A"});
 for (x,axis) in [(v,None),(a,None),(Bounded{value:c[0],error},Some(span[0])),(Bounded{value:c[1],error},Some(span[1])),(Bounded{value:c[2],error},Some(span[2]))]{
 let r=if axis.is_some() && v.readable(None).is_none(){None}else{x.readable(axis)};
 print!("\t{}\t{}\t{}",x.value,shown_step(x.error),r.map_or("-".to_owned(),|val|format!("{val:.3}")));
 }
 println!();
 }
 }
 }
 }}
