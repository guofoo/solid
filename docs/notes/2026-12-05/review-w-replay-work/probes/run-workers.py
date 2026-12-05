from pathlib import Path
import sys,subprocess,time
r=Path(__file__).resolve().parents[1];n=sys.argv[1];b=r/('worker-'+n)
if n=='main':
 while 'BASE LIBS READY' not in (r/'base-volumes.log').read_text():time.sleep(2)
 with (r/'link-main.log').open('w') as f:subprocess.run([sys.executable,r/'probes/link-replay.py','main'],stdout=f,stderr=f,check=True)
else:
 while not b.exists() or b.stat().st_size==0:
  if 'error[' in (r/'link-head.log').read_text():raise ValueError('inspect compiler log')
  time.sleep(2)
procs=[]
for k in ['side','corpus','author','gate']:
 with (r/(n+'-'+k+'.tsv')).open('w') as f:
  procs.append((k,subprocess.Popen([b,'author' if k=='author' else r/(k+'.list')],stdout=f,stderr=(r/(n+'-'+k+'.err')).open('w'))))
for k,p in procs:print(n,k,p.wait(),flush=True)
