use solid_model::Document;
use solid_engine::{DisplayWorker,Job};
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;
fn main(){
 let timeout=Duration::from_secs(std::fs::read_to_string("tools/gate/hang-seconds").unwrap().trim().parse().unwrap());
 for file in std::env::args().skip(1){
 let (p,which)=file.split_once('#').unwrap_or((&file,""));let doc=Document::open(Path::new(p)).unwrap();
 let ids:Vec<_>=if which.is_empty(){doc.roots().into_iter().filter(|i|i.is_body()).map(|i|i.id).collect()}else{vec![which.parse().unwrap()]};
 for id in ids {
 let(s,r)=mpsc::channel();let worker=DisplayWorker::new(move||{let _=s.send(());});
 worker.submit(Job{revision:1,bodies:vec![(id,doc.tagged_solid_of(id).unwrap())]});
 loop {
 if let Some((res,last))=worker.poll(){if !last{continue} for (_,m) in res.bodies{match m {
 Ok(m)=>{let miss=doc.sketch_miss(id);let v=m.shown_volume(miss);let a=m.shown_area(miss);let(c,e)=m.shown_centre(miss);
 for (ix, face) in m.face_info.iter().enumerate(){
 let val=m.shown_face_area(ix as u32,miss).unwrap();
 println!("FACE\t{p}\t{id}\t{ix}\t{:.15}\t{:.15}\t{:.15e}\t{:?}",face.area,val.value,val.error,ix);
 }
 println!("DISPLAY\t{p}\t{id}\t{}\t{:.15}\t{:.15}\t{:.15e}\t{:.15}\t{:.15}\t{:.15e}\t{:?}\t{:?}\t{:.15e}\t{:.8e}\t{:?}\t{:?}",m.exact,m.volume,v.value,v.error,m.area,a.value,a.error,m.centre,c,e,miss,m.approximation_reason(),m.combination);},
 Err(e)=>println!("ERR\t{p}\t{id}\t{}",e.message)}} break;}
 if let Some(f)=worker.take_failure(){panic!("{file}: {f}")};r.recv_timeout(timeout).unwrap_or_else(|_|panic!("waiting for final build of {file}"));
 }
 }
 }
}
