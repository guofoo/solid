from pathlib import Path
import subprocess,os,sys,shutil
r=Path(__file__).resolve().parents[1];root=Path.cwd();d=r/'source';d.mkdir(exist_ok=True)
valid=not (d/'Cargo.toml').exists()
if valid:
 with (r/'src.tar').open('wb') as f:subprocess.run(['git','archive','HEAD'],stdout=f,check=True)
 subprocess.run(['tar','xf',r/'src.tar','-C',d],check=True)
 if not (r/'mp').exists():(r/'mp').symlink_to('/Users/edwardtan/git/mp',target_is_directory=True)
env=dict(os.environ,CARGO_BUILD_JOBS='6',RUST_TEST_THREADS='5')
files=['crates/engine/src/exact/measure.rs','crates/engine/src/digits.rs'];src={f:(root/f).read_text() for f in files}
patch=Path('/private/tmp/claude-501/s/283008210176/scratchpad/measure/putback.py').read_text()
# Apply the documented semantic mutations only to this private archive.
patch=patch.replace("'/Users/edwardtan/git/solid-new/.worktrees/v019/crates/engine/src/'",repr(str(d/'crates/engine/src')+'/'))
(r/'probes/putback-local.py').write_text(patch)
try:
 for n in [4,1,2,3,5]:
  for f in files:(d/f).write_text(src[f])
  subprocess.run([sys.executable,r/'probes/putback-local.py',str(n)],check=True)
  with (r/f'mut-{n}.log').open('w') as log:
   p=subprocess.run(['cargo','test','--release','--offline','-p','solid-model','--test','measure_table','--','--nocapture'],cwd=d,env=env,stdout=log,stderr=log)
  print('MUTATION',n,p.returncode,flush=True)
finally:
 for f in files:(d/f).write_text(src[f])
