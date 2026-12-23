pub(crate) fn inspect(kind:&str, m:&TriMesh,op:&[(usize, FacePick)]) {
 let Some(&(_,p))=op.first() else{return};
 let nn=p.normal;let n=dvec3(nn[0],nn[1],nn[2]);let o=dvec3(p.point[0],p.point[1],p.point[2]);
 let u=if nn[0].abs()<0.9{dvec3(1.,0.,0.)}else{dvec3(0.,1.,0.)};let v=n.cross(u);
 let cap:Vec<Triangle>=(0..m.triangle_count()).filter(|&i|direct::on_cap(m,i,p,1e-8)).map(|i|m.triangles[i].map(|j|{let a=m.vertices[j as usize]-o;[a.dot(u),a.dot(v)]})).collect();
 let area=cap.iter().map(|&[[a,b],[c,d],[e,f]]|((c-a)*(f-b)-(d-b)*(e-a)).abs()*0.5).sum::<f64>();
 let far=m.vertices.iter().map(|&p|(p-o).dot(n)).fold(f64::NEG_INFINITY,f64::max);
 let mut levels:Vec<_>=cap.iter().flatten().map(|p|p[1]).collect();
 levels.sort_unstable_by(f64::total_cmp);levels.dedup_by(|x,y|(*x-*y).abs()<1e-8);
 let mut width=0_f64;
 if kind!="stock"&&kind!="tool" {
  for h in levels.windows(2){
   let r=sections(&cap,0.5*(h[0]+h[1]),1e-8);
   for e in r.windows(2){width=width.max(e[1][0]-e[0][1]);}
  }
 }
 let bb=m.bounding_box();
 let signed=super::volume(m,bb.min);
 let mut edges=HashMap::new();
 for tri in &m.triangles {
  let pts=tri.map(|j|{let q=m.vertices[j as usize];[q.x+0.,q.y+0.,q.z+0.].map(f64::to_bits)});
  for i in 0..3 {let (a,b)=(pts[i],pts[(i+1)%3]);if a<b{*edges.entry((a,b)).or_insert(0i32)+=1;}else if a>b{*edges.entry((b,a)).or_insert(0i32)-=1;}}
 }
 let mut count=0;let mut longest=0_f64;
 for ((a,b),x) in edges{if x!=0{count+=x.unsigned_abs();longest=longest.max((0..3).map(|i|(f64::from_bits(a[i])-f64::from_bits(b[i])).powi(2)).sum::<f64>().sqrt());}}
 eprintln!("DIAG\t{kind}\t{}\t{}\t{}\t{area}\t{far}\t{width}\t{signed}\t{count}\t{longest}",m.triangle_count(),super::closed(m),cap.len());
 if let Ok(dir)=std::env::var("SAVE_TRI") {
   use std::io::Write;
   let mut f=std::io::BufWriter::new(std::fs::OpenOptions::new().create(true).append(true).open(format!("{dir}/{kind}.tri")).unwrap());
   writeln!(f,"{}",m.triangle_count()).unwrap();
   for tri in &m.triangles {for &j in tri{let a=m.vertices[j as usize];writeln!(f,"{} {} {}",a.x,a.y,a.z).unwrap();}}
 }
}
