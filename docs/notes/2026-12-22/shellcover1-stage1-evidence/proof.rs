use solid_model::{Document,LooseCurve,SketchPoint::At};
use solid_engine::*;
use std::io::BufRead;
fn face(point:P3,i:usize,s:f64)->FacePick {let mut normal=[0.;3];normal[i]=s;FacePick{point,normal}}
fn recipe(k:&str,o:&str,t:f64,x:f64,y:f64)->Option<(Document,solid_model::ItemId,Vec<FacePick>)>{
 let mut d=Document::new();
 let sk=d.add_sketch(Plane::Xy);
 let (w,h,z)=match k{"small"=>(20.,24.,12.),"big"=>(96.,128.,64.),"L"=>(40.,40.,20.),"lip"=>(8.,6.,4.),"post"=>(24.,24.,20.),"turn"=>(20.,24.,20.),_=>(48.,56.,32.)};
 let outline=match k{
 "post"=>Outline::Circle{center:[x,y],radius:12.},
 "L"=>Outline::Path{start:[x-20.,y-20.],segments:[[x+20.,y-20.],[x+20.,y-17.],[x,y-17.],[x,y+20.],[x-20.,y+20.]].map(|to|Segment::Line{to}).to_vec()},
 "turn"=>Outline::Rect{center:[x+5.,y+12.],size:[10.,24.]},
 _=>Outline::Rect{center:[x,y],size:[w,h]}};
 d.sketch_add(sk,outline)?;
 let id=if k=="turn" {let a=d.sketch_add_curve(sk,LooseCurve::Line{a:At([x,y-2.]),b:At([x,y+26.])}).ok()?;d.revolve_about(sk,a,360.).ok()?}else{d.extrude(sk,z)?};
 let id=match k{
 "post"=>d.chamfer(id,1.5,vec![[x+12.,y,20.]])?,
 "small"=>d.fillet(id,2.,vec![[x-10.,y,12.]])?,
 "big"=>d.fillet(id,16.,vec![[x,y-64.,64.]])?,
 "lip"=>d.chamfer(id,1.2,vec![[x+4.,y-3.,2.],[x,y-3.,0.],[x-4.,y-3.,2.],[x,y-3.,4.]])?,
 "hole"=>d.hole(id,8.,None,face([x,y,z],2,1.))?,
 _=>id};
 let u=match k{"hole"=>x+14.,"L"=>x-10.,_=>x};
 let (a,b)=match k {
 "turn"=>(face([x+0.8,y,0.],1,-1.),face([x+0.8,y+24.,0.],1,1.)),
 "small"|"lip"=>(face([x,y-h/2.,z/2.],1,-1.),face([x,y+h/2.,z/2.],1,1.)),
 "big"=>(face([x-w/2.,y,z/2.],0,-1.),face([x+w/2.,y,z/2.],0,1.)),
 _=>(face([u,y,0.],2,-1.),face([u,y,z],2,1.))};
 let open=match o{"lo"=>vec![a],"hi"=>vec![b],"both"=>vec![a,b],"side"=>vec![face([x+w/2.,if k=="L"{y-18.5}else{y},z/2.],0,1.)],_=>panic!()};
 let root=d.shell_faces(id,t,open.clone())?;
 Some((Document::from_json(&d.to_json()).ok()?,root,open))
}
fn ray(m:&Mesh,f:FacePick,du:f64,dv:f64)->Vec<f64>{
 let i=f.normal.iter().position(|x|x.abs()>0.9).unwrap();
 let (j,k)=((i+1)%3,(i+2)%3);let x=f.point[j]+du;let y=f.point[k]+dv;
 let mut hits=vec![];
 for (_, [a,b,c]) in m.face_triangles(){
 let det=(b[j]-a[j])*(c[k]-a[k])-(b[k]-a[k])*(c[j]-a[j]);if det.abs()<1e-16{continue;}
 let u=((x-a[j])*(c[k]-a[k])-(y-a[k])*(c[j]-a[j]))/det;
 let v=((b[j]-a[j])*(y-a[k])-(b[k]-a[k])*(x-a[j]))/det;
 if u>=-1e-10&&v>=-1e-10&&u+v<=1.+1e-10{hits.push((f.point[i]-a[i]-u*(b[i]-a[i])-v*(c[i]-a[i]))*f.normal[i]);}}
 hits.sort_by(f64::total_cmp);hits.dedup_by(|a,b|(*a-*b).abs()<1e-6);hits
}
fn read(key:&str)->String{
 let q:Vec<_>=key.split_whitespace().collect();
 let (k,o,t,x,y)=(q[0],q[1],q[2].parse().unwrap(),q[3].parse().unwrap(),q[4].parse().unwrap());
 let Some((d,id,open))=recipe(k,o,t,x,y)else{return "doc".into()};
 let Some(s)=d.tagged_solid_of(id) else{return "recipe".into()};
 let miss=d.sketch_miss(id);
 let mut eng=MeshEngine::new();
 let m=match eng.build_within(&s,std::time::Duration::from_secs(120)){Ok(m)=>m,Err(e)=>return format!("refused\t{}",e.message)};
 let v=m.shown_volume(miss);let a=m.shown_area(miss);
 let mut counts=vec![];let mut hits=vec![];
 for f in open{
 let mut n=0;
 for du in [-0.18,0.137,0.29]{for dv in [-0.133,0.091,0.227]{
 let r=ray(&m,f,du,dv);
 if r.iter().any(|h| *h>=-1e-5 && *h<=1.1*t){n+=1;}
 if du==0.137 && dv== -0.133 {hits.push(r);}
 }}
 counts.push(n.to_string());}
 format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{}\t{hits:?}\t{:?}",if m.exact{"exact"}else{"tri"},m.volume,m.area,v.value,v.error,a.value,a.error,v.readable(None),a.readable(None),counts.join(","),m.approximation_reason())
}
mod topology { use solid_engine::P3;
pub(super) fn weld_key(p: P3) -> [i64; 3] {
    p.map(|x| (x / 1e-5).round() as i64)
}
pub(super) fn edge_key(mut ends: [[i64; 3]; 2]) -> [[i64; 3]; 2] {
    ends.sort_unstable();
    ends
}
} use makepad_csg_mesh::TriMesh;mod verify;
const EPS: f64 = 1e-8; // millimetres, in a frame centred on the source

