use solid_engine::*;
fn main(){
 for name in std::env::args().skip(1){
 let base=Solid::Imported(import_step(&std::fs::read_to_string(&name).unwrap()).unwrap().bodies.remove(0).1);
 let show=|case:&str,s:&Solid|{
 std::env::set_var("CASE",case);eprintln!("START {} {case}",name);
 match MeshEngine::new().build(s){
 Ok(m)=>{let v=m.shown_volume(0.);let a=m.shown_area(0.);let (c,e)=m.shown_centre(0.);
 println!("ROW {case} {} {:.10} {:.10} {:.3} {:.3} {:.3?} {:.5e} {:.5e}",m.exact,v.value,a.value,v.shown(),a.shown(),c.map(|x|rounded_within(x,e)),v.error,a.error);}
 Err(e)=>println!("error {case} {e:?}")}
 };
 let cut=|tool:Solid|Solid::Boolean{mode:BoolMode::Difference,a:Box::new(base.clone()),tools:vec![tool]};
 let tool=|s:Solid,position,rotation|Solid::Placed{solid:Box::new(s),position,rotation};
 let halves=Solid::Extrude{plane:Plane::Yz,height:10.,both:true,profile:Profile{outlines:vec![Outline::Path{start:[-2.,0.],segments:vec![Segment::Arc{through:[0.,2.],to:[2.,0.]},Segment::Arc{through:[0.,-2.],to:[-2.,0.]}]}]}};
 show("split",&cut(tool(halves,[23.,40.,0.],[0.,0.,-0.175f64.atan().to_degrees()])));
}}
