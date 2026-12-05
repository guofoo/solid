from pathlib import Path
import os,subprocess,re,hashlib,shutil
o=Path(__file__).resolve().parents[1];dest=o/'exchange';dest.mkdir(exist_ok=True)
apps={'head':Path('target/release/solid').resolve(),'main':Path('../gate/target/release/solid').resolve()}
env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(o/'data'),SOLID_LOCK_DIR=str(o/'locks'))
for n in ['ball-trim-pole','sphere-plane-z3','shallow-1e-07','cross-near-axis','torus-revolved-arcs','two-roots','parted','ph-spline-end-hole','nurbs-loft-hole']:
 path=dest/(n+'.solid');shutil.copyfile(o/'parts'/path.name,path)
 for mode,app in apps.items():
  step=dest/(mode+'-'+n+'.step')
  r=subprocess.run([app,'--export-step',step,path],env=env,capture_output=True,text=True)
  if r.returncode:
   print(n,mode,'REJECT',r.stderr.strip() or r.stdout.strip(),flush=True);continue
  raw=step.read_bytes();data=raw.split(b'DATA;',1)[1].split(b'ENDSEC;',1)[0]
  res=dest/(mode+'-'+n+'.solid')
  imp=subprocess.run([o/'diag/target/release/examples/save_import',step,res],capture_output=True,text=True)
  print(n,mode,'STEP data',hashlib.sha256(data).hexdigest(),'import',imp.returncode,imp.stderr.strip(),flush=True)
  if imp.returncode==0:
   d=subprocess.run([o/'display',res],capture_output=True,text=True);print(d.stdout,flush=True)
