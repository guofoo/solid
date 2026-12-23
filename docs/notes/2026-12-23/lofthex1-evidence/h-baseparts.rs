#[test]
fn parts(){
 let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
 let list=std::fs::read_to_string(std::path::Path::new(&std::env::var("P").unwrap()).join("h-parts")).unwrap();
 for path in list.lines(){
 let d=solid_model::Document::open(&root.join(path)).unwrap();
 let mut engine=solid_engine::MeshEngine::new();
 if d.roots().is_empty(){eprintln!("ROOT\t{path}\tempty");}
 for item in d.roots(){
 let id=item.id;
 let Some(s)=d.tagged_solid_of(id) else {eprintln!("ROOT\t{path}\t{id}\tnone");continue};
 let result=engine.build_within(&s,std::time::Duration::from_secs(120));
 let word=match result{Ok(m)=>{
 let v=m.shown_volume(0.);let a=m.shown_area(0.);
 format!("{}\t{}\t{}\t{:?}\t{:?}\t{}\t{}\t{:?}",m.exact,m.volume,m.area,v,a,solid_engine::shown_step(v.error),solid_engine::shown_step(a.error),m.approximation_reason())},Err(err)=>format!("err\t{}",err.message)};
 eprintln!("ROOT\t{path}\t{id}\t{word}");
 }
 }
}
