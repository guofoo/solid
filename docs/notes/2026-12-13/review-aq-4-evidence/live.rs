use solid_engine::{Engine,MeshEngine};
use solid_model::Document;
use std::path::PathBuf;
#[test]
fn live(){
 let root=PathBuf::from(std::env::var("V").unwrap()).join("windows");
 for name in ["old-make-pr615_395_ex/make-pr615_395_ex.solid","old-make-tied/make-tied.solid","old-make-ref/make-ref.solid","old-refmove/refmove.solid","new-from-projection/from-projection.solid"] {
  let d=Document::open(&root.join(name)).unwrap();
  let mut engine=MeshEngine::new();
  let query=d.sketch_plane_query(2).unwrap();
  let m=engine.build(&query).unwrap();
  println!("{name} error={:?}",m.sketch_error);
  if let Some(g)=&m.sketch_geometry {
   let a=g.points[0].1; let b=g.points[1].1;
   println!("points {:?} edge={:?}",g.points,(b[0]-a[0]).hypot(b[1]-a[1]));
  }
  for item in d.roots().into_iter().filter(|it|it.is_body()){
   match engine.build(&d.tagged_solid_of(item.id).unwrap()){
    Ok(m)=>println!("{} exact={} volume={:?}",item.id,m.exact,m.volume),
    Err(e)=>println!("{} failed {:?}",item.id,e)
   }
  }
 }
}
