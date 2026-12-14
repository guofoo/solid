use solid_engine::{DisplayWorker,Job,Solid};
use solid_model::Document;
use std::{path::PathBuf,fs,sync::{atomic::{AtomicUsize,Ordering},mpsc},time::Duration};
fn measure(idx:usize,id:u64,solid:Solid){
 let (send,wake)=mpsc::channel();
 let worker=DisplayWorker::new(move||{let _=send.send(());});
 worker.submit(Job{revision:1,bodies:vec![(id,solid)]});
 loop{
  if let Some((built,last))=worker.poll(){
   if !last{continue}
   for (_,result) in built.bodies{
    match result{
     Ok(m)=>{
       let mut bounds=[[f64::INFINITY;3],[f64::NEG_INFINITY;3]];
       for p in &m.positions{for i in 0..3{bounds[0][i]=bounds[0][i].min(p[i] as f64);bounds[1][i]=bounds[1][i].max(p[i] as f64)}}
       println!("BOUNDS {idx} {bounds:?}");
       if idx<4{for i in 0..3{for side in [0,1]{let mut xs=m.positions.iter().filter(|p|f64::abs(p[i] as f64-bounds[side][i])<0.0001).map(|p|p[0]).collect::<Vec<_>>(); xs.sort_by(f32::total_cmp);println!("plane {i} {side} x range {:?} {:?}",xs.first(),xs.last());}}}
       println!("RESULT\t{idx}\t{}\t{:?}\t{:?}\t{:?}",m.exact,m.volume,m.area,m.approximation_reason())},
     Err(e)=>println!("RESULT\t{idx}\tfailed\t-\t-\t{:?}",e.message)
    }
    return
   }
  }
  if let Some(why)=worker.take_failure(){panic!("job {idx} failed {why}")}
  wake.recv_timeout(Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())).unwrap_or_else(|_|panic!("waiting for final display job {idx}"));
 }
}

#[test]
fn inspect(){
 let v=PathBuf::from(std::env::var("V").unwrap());
 let mut i=0;
 for row in fs::read_to_string(v.join("relinputs")).unwrap().lines(){
  let f=v.join("windows").join(row);let d=Document::open(&f).unwrap();
  println!("INPUT {i} {row}");
  for item in d.sketches(){let g=d.sketch_geometry(item.id).unwrap();println!("S {} door={:?} volume_hint={:?}",item.id,d.sketch_door(item.id),d.profile_of(item.id).and_then(|p|p.overlap_reason()));if i==0{println!("points {:?}",g.points)}}
  for item in d.roots().into_iter().filter(|it|it.is_body()){
   let s=d.tagged_solid_of(item.id).unwrap_or_else(||Solid::Invalid("missing".to_string()));
   println!("VOLUME_OF {:?}",d.volume_of(item.id));measure(i,item.id,s);i+=1;
  }
 }
}
