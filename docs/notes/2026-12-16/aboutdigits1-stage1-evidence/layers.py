import os,pathlib
p=pathlib.Path(os.environ['REPORT'])
src=pathlib.Path('crates/engine/src/shell.rs').read_text()
body=src[src.index('fn wall_layers('):src.index('pub(super) fn shell_error')].replace('    push(graph, Op::Boolean { mode: BoolMode::Difference, a: source, b: tools })','''    let mut cavity=source;
    for (i,tool) in tools.iter().enumerate(){
        let abc=mesh.triangle_vertices(i);
        cavity=push(graph,Op::Boolean{mode:BoolMode::Difference,a:cavity,b:vec![*tool]})?;
        let m=evaluator.mesh(graph,cavity,None).unwrap();
        stats(&format!("cut {} {:?}",i+1,abc),&m);
    }
    push(graph, Op::Boolean { mode: BoolMode::Difference, a: source, b: tools })''')
(p/'layers.rs').write_text('''
use makepad_csg_graph::{BoolMode,Evaluator,Graph,NodeId,Op};
use makepad_csg_mesh::TriMesh;
use makepad_csg_math::dvec3;
use solid_engine::BuildError;
const EPS:f64=1e-8;
fn dot(a:[f64;3],b:[f64;3])->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn push(g:&mut Graph,op:Op)->Result<NodeId,BuildError>{Ok(g.push(op).unwrap())}
fn shell_error(_:makepad_csg_graph::Failure,_:f64)->BuildError{panic!()}
fn stats(k:&str,m:&TriMesh){
let mut flux=dvec3(0.,0.,0.);let mut v=0.;let mut floor=0.;
for i in 0..m.triangles.len(){let(a,b,c)=m.triangle_vertices(i);let n=(b-a).cross(c-a)/2.;flux=flux+n;v+=a.dot(n)/3.;
if [a,b,c].iter().all(|p|(p.y-2.).abs()<1e-7){floor+=n.y;}}
println!("{} n={} V0={} Vmid={} Vmin={} floor={} flux={:?}",k,m.triangles.len(),v,v-20.*flux.y/3.,v-dvec3(-15.,0.,-7.5).dot(flux)/3.,floor,flux);
}
'''+body+'''
fn main(){for arg in std::env::args().skip(1){
let mut m=TriMesh::new();
for l in std::fs::read_to_string(arg).unwrap().lines(){
let a:Vec<f64>=l.split(|c:char|c=='['||c==']'||c==' '||c==',').filter_map(|s|s.parse().ok()).collect();
let mut tri=[0;3];
for j in 0..3{let v=dvec3(a[j*3+1],a[j*3+2],a[j*3+3]);
let id=if let Some(i)=m.vertices.iter().position(|p|*p==v){i}else{m.vertices.push(v);m.vertices.len()-1};
tri[j]=id as u32;}
m.triangles.push(tri);}
let mut g=Graph::new();let mut e=Evaluator::new();e.tolerance.min_segments=72;
let s=g.push(Op::Mesh{mesh:std::sync::Arc::new(m.clone())}).unwrap();
let open=(0..m.triangles.len()).filter(|&i|m.triangle_normal(i).y>0.999).collect();
stats("input",&m);
let c=wall_layers(&mut g,&mut e,s,&m,2.,&open,&||false).unwrap();stats("cavity",&e.mesh(&g,c,None).unwrap());
let b=g.push(Op::Boolean{mode:BoolMode::Difference,a:s,b:vec![c]}).unwrap();
stats("result",&e.mesh(&g,b,None).unwrap());}}
''')
exec((p/'compile.py').read_text().replace('probe','layers').replace("'solid_model'","'makepad_csg_graph','makepad_csg_mesh','makepad_csg_math'"))
