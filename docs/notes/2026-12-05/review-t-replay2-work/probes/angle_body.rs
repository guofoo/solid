include!("replay_edges_helpers.inc");
#[test]fn angle_body(){
 let mut d=Document::open(&out().join("angle-true-before.solid")).unwrap();let s=1;let(a,b)=cv(&d,s,2).ends().unwrap();
 let add=d.sketch_add_path(s,[10.,0.],&[Segment::Line{to:[10.,5.]},Segment::Line{to:[20.,5.]},Segment::Line{to:[20.,0.]}],&[DrawRelation::Shared(0,b),DrawRelation::Shared(3,a)]);
 eprintln!("PATH {add:?}");let extr=d.extrude(s,5.);eprintln!("BEFORE extrude={extr:?} {:?}",d.sketch_buildable(s));save(&mut d,"angle-body-before");
 let ans=d.sketch_trim(s,1,[5.,0.]);eprintln!("AFTER {ans:?} buildable={:?} {}",d.sketch_buildable(s),state(&d,s));save(&mut d,"angle-body-after");
}
