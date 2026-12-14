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
     Ok(m)=>println!("RESULT\t{idx}\t{}\t{:?}\t{:?}\t{:?}",m.exact,m.volume,m.area,m.approximation_reason()),
     Err(e)=>println!("RESULT\t{idx}\tfailed\t-\t-\t{:?}",e.message)
    }
    return
   }
  }
  if let Some(why)=worker.take_failure(){panic!("job {idx} failed {why}")}
  wake.recv_timeout(Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())).unwrap_or_else(|_|panic!("waiting for final display job {idx}"));
 }
}
#[test]fn volumes(){
 let t=PathBuf::from(std::env::var("T").unwrap());
 let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
 let list=fs::read_to_string(t.join("list")).unwrap();
 let orig=list.lines().collect::<Vec<_>>();
 let mut jobs=Vec::<(u64,Solid)>::new();
 let stages=if std::env::var("STAGE").unwrap()=="volold"{vec!["tag","head","edit","source"]}else{vec!["tag","edit","source","head"]};
 for mode in stages{
  for id in 0..orig.len()+20{
   let path=if mode=="source"{if id>=orig.len(){continue}root.join(orig[id])}else{t.join(mode).join(format!("{id:04}.solid"))};
   if !path.exists(){continue}
   let doc=match Document::open(&path){Ok(d)=>d,Err(why)=>{println!("FAIL\t{mode}\t{id}\t{why}");continue}};
   if doc.sketches().next().is_none(){continue}
   for item in doc.roots().into_iter().filter(|it|it.is_body()){
    let s=doc.tagged_solid_of(item.id).unwrap_or_else(|| Solid::Invalid(format!("{} has no solid",item.name)));
    let job=jobs.iter().position(|(n,x)| *n==item.id && *x==s).unwrap_or_else(||{jobs.push((item.id,s));jobs.len()-1});
    println!("JOB\t{mode}\t{id}\t{}\t{job}",item.id);
   }
  }
 }
 println!("COUNT {}",jobs.len());
 let next=AtomicUsize::new(0);
 std::thread::scope(|scope|{
  for _ in 0..4{
   scope.spawn(||loop{
    let j=next.fetch_add(1,Ordering::Relaxed);let Some((id,s))=jobs.get(j) else{break};
    measure(j,*id,s.clone());
   });
  }
 });
}
