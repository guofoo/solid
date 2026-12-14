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
text=(E/'second.out').read_text()+(E/'more.out').read_text()
for name in ['fillet','chamfer','cap','sketch','hole','linear','circular','faceLine','freeLine','sideHole','shell','sidePlane']:
 def read(stage):
  s=next(l for l in text.splitlines() if 'ROUND '+name+' '+stage+' ' in l)
  return re.search(r'v=([\d.]+)',s)[1]
 print(name,'same bytes', (E/(name+'.solid')).read_bytes()==(E/(name+'-again.solid')).read_bytes(),'volumes',*[read(x) for x in ['start','open','live moved','live undo','live redo','reopened moved','reopened undo','reopened redo']])
for n in ['wide','narrow','three','startRight']:
 for v in ['Bottom','Right','Top','Left']:
  u=(E/(n+'-'+v+'-3')/'pick.txt').read_text()
  print(n,v,re.search('static_text "(.*? to .*? mm)[;"]',u)[1],re.search('Selected: 1 face, (.*?) mm2',u)[1])
