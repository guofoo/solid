include!("replay_edges_helpers.inc");
#[test]fn remapped(){for name in ["joint-window-saved","joint-remapped-control"]{
 let mut d=Document::open(&out().join(format!("{name}.solid"))).unwrap();let s=1;eprintln!("JOINT {name} {}",state(&d,s));
 let fix=d.sketch_constrain_many(s,&[Fix(3),Fix(2)]);let drag=d.sketch_move_point(s,5,[12.,7.]);eprintln!("DRAG {name} fix={fix:?} drag={drag:?} {} {:?}",state(&d,s),d.take_name_notes());}}
