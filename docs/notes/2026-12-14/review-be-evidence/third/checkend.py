from pathlib import Path
import re,os,subprocess
E=Path(os.environ['E'])
procs=[]
for f in E.glob('*.out'):
 for p in re.findall(r' (\d+) quit 0 pgrep absent',f.read_text()):
  procs.append(int(p))
print('PID checks',len(procs),'distinct',len(set(procs)))
r=subprocess.run(['pgrep','-x','solid'],capture_output=True,text=True)
assert r.returncode in (0,1)
print('mine remaining',set(procs).intersection(map(int,r.stdout.split())))
