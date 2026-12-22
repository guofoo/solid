#[test] fn dd_sections(){
 for (k,t,c) in [("wedge",1.,1.2),("cone",1.,0.58),("cone",0.5,0.35)]{
  let s=make_class_solid(k,t,c,1);
  let m=MeshEngine::new().build_within(&s,std::time::Duration::from_secs(120)).unwrap();
  println!("SAMPLE {k} {t} {c} {} {:?} {:?} {} {:?} {:?}",m.exact,m.shown_volume(0.),m.shown_area(0.),measure_min_wall(&m,k,t,c,1),hand_class(k,t,c,1),m.approximation_reason());
 }
}
