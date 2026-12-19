import os,sys,re,math,json,subprocess as sp,time,shutil,pathlib,contextlib,traceback
P=pathlib.Path
D=P(__file__).parent
H=int(P('tools/gate/hang-seconds').read_text())
def until(read,check,what):
 end=time.monotonic()+H
 while time.monotonic()<end:
  v=read()
  if check(v):return v
 raise Exception('waited for '+what+' '+str(v)[:200])
class Window:
 def __init__(self,tag,source=None):
  self.tag=tag
  self.root=D/'windows'/tag;self.root.mkdir(parents=True)
  self.path=self.root/'part.solid'
  if isinstance(source,dict):self.path.write_text(json.dumps(source))
  elif source:shutil.copyfile(source,self.path)
  self.record=(self.root/'steps.jsonl').open('w')
  out=self.root/'app.out'
  env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',MAKEPAD_WINDOW='1320x820@1',SOLID_DATA_DIR=str(self.root/'data'),SOLID_LOCK_DIR=str(self.root/'locks'))
  self.proc=sp.Popen([os.environ.get('APP','./target/release/solid'),'--remote',str(self.path)],env=env,stdout=out.open('w'),stderr=sp.STDOUT)
  self.pid=str(self.proc.pid)
  until(out.read_text,lambda s:'[makepad-remote] pid='+self.pid in s,'remote pid')
 def rc(self,*args):
  r=sp.run(['./target/release/solid-remote',self.pid,*args],capture_output=True,text=True)
  s=r.stdout+r.stderr
  print(json.dumps([args,s.split(',"wire"')[0] if 'json=1' in args else s]),file=self.record,flush=True)
  return s
 def quit(self):
  reply=self.rc('quit')
  code=self.proc.wait(timeout=H)
  check=sp.run(['/usr/bin/pgrep','-x','solid'],capture_output=True,text=True)
  gone=check.returncode in (0,1) and self.pid not in check.stdout.split()
  print(self.tag,self.pid,code,gone,repr(reply),file=(D/'quits').open('a'))
  assert gone and code==0
 def tree(self):return self.rc('ui','json=1')
 def click(self,x,y,shift=False,dbl=False,fast=False):
  return self.rc('mouse','k='+('dblclick' if dbl else 'click'),f'x={x}',f'y={y}',*(['shift=1'] if shift else []),*([] if fast else ['wait=1']))
 def key(self,name,*args):return self.rc('key','c='+name,*args,'wait=1')
 def text(self,t,fast=False):return self.rc('key','t='+t,*([] if fast else ['wait=1']))
@contextlib.contextmanager
def session(*a):
 w=Window(*a)
 try:
  until(w.tree,lambda t:'3D view' in t,'canvas')
  yield w
 finally:w.quit()
class Window(Window):
 def nodes(self):return json.loads(self.tree())['trees'][0]['nodes']
 def button(self,name,nodes=None):
  assert name not in ['Open','Import STEP','Save As','Export STL','Export STEP','New']
  for n in nodes or self.nodes():
   if n['role']=='button' and n['name']==name and n['bounds'][2]>0 and 'offscreen' not in n['states']:return n
  raise Exception('button missing '+name)
 def hit(self,node,**kw):
  x,y,a,b=node['bounds']
  assert 0<=x+a/2<=1320 and 0<=y+b/2<=820
  return self.click(round(x+a/2,2),round(y+b/2,2),**kw)
 def press(self,name,**kw):return self.hit(self.button(name),**kw)
 def at(self,u,v,**kw):
  x,y,k=getattr(self,'projection',(650,450,3.29))
  return self.click(round(x+k*u,2),round(y-k*v,2),**kw)
 def grab(self,name):return self.rc('grab','out='+str(self.root/(name+'.png')))
 def bar(self):return json.loads(self.rc('ui','find','path=status','json=1'))['trees'][0]['nodes'][0]['text']
 def line(self):
  self.press('Sketch Top');self.press('Line');self.at(20,20);self.at(30,20);self.key('Escape')
 def place(self,fast=False):
  self.press('Dimension');self.at(25,20);self.at(25,12,fast=fast)
class Window(Window):
 def state(self,when,show=True):
  ns=self.nodes()
  lookup=lambda suffix:next((n['text'] for n in ns if n['path'].endswith('.'+suffix)),None)
  val=next((ns[i+1] for i,n in enumerate(ns) if n['text']=='Value' and n['role']=='static_text'),{})
  foc=next((n for n in ns if 'focused' in n['states']),{})
  sel=None
  if (val and foc==val) or foc.get('path','').endswith('.sketch_size'):
   # Only selection metadata, no text read from compact rendering.
   meta=self.rc('ui','find','node='+foc['id'])
   m=re.search(r' sel=([0-9.:,-]+)',meta)
   sel=m[1] if m else None
  s=dict(step=when,bar=lookup('status'),pick=lookup('sketch_picks'),focus='Value' if val and val==foc else foc.get('path','').split('.')[-1],value=val.get('value'),sel=sel,size=lookup('sketch_size'))
  for key,node in [('valueSel',val),('sizeSel',next((n for n in ns if n['path'].endswith('.sketch_size')),None))]:
   if node:
    if node==foc:s[key]=sel;continue
    metadata=self.rc('ui','find','node='+node['id'])
    found=re.search(r' sel=([0-9.:,-]+)',metadata)
    s[key]=found[1] if found else None
  if show:print(self.tag,s)
  print(json.dumps(s,ensure_ascii=False),file=(self.root/'states').open('a'))
  return s
 def save(self,name='saved'):
  old=self.path.stat().st_ino if self.path.is_file() else None
  self.press('Save')
  s=self.state(name,False)
  if 'Saved' not in s['bar']:
   print('SAVE?',s)
   if not any(t in s['bar'] for t in ('wait','Refused','checking','unchanged','please','Nothing','nothing','cannot','before saving','not saved')):
    until(self.bar,lambda b:'Saved' in b,'Saved')
   s=self.state(name+'-after',False)
  if self.path.is_file():
   raw=self.path.read_text();(self.root/(name+'.json')).write_text(raw)
   dims=[[(c['type'],c.get('value')) for c in it['sketch']['constraints'] if 'value' in c] for it in json.loads(raw)['items'] if 'sketch' in it]
   print(self.tag,name,s['bar'].replace(str(self.path),'<file>'),dims)
   return dims
 def size(self):self.hit(next(n for n in self.nodes() if n['path'].endswith('.sketch_size')))
 def enter(self,t,field='value',key='ReturnKey',fast=False):
  for c in t:self.text(c,fast)
  s=self.state('typed')
  assert s[field]==t,s
  if key:self.key(key);self.state(key)
