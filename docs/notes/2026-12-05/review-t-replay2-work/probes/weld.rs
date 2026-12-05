include!("replay_edges_helpers.inc");
#[test]fn independent_ends(){
 let(mut d,s)=simple();
 let a=l(&mut d,s,[0.,0.],[0.,-10.]);let b=l(&mut d,s,[0.,0.],[-12.,0.]);let c=l(&mut d,s,[0.,0.],[12.,6.]);
 save(&mut d,"weld-input");for after in [false,true]{
 let mut d=Document::open(&out().join("weld-input.solid")).unwrap();
 if after {eprintln!("CUT {:?}",d.sketch_trim(s,a,[0.,-5.]));save(&mut d,"weld-cut");}
 let bp=cv(&d,s,b).ends().unwrap().0;let cp=cv(&d,s,c).ends().unwrap().0;
 eprintln!("before drag after={} dof={} b={} c={}",after,d.sketch_state(s).unwrap().freedom,bp,cp);
 let drag=d.sketch_move_point(s,bp,[-2.,1.]);eprintln!("after drag {:?} B={:?} C={:?}",drag,pt(&d,s,bp),pt(&d,s,cp));
 }}
#[test]fn tangent_weld(){
 let(mut d,s)=simple();let spare=l(&mut d,s,[-8.,17.],[0.,10.]);let circle=circ(&mut d,s,[0.,0.],10.);let top=l(&mut d,s,[0.,10.],[12.,10.]);let p=cv(&d,s,top).ends().unwrap().0;
 let add=d.sketch_constrain_many(s,&[PointOn(p,circle),TangentAt(top,circle,p)]);eprintln!("SETUP {add:?}");
 let victim=l(&mut d,s,[0.,10.],[3.,14.]);save(&mut d,"joint-input");eprintln!("original {:?}",d.sketch_geometry(s).unwrap().constraints);
 eprintln!("CUT {:?}",d.sketch_trim(s,victim,[1.5,12.]));eprintln!("spare {spare} final {}",state(&d,s));save(&mut d,"joint-cut");}
