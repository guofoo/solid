from pathlib import Path
import os,subprocess as sp
r=Path(os.environ['REVIEW'])
root=r/'sourcecheck'
src=(root/'app/src/tests/sources.rs').read_text().splitlines()
(r/'guard.rs').write_text('mod sources {\n'+'\n'.join(src[2:3]+src[7:142]+src[304:])+'\n}\n')
sp.run(['rustc','--edition=2021','--test','-O',r/'guard.rs','-o',r/'guard'],env=dict(os.environ,CARGO_MANIFEST_DIR=str(root/'app')),check=True)
p=root/'crates/engine/tests/shellexact1.rs'
q=p.with_name('additional.rs')
orig=p.read_text()
for path in [p,q]:
 for name,code in [('plain',''),('direct','fn outside(){ops::set_promote_loft_planes(false);}'),('alias','use makepad_csg_brep_model::ops::set_promote_loft_planes as flip; fn outside(){flip(false);}'),('pointer','fn outside(){let f:fn(bool)->bool=makepad_csg_brep_model::ops::set_promote_loft_planes;f(false);}'),('space','fn outside(){makepad_csg_brep_model::ops::set_promote_loft_planes (false);}')]:
  path.write_text((orig if path==p else 'use makepad_csg_brep_model::ops;\n')+'\n'+code+'\n')
  z=sp.run([r/'guard'],capture_output=True,text=True)
  print(path.name,name,z.returncode,[s for s in z.stdout.splitlines() if ': calls or' in s or 'called directly' in s])
  p.write_text(orig)
