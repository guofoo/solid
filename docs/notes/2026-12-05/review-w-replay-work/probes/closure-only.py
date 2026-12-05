from pathlib import Path
import os,sys,time,subprocess
r=Path(__file__).resolve().parents[1];d=r/'source';root=Path.cwd();files=['crates/engine/src/exact/measure.rs','crates/engine/src/digits.rs']
while 'MUTATION 5' not in (r/'mutations.log').read_text() or any((d/f).read_bytes()!=(root/f).read_bytes() for f in files):time.sleep(2)
try:
 for n in [1,3,4]:subprocess.run([sys.executable,r/'probes/putback-local.py',str(n)],check=True)
 with (r/'closure-only.log').open('w') as out:
  for name in ['ball-trim-','sphere-plane-z3','sphere-plane-x3','cross-near-axis','near-cross--1e-05']:
   subprocess.run(['cargo','test','--release','--offline','-p','solid-model','--test','measure_table','review_ws_documents','--','--nocapture'],cwd=d,env=dict(os.environ,CARGO_BUILD_JOBS='6',MEASURE_ROWS=name),stdout=out,stderr=out)
finally:
 for f in files:(d/f).write_bytes((root/f).read_bytes())
 print('closure-only completed; restored private files')
