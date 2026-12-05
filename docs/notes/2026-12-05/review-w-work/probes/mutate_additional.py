from pathlib import Path
import os,sys,subprocess,stat
from shutil import copyfile
o=Path(__file__).resolve().parents[1];d=o/'mutation';root=Path.cwd()
spec=['crates/engine/src/exact.rs','crates/engine/src/exact/measure.rs']
assert (o/'mutation-full-exits.tsv').read_text().strip()=='quadrature-all-engine-app 101'
assert 'PermissionError' in (o/'mutate-full.log').read_text()
(d/spec[0]).chmod((d/spec[0]).stat().st_mode|stat.S_IWUSR)
env=dict(os.environ,CARGO_BUILD_JOBS='6',RUST_TEST_THREADS='4')
def restore():
 for f in spec:copyfile(root/f,d/f)
try:
 for mode in ['edge','kernel']:
  restore()
  f=spec[1 if mode=='edge' else 0];p=d/f
  a,b=('as_is: seam || tangent || exact_kind','as_is: true') if mode=='edge' else ('mesh.measured = measured.as_ref().and_then(|m| crate::digits::Written::checked(m, &mesh));','mesh.measured = None;')
  s=p.read_text();assert s.count(a)==1;p.write_text(s.replace(a,b))
  for name,args in [('mass',['-p','solid','--lib','mass_properties::','--','--skip','the_volume_the_window_writes_for_a_body_of_triangles_is_true_to_its_last_digit']),('kernel-decisions',['-p','solid-engine','--test','crossing_bores','--test','digits'])]:
   with (o/(mode+'-'+name+'.log')).open('w') as log:
    r=subprocess.run(['cargo','test','--release','--offline','--no-fail-fast']+args,cwd=d,env=env,stdout=log,stderr=log)
   with (o/'mutate-additional-exits.tsv').open('a') as out:print(mode,name,r.returncode,file=out)
finally:restore()
