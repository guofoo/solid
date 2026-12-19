use solid_model::{Document,PatternKind,Axis};
use solid_engine::{Plane,Segment,Outline};
fn main(){
let root=std::env::var("REVIEW").unwrap();
for k in [1.,2.]{
let mut d=Document::new();let s=d.add_sketch(Plane::Xy);
d.sketch_add(s,Outline::Path{start:[0.,0.],segments:vec![Segment::Line{to:[10.*k,0.]},Segment::Line{to:[0.,10.*k]}]}).unwrap();
let i=d.extrude(s,20.*k).unwrap();d.chamfer(i,9.5*k,vec![[0.,0.,10.*k]]).unwrap();
std::fs::write(format!("{root}/parts/Huge{k}.solid"),d.to_json()).unwrap();
let mut d=Document::from_json(&std::fs::read_to_string(format!("{root}/parts/W30-{k}-angle.solid")).unwrap()).unwrap();
d.set_rotation(3,[0.,37.,0.]);d.set_position(3,[10000.,0.,0.]);
let pat=d.pattern(3,PatternKind::Linear{axis:Axis::X,count:3,spacing:130.*k}).unwrap();
d.set_whole_body(pat,true);
std::fs::write(format!("{root}/parts/Spin{k}.solid"),d.to_json()).unwrap();
}}
