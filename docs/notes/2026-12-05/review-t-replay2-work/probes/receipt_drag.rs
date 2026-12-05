include!("replay_edges_helpers.inc");
#[test]fn receipt_drag(){
 for ring in [false,true]{for copy in [false,true]{let members=if ring{[1,6,9]}else{[1,2,3]};let tag=format!("line-pattern-{ring}-{copy}-after");
 for &target in &members{for only_seed in [false,true]{if only_seed && target==1{continue}
 let mut d=Document::open(&out().join(format!("{tag}.solid"))).unwrap();let s=1;
 for &k in &members{if k!=target&&(!only_seed||k==1){let(a,b)=cv(&d,s,k).ends().unwrap();for p in [a,b]{let _=d.sketch_constrain(s,Fix(p));}}}
 let(a,b)=cv(&d,s,target).ends().unwrap();for p in [a,b]{let start=pt(&d,s,p);let mut work=Document::from_json(&d.to_json()).unwrap();let ans=work.sketch_move_point(s,p,[start[0]+3.,start[1]+4.]);let end=pt(&work,s,p);let dist=(start[0]-end[0]).hypot(start[1]-end[1]);eprintln!("RECEIPT {tag} target {target} seedonly={only_seed} point={p} moved={dist:.10} answer={ans:?}");}
 }}}}}
