import os
d=os.environ['D']
for name in ['probe','control']:
 s=open(d+'/'+name+'.rs').read().split('fn tracked(){')[0]
 s+='''use makepad_csg_mesh::TriMesh;
include!("V.rs");
fn main(){
 println!("case\\tround\\tg\\ts\\troute\\tVfacetsHit\\tvolume\\tarea");
 for case in ["pocket","Simple"]{
 for round in [false,true]{
 if round&&PRISM {continue}
 let reach=if round{2.+2f64.sqrt()}else{2.};
 for g in [-0.01,-0.001,-0.0001,-0.00001,-0.000001,0.,0.000001,0.00001,0.00002,0.00005,0.0001,0.0002,0.0005,0.001]{
 let s=reach+g;let solid=body(case,round,s);
 print!("{case}\\t{round}\\t{g}\\t{s}\\t");
 match MeshEngine::new().build_within(&solid,Duration::from_secs(120)){
 Err(e)=>println!("refused\\t-\\t-\\t-\\t{e}"),
 Ok(m)=>{
 let mut mesh=TriMesh::new();
 for (_,t) in m.face_triangles(){
 let tri=t.map(|[x,y,z]|mesh.add_vertex(makepad_csg_math::dvec3(x,y,z)));mesh.triangles.push(tri);
 }
 println!("{}\\t{}\\t{}\\t{}",if m.exact{"exact"}else{"about"},finish_crosses_itself(&mesh),m.volume,m.area)
 }
 }
 }
 }}
}
'''.replace('PRISM','true' if name=='control' else 'false')
 open(d+'/near'+name+'.rs','w').write(s)
