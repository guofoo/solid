include!("replay_edges_helpers.inc");
fn read(n:&str)->Document{Document::open(&out().join(format!("{n}.solid"))).unwrap()}
#[test]fn old_cut_and_reverse(){
 let mut d=read("old-explicit-split");let old=2;let other=6;let s=1;
 for k in [old,other]{eprintln!("OLD {k} {:?}",cv(&d,s,k));}
 let (a,_)=cv(&d,s,other).ends().unwrap();eprintln!("MOVE {:?}",d.sketch_move_point(s,a,[-12.,9.]));let before=d.to_json();
 let(f,g)=cv(&d,s,old).ends().unwrap();let(x,y)=(pt(&d,s,f),pt(&d,s,g));let at=[(x[0]+y[0])/2.,(x[1]+y[1])/2.];let result=d.sketch_trim(s,old,at);eprintln!("AFTER OLD {result:?} {}",state(&d,s));save(&mut d,"old-split-after");
 for mut doc in [Document::from_json(&before).unwrap(),d]{let(a,b)=cv(&doc,s,other).ends().unwrap();let _=doc.sketch_constrain(s,Fix(b));let result=doc.sketch_move_point(s,a,[-12.,7.]);eprintln!("DRAG OLD {result:?} {:?} {:?}",pt(&doc,s,a),pt(&doc,s,b));}
 let mut d=read("angle-true-before");let pre=d.to_json();let resp=d.sketch_constrain(1,Angle(2,3,60.));eprintln!("ANGULAR COUNTERFACTUAL {resp:?} state_changed={}",d.to_json()!=pre);}
#[test]fn three_new(){
 let mut d=read("explicit-split");let s=1;
 for(k,at) in [(2,[20.,10.]),(6,[-5.,10.]),(6,[1.,10.])] {let ans=d.sketch_trim(s,k,at);eprintln!("THREE id={k} at={at:?} answer={ans:?} {:?}",d.sketch_geometry(s).unwrap().constraints);}
 save(&mut d,"three-true");}
#[test]fn zero_vs_coincident(){
 for f in ["f-zero-before","f-zero-control"]{
 let mut d=read(f);let s=1;assert!(d.sketch_unconstrain(s,4));eprintln!("ZERO {f} {} {:?}",state(&d,s),d.take_name_notes());let fix=d.sketch_constrain(s,Fix(3));let mov=d.sketch_move_point(s,4,[21.,4.]);eprintln!("ZERO DRAG {f} fix={fix:?} moved={mov:?} {}",state(&d,s));save(&mut d,&format!("{f}-drag"));}}
#[test]fn mirror_away(){use solid_model::{LooseCurve,SketchPoint::At};
 let mut d=read("oblique-point-related");let s=1;let axis=d.sketch_add_curve(s,LooseCurve::Line{a:At([30.,-20.]),b:At([30.,20.])}).unwrap();let ids=d.sketch_mirror(s,&[1,2],axis);
 eprintln!("MIRROR {ids:?} {}",state(&d,s));eprintln!("SIZE {:?}",d.sketch_set_dimension(s,3,12.));save(&mut d,"f-mirror-offset");}
