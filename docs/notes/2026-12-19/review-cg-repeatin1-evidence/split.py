from pathlib import Path
f=Path('probe.rs');s=f.read_text()
s=s.replace('if mode == "negative" {','''if mode=="split"{
 for x in [-28.,28.]{
 let (mut d,b)=stock(e,0.,-50.,12.,16.,-6.);
 let m=mesh(&d,b,e);let q=[x,-50.,10.];let p=[x,0.,10.];let r=later(&mut d,b,&m,k,p,q);
 let pick=d.item(r).unwrap().pick_names[0].as_ref().unwrap();assert_eq!(pick.ends.len(),2);
 let w=insert(&mut d,b,linear(120.,2),true).unwrap();let mm=mesh(&d,w,e);
 let now=mm.edge_name_at(mm.edge_at(q).unwrap() as usize,q).unwrap();
 let written=d.item(r).unwrap().pick_names[0].as_ref().unwrap();
 println!("SPLIT {x} faces={} ends={} beside={} {:?}",written.faces==now.faces,written.ends==now.ends,written.piece_beside==now.piece_beside,written.ends);
 file(&d,&format!("split-{x}"));
 check(&format!("split/front/{x}"),&d,r,e,k,p,q,198842.5);
 assert_eq!(written.ends,now.ends,"split edge at {x}, ends missing repeat 0");
 }
 }
 if mode == "negative" {''')
assert 'if mode=="split"' in s
f.write_text(s)
