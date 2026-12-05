include!("replay_edges_helpers.inc");
fn arc(d:&mut Document,s:u64,first:f64,last:f64)->u32{let xy=|deg:f64| [10.*deg.to_radians().cos(),10.*deg.to_radians().sin()];d.sketch_add_path(s,xy(first),&[Segment::Arc{through:xy((first+last)/2.),to:xy(last)}],&[]).unwrap()[0]}
fn drag(d:&Document,s:u64,id:u32,target:P2)->String{
 let mut t=Document::from_json(&d.to_json()).unwrap();let (a,b)=cv(&t,s,id).ends().unwrap();let fix=t.sketch_constrain(s,Fix(a));let result=t.sketch_move_point(s,b,target);format!("fix={fix:?} drag={result:?} near={:?} tip={:?}",pt(&t,s,a),pt(&t,s,b))}
#[test]fn h_round(){
 for eq in [false,true]{let(mut d,s)=simple();let base=arc(&mut d,s,0.,60.);let other=arc(&mut d,s,90.,140.);
 let(c1,c2)=(cv(&d,s,base).center().unwrap(),cv(&d,s,other).center().unwrap());
 l(&mut d,s,[10.,0.],[16.,0.]);let mut c=vec![Coincident(c1,c2),Diameter(base,20.)];if eq{c.push(Equal(base,other));}
 eprintln!("Hround equal={eq} add={:?}",d.sketch_constrain_many(s,&c));let target=[-9.,9.];eprintln!("BEFORE {}",drag(&d,s,other,target));let cut=d.sketch_trim(s,base,[8.66,5.]);eprintln!("Hround {eq} cut={cut:?} {}",state(&d,s));eprintln!("AFTER {}",drag(&d,s,other,target));save(&mut d,&format!("h-round-{eq}"));}}
#[test]fn h_line(){
 for two in [false,true]{let(mut d,s)=simple();let base=l(&mut d,s,[0.,0.],[10.,0.]);let other=l(&mut d,s,[10.,0.],[17.,0.]);let(p,q)=cv(&d,s,other).ends().unwrap();let c=if two {PointOn(q,base)}else{Parallel(base,other)};
 eprintln!("Hline two={two} add={:?}",d.sketch_constrain_many(s,&[Horizontal(base),PointOn(p,base),c]));
 eprintln!("BEFORE {}",drag(&d,s,other,[17.,4.]));let cut=d.sketch_trim(s,base,[5.,0.]);eprintln!("Hline {two} {cut:?} {}",state(&d,s));eprintln!("AFTER {}",drag(&d,s,other,[17.,4.]));save(&mut d,&format!("h-line-{two}"));}}
fn pieces()->(Document,u32,u32){let(mut d,s)=simple();let whole=l(&mut d,s,[-12.,0.],[12.,0.]);d.sketch_constrain(s,Horizontal(whole)).unwrap();
 for x in [-2.,2.]{l(&mut d,s,[x,-4.],[x,4.]);}
 let cut=d.sketch_trim(s,whole,[0.,0.]);eprintln!("SPLIT {cut:?}");let piece=d.sketch_geometry(s).unwrap().curves.last().unwrap().0;(d,whole,piece)}
#[test]fn double_named(){
 for mode in 0..3{let(mut d,old,new)=pieces();let s=1;let(p,_)=cv(&d,s,new).ends().unwrap();
 let ties=match mode {0=>vec![Equal(old,new)],1=>vec![PointOn(p,old),Parallel(old,new)],_=>vec![Parallel(old,new)]};
 let added=d.sketch_constrain_many(s,&ties);eprintln!("BOTH {mode} added={added:?} {}",state(&d,s));
 save(&mut d,&format!("both-{mode}-before"));let(a,b)=cv(&d,s,old).ends().unwrap();let(u,v)=(pt(&d,s,a),pt(&d,s,b));let cut=d.sketch_trim(s,old,[(u[0]+v[0])*0.5,(u[1]+v[1])*0.5]);eprintln!("BOTH {mode} gone={cut:?} {}",state(&d,s));save(&mut d,&format!("both-{mode}-after"));}}
#[test]fn previous_build(){
 let mut d=Document::open(&out().join("old-overhangs-once.solid")).unwrap();let s=1;
 eprintln!("OLD INPUT {}",state(&d,s));let geo=d.sketch_geometry(s).unwrap();
 for &(k,c) in &geo.curves{if let Some((a,b))=c.ends(){let(u,v)=(pt(&d,s,a),pt(&d,s,b));if u[1].abs()<1e-9 && v[1].abs()<1e-9{eprintln!("OLD piece {k} {} -> {}",u[0],v[0])}}}
 let mut ids:Vec<_>=geo.curves.iter().filter_map(|(k,c)|{let(a,b)=c.ends()?;let(u,v)=(pt(&d,s,a),pt(&d,s,b));(u[1].abs()<1e-9&&v[1].abs()<1e-9).then_some((*k,a,b))}).collect();
 if ids.len()>=2{ids.sort();let(k,a,b)=ids[0];let(other,_,far)=ids[1];let farxy=pt(&d,s,far);let after=[farxy[0]+1.,farxy[1]+1.];let was=d.sketch_move_point(s,far,after);let(u,v)=(pt(&d,s,a),pt(&d,s,b));eprintln!("OLD after drag {was:?} {} {}",state(&d,s),drag(&d,s,other,after));let ans=d.sketch_trim(s,k,[(u[0]+v[0])*0.5,(u[1]+v[1])*0.5]);eprintln!("OLD gone {ans:?} {}, {}",state(&d,s),drag(&d,s,other,after));save(&mut d,"old-overhangs-gone");}}
#[test]fn three_cuts_and_contact(){
 let mut d=Document::open(&out().join("explicit-split.solid")).unwrap();let s=1;
 for (k,at) in [(1,[20.,10.]),(6,[-5.,10.]),(6,[1.,10.])] {let ans=d.sketch_trim(s,k,at);eprintln!("THIRD {k} {at:?} {ans:?} {}",state(&d,s));}
 save(&mut d,"third-cut");}
