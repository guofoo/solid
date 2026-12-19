use makepad_csg_brep_model::engine::Engine;
use makepad_csg_cad::{Sketch,Shape};
use makepad_csg_graph::{BrepStep,BrepOp};
fn main(){
 for n in [2,3] {
 let sketch=Sketch::new(vec![Shape::Rect{center:[0.;2],size:[12.,6.],corner:0.,chamfer:0.}]);
 let path=(0..n).map(|i|[0.,30.*i as f64/(n-1) as f64,0.]).collect();
 let v=Engine::default().display_properties(vec![BrepStep{key:[2;32],op:BrepOp::Sweep{sketch,path,scale:vec![]},inputs:vec![]}],&||false).unwrap();
 println!("{n} {} {} {:?} {:?}",v.volume,v.faces.iter().map(|f|f.size).sum::<f64>(),v.centre,v.faces.iter().map(|f|f.kind).collect::<Vec<_>>());
 println!("{:?} {:?}",v.non_plane_flat_faces,v.non_plane_flat_trim_gaps);
 }
}
