from pathlib import Path
import sys,json,os,subprocess as sp,time,re
P=Path(os.environ['P'])
target,label,task=sys.argv[1:4]
d=P/(target+'-'+label+'-'+task)
d.mkdir(exist_ok=True)
app=(P/'main' if target=='main' else Path.cwd())/'target/release/solid'
data=d/'data';locks=d/'locks'
for sub in [data,locks]:sub.mkdir(exist_ok=True)
def item(i,name,pos=[0.,0.,0.],**kw):return dict(id=i,name=name,position=pos,rotation=[0.,0.,0.],color=[138,160,186],visible=True,**kw)
def ch(i,point):return item(i,'Chamfer 1',chamfer=dict(source=i-1,size=2.,edges=[point]))
path=d/(label+'.solid')
if label=='prism':
 items=[item(1,'Prism',imported_step=(P/'prism.step').read_text()),ch(2,[10.,20.,10.])]
elif label=='sphere':
 items=[item(1,'Sphere 1',shape=dict(type='sphere',radius=20.)),item(2,'Box 1',[0.,60.,0.],shape=dict(type='box',width=160.,height=100.,depth=160.)),item(3,'Cut 1',combine=dict(mode='cut',inputs=[1,2])),ch(4,[0.,10.,300**.5])]
else:
 items=json.loads(Path('crates/model/tests/copywords/chamfer.solid').read_text())['items'][:3]
 for pt in items[0]['sketch']['points']:pt['at']=[v*3 for v in pt['at']]
 items.append(ch(4,[0.,-15.,0.]))
path.write_text(json.dumps(dict(format='solid-document',units='mm',version=24,next_id=len(items)+1,items=items)))
if len(sys.argv)>4:path.write_bytes(Path(sys.argv[4]).read_bytes())
old=path.read_bytes()
limit=int(Path('tools/gate/hang-seconds').read_text())
proc=sp.Popen([app,'--remote',path],env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(data),SOLID_LOCK_DIR=str(locks),MAKEPAD_WINDOW='1320x900@1',SOLID_ENGINE_TRACE='1'),stdout=(d/'app.log').open('w'),stderr=sp.STDOUT)
print(d,proc.pid,flush=True)
def rc(*args):return sp.run([app.with_name('solid-remote'),str(proc.pid),*args],text=True,capture_output=True,timeout=limit).stdout
def wait(what,ok):
 until=time.monotonic()+limit
 while time.monotonic()<until:
  assert proc.poll()==None, (d/'app.log').read_text()[-700:]
  tree=rc('ui')
  if '3D view' in tree and ok(tree):return tree
 raise RuntimeError(what)
def show(t,name):
 (d/name).write_text(t)
 print('\n'.join(x for x in t.splitlines() if re.search('mm3|mm2|angle stays|approximate|Opened|Saved|\.solid|failed|not built|cannot|could not|exact chamfer|error',x,re.I)),flush=True)
def press(button):print(rc('ui','act','q=role=button name="'+button+'"','press','wait=1')[:110])
try:
 tree=wait('view',lambda t:'Chamfer 1' in t or 'open' in t.lower() and 'Opened' not in t)
 show(tree,'start')
 if 'Chamfer 1' in tree:
  press('Chamfer 1')
  tree=wait('final volume or diagnosis',lambda t:('mm3' in t or 'volume ' in t or 'not built' in t or 'failed' in t) and 'checking exact geometry' not in t and 'building' not in t.lower())
  show(tree,'final')
  print(rc('grab','out='+str(d/'frame.png'))[:100])
  if task=='save':
   press('Save')
   show(wait('Save acknowledgment',lambda t:'Saved ' in t),'saved')
   print('bytes',len(old),len(path.read_bytes()),old==path.read_bytes())
finally:
 if proc.poll()==None:print('quit',rc('quit')[:100],flush=True)
 print('exit',proc.wait(timeout=limit),'pgrep',sp.run(['/usr/bin/pgrep','-x','solid'],capture_output=True,text=True).stdout.splitlines().count(str(proc.pid)),flush=True)
