from pathlib import Path
import os
r=Path(os.environ['R'])
root=r/'head'
lab=root/'lab/facade/src'
assert (lab/'query.rs').read_bytes()==(root/'vendor/csg_brep_model/src/query.rs').read_bytes()
with (lab/'query.rs').open('a') as out:
 for file in ['oldgap','newgap','labcost']:out.write('\n'+(r/(file+'.rs')).read_text()+'\n')
def add(path,s,more):
 t=path.read_text()
 assert t.count(s)==1
 path.write_text(t.replace(s,s+more))
add(lab/'engine.rs','let gap = query::trim_gap(k, copy, ce, cf);','query::costs(k,copy,ce,cf,gap);')
add(root/'crates/engine/tests/shellexact1.rs','for row in seven_tapered_shells() {','eprintln!("START seven {}",row.name);')
p=root/'crates/engine/examples'
p.mkdir(exist_ok=True)
(p/'costs.rs').write_text((r/'cases.rs').read_text().replace('[30.,80.,0.]','[0.,80.,15.]'))
p=p/'costs.rs'
p.write_text(p.read_text().replace('eprintln!("START', 'std::env::set_var("CASE",case);eprintln!("START').replace('let slot=','''let halves=Solid::Extrude{plane:Plane::Yz,height:10.,both:true,profile:Profile{outlines:vec![Outline::Path{start:[-2.,0.],segments:vec![Segment::Arc{through:[0.,2.],to:[2.,0.]},Segment::Arc{through:[0.,-2.],to:[-2.,0.]}]}]}};
 show("split",&cut(tool(halves,[23.,40.,0.],[0.,0.,-0.175f64.atan().to_degrees()])));
 let slot='''))
