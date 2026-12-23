use solid_engine::{MeshEngine,exact_cost};
use solid_model::Document;
use makepad_csg_mesh::TriMesh;
use std::{path::Path,time::Duration,hint::black_box};
include!("V.rs");
fn main(){
 println!("part\ttriangles\thit\trepeats\ttotal_cpu_ns\tmean_us");
 for p in include_str!("bench.txt").lines(){
 let d=Document::open(Path::new(p)).unwrap();
 let item=d.roots().into_iter().find(|i|i.is_body()).unwrap();
 let m=MeshEngine::new().build_within(&d.tagged_solid_of(item.id).unwrap(),Duration::from_secs(120)).unwrap();
 let mut mesh=TriMesh::new();
 for (_,t) in m.face_triangles(){
 let tri=t.map(|[x,y,z]|mesh.add_vertex(makepad_csg_math::dvec3(x,y,z)));
 mesh.triangles.push(tri);
 }
 let n=(200000/mesh.triangles.len()).clamp(5,300);
 let (hit,cost)=exact_cost(||{
 let mut hit=false;
 for _ in 0..n{hit|=black_box(finish_crosses_itself(black_box(&mesh)));}
 hit});
 println!("{p}\t{}\t{hit}\t{n}\t{}\t{}",mesh.triangles.len(),cost.cpu.as_nanos(),cost.cpu.as_nanos() as f64/(n as f64*1000.));
 }
}
