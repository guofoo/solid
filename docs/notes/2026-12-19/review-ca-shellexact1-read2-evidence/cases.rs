use solid_engine::*;
fn main(){
 for name in std::env::args().skip(1){
 let base=Solid::Imported(import_step(&std::fs::read_to_string(&name).unwrap()).unwrap().bodies.remove(0).1);
 let show=|case:&str,s:&Solid|{
 eprintln!("START {} {case}",name);
 match MeshEngine::new().build(s){
 Ok(m)=>{let v=m.shown_volume(0.);let a=m.shown_area(0.);let (c,e)=m.shown_centre(0.);
 println!("ROW {case} {} {:.10} {:.10} {:.3} {:.3} {:.3?} {:.5e} {:.5e}",m.exact,v.value,a.value,v.shown(),a.shown(),c.map(|x|rounded_within(x,e)),v.error,a.error);}
 Err(e)=>println!("error {case} {e:?}")}
 };
 show("bare",&base);
 for (key,p,n) in [("hole",[23.,40.,0.],[1.,-0.175,0.]),("other",[0.,40.,11.5],[0.,-0.0875,1.]),("back",[-23.,40.,0.],[-1.,-0.175,0.])] {
 let len=n.into_iter().map(|x:f64|x*x).sum::<f64>().sqrt();
 show(key,&Solid::Hole{solid:Box::new(base.clone()),shape:HoleShape::Straight,diameter:4.,depth:Some(5.),at:FacePick{point:p,normal:n.map(|x|x/len)}});
 }
 let cut=|tool:Solid|Solid::Boolean{mode:BoolMode::Difference,a:Box::new(base.clone()),tools:vec![tool]};
 let tool=|s:Solid,position,rotation|Solid::Placed{solid:Box::new(s),position,rotation};
 show("slant",&cut(tool(Solid::Cylinder{radius:2.,top_radius:2.,height:100.},[0.,40.,0.],[0.,0.,90.])));
 show("cut",&cut(tool(Solid::Box{size:[20.,40.,20.]},[0.,40.,15.],[0.;3])));
 show("fillet",&Solid::Fillet{solid:Box::new(base.clone()),radius:2.,edges:vec![[23.,40.,11.5]]});
 show("rim",&Solid::Fillet{solid:Box::new(base.clone()),radius:2.,edges:vec![[30.,80.,0.]]});
 let slot=Solid::Extrude{plane:Plane::Yz,height:100.,both:true,profile:Profile{outlines:vec![Outline::Path{start:[-3.,-2.],segments:vec![Segment::Line{to:[3.,-2.]},Segment::Arc{through:[5.,0.],to:[3.,2.]},Segment::Line{to:[-3.,2.]},Segment::Arc{through:[-5.,0.],to:[-3.,-2.]}]}]}};
 show("obround",&cut(tool(slot,[0.,40.,0.],[0.;3])));
 }
}
