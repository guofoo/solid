// Input: vertex and face counts, XYZ triples, index triples + tag, hull count,
// then per hull the number of points followed by XYZ triples.
// A negative hull count supplies a second mesh instead.
use makepad_csg_graph::{Graph,Op,Evaluator,TriMesh,BoolMode};
use makepad_csg_math::dvec3;
use std::{sync::Arc,io::Read};
fn read(it:&mut std::str::SplitWhitespace)->TriMesh{
 let mut m=TriMesh::new();
 let n:usize=it.next().unwrap().parse().unwrap();
 let f:usize=it.next().unwrap().parse().unwrap();
 for _ in 0..n{let [x,y,z]=std::array::from_fn(|_|it.next().unwrap().parse().unwrap());m.add_vertex(dvec3(x,y,z));}
 for _ in 0..f{let [a,b,c,t]=std::array::from_fn(|_|it.next().unwrap().parse().unwrap());m.add_tagged_triangle(a,b,c,t);}
 m
}
fn emit(name:&str,m:&TriMesh){
 println!("{}\t{:?}\t{:?}\t{:?}",name,m.vertices.iter().map(|p|[p.x,p.y,p.z]).collect::<Vec<_>>(),m.triangles,m.tags);
}
fn main(){
 let mut input=String::new();std::io::stdin().read_to_string(&mut input).unwrap();
 let mut it=input.split_whitespace();let stock=read(&mut it);
 let count:i32=it.next().unwrap().parse().unwrap();
 let mut tools=vec![];
 if count<0{tools.push(Op::Mesh{mesh:Arc::new(read(&mut it))});}
 for _ in 0..count{
 let n:usize=it.next().unwrap().parse().unwrap();
 let points=(0..n).map(|_|std::array::from_fn(|_|it.next().unwrap().parse().unwrap())).collect();
 tools.push(Op::Hull{points});
 }
 let center=(stock.bounding_box().min+stock.bounding_box().max)*0.5;
 for mode in std::env::args().skip(1){
 let mut g=Graph::new();let mut e=Evaluator::new();
 let mut a0=stock.clone();let mut ops=tools.clone();
 let transform=|m:&mut TriMesh|{
 if mode=="weld"{m.weld_vertices(1e-8);}
 if mode=="center"{for v in &mut m.vertices{*v=*v-center;}}
 if mode=="reverse" && count<0{m.triangles.reverse();m.tags.reverse();}
 };
 transform(&mut a0);
 let a=g.push(Op::Mesh{mesh:Arc::new(a0)}).unwrap();
 if mode=="reverse"{ops.reverse();}
 let mut b=vec![];
 for mut op in ops{
 match &mut op{
 Op::Hull{points} if mode=="center"=>for p in points{p[0]-=center.x;p[1]-=center.y;p[2]-=center.z;},
 Op::Mesh{mesh}=>transform(Arc::make_mut(mesh)),_=>{}
 }
 let mut id=g.push(op).unwrap();
 if mode=="weld" && count>0{let mut m=(*e.mesh(&g,id,None).unwrap()).clone();transform(&mut m);id=g.push(Op::Mesh{mesh:Arc::new(m)}).unwrap();}
 b.push(id);
 if mode=="prefix"{emit("hull",&*e.mesh(&g,id,None).unwrap());let step=g.push(Op::Boolean{a,b:b.clone(),mode:BoolMode::Difference}).unwrap();emit("partial",&*e.mesh(&g,step,None).unwrap());}
 }
 let out=g.push(Op::Boolean{a,b,mode:BoolMode::Difference}).unwrap();
 match e.mesh(&g,out,None){Ok(m)=>emit(&mode,&m),Err(_)=>println!("{mode}\tempty")}
 }
}
