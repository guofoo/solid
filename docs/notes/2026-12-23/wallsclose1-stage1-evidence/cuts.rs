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
 writeln!(f,"{}",m.triangle_count()).unwrap();
 for i in 0..m.triangle_count(){let(a,b,c)=m.triangle_vertices(i);for p in [a,b,c]{writeln!(f,"{} {} {}",p.x,p.y,p.z).unwrap();}}
 }}
fn run(a:&TriMesh,b:&TriMesh,op:BoolOp,id:&str)->TriMesh{
 let finish=FinishParams{tolerance:(a.bounding_box().union(b.bounding_box()).size().length()*1e-6).clamp(1e-5,1e-3)};
 let (out,r)=mesh_boolean_report(a,b,op,finish);
 let ok=closed(&out);
 println!("{id} {} {} {} {} {} {} {} {} {:?}",a.triangle_count(),b.triangle_count(),out.triangle_count(),closed(a),closed(b),ok,cad::signed_volume(&out),out.bounding_box().max.y,r);
 if !ok && id.starts_with("C") && std::env::var("OUTPUT").is_ok(){save(id,&[a,b]);}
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

fn loft(mesh:&TriMesh,t:f64){
 let mut ns:Vec<Vec3d>=vec![];
 for i in 0..mesh.triangle_count(){
 let n=mesh.triangle_normal(i);
 if n.is_finite() && n.length_sq()>0.9 && !ns.iter().any(|a|a.dot(n)>1.-1e-12){ns.extend([n,-n]);}
 }
 let hull=makepad_csg_primitives::hull(&ns).unwrap();
 let mut offsets=vec![];
 for i in 0..hull.triangle_count(){
 let n=hull.triangle_normal(i);
 let d=hull.triangle_vertices(i).0.dot(n);
 let corner=n*(t/d);
 if !offsets.iter().any(|p|corner.distance(*p)<1e-8){offsets.push(corner);}
 }
 let mut a=mesh.clone();let mut first=true;
 for i in 0..mesh.triangle_count(){
 let (u,v,w)=mesh.triangle_vertices(i);if [u,v,w].iter().all(|p|p.y==40.){continue;}
 let mut points=vec![];for p in [u,v,w]{for &o in &offsets{points.push(p+o);}}
 let b=makepad_csg_primitives::hull(&points).unwrap();
 let id=format!("L{t}-{i}");let out=run(&a,&b,BoolOp::Difference,&id);
 if !closed(&out)&&first{first=false;save(&id,&[&a,&b]);}
 a=out;
 }
 run(mesh,&a,BoolOp::Difference,&format!("L{t}-diff"));
}
fn main(){
 let cmd=std::env::args().nth(1).unwrap();
 let s=std::fs::read_to_string(std::env::args().nth(2).unwrap()).unwrap();
 let mut it=s.split_whitespace();let mut v=vec![];
 for _ in 0..600{
 let Some(n)=it.next()else{break};let n:usize=n.parse().unwrap();assert!(n<500000);
 let mut m=TriMesh::new();
 for i in 0..n as u32{for _ in 0..3{let mut q=||it.next().unwrap().parse().unwrap();m.vertices.push(dvec3(q(),q(),q()));}m.triangles.push([3*i,3*i+1,3*i+2]);}
 v.push(m);}
 match cmd.as_str(){
 "L"=>for i in 10..=60{loft(&v[0],i as f64/20.);},
 "C"=>for i in [3,5]{let m=transform_mesh(v[i].clone(),[0.;3],[90.,0.,0.],[1.;3]);shell(&m,2.,&Open::Top,None,1.,&format!("C{i}")).unwrap();},
 "U"|"D"=>{run(&v[0],&v[1],if cmd=="U"{BoolOp::Union}else{BoolOp::Difference},"pair");},
 "many"=>for (j,l) in std::io::stdin().lines().take(300).enumerate(){let l=l.unwrap();let e:Vec<_>=l.split_whitespace().collect();let i:usize=e[0].parse().unwrap();let t=e[1].parse().unwrap();let m=transform_mesh(v[i].clone(),[0.;3],[90.,0.,0.],[1.;3]);shell(&m,t,&Open::Top,None,1.,&format!("c{j}")).unwrap();},
 _=>unreachable!()}
}
