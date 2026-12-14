from pathlib import Path
import os,subprocess as sp,re,time,sys,shlex,shutil,json,contextlib
R=Path(os.environ['R'])
D=R/'parts'
B=Path('target/release').resolve()
T=Path(os.environ['T'])
limit=int(Path('tools/gate/hang-seconds').read_text())
def date():return sp.check_output(['date','+%F %T %s'],text=True).strip()
def until(fn,what):
 end=time.monotonic()+limit
 while time.monotonic()<end:
  r=fn()
  if r:return r
 raise RuntimeError('waiting for '+what)
class Win:
 def __init__(self,file,tag=False,label=None,src=None):
  self.bin=T if tag else B
  self.name=label or file
  self.file=D/(file+'.solid')
  if src:shutil.copy(D/(src+'.solid'),self.file)
 def __enter__(self):
  self.out=R/(self.name+'.app.txt')
  self.p=sp.Popen([self.bin/'solid','--remote',self.file],stdout=self.out.open('w'),stderr=sp.STDOUT)
  def started():
   if self.p.poll()!=None:raise Exception(self.out.read_text()[-500:])
   return re.search(r'\[makepad-remote\] pid=(\d+)',self.out.read_text(errors='replace'))
  self.pid=until(started,'remote pid').group(1)
  assert self.pid==str(self.p.pid)
  print(date(),'start',self.name,self.pid,flush=True)
  until(lambda:' window "' in self.rc('ui find role=window'),'window')
  return self
 def __exit__(self,*args):
  print(self.rc('quit'),self.p.wait(timeout=limit))
  found=sp.run(['pgrep','-x','solid'],capture_output=True,text=True)
  assert self.pid not in found.stdout.split() and found.returncode in [0,1]
  print(date(),'pgrep confirmed gone',self.pid,flush=True)
 def rc(self,*args):
  if len(args)==1:args=shlex.split(args[0])
  s=sp.run([self.bin/'solid-remote',self.pid,*args],capture_output=True,text=True,timeout=limit)
  return (s.stdout+s.stderr).strip()
 def ui(self):return self.rc('ui find')
 def wait(self,word):
  return until(lambda:word in self.ui(),word)
 def press(self,name):
  assert name not in ('Open','Import STEP','Save As','Export STL','Export STEP')
  s=self.rc('ui','act','q=role=button name="'+name+'"','press','wait=1')
  if not s.startswith('handled'):raise Exception(name+' '+s)
 def key(self,k):return self.rc('key c='+k+' wait=1')
 def field(self,n,t,ret=True):
  z=self.rc('ui find role=text_field nth='+str(n))
  m=re.match(r'#(\w+) text_field(?: ="([^"]*)")?',z)
  assert m,z
  s=self.rc('ui','type','node='+m[1],'t='+str(t),'from=0','to='+str(len(m[2] or "")))
  assert s.startswith('handled'),s
  if ret:self.key('ReturnKey')
 def click(self,x,y):
  self.rc(f'mouse k=move x={x} y={y} wait=1')
  return self.rc(f'mouse k=click x={x} y={y} wait=1')
 def snap(self,n):
  path=R/'frames'/n
  print(date(),n,self.rc('grab','out='+str(path)+'.png'))
  u=self.ui()
  Path(str(path)+'.txt').write_text(u+'\n')
  print('\n'.join(l for l in u.splitlines() if ' 11,' in l or ('static_text' in l and len(l)>115)),flush=True)
if __name__=='__main__':
 with Win('s4-twofail') as w:
  print(w.rc('help'));print(w.ui()[-2600:])
def size(w,x=1320,y=900):print(w.rc(f'resize w={x} h={y}'))
def ready(w):
 def ok():
  u=w.ui()
  return 'Objects' in u and not any(k in u for k in ['checking exact geometry','Opening ','still being built','building the exact','Saving '])
 until(ok,'final display')
def row(w,name):
 u=w.ui()
 m=next((l for l in u.splitlines() if ' button "'+name in l and re.search(' (54|70|86|102),',l)),None)
 assert m,(name,u[-1900:])
 print(w.rc('ui act node='+m.split()[0][1:]+' press wait=1'))
def both(w,n):
 ready(w);w.snap(n+'-1320');size(w,900,700);w.snap(n+'-900');size(w)
def show(w):print(w.ui().split('static_text "Properties"')[-1][:1900])
def point(w,u,v):
 x,y,b,h=map(int,re.search(r'(\d+),(\d+) (\d+)x(\d+)',w.rc('ui find role=canvas')).groups())
 m=min(b,h)/200
 return w.click(round(x+b/2+u*m),round(y+h/2-v*m))
def make(src,name,fn):
 d=json.loads((D/(src+'.solid')).read_text())
 fn(d['items'])
 (D/(name+'.solid')).write_text(json.dumps(d,ensure_ascii=False))
def series(cases):
 import traceback
 for n,f in cases:
  try:
   with Win(n) as w:
    size(w)
    if w.file.exists():w.wait('Opened ');ready(w)
    f(w)
  except Exception:traceback.print_exc()
