from pathlib import Path
import shutil,subprocess,os,json
r=Path(__file__).resolve().parents[1];d=r/'step-gate';d.mkdir(exist_ok=True)
for p in [Path('crates/model/tests/fixtures/recheck-border.solid'),Path('tools/gate/parts/enclosure.solid')]:
 dest=d/p.name;shutil.copy2(p,dest);step=dest.with_suffix('.step')
 z=subprocess.run([Path('target/release/solid').resolve(),'--export-step',step,dest],cwd=d,env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(r/'data'),SOLID_LOCK_DIR=str(r/'locks')),capture_output=True,text=True)
 print(p,z.returncode,z.stdout[-250:],z.stderr[-150:],flush=True)
 if z.returncode==0:
  q=subprocess.run(['python3','-B','crates/engine/tests/step_readback/check.py',step],capture_output=True,text=True)
  print('reader',q.returncode,q.stdout[-850:],q.stderr[-150:],flush=True)
