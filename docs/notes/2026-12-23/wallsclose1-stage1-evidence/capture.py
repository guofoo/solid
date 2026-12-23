from pathlib import Path
d=Path(__file__).parent
exec((d/'prepare').read_text().split("a='    push(")[0])
a='                        let raw = engine.evaluator.mesh(graph, shell, Some(stop)).map_err(|e| build_error(graph, e))?;'
b='        return erode(graph, tools);'
c='mod mitres;'
save('capture',{'mesh_engine.rs':[(a,'''                        if let Some(&(node,_,_))=turns.get(1) {
                            if let csg::Op::Shell{source,..}=&graph.node(node).op {
                                let m=engine.evaluator.mesh(graph,*source,Some(stop)).unwrap();
                                crate::shell::dump(&m);
                                return Err(BuildError::new(crate::shell::NOT_CLOSED));
                            }
                        }
'''+a)],'shell.rs':[(b,'''        dump(mesh);
        for &tool in &tools {dump(&evaluator.mesh(graph,tool,Some(stop)).unwrap());}
'''+b),(c,c+'''
pub(crate) fn dump(m:&TriMesh) {
 use std::io::{Write,BufWriter};
 let mut f=BufWriter::new(std::fs::OpenOptions::new().create(true).append(true).open(std::env::var("DUMP").unwrap()).unwrap());
 writeln!(f,"{} {} {}",m.vertices.len(),m.triangle_count(),m.tags.len()).unwrap();
 eprintln!("DUMP {}",m.triangle_count());
 for p in &m.vertices {writeln!(f,"{} {} {}",p.x,p.y,p.z).unwrap();}
 for t in &m.triangles {writeln!(f,"{} {} {}",t[0],t[1],t[2]).unwrap();}
 for x in &m.tags {writeln!(f,"{}",x).unwrap();}
}''')]})
c=(d/'cuts.rs').read_text()
c=c[:c.index('fn loft(')]+'''
fn load(file:&str)->Vec<TriMesh>{
 let s=std::fs::read_to_string(file).unwrap();
 let mut it=s.split_whitespace();let mut v=vec![];
 for _ in 0..2000{
 let Some(n)=it.next()else{break};let nv:usize=n.parse().unwrap();let n:usize=it.next().unwrap().parse().unwrap();let nt:usize=it.next().unwrap().parse().unwrap();assert!(nv<2000000&&n<500000&&nt<=n);
 let mut m=TriMesh::new();
 for _ in 0..nv {let mut q=||it.next().unwrap().parse().unwrap();m.vertices.push(dvec3(q(),q(),q()));}
 for _ in 0..n{m.triangles.push(std::array::from_fn(|_|it.next().unwrap().parse().unwrap()));}
 for _ in 0..nt{m.tags.push(it.next().unwrap().parse().unwrap());}
 v.push(m);}
 v
}
fn main(){
 let args:Vec<_>=std::env::args().collect();
 let v=load(&args[2]);
 match args[1].as_str(){
 "L"=>for (j,ms) in v.chunks(24).enumerate(){
 let mut a=ms[0].clone();let mut first=true;
 for (i,b) in ms[1..].iter().enumerate(){
 let id=format!("loft{}-{}",j+10,i+1);
 let out=run(&a,b,BoolOp::Difference,&id);
 if !closed(&out)&&first{first=false;save(&id,&[&a,b]);}
 a=out;
 }
 run(&ms[0],&a,BoolOp::Difference,&format!("loft{}-diff",j+10));
 },
 "U"|"D"=>{run(&v[0],&v[1],if args[1]=="U"{BoolOp::Union}else{BoolOp::Difference},"pair");},
 "C"=>for (j,l) in std::io::stdin().lines().take(300).enumerate(){let l=l.unwrap();let e:Vec<_>=l.split_whitespace().collect();let i:usize=e[0].parse().unwrap();let t=e[1].parse().unwrap();let cell=e.get(2).map(|x|x.parse().unwrap());shell(&v[i],t,&Open::Top,cell,1.,&format!("C{j}")).unwrap();},
 _=>unreachable!()}
}
'''
c=c.replace('writeln!(f,"{}",m.triangle_count()).unwrap();\n for i in 0..m.triangle_count(){let(a,b,c)=m.triangle_vertices(i);for p in [a,b,c]{writeln!(f,"{} {} {}",p.x,p.y,p.z).unwrap();}}', 'writeln!(f,"{} {} {}",m.vertices.len(),m.triangle_count(),m.tags.len()).unwrap();for p in &m.vertices{writeln!(f,"{} {} {}",p.x,p.y,p.z).unwrap();}for t in &m.triangles{writeln!(f,"{} {} {}",t[0],t[1],t[2]).unwrap();}for x in &m.tags{writeln!(f,"{}",x).unwrap();}')
(d/'indexed.rs').write_text(c)
