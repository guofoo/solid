from pathlib import Path
p=Path('review.rs')
s=p.read_text()
s=s.replace('fn run(id:&str,s:&Solid,center:P3,detail:bool){','''fn run(id:&str,s:&Solid,center:P3,detail:bool){
 if std::env::args().nth(1).unwrap()=="command"{
 let mut engine=MeshEngine::for_command();
 let r=engine.build(s).map(|m|stats(&m,center,false)).unwrap_or_else(|e|format!("ERR\\t{}",e.message));println!("{id}\\tcommand\\t{r}");return
 }
 if std::env::args().nth(1).unwrap()=="display"{
 if !["plate","tube","corner","bands2","rotated","L2","U2","hole2","neck1","neck2"].contains(&id){return}
 for (route,mut engine) in [("preview",MeshEngine::mesh_only()),("final",MeshEngine::new())]{
 let m=engine.build_within(s,std::time::Duration::from_secs(15)).unwrap();let mut v=0.;let mut a=0.;
 for tri in m.indices.chunks_exact(3){
 let [x,y,z]=[0,1,2].map(|j|m.positions[tri[j] as usize].map(f64::from));
 let n=cross(sub(y,x),sub(z,x)); v+=dot(sub(x,center),n)/6.; a+=dot(n,n).sqrt()/2.;
 }
 println!("{id}\\t{route}\\t{}\\t{}\\t{v}\\t{a}",m.volume,m.area);
 }return
 }''')
s=s.replace('{"spline"=>spline()', '{"command"=>{curves();spline()},"display"=>sides(),"spline"=>spline()')
s=s.replace('match ImportedBody::from_step_source(&fs::read_to_string("spline.step")','if std::env::args().nth(1).unwrap()!="command" {match ImportedBody::from_step_source(&fs::read_to_string("spline.step")').replace('("import error {e:?}")}', '("import error {e:?}")}}')
Path('extra.rs').write_text(s)