mod direct;

fn straight(o: &Outline) -> bool {
    match o {
        Outline::Rect { .. } => true,
        Outline::Path { segments, .. } => segments.iter().all(|s| matches!(s, Segment::Line { .. })),
        Outline::Circle { .. } => false,
    }
}

// Even very shallow dihedrals on a straight-sided sketch are real planes.
fn known_planar(solid: &Solid) -> bool {
    match solid {
        Solid::Box { .. } => true,
        Solid::Extrude { profile, .. } | Solid::DraftedExtrude { profile, .. } => {
            profile.outlines.iter().all(straight)
        }
        // A rib is a prism of straight segments against the stock section.
        // rib::tool rejects arcs and changing contact walls before lowering.
        Solid::Tagged { solid, .. }
        | Solid::Pattern { solid, .. }
        | Solid::Placed { solid, .. }
        | Solid::Mirror { solid, .. }
        | Solid::Rib { solid, .. }
        | Solid::Chamfer { solid, .. }
        | Solid::Shell { solid, .. } => known_planar(solid),
        Solid::Boolean { a, tools, .. } => known_planar(a) && tools.iter().all(known_planar),
        _ => false,
    }
}
mod closure;
pub(crate) use closure::closed;

// Compare in the same local frame. Compensate the tetrahedron sum so
// a change of triangulation alone cannot masquerade as a small cavity.
fn volume(mesh: &TriMesh, origin: makepad_csg_math::Vec3d) -> f64 {
    let mut total = 0.;
    let mut carry = 0.;
    for tri in &mesh.triangles {
        let [a, b, c] = tri.map(|i| mesh.vertices[i as usize] - origin);
        let part = a.dot((b - a).cross(c - a)) - carry;
        let next = total + part;
        carry = (next - total) - part;
        total = next;
    }
    total / 6.
}

fn check_volume(source: &TriMesh, shell: &TriMesh) -> Result<(), BuildError> {
    if !closed(shell) {
        return Err(BuildError::new("The shell walls do not close. Change the thickness or choose another opening."));
    }
    let origin = source.bounding_box().min;
    let stock = volume(source, origin);
    let material = volume(shell, origin);
    // Match the exact Shell's minimum evidence of material removed.
    // A few ulps between two readings of the stock establish no cavity.
    if material > 0. && stock - material > stock * 1e-10 { return Ok(()); }
    Err(verify::failure())
}
fn tri(m:&Mesh)->TriMesh{
 let mut a=TriMesh::new();let mut ids=std::collections::HashMap::new();
 for (_,p) in m.face_triangles(){
 let [x,y,z]=p.map(|p|*ids.entry(p.map(|c|(c+0.).to_bits())).or_insert_with(||a.add_vertex(makepad_csg_math::dvec3(p[0],p[1],p[2]))));
 a.add_triangle(x,y,z);
 }
 a
}
fn main(){
 for (k,o,t,x,sampled) in [("post","lo",2.,1e7,true),("L","side",2.,0.,false),("lip","lo",1.,0.,false)]{
 let (d,id,p)=recipe(k,o,t,x,0.).unwrap();
 let s=d.tagged_solid_of(id).unwrap();
 let mut src=&s;
 while let Solid::Tagged{solid,..}=src{src=solid;}
 let Solid::Shell{solid,..}=src else {panic!("{src:?}")};
 let build=|s:&Solid|tri(&MeshEngine::mesh_only().build_within(s,std::time::Duration::from_secs(120)).unwrap());
 let source=build(solid);let out=build(&s);
 let seed=(0..source.triangle_count()).find(|&i|direct::on_cap(&source,i,p[0],1e-7)).unwrap();
 let picks=[(seed,p[0])];
 println!("{k} seed {seed} closed {} check {:?} direct {} ref {}",closed(&out),check_volume(&source,&out),direct::build(&source,t,&picks,&||false).is_some(),direct::reference(&source,t,&picks,&||false).is_some());
 println!("verify {:?}",verify::fallback(solid,&source,&out,t,&picks,sampled,&||false));
 }
}
