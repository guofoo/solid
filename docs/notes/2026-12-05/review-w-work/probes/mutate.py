from pathlib import Path
import os,sys,subprocess
root=Path.cwd();o=Path(__file__).resolve().parents[1];copy=o/'mutation'
assert root != copy and copy.is_relative_to(o)
env=dict(os.environ,CARGO_BUILD_JOBS='6',RUST_TEST_THREADS='2')
files=['crates/engine/src/exact.rs','crates/engine/src/exact/measure.rs']
orig={f:(root/f).read_text() for f in files}
def tests(label,args):
 with (o/(label+'.log')).open('w') as log:
  r=subprocess.run(['cargo','test','--release','--offline','--no-fail-fast']+args,cwd=copy,env=env,stdout=log,stderr=log)
 with (o/'mutation-exits.tsv').open('a') as x: print(label,r.returncode,file=x)
for mode in ['kernel','edge','quadrature']:
 for f in files:(copy/f).write_text(orig[f])
 if mode=='kernel':
  f=files[0];a='mesh.measured = measured.as_ref().and_then(|m| crate::digits::Written::checked(m, &mesh));';b='mesh.measured = None;'
 elif mode=='edge':
  f=files[1];a='as_is: seam || tangent || exact_kind';b='as_is: true'
 else:
  f=files[1];a='spread.0[1] + 1e-13 * rounding + miss;';b='spread.0[1];'
 s=orig[f];assert s.count(a)==1
 s=s.replace(a,b)
 if mode=='quadrature':
  s=s.replace('spread.0[0] + 1e-14 * area + out.residual * body.size * 4.;','spread.0[0];').replace(' + 1e-13 * rounding * body.size + miss * body.size;',';')
 (copy/f).write_text(s)
 patch=subprocess.run(['diff','-u',root/f,copy/f],stdout=subprocess.PIPE)
 (o/'probes'/(mode+'.diff')).write_bytes(patch.stdout)
 tests(mode+'-table',['-p','solid-model','--test','measure_table','--','--nocapture'])
 tests(mode+'-engine',['-p','solid-engine','--test','facet_table','--test','plane_frames','--','--nocapture'])
 tests(mode+'-window',['-p','solid','the_volume_the_window_writes_is_true_to_its_last_digit','--','--nocapture'])
for f in files:(copy/f).write_text(orig[f])
