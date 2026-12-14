from pathlib import Path
import os,sys,re,time,subprocess,shutil,contextlib,json,math
r=Path(__file__).resolve().parent
w=Path('/Users/edwardtan/git/solid-new/.worktrees/new/reviewP')
old=Path(os.environ['F'])
hang=int((w/'tools/gate/hang-seconds').read_text())
class Window:
 def __init__(self,platform,label,src):
  self.top=old if platform=='old' else w/'target/release'
  self.dir=r/'windows'/(platform+'-'+label)
  self.dir.mkdir(parents=True,exist_ok=True)
  self.path=self.dir/(label+'.solid')
  if src:shutil.copyfile(src,self.path)
  else:assert not self.path.exists()
 def rc(self,*args):
  reply=subprocess.run([self.top/'solid-remote',str(self.p.pid),*args],capture_output=True,text=True,timeout=hang)
  return reply.stdout
 def ui(self):return self.rc('ui')
 def wait(self,test,what):
  end=time.monotonic()+hang
  while time.monotonic()<end:
   assert self.p.poll() is None,'window stopped'
   tree=self.ui()
   if test(tree):return tree
  self.record('timeout',tree)
  raise AssertionError(f'waited for {what}')
 def record(self,label,tree=None):
  tree=self.ui() if tree is None else tree
  (self.dir/(label+'.txt')).write_text(tree)
  print(label, [line.strip()[:480] for line in tree.splitlines() if 'mm3' in line or 'Conflicts with' in line or 'added' in line or 'Trimmed' in line or 'Refused' in line or 'Undo ' in line][-4:],flush=True)
  return tree
 def press(self,name):
  assert name not in ('Open','Import STEP','Save As','Export STL','Export STEP') and (name!='Save' or self.path.exists() or self.path.name in self.ui().splitlines()[0])
  answer=self.rc('ui','act',f'q=role=button name="{name}"','press','wait=1')
  if 'handled:' not in answer:
   self.record('press-error');raise AssertionError((name,answer[:180]))
 def field(self,n,value,enter=True):
  node=self.rc('ui','find','role=text_field',f'nth={n}')
  m=re.search(r'#([0-9a-f]+) text_field(?: ="([^"]*)")?',node)
  assert m,node
  reply=self.rc('ui','type','node='+m[1],'t='+str(value),'from=0',f'to={len(m[2] or "")}')
  assert 'handled:' in reply,reply
  if enter:self.rc('key','c=ReturnKey','wait=1')
 def click(self,x,y,shift=False):
  pos=[f'x={round(x)}',f'y={round(y)}']
  self.rc('mouse','k=move',*pos,'wait=1')
  self.rc('mouse','k=click',*pos,f'shift={int(shift)}','wait=1')
 def frame(self,label):
  file=self.dir/(label+'.png')
  print(self.rc('grab',f'out={file}').strip()[:85],flush=True)
  assert file.stat().st_size>1000
 def edit(self,name='Sketch 1'):
  self.press(name);self.press('Edit Sketch')
  self.wait(lambda t:'button "Finish Sketch"' in t,'sketch editor')
  self.press('Pick');self.record('sketch')
 def __enter__(self):
  data=self.dir/'data';locks=self.dir/'locks'
  for p in (data,locks):p.mkdir(exist_ok=True)
  env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',MAKEPAD_WINDOW='1500x980@1',SOLID_DATA_DIR=str(data),SOLID_LOCK_DIR=str(locks))
  with open(self.dir/'app.log','w') as sink:self.p=subprocess.Popen([self.top/'solid','--remote',self.path],env=env,stdout=sink,stderr=sink)
  print('window',self.dir.name,self.p.pid,flush=True)
  try:
   t=self.wait(lambda t:'3D view' in t and ('Sketch Front' in t or 'Sketch 1' in t or 'damaged' in t or 'Could not open' in t),'open Sketch 1 and 3D view')
   self.record('opened',t)
   return self
  except BaseException:
   self.__exit__(None,None,None);raise
 def __exit__(self,*args):
  if self.p.poll() is None:
   self.rc('quit');self.p.wait(timeout=hang)
  check=subprocess.run(['pgrep','-fl',str(self.path)],capture_output=True,text=True)
  assert not any(l.startswith(f'{self.p.pid} ') for l in check.stdout.splitlines())
  print('exited',self.p.pid,self.p.returncode,check.returncode,flush=True)
def src(name):
 return {'knob':w/'crates/model/tests/digits/knob-v1.solid','channel':w/'docs/notes/2026-12-02/by-hand-5/channel.solid','f1c':w/'docs/notes/2026-12-07/review-z6-parts/f1c-parallel-side-before-first-corner-moved.solid','zero':r/'zero.solid'}.get(name,w/'docs/notes/2026-12-11/by-hand-13-parts'/(name+'.solid.unchecked'))
def zero():
 p=w/'crates/model/tests/fixtures/opens-as-main/cells/LineCircle_PointOn_plain_free_ZeroLine.solid'
 d=json.loads(p.read_text());s=d['items'][0]['sketch']
 s['curves'][0]['radius']=10.;s['points'][1]['at']=[5.000000000000001,8.660254037844386];s['points'][2]['at']=[-12.320508075688771,18.66025403784439]
 s['constraints']=s['constraints'][:1];s['next_ids'][-1]=2
 (r/'zero.solid').write_text(json.dumps(d))
def cone(platform,t):
 with Window(platform,'cone'+str(t),r.parents[2]/'port1/frames'/f'cone-shelled-{t}.solid') as v:
  v.press('Shell 1');seen=[]
  def ready(tree):
   vol=re.search('static_text "([^"]*mm3)"',tree)
   if vol and (not seen or seen[-1]!=vol[1]):
    seen.append(vol[1]);v.record(f'vol{len(seen)}',tree)
   return seen and 'about' not in seen[-1] and 'checking exact geometry' not in tree
  v.wait(ready,'final exact cone volume')
  v.frame('exact');print('seen',seen)
