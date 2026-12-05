include!("replay_edges_helpers.inc");
#[test]fn pattern_line(){
 use solid_model::{SketchRowDirection,SketchDatum};
 for ring in [false,true]{for copy in [false,true]{
 let(mut d,s)=simple();let a=l(&mut d,s,[10.,0.],[30.,0.]);
 let copies=if ring {let origin=d.sketch_datum(s,SketchDatum::Origin).unwrap();d.sketch_ring(s,&[a],3,origin).unwrap()} else {d.sketch_row(s,&[a],3,18.,SketchRowDirection::Y).unwrap()};
 let k=if copy{copies[0]}else{a};let (p,q)=cv(&d,s,k).ends().unwrap();let u=pt(&d,s,p);let v=pt(&d,s,q);let m=[(u[0]+v[0])/2.,(u[1]+v[1])/2.];let n=[(v[1]-u[1])/4.,(u[0]-v[0])/4.];
 l(&mut d,s,[m[0]+n[0],m[1]+n[1]],[m[0]-n[0],m[1]-n[1]]);
 save(&mut d,&format!("line-pattern-{ring}-{copy}-before"));let ans=d.sketch_trim(s,k,[(u[0]+m[0])/2.,(u[1]+m[1])/2.]);
 let mut lengths=vec![];for id in std::iter::once(&a).chain(copies.iter()){let(p,q)=cv(&d,s,*id).ends().unwrap();let(u,v)=(pt(&d,s,p),pt(&d,s,q));lengths.push((*id,(v[0]-u[0]).hypot(v[1]-u[1])));}
 eprintln!("PATTERN ring={ring} copy={copy} {ans:?} lengths {lengths:?}");save(&mut d,&format!("line-pattern-{ring}-{copy}-after"));
 }}
}
#[test]fn tangent_held_on_short_piece(){
 let(mut d,s)=simple();let circle=circ(&mut d,s,[0.,0.],10.);let top=l(&mut d,s,[-11.,10.],[40.,10.]);let bottom=l(&mut d,s,[-20.,-10.],[20.,-10.]);d.sketch_constrain_many(s,&[Tangent(top,circle),Tangent(bottom,circle)]).unwrap();
 let cut0=d.sketch_trim(s,circle,[10.,0.]);eprintln!("SETUP {cut0:?} {}",state(&d,s));
 l(&mut d,s,[2.,6.],[2.,14.]);l(&mut d,s,[8.,6.],[8.,14.]);
 let cut1=d.sketch_trim(s,top,[5.,10.]);eprintln!("MIDDLE {cut1:?} {}",state(&d,s));save(&mut d,"explicit-split");
 let cut2=d.sketch_trim(s,top,[20.,10.]);eprintln!("DELETE LONG {cut2:?} {}",state(&d,s));save(&mut d,"explicit-survivor");
}
#[test]fn normal_window_relation_then_remove(){
 let mut d=Document::open(&out().join("oblique-point-related.solid")).unwrap();let s=1;
 eprintln!("WINDOW BEFORE {}",state(&d,s));let g=d.sketch_geometry(s).unwrap();let (a,b,p)=g.constraints.iter().find_map(|r|match r.1{TangentAt(a,b,p)=>Some((a,b,p)),_=>None}).unwrap();let line=if cv(&d,s,a).ends().is_some(){a}else{b};let circle=if line==a{b}else{a};let on=g.constraints.iter().find(|r|r.1==PointOn(p,circle)).unwrap().0;assert!(d.sketch_unconstrain(s,on));
 let dimension=g.constraints.iter().find(|r|matches!(r.1,Diameter(_,_)|Radius(_,_))).unwrap().0;let resize=d.sketch_set_dimension(s,dimension,12.);
 let (a,b)=cv(&d,s,line).ends().unwrap();let(u,v,c)=(pt(&d,s,a),pt(&d,s,b),pt(&d,s,cv(&d,s,circle).center().unwrap()));let dist=((v[0]-u[0])*(u[1]-c[1])-(v[1]-u[1])*(u[0]-c[0])).abs()/(v[0]-u[0]).hypot(v[1]-u[1]); eprintln!("WINDOW AFTER resize={resize:?} centre_to_line={dist} {}",state(&d,s));save(&mut d,"window-disconnected");}

