from pathlib import Path
import sys,subprocess,json,runpy
r=Path(__file__).resolve().parents[1];which=sys.argv[1];lib=runpy.run_path(str(r/'probes/step-quantities.py'))
folder=r/('step-selected-'+which);source='author' if which=='author' else r/'gate.list';results={};out=r/('step-selected-'+which+'.json')
with subprocess.Popen([r/'export-recipes',source,folder],stdout=subprocess.PIPE,text=True,stderr=(r/('step-selected-'+which+'.err')).open('w')) as proc:
 for line in proc.stdout:
  f=line.rstrip('\n').split('\t')
  if f[0]!='OK':print(line.rstrip('\n')[:165],flush=True);continue
  _,n,p=f
  try:
   q=lib['result'](Path(p));assert len(q)==1;q=q[0][1];results[n]=q;out.write_text(json.dumps(results,indent=1))
   print(n,q['v'],q['area'],len(q['faces']),flush=True)
  except Exception as e:print(n,'unavailable',repr(e)[:165],flush=True)
 print('export status',proc.wait(),flush=True)
