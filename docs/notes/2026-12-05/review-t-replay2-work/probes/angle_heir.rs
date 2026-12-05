include!("replay_edges_helpers.inc");
#[test]fn reversed_neighbour(){
 for rev in [false,true]{let(mut d,s)=simple();let base=l(&mut d,s,[0.,0.],[10.,0.]);let (u,v)=if rev{([20.,0.],[10.,0.])}else{([10.,0.],[20.,0.])};let next=l(&mut d,s,u,v);let guide=l(&mut d,s,[25.,10.],[30.,10.+5.*3f64.sqrt()]);let (p,q)=cv(&d,s,next).ends().unwrap();
 let (ga,gb)=cv(&d,s,guide).ends().unwrap();let added=d.sketch_constrain_many(s,&[Fix(ga),Fix(gb),PointOn(p,base),PointOn(q,base),Angle(base,guide,60.)]);eprintln!("ANGLE SETUP rev={rev} {added:?} {}",state(&d,s));
 save(&mut d,&format!("angle-{rev}-before"));let ans=d.sketch_trim(s,base,[5.,0.]);eprintln!("ANGLE RESULT rev={rev} cut={ans:?} {}",state(&d,s));save(&mut d,&format!("angle-{rev}-after"));}}
