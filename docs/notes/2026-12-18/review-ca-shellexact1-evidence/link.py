from pathlib import Path
import os,sys,subprocess as sp
r=Path(os.environ['REVIEW'])
name=sys.argv[1]
src=r/sys.argv[2]
target=(r/'base' if name.startswith('base') else Path(os.environ['BRANCH']))/'target/release'
args=['rustc','--edition=2021','-O','-C','codegen-units=1',str(src),'-o',str(r/name)]
dirs=set(p.parent for p in target.rglob('*.dylib'))
for p in target.rglob('lib*.rlib'):
 dirs.add(p.parent)
 lib=p.name[3:].split('-')[0]
 if lib in ['solid_engine','solid_model','makepad_csg_brep_model','makepad_csg_brep','makepad_csg_cad','makepad_csg_graph']:
  args+=['--extern',lib+'='+str(p)]
for d in dirs:args+=['-L','dependency='+str(d)]
sp.run(args,check=True)
