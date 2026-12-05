from pathlib import Path
import shutil,subprocess
o=Path(__file__).resolve().parents[1]
s=Path('/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts')
for n in ['bushing','clamp','lever-changed','block-changed','bracket']:
 p=o/'designer'/(n+'-visit.step');shutil.copyfile(s/(n+'.step'),p)
 q=p.with_suffix('.solid');a=subprocess.run([o/'diag/target/release/examples/save_import',p,q],capture_output=True,text=True)
 print(n,'IMPORT',a.returncode,a.stderr.strip(),flush=True)
 if a.returncode==0:
  a=subprocess.run([o/'display',q],capture_output=True,text=True);print(a.stdout.strip(),a.stderr.strip(),flush=True)
