use solid_model::{Document,Kind};
use solid_engine::*;
fn main(){
for file in std::io::stdin().lines(){
let f=file.unwrap();
let d=Document::from_json(&std::fs::read_to_string(&f).unwrap()).unwrap();
for i in d.items(){if matches!(i.kind,Kind::Shell{..}){
let s=d.tagged_solid_of(i.id).unwrap();
print!("{f} {:?} ",i.id);let _=MeshEngine::new().record(&s);
}}
}}

type Answer=Result<std::sync::Arc<solid_engine::Mesh>,solid_engine::BuildError>;
trait Record{
fn logged(&mut self,s:&solid_engine::Solid,_:std::time::Duration)->Answer;
fn record(&mut self,s:&solid_engine::Solid)->Answer{self.logged(s,std::time::Duration::from_secs(120))}
}
impl Record for solid_engine::MeshEngine{
fn logged(&mut self,s:&solid_engine::Solid,_:std::time::Duration)->Answer{
use solid_engine::shown_step;
let r=self.build_within(s,std::time::Duration::from_secs(120));
thread_local!{static NEXT:std::cell::Cell<usize>=std::cell::Cell::new(0);}
let key=format!("{}-{}",std::thread::current().name().unwrap_or(""),NEXT.with(|n|{n.set(n.get()+1);n.get()}));
match &r{Err(e)=>println!("REC\t{key}\tERR\t{}",e.message),Ok(m)=>{
let v=m.shown_volume(0.);let a=m.shown_area(0.);
println!("REC\t{key}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}",m.exact,m.volume,m.area,v.value,a.value,shown_step(v.error),shown_step(a.error),v.error,a.error,v.readable(None),a.readable(None));}}
r
}}
