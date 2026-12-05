use solid_model::Document;
use solid_engine::measure_exact;
use std::path::Path;
fn main(){
 for name in std::env::args().skip(1){
 let (p,id)=name.split_once('#').unwrap_or((&name,""));
 let doc=match Document::open(Path::new(p)){Ok(d)=>d,Err(e)=>{println!("BAD {name} {e}");continue}};
 let ids:Vec<_>=if id.is_empty(){doc.roots().iter().filter(|i|i.is_body()).map(|i|i.id).collect()}else{vec![id.parse().unwrap()]};
 for i in ids{
 let Some(s)=doc.tagged_solid_of(i) else {println!("MISSING {p} {i}");continue};
 match measure_exact(&s){
 Ok((kernel,w,m,ns,faces))=>println!("RESULT\t{}\t{}\t{:.15}\t{:.15}\t{:.15e}\t{:.15}\t{:.15e}\t{:.15}\t{:.15e}\t{:?}\t{:.15e}\t{:.9}\t{}\t{:?}\t{:.9e}\t{:.9e}\t{}",p,i,kernel,w.value,w.error,m.volume,m.volume_error,m.area,m.area_error,m.centre,m.centre_error,ns as f64*1e-9,faces,m.unknown,m.moved,m.residual,m.nodes),
 Err(e)=>println!("ERROR\t{p}\t{i}\t{e}")}
 }
 }
}
