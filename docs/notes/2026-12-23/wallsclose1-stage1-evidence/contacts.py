from pathlib import Path
d=Path(__file__).parent
s=(d/'indexed.rs').read_text()
s=s[:s.index('fn main()')].replace('if !ok && id.starts_with("C") && std::env::var("OUTPUT").is_ok(){save(id,&[a,b]);}', '''if id.starts_with("C")||id.ends_with("-8") {contact(id,a,b);}''')
s+='''
fn contact(id:&str,a:&TriMesh,b:&TriMesh){
 let mut planes=0;let mut touches=[0;2];let mut shared=0;let mut witness=String::new();let mut pexample=String::new();
 let bb=b.bounding_box();let e=1e-8;
 let point=|p:Vec3d|format!("{:.10},{:.10},{:.10}",p.x,p.y,p.z);
 let boxes=|m:&TriMesh|->Vec<_>{(0..m.triangle_count()).map(|i|{let(p,q,r)=m.triangle_vertices(i);
 let lo=dvec3(p.x.min(q.x).min(r.x),p.y.min(q.y).min(r.y),p.z.min(q.z).min(r.z));
 let hi=dvec3(p.x.max(q.x).max(r.x),p.y.max(q.y).max(r.y),p.z.max(q.z).max(r.z));
 (lo,hi,[p,q,r],m.triangle_normal(i))}).collect()};
 let apart=|p:Vec3d,q:Vec3d|p.x+e<q.x||p.y+e<q.y||p.z+e<q.z;
 let aa=boxes(a);let bs=boxes(b);
 for (i,&(x,y,ta,na)) in aa.iter().enumerate(){
 if apart(y,bb.min)||apart(bb.max,x){continue;}
 for (j,&(u,v,tb,nb)) in bs.iter().enumerate(){
 if apart(y,u)||apart(v,x){continue;}
 if na.dot(nb).abs()>1.-1e-12&&tb.iter().all(|&p|(p-ta[0]).dot(na).abs()<e)&&ta.iter().all(|&p|(p-tb[0]).dot(nb).abs()<e) {
 planes+=1;
 if pexample.is_empty(){pexample=format!("{i}/{j} n={} d={:.10}",point(na),ta[0].dot(na));}
 }
 for (k,(t,h)) in [(ta,tb),(tb,ta)].into_iter().enumerate(){
 for p in t{
 for l in 0..3{
 let (q,r)=(h[l],h[(l+1)%3]);let z=r-q;let len=z.length();
 if p.distance(q)<e{shared+=1;}
 if len<=e{continue;}
 let f=(p-q).dot(z)/len;
 if f>e&&f<len-e&&p.distance(q+z*(f/len))<e{
 touches[k]+=1;
 if witness.is_empty(){witness=format!("{i}/{j} side{k} {} on {} to {}",point(p),point(q),point(r));}
 }
 }
 }
 }
 }}
 println!("CONTACT\t{id}\t{planes}\t{}\t{}\t{}\t{pexample}\t{witness}",shared/2,touches[0],touches[1]);
}
'''
s+=(d/'indexed.rs').read_text().split('fn main(){')[1].join(['fn main(){',''])
s=s.replace('if !closed(&out)&&first{first=false;save(&id,&[&a,b]);}','if i==7{break;}')
s=s.replace('for (i,b) in ms[1..].iter().enumerate(){','for (i,b) in ms[1..].iter().enumerate(){').replace('run(&ms[0],&a,BoolOp::Difference,&format!("loft{}-diff",j+10));','')
s=s.replace('if id.starts_with("C")','if (id.starts_with("C")&&std::env::var("GEOM").is_ok())')
(d/'geo.rs').write_text(s)
