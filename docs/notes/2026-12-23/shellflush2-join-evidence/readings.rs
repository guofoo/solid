#[path="shell_mitres/cases.rs"] mod cases;
#[path="shell_mitres/document.rs"] mod document;
#[path="shell_mitres/planes.rs"] mod planes;
use cases::Stock;
use solid_engine::{MeshEngine,shown_step};
use std::time::Duration;
#[test]
fn readings(){
 for case in cases::generated(vec![("loft".into(),Stock::Loft),("wedge".into(),Stock::Wedge)]){
  if case.layout!="flush" || case.wall>=case.first_event {continue;}
  let solid=document::recipe(&case);
  let [v,a]=planes::figures(&case);
  for (entry,mut engine) in [("new",MeshEngine::new()),("cmd",MeshEngine::for_command())]{
   let mesh=engine.build_within(&solid,Duration::from_secs(120)).unwrap();
   let [x,y]=[mesh.shown_volume(0.),mesh.shown_area(0.)];
   eprintln!("ROW\t{}\t{entry}\t{}\t{v}\t{a}\t{:.3}\t{:.3}\t{}\t{}",case.name,mesh.exact,x.readable(None).unwrap(),y.readable(None).unwrap(),shown_step(x.error),shown_step(y.error));
  }
 }
}
