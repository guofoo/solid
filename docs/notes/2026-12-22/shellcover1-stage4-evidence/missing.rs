use solid_engine::{Solid,FacePick,MeshEngine};
#[test]
fn check_diagnostic(){
 let s=Solid::Shell{solid:Box::new(Solid::Box{size:[40.;3]}),thickness:2.,open:vec![FacePick{point:[0.,0.,20.],normal:[0.,0.,1.]}]};
 let m=MeshEngine::new().build_within(&s,std::time::Duration::from_secs(120)).unwrap();
 println!("EXACT {} {:?} {}",m.exact,m.approximation_reason(),m.volume);
 assert!((m.volume-(64000.-36.*36.*38.)).abs()<1e-5);
 if std::env::var_os("BREAK_EXACT").is_some(){
   assert!(!m.exact);
   assert_eq!(m.approximation_reason(),Some("the exact surface failed its triangle check"));
 }else{assert!(m.exact);}
}
