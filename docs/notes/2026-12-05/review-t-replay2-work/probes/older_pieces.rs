include!("replay_edges_helpers.inc");
#[test]fn older(){
 let s=1;let mut d=Document::open(&out().join("old-oblique-pieces.solid")).unwrap();let extra=l(&mut d,s,[55.,25.],[70.,32.5]);let rel=d.sketch_constrain(s,Parallel(1,extra));eprintln!("BASE ANGULAR REL {rel:?}");let tip=cv(&d,s,4).ends().unwrap().0;
 let to=[-1.,1.];let result=d.sketch_move_point(s,tip,to);eprintln!("FIRST DRAG {result:?} to {:?} actually {:?}",to,pt(&d,s,tip));save(&mut d,"old-dragged");
 let mut ctrl=Document::from_json(&d.to_json()).unwrap();let (a,b)=cv(&d,s,1).ends().unwrap();let (u,v)=(pt(&d,s,a),pt(&d,s,b));let ans=d.sketch_trim(s,1,[(u[0]+v[0])/2.,(u[1]+v[1])/2.]);eprintln!("CUT {ans:?} {}",state(&d,s));save(&mut d,"old-dragged-gone");
 for (name,doc) in [("before",&mut ctrl),("after",&mut d)]{let (_a,b)=cv(doc,s,4).ends().unwrap();let f=doc.sketch_constrain(s,Fix(b));let mut to=pt(doc,s,tip);to[0]-=1.;to[1]+=2.;let result=doc.sketch_move_point(s,tip,to);eprintln!("FAR {name} {f:?} {result:?} => {:?}",pt(doc,s,tip));}}
#[test]fn write_both_halves(){
 for mode in ["parallel","collinear"] {let mut d=Document::open(&out().join("both-0-before.solid")).unwrap();let s=1;
 for id in [6,4]{assert!(d.sketch_unconstrain(s,id));}
 if mode=="parallel"{assert!(d.sketch_unconstrain(s,5));}
 let r=d.sketch_constrain(s,Parallel(1,4));eprintln!("BOTH {mode} before {r:?} {}",state(&d,s));save(&mut d,&format!("both-{mode}-true"));let ans=d.sketch_trim(s,1,[-7.,0.]);eprintln!("BOTH {mode} after {ans:?} {}",state(&d,s));save(&mut d,&format!("both-{mode}-gone"));}
}
