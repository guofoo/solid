from pathlib import Path
import subprocess as sp,os
p=Path(os.environ['REVIEW'])
src=Path("crates/engine/src/shell.rs").read_text()
code=src[src.index("fn closed("):src.index('/// Compare in a local frame',src.index('fn closed('))]
(p/'edges.rs').write_text('''use makepad_csg_mesh::TriMesh;
const EPS:f64=1e-8;
'''+code+'''
fn main(){
 for scale in [0.01,1.,100.]{
 for typ in ["tet","split","two","three","flat","double","weld","gap","collapse","inverted"]{
 let mut m=TriMesh::new();
 let mut points=vec![[0.,0.,0.],[0.,0.,1.],[1.,0.,0.],[0.,1.,0.]];
 let mut triangles=vec![[0,2,1],[0,1,3],[1,2,3],[0,3,2]];
 match typ{
 "split"=>{points.push([0.,0.,0.5]);triangles[0]=[0,2,4];triangles.push([4,2,1]);},
 "two"|"three"=>{points.extend([[-1.,0.,0.],[0.,-1.,0.]]);triangles.extend([[0,4,1],[0,1,5],[1,4,5],[0,5,4]]);
 if typ=="three"{points.extend([[-1.,2.,0.],[-2.,1.,0.]]);triangles.extend([[0,6,1],[0,1,7],[1,6,7],[0,7,6]]);}},
 "flat"=>{triangles=vec![[0,2,1],[0,1,2]];},
 "double"=>{triangles.extend(triangles.clone());},
 "weld"|"gap"=>{points.push([if typ=="weld"{0.4e-8}else{0.6e-8},0.,0.]);triangles[0][0]=4;},
 "collapse"=>points[2][0]=0.4e-8,
 "inverted"=>{for t in &mut triangles{t.swap(1,2);}},
 _=>{}}
 m.vertices=points.iter().map(|a|makepad_csg_math::dvec3(a[0]*scale,a[1]*scale,a[2]*scale)).collect();
 m.triangles=triangles;
 println!("{typ} {scale} {}",closed(&m));
 }}}
''')
