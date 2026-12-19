use solid_engine::*;
use solid_model::Document;
fn main(){
 for (label,deg) in [("tilt",5e-8),("level",0.),("refused",6e-8)]{
 let dst=std::path::PathBuf::from(std::env::var("REVIEW").unwrap()).join("parts").join(format!("{label}.solid"));
 if std::env::args().nth(1).is_some(){
 let mut d=Document::new();
 let a=d.add_sketch_placed(Plane::Xz,[0.;3],[0.;3]).unwrap();
 let b=d.add_sketch_placed(Plane::Xz,[100.,800.,0.],[0.,0.,deg]).unwrap();
 d.try_sketch_add(a,Outline::Rect{center:[0.;2],size:[320.,160.]}).unwrap();
 d.try_sketch_add(b,Outline::Rect{center:[0.;2],size:[600.,300.]}).unwrap();
 match d.loft(&[a,b]){Ok(_)=>d.save(&dst).unwrap(),Err(e)=>{println!("{label} {e}");continue}}
 }
 if !dst.exists(){continue}
 let d=Document::open(&dst).unwrap();
 let s=d.tagged_solid_of(3).unwrap();
 println!("{label} {s:?}");
 match MeshEngine::new().build(&s){
 Ok(m)=>println!("{label} {} {:?} {:.3} {:?}",m.exact,m.shown_volume(d.sketch_miss(3)),m.shown_volume(d.sketch_miss(3)).shown(),m.approximation_reason()),Err(e)=>println!("{e:?}")}
 }
}
