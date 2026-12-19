use solid_model::{Document,CombineMode};
use solid_engine::*;
fn main(){
 let root=std::path::PathBuf::from(std::env::var("REVIEW").unwrap()).join("parts");
 for (name,t) in [("turn",1e-6),("turn2",1e-5),("turn3",0.001),("boss",0.)]{
 let dst=root.join(format!("{name}.solid"));
 if std::env::args().nth(1).is_some(){
 let mut d=Document::open(&root.join("bare.solid")).unwrap();
 if t>0.{d.set_rotation(2,[0.,t,0.]);}else{
 let m=MeshEngine::new().build(&d.tagged_solid_of(3).unwrap()).unwrap();
 let side=m.face_info.iter().position(|f|f.normal.is_some_and(|n|n[0]>0.9)).unwrap();
 let (nm,g,p)=m.sketch_support(side).unwrap();
 let fr=m.resolve_sketch_plane(&nm,&g,p).unwrap();let (u,v,_)=fr.axes();let off=|a:P3| (0..3).map(|i|([23.,40.,0.][i]-fr.position[i])*a[i]).sum::<f64>();
 let s=d.add_sketch(p);d.attach_sketch(s,3,nm,g,p,(fr.position,fr.rotation)).unwrap();
 d.try_sketch_add(s,Outline::Rect{center:[off(u),off(v)],size:[4.,4.]}).unwrap();
 d.extrude_on_body(CombineMode::Union,3,s,3.).unwrap();}
 d.save(&dst).unwrap();
 }
 let d=Document::open(&dst).unwrap();let id=d.roots()[0].id;
 let m=MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap();
 let v=m.shown_volume(d.sketch_miss(id));println!("{name} {id} {} {:.9} err {:.9e} {:.3} {:?} {:?}",m.exact,v.value,v.error,v.shown(),m.shown_centre(0.),m.approximation_reason());
 }
}
