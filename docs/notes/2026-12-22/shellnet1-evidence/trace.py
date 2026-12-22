from pathlib import Path
import os
d=Path(os.environ['D'])
f=Path("vendor/csg_brep_model/src/ops/shell_check.rs")
(d/'clean.rs').write_text(f.read_text())
a=(d/'notes/cq4/netdump.rs').read_text().replace('if ii==1&&z>18.1{continue;}','if ii==1&&z>18.0{continue;}').replace('let (u,v,pts)', '''let Some(curve)=rev.gen_curve() else{continue};
let o=rev.position().origin();
let axis=rev.position().z_axis();
let t=if rev.swap_uv(){[d.min().x,d.max().x]}else{[d.min().y,d.max().y]};
let ab=t.map(|v|curve.evaluate_point(k,v).unwrap());
eprintln!("GEN {ii} {o:?} {axis:?} {ab:?} {:?}",Carrier::read(k,b,id)?);
let (u,v,pts)''')
f.write_text(f.read_text().replace('    let why = || {',a+'    let why = || {',1))
