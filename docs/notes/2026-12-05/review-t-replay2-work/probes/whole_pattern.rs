include!("replay_edges_helpers.inc");
#[test]fn whole(){
 use solid_model::{SketchDatum,SketchRowDirection};
 for ring in [false,true]{for copy in [false,true]{let(mut d,s)=simple();let a=l(&mut d,s,[10.,0.],[30.,0.]);
 let members=if ring{let o=d.sketch_datum(s,SketchDatum::Origin).unwrap();d.sketch_ring(s,&[a],3,o).unwrap()}else{d.sketch_row(s,&[a],3,18.,SketchRowDirection::Y).unwrap()};let k=if copy{members[0]}else{a};let (u,v)=cv(&d,s,k).ends().unwrap();let (u,v)=(pt(&d,s,u),pt(&d,s,v));let m=[(u[0]+v[0])/2.,(u[1]+v[1])/2.];let n=[(v[1]-u[1])/8.,(u[0]-v[0])/8.];
 l(&mut d,s,[u[0]-n[0],u[1]-n[1]],[u[0]+n[0],u[1]+n[1]]);
 let ans=d.sketch_trim(s,k,m);eprintln!("WHOLE ring={ring} copy={copy} removed={} ans={ans:?} {:?}",!d.sketch_geometry(s).unwrap().curves.iter().any(|c|c.0==k),d.sketch_geometry(s).unwrap().constraints);save(&mut d,&format!("whole-pattern-{ring}-{copy}"));
 } }}
