use makepad_csg_mesh::TriMesh;
use makepad_csg_math::{Vec3d,dvec3};
use makepad_csg_graph::{Open,P3,eval::transform_matrix};
use makepad_csg_cad as cad;
use makepad_csg_boolean::boolean::{mesh_boolean_report,FinishParams,BoolOp};
use std::io::{Write,BufWriter};
#[path="/Users/edwardtan/git/solid-new/.worktrees/new/reviewR/crates/engine/src/shell/closure.rs"]
mod closure;use closure::closed;
fn save(name:&str,ms:&[&TriMesh]){
 let mut f=BufWriter::new(std::fs::File::create(format!("{}/{}.tri",std::env::var("D").unwrap(),name)).unwrap());
 for m in ms{
 writeln!(f,"{} {} {}",m.vertices.len(),m.triangle_count(),m.tags.len()).unwrap();for p in &m.vertices{writeln!(f,"{} {} {}",p.x,p.y,p.z).unwrap();}for t in &m.triangles{writeln!(f,"{} {} {}",t[0],t[1],t[2]).unwrap();}for x in &m.tags{writeln!(f,"{}",x).unwrap();}
 }}
fn run(a:&TriMesh,b:&TriMesh,op:BoolOp,id:&str)->TriMesh{
 let finish=FinishParams{tolerance:(a.bounding_box().union(b.bounding_box()).size().length()*1e-6).clamp(1e-5,1e-3)};
 let (out,r)=mesh_boolean_report(a,b,op,finish);
 let ok=closed(&out);
 println!("{id} {} {} {} {} {} {} {} {} {:?}",a.triangle_count(),b.triangle_count(),out.triangle_count(),closed(a),closed(b),ok,cad::signed_volume(&out),out.bounding_box().max.y,r);
 if (id.starts_with("C")&&std::env::var("GEOM").is_ok())||id.ends_with("-8") {contact(id,a,b);}
 out
}
fn transform_mesh(mut out: TriMesh, at: P3, rotate: P3, scale: P3) -> TriMesh {
    let m = transform_matrix(at, rotate, scale);
    out.clear_normals();
    for p in &mut out.vertices {
        let q = [p.x, p.y, p.z];
        *p = dvec3(
            m[0][0] * q[0] + m[0][1] * q[1] + m[0][2] * q[2] + m[0][3],
            m[1][0] * q[0] + m[1][1] * q[1] + m[1][2] * q[2] + m[1][3],
            m[2][0] * q[0] + m[2][1] * q[1] + m[2][2] * q[2] + m[2][3],
        );
    }
    // A mirroring scale turns the triangles inside out.
    if scale[0] * scale[1] * scale[2] < 0.0 {
        for t in &mut out.triangles {
            t.swap(1, 2);
        }
    }
    out
}

struct Cavity {
    bvh: makepad_csg_mesh::bvh::Bvh,
    t: f64,
}

impl makepad_csg_sdf::Sdf3 for Cavity {
    fn distance(&self, p: Vec3d) -> f64 {
        self.bvh.signed_distance(p) + self.t
    }
}

fn shell(source: &TriMesh, t: f64, open: &Open, cell: Option<f64>, draft: f64,id:&str) -> Result<TriMesh, String> {
    if let Open::Faces(_) = open {
        return Err("a shell opens faces by name only on an exact body (m.brep.shell)".into());
    }
    if !(t > 0.0) {
        return Err("'thickness' must be positive".into());
    }
    let bb = source.bounding_box();
    let ext = bb.max - bb.min;
    let smallest = ext.x.min(ext.y).min(ext.z);
    if 2.0 * t >= smallest {
        return Err(format!("a {t} wall fills the object (its thinnest extent is {smallest:.2})"));
    }
    let cell = cell.unwrap_or((t / 3.0).clamp(0.1, 2.0) * draft);
    let largest = ext.x.max(ext.y).max(ext.z);
    let depth = ((largest / cell).log2().ceil() as usize).clamp(4, 8);
    let field = Cavity { bvh: makepad_csg_mesh::bvh::Bvh::build(source), t };
    let pad = dvec3(cell, cell, cell);
    let mut cavity = makepad_csg_sdf::sdf_to_mesh(field, bb.min - pad, bb.max + pad, depth);
    if cavity.triangles.is_empty() {
        return Err("the walls fill the object: nothing left to hollow".into());
    }
    if cad::signed_volume(&cavity) < 0.0 {
        cavity.clear_normals();
        for tri in &mut cavity.triangles {
            tri.swap(1, 2);
        }
    }
    // Open it: the cavity's outline just inside the open face, carried out past it.
    let face = match open {
        Open::Top => Some(true),
        Open::Bottom => Some(false),
        Open::Closed | Open::Faces(_) => None,
    };
    if let Some(top) = face {
        let cut_y = if top { bb.max.y - t - cell } else { bb.min.y + t + cell };
        let regions = cad::measure::section(&cavity, 1, cut_y);
        if regions.is_empty() {
            return Err("the cavity does not reach the open face: a thinner wall or a smaller cell".into());
        }
        let (from, to) = if top { (cut_y - cell, bb.max.y + 1.0) } else { (bb.min.y - 1.0, cut_y + cell) };
        let mut prism = cad::extrude(&regions, to - from, 0.0, false)?;
        prism.clear_normals();
        // Section (u, v) = model (x, z); extrude +Z = model +Y.
        for p in &mut prism.vertices {
            *p = dvec3(p.x, from + p.z, p.y);
        }
        if cad::signed_volume(&prism) < 0.0 {
            for tri in &mut prism.triangles {
                tri.swap(1, 2);
            }
        }
        cavity = run(&cavity,&prism,BoolOp::Union,&format!("{id}-union"));
    }
    let out = run(source,&cavity,BoolOp::Difference,&format!("{id}-diff"));
    if out.triangles.is_empty() {
        return Err("the shell removed the whole object".into());
    }
    Ok(out)
}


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
 println!("CONTACT	{id}	{planes}	{}	{}	{}	{pexample}	{witness}",shared/2,touches[0],touches[1]);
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
 if i==7{break;}
 a=out;
 }
 
 },
 "U"|"D"=>{run(&v[0],&v[1],if args[1]=="U"{BoolOp::Union}else{BoolOp::Difference},"pair");},
 "C"=>for (j,l) in std::io::stdin().lines().take(300).enumerate(){let l=l.unwrap();let e:Vec<_>=l.split_whitespace().collect();let i:usize=e[0].parse().unwrap();let t=e[1].parse().unwrap();let cell=e.get(2).map(|x|x.parse().unwrap());shell(&v[i],t,&Open::Top,cell,1.,&format!("C{j}")).unwrap();},
 _=>unreachable!()}
}
