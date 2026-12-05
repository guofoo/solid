from pathlib import Path
import subprocess,sys
build=Path('target/release/build')
libs=sorted(build.glob('*/*/out/*.rlib'),key=lambda p:p.stat().st_mtime,reverse=True)
args=['rustc','--crate-name','replay_worker','--edition=2021','-C','opt-level=3',sys.argv[1],'-o',sys.argv[2]]
for n in ['solid_engine','solid_model']:
 p=next(p for p in libs if p.name.startswith('lib'+n+'-'));args+=['--extern',n+'='+str(p)]
for d in sorted({p.parent for p in libs},key=lambda d:max(p.stat().st_mtime for p in d.glob('*.rlib')),reverse=True):args+=['-L','dependency='+str(d)]
for d in {p.parent for p in build.glob('*/*/out/*.dylib')}:args+=['-L','dependency='+str(d)]
for d in {p.parent for p in build.rglob('*.a')}:args+=['-L','native='+str(d)]
subprocess.run(args,check=True)
