use solid_engine::{Engine,MeshEngine,shown_step,rounded_within};
use solid_model::Document;
fn main(){std::thread::Builder::new().stack_size(128<<20).spawn(run).unwrap().join().unwrap();}
fn run(){
let limit=std::time::Duration::from_secs(std::fs::read_to_string("tools/gate/hang-seconds").unwrap().trim().parse().unwrap());
for line in std::io::stdin().lines(){
 let line=line.unwrap(); let (name,id)=line.split_once(' ').unwrap();let id=id.parse().unwrap();
 let d=Document::open(&std::path::Path::new(&std::env::var("P").unwrap()).join(format!("parts/{name}.solid"))).unwrap();
 let s=d.tagged_solid_of(id).unwrap();let miss=d.sketch_miss(id);
 println!("case\t{name}");
 for exact in [false,true]{
 if exact && name.starts_with("flat"){continue;}
 println!("mode\t{exact}");
 let result=if exact{MeshEngine::new().build_within(&s,limit)}else{MeshEngine::mesh_only().build(&s)};
 match result{Err(e)=>println!("error\t{}",e.message),Ok(m)=>{
 let v=m.shown_volume(miss);let a=m.shown_area(miss);let (c,e)=m.shown_centre(miss);
 println!("display\t{:?}",m.face_triangles().map(|(_,p)|p).collect::<Vec<_>>());
 println!("read\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",m.exact,m.volume,m.area,v.shown(),a.shown(),c.map(|x|rounded_within(x,e)),shown_step(v.error),shown_step(a.error),shown_step(e),v.value,a.value,v.error,m.lost_display_facets);
 }}
}
}}
