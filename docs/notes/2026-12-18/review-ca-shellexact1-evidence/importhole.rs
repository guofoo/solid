use solid_engine::*;
fn main(){
 for name in std::env::args().skip(1){
 println!("SOURCE {name}");
 let data=std::fs::read_to_string(&name).unwrap();
 match import_step(&data){
 Ok(r)=>{
 println!("{} bodies {:?} {:?}",r.bodies.len(),r.omitted,r.notes);
 for (_,body) in r.bodies{
 let s=Solid::Imported(body);
 for op in [Solid::Hole{solid:Box::new(s),shape:HoleShape::Straight,diameter:4.,depth:Some(5.),at:FacePick{point:[23.,40.,0.],normal:[0.9850304671557042,-0.17238033175224823,0.]}}]{
 match MeshEngine::new().build(&op){
 Ok(m)=>{let v=m.shown_volume(0.);let a=m.shown_area(0.);let (c,e)=m.shown_centre(0.);
 println!("RESULT {} {:.9} {:.9} {:.9?} {:.3} {:.3} {:.3?} err {:.5e} {:.5e} {:.5e} {:?}",m.exact,v.value,a.value,c,v.shown(),a.shown(),c.map(|x|rounded_within(x,e)),v.error,a.error,e,m.approximation_reason());}
 Err(e)=>println!("rejected {e:?}")}
 if name.contains("double-"){break}
 }
 }
 },Err(e)=>println!("{e:?}")}
 }
}
