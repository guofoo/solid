import os,pathlib
p=pathlib.Path(os.environ['REPORT']);src=(p/'layers.rs').read_text()
(p/'grid.rs').write_text(src[:src.index('use solid_engine')] + '''
extern "C" {fn clock()->i64;}
''' + src[src.index('fn stats'):src.index('fn wall_layers')]+src[src.index('fn main()'):src.index('let mut g=Graph::new()')]+'''
for cell in [2./3.,1./3.] {
let mut times=vec![];
for rep in 0..3{
let mut g=Graph::new();let mut e=Evaluator::new();e.tolerance.min_segments=72;
let s=g.push(Op::Mesh{mesh:std::sync::Arc::new(m.clone())}).unwrap();
let node=g.push(Op::Shell{source:s,thickness:2.,open:makepad_csg_graph::Open::Top,cell:Some(cell)}).unwrap();
let a=unsafe{clock()};let out=e.mesh(&g,node,None).unwrap();let b=unsafe{clock()};times.push(b-a);
if rep==2{times.sort();stats(&format!("cell={} CPU_us={}",cell,times[1]),&out);}
}
}
}}
''')
exec((p/'compile.py').read_text().replace('probe','grid').replace("'solid_engine','solid_model'","'makepad_csg_graph','makepad_csg_mesh','makepad_csg_math'"))
