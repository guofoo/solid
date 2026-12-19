use solid_model::Document;
use solid_engine::{Plane,Outline,Segment};
fn main(){
 for k in [1.,2.]{
 for acute in [true,false]{
 let mut d=Document::new(); let s=d.add_sketch(Plane::Xy);let far=10.+24.*3f64.sqrt();
 let (a,b)=if acute{(10.*k,far*k)}else{(far*k,10.*k)};
 d.sketch_add(s,Outline::Path{start:[-a,0.],segments:vec![Segment::Line{to:[a,0.]},Segment::Line{to:[b,24.*k]},Segment::Line{to:[-b,24.*k]}]}).unwrap();
 let id=d.extrude(s,12.*k).unwrap();d.chamfer(id,k,vec![[b,24.*k,6.*k]]).unwrap();
 std::fs::write(format!("{}/parts/W{}-{k}-angle.solid",std::env::var("REVIEW").unwrap(),if acute{30}else{150}),d.to_json()).unwrap();
 }}}
