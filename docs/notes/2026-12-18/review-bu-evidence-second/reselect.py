from pathlib import Path
import os,json,subprocess as sp,re,sys
p=Path(os.environ['SECOND'])
for name in sys.argv[1:]:
 d=p/'ui'/name
 pid=re.search(r'\[makepad-remote\] pid=(\d+)',(d/'app.log').read_text()).group(1)
 if any(l.split()[1]==pid for l in open(p/'quits')):continue
 def rc(*args):return sp.check_output(['./target/release/solid-remote',pid,*args])
 l=json.loads(rc('ui','json=1'))['trees'][0]['nodes']
 row=json.load(open(d/'part.solid'))['items'][-1]['name']
 if not any(n['path'].endswith('.measure') and n.get('text') for n in l):
  x,y,w,h=next(n['bounds'] for n in l if n['role']=='button' and n['name'].split(' (')[0]==row)
  print(pid,rc('click','x='+str(x+w/2),'y='+str(y+h/2),'wait=1'))
