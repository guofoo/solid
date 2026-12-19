import os,pathlib,subprocess,statistics
p=pathlib.Path(os.environ['REPORT']);s=(p/'layers.rs').read_text()
src=pathlib.Path('crates/engine/src/finish.rs').read_text()
(p/'cost.rs').write_text('''
use makepad_csg_mesh::TriMesh;
use makepad_csg_math::dvec3;
use makepad_csg_cad as cad;
extern "C" {fn clock()->i64;}
'''+src[src.index('fn straight_tool('):]+s[s.index('fn main()'):s.index('let mut g=Graph::new()')]+'''
let chains=cad::edges::feature_edges(&m,30.);
let c=chains.iter().find(|c|c.midpoint().distance(dvec3(0.,0.,4.))<0.001).unwrap();
for min in [72,144,288,512]{
 let t=cad::Tolerance{min_segments:min,..Default::default()};
 let mut times=vec![];
 for i in 0..21{
 let a=unsafe{clock()};
 let tool=straight_tool(&m,c,cad::EdgeOp::Fillet(2.),&t).unwrap();
 let result=cad::difference(&m,&tool);
 let b=unsafe{clock()};
 if i>0{times.push(b-a);}
 if i==20{times.sort();println!("segments {} steps {} triangles {} {} V {} A {} CPU_us {}",min,t.segments(2.,c.bend_deg.to_radians()),tool.triangles.len(),result.triangles.len(),makepad_csg_mesh::volume::mesh_volume(&result),makepad_csg_mesh::volume::mesh_surface_area(&result),times[10]);}
 }
}
}}
''')
exec((p/'compile.py').read_text().replace('probe','cost').replace("'solid_engine','solid_model'","'makepad_csg_cad','makepad_csg_mesh','makepad_csg_math'"))
