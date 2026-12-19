use makepad_csg_graph::{BoolMode, Evaluator, Graph, NodeId, Op};
use makepad_csg_mesh::TriMesh;
const EPS:f64=1e-8;
type BuildError=String;
fn shell_error(e:makepad_csg_graph::Failure,_:f64)->String{e.message.to_string()}
fn dot(a:[f64;3],b:[f64;3])->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn push(g:&mut Graph,op:Op)->Result<NodeId,String>{g.push(op).map_err(|_|"push".to_string())}
fn sample(stage:&str,m:&TriMesh){
 let mut area=0.;let mut vol=0.;let mut cap=[0.;2];let mut biggest:[f64;2]=[0.;2];let mut planes=std::collections::BTreeMap::new();
 for i in 0..m.triangles.len(){
 let(a,b,c)=m.triangle_vertices(i);let cross=(b-a).cross(c-a)*0.5;
 let s=cross.length();area+=s;vol+=a.dot(cross)/3.;
 for (j,y) in [-12.,12.].into_iter().enumerate(){
 if [a,b,c].iter().all(|p|(p.y-y).abs()<1e-11){cap[j]+=s;biggest[j]=biggest[j].max(s)}
 }
 if stage=="shell" && s>1e-16 {
 let n=cross*(1./s);
 for (axis,v) in [n.x,n.y,n.z].into_iter().enumerate(){if v.abs()>0.999999{
 let p=[a.x,a.y,a.z][axis];*planes.entry(format!("{}{}@{:.10}",["X","Y","Z"][axis],v.signum(),p)).or_insert(0.)+=s;
 }}
 }
 }
 println!("{stage} tris={} vol={vol} area={area} ends={cap:?} largest={biggest:?}",m.triangles.len());if stage=="shell"{println!("{planes:?}")}
}
fn main(){
 for (count,t) in [(3,6e-8),(2,1.6e-7),(3,1.6e-7),(2,1.2e-7),(3,1.2e-7),(2,2.4e-7),(3,2.4e-7),(3,0.1)]{
 println!("open={count} t={t}");
 let mut graph=Graph::new();let mut ev=Evaluator::new();
 let source=graph.push(Op::Box{size:[20.,24.,12.],radius:0.}).unwrap();
 let mesh=ev.mesh(&graph,source,None).unwrap();
 let opened=(0..mesh.triangles.len()).filter(|&i|{let n=mesh.triangle_normal(i); n.y.abs()>0.99 || count==3 && n.x>0.99}).collect();
 let cavity=wall_layers(&mut graph,&mut ev,source,&mesh,t,&opened,&||false).unwrap();
 sample("cavity",&ev.mesh(&graph,cavity,None).unwrap());
 let tag=graph.push(Op::Tag{source:cavity,tag:u32::MAX-1}).unwrap();
 let result=graph.push(Op::Boolean{mode:BoolMode::Difference,a:source,b:vec![tag]}).unwrap();
 sample("shell",&ev.mesh(&graph,result,None).unwrap());
 }}
fn wall_layers(
    graph: &mut Graph,
    evaluator: &mut Evaluator,
    source: NodeId,
    mesh: &TriMesh,
    t: f64,
    opened: &std::collections::HashSet<usize>,
    stop: &dyn Fn() -> bool,
) -> Result<NodeId, BuildError> {
    // Polar dual: each face of the hull of the unit normals gives one
    // intersection of the tangent planes. Its outward normal divided by its
    // distance from the origin is that corner of the unit offset polyhedron.
    let mut normals = Vec::new();
    for i in 0..mesh.triangles.len() {
        if stop() {
            return Err(String::from("Build cancelled."));
        }
        let v = mesh.triangle_normal(i);
        let n = [v.x, v.y, v.z];
        if v.is_finite() && v.length_sq() > 0.9 && !normals.iter().any(|&a| dot(a, n) > 1. - 1e-12) {
            normals.extend([n, n.map(|x| -x)]);
        }
    }
    let dual = push(graph, Op::Hull { points: normals })?;
    let hull = evaluator.mesh(graph, dual, Some(stop)).map_err(|e| shell_error(e, t))?;
    let mut offsets = Vec::new();
    for i in 0..hull.triangles.len() {
        let n = hull.triangle_normal(i);
        let d = hull.triangle_vertices(i).0.dot(n);
        if !(d > 0.) {
            return Err(String::from(format!("The face planes cannot enclose a {t} mm cavity.")));
        }
        let corner = n * (t / d);
        if !offsets.iter().any(|p| corner.distance(*p) < EPS) {
            offsets.push(corner);
        }
    }
    let mut tools = Vec::new();
    println!("offsets={offsets:?}");
    for i in 0..mesh.triangles.len() {
        if stop() {
            return Err(String::from("Build cancelled."));
        }
        let (a, b, c) = mesh.triangle_vertices(i);
        if opened.contains(&i) {
            continue;
        }
        let mut points = Vec::new();
        for v in [a, b, c] {
            for &o in &offsets {
                let p = v + o;
                points.push([p.x, p.y, p.z]);
            }
        }
        tools.push(push(graph, Op::Hull { points })?);
    sample("sweep",&evaluator.mesh(graph,*tools.last().unwrap(),None).unwrap());
    }
    push(graph, Op::Boolean { mode: BoolMode::Difference, a: source, b: tools })
}
