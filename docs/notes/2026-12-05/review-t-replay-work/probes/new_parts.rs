use solid_model::{Document,Kind,DrawRelation};
use solid_engine::{Constraint::*,Curve,Outline,Plane,Segment,P2};
use std::path::PathBuf;
fn line(d:&mut Document,s:u64,a:P2,b:P2)->u32{d.sketch_add_path(s,a,&[Segment::Line{to:b}],&[]).unwrap()[0]}
fn arc(d:&mut Document,s:u64,c:P2,r:f64,a:f64,e:f64,shared:&[DrawRelation])->u32{
 let p=|u:f64|[c[0]+r*u.to_radians().cos(),c[1]+r*u.to_radians().sin()];
 d.sketch_add_path(s,p(a),&[Segment::Arc{through:p((a+e)/2.),to:p(e)}],shared).unwrap()[0]
}
fn circle(d:&mut Document,s:u64,c:P2,r:f64)->u32{let id=d.try_sketch_add(s,Outline::Circle{center:c,radius:r}).unwrap();let Kind::Sketch(ref sk)=d.item(s).unwrap().kind else{panic!()};sk.outlines.iter().find(|q|q.0==id).unwrap().1[0]}
#[test]fn make_main_authored_parts(){
 let out=PathBuf::from(std::env::var("REPLAY_PARTS").unwrap());
 for (i,pair) in ["line-circle","line-arc","arc-arc","arc-circle","circle-circle"].iter().enumerate(){
 for (j,mode) in ["end","interior","point_on","coincident","midpoint","fixed","overdefined"].iter().enumerate(){
 let name=format!("{pair}-{mode}");let mut d=Document::new();let s=d.add_sketch(Plane::Xy);
 let x=2.375+0.75*i as f64;let y=-4.25+0.375*j as f64;let r=12.125+j as f64/4.;let r2=4.75+i as f64/2.;
 let at=[x+r,y];let full=*mode=="interior"||*mode=="midpoint";let a=if pair.ends_with("arc")||*pair=="arc-circle"{arc(&mut d,s,[x,y],r,-100.,if full{58.}else{0.},&[])}else{circle(&mut d,s,[x,y],r)};
 let b=if pair.starts_with("line"){line(&mut d,s,[at[0],y-if full{8.75}else{0.}],[at[0],y+8.75])}
 else if *pair=="arc-arc"{arc(&mut d,s,[at[0]+r2,y],r2,if full{125.}else{180.},285.,&[])}else{circle(&mut d,s,[at[0]+r2,y],r2)};
 let cv=|d:&Document,id|d.sketch_geometry(s).unwrap().curves.into_iter().find(|q|q.0==id).unwrap().1;
 let gp=|d:&Document,p|d.sketch_geometry(s).unwrap().points.into_iter().find(|q|q.0==p).unwrap().1;
 let mut cmds=vec![];let mut constrain=|d:&mut Document,c|{let result=d.sketch_constrain(s,c);cmds.push(format!("{c:?}={result:?}"));};
 let contact_end=[a,b].into_iter().filter_map(|id|cv(&d,id).ends().map(|(u,v)|(id,[u,v]))).flat_map(|(id,ps)|ps.map(|p|(id,p))).find(|&(_,p)|{let v=gp(&d,p);(v[0]-at[0]).hypot(v[1]-at[1])<1e-7});
 if ["point_on","fixed","overdefined"].contains(mode){if let Some((id,p))=contact_end{constrain(&mut d,PointOn(p,if id==a{b}else{a}));}else{let p=d.sketch_add_point(s,at,&[]).unwrap();constrain(&mut d,PointOn(p,a));constrain(&mut d,PointOn(p,b));}}
 if *mode=="coincident"{let p=d.sketch_add_point(s,at,&[]).unwrap();constrain(&mut d,PointOn(p,a));let q=contact_end.filter(|(k,_)|*k==b).map(|q|q.1).unwrap_or_else(||{let q=d.sketch_add_point(s,at,&[]).unwrap();constrain(&mut d,PointOn(q,b));q});constrain(&mut d,Coincident(p,q));}
 if *mode=="midpoint"{let mid=d.sketch_add_point(s,at,&[]).unwrap();let l=if pair.starts_with("line"){b}else{line(&mut d,s,[at[0]-2.,y-2.],[at[0]+2.,y+2.])};constrain(&mut d,Midpoint(mid,l));constrain(&mut d,PointOn(mid,a));if l!=b{constrain(&mut d,PointOn(mid,b));}}
 constrain(&mut d,Tangent(a,b));
 if *mode=="fixed"||*mode=="overdefined"{for (p,_) in d.sketch_geometry(s).unwrap().points{constrain(&mut d,Fix(p));}
 for (c,cr) in d.sketch_geometry(s).unwrap().curves{if let Curve::Circle{radius,..}=cr{constrain(&mut d,Radius(c,radius));}}
 if *mode=="overdefined"{constrain(&mut d,Tangent(a,b));constrain(&mut d,Fix(1));}}
 let before=d.sketch_state(s).unwrap().freedom;
 // Some profiles can be extruded directly. A separate round stock gives every other
 // document a measurable body alongside the open drawing.
 if d.extrude(s,6.25).is_none(){let stock=d.add_sketch(Plane::Xy);circle(&mut d,stock,[x+41.,y+2.],r2+0.5);d.extrude(stock,7.5).unwrap();}
 d.save(&out.join(format!("{name}.solid"))).unwrap();eprintln!("CASE {name}: freedom {before} {}",cmds.join(" | "));
 }}}

