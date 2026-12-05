use std::path::Path;
use solid_engine::integrate_exact;
use solid_model::Document;
fn main(){
 for arg in std::env::args().skip(1){
  let (path,feature)=arg.rsplit_once('#').unwrap();
  let doc=Document::open(Path::new(path)).unwrap();
  let recipe=doc.tagged_solid_of(feature.parse().unwrap()).unwrap();
  match integrate_exact(&recipe,vec![1e-9]){
   Ok(r)=>println!("KERNEL\t{arg}\t{:.12}\t{:.12}\t{:.9}",r[0].0,r[0].1,r[0].2 as f64/1e9),
   Err(e)=>println!("REFUSED\t{arg}\t{e}")
  }
 }
}