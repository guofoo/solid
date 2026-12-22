include!("debug/lib.rs");
static MODE:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(99);
fn override_t(t:f64,i:usize)->f64{
 if MODE.load(std::sync::atomic::Ordering::Relaxed)==i {0.00358258850045} else {t}
}
use solid_engine::*;
use solid_model::Document;
use makepad_csg_math::{dvec3,Vec3d};
use makepad_csg_mesh::mesh::TriMesh;
use makepad_csg_cad as cad;
use makepad_csg_graph::Open;
fn stats(k:&str,m:&TriMesh){
 let bb=m.bounding_box();
 println!("{} {} {:?} {:?} v={}",k,m.triangle_count(),bb.min,bb.max,cad::signed_volume(m));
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
fn shell(source: &TriMesh, t: f64, open: &Open, cell: Option<f64>, draft: f64) -> Result<TriMesh, String> {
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
        stats("cavity",&cavity);println!("cut {} regions {} {:?}",cut_y,regions.len(),regions.iter().map(|r|r.outer.len()).collect::<Vec<_>>());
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
        stats("prism",&prism);
        for i in 4..=5 {if bb.min.x!=3582567. && i!=5 {continue;} MODE.store(i,std::sync::atomic::Ordering::Relaxed);let (m,r)=mesh_boolean_report(&cavity,&prism,BoolOp::Union,boolean::FinishParams{tolerance:cavity.bounding_box().union(prism.bounding_box()).size().length()*1e-6});println!("mode {i} {} {r:?}",cad::signed_volume(&m));if i==5{cavity=m;}}
        stats("union",&cavity);
    }
    let out = cad::difference(source, &cavity);
    stats("diff",&out);
    if out.triangles.is_empty() {
        return Err("the shell removed the whole object".into());
    }
    Ok(out)
}
fn main(){
for x in [3582578.5,3582579.,1.7e7,2e7] {
 let mut d=Document::new();let sk=d.add_sketch(Plane::Xy);
 d.sketch_add(sk,Outline::Circle{center:[x,0.],radius:12.}).unwrap();
 let id=d.extrude(sk,20.).unwrap();let id=d.chamfer(id,1.5,vec![[x+12.,0.,20.]]).unwrap();
 let stock=d.tagged_solid_of(id).unwrap();
 let id=d.shell(id,2.,Some(FacePick{point:[x,0.,0.],normal:[0.,0.,-1.]})).unwrap();
 let m=MeshEngine::mesh_only().build_within(&stock,std::time::Duration::from_secs(120)).unwrap();
 let mut src=TriMesh::new();
 for (_,tri) in m.face_triangles(){let [a,b,c]=tri.map(|[x,y,z]|src.add_vertex(dvec3(x,-z,y)));src.add_triangle(a,b,c);}
 stats("stock",&src);
 let _=shell(&src,2.,&Open::Top,None,1.).unwrap();
 let m=MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(),std::time::Duration::from_secs(120)).unwrap();
 println!("actual {x} {} {} {:?} {:?} {:?}",m.exact,m.volume,m.shown_volume(0.),m.shown_area(0.),m.approximation_reason());
}}
