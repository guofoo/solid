use solid_model::Document;
use solid_engine::{MeshEngine,Engine};
fn main(){
 for path in std::env::args().skip(1){
 let d=Document::from_json(&std::fs::read_to_string(&path).unwrap()).unwrap();
 let s=d.tagged_solid_of(d.items().last().unwrap().id).unwrap();
 let mesh=MeshEngine::mesh_only().build(&s).unwrap();
 println!("{path} V={} A={} {:?}",mesh.volume,mesh.area,mesh.shown_volume(0.));
 let mut buf=String::new();
 for (_,tri) in mesh.face_triangles(){buf.push_str(&format!("{tri:?}\n"));}
 std::fs::write(format!("{path}.tri"),buf).unwrap();
 }}
