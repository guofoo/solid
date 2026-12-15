from pathlib import Path
import json,os,re,sys,subprocess as sp,math,time,contextlib,traceback,shutil
root=Path(__file__).resolve().parent
parts=root/'parts'
binpath=Path.cwd()/'target/release'
notes=Path('docs/notes/2026-12-14/by-hand-16-parts')
limit=int(Path('tools/gate/hang-seconds').read_text())
os.environ.update(SOLID_TEST_HANG_SECONDS=str(limit),MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(root/'data'),SOLID_LOCK_DIR=str(root/'locks'))
def readpart(name):
 return json.loads((notes/(name+'.solid.unchecked')).read_text())
def waitfor(what,check):
 deadline=time.monotonic()+limit
 while time.monotonic()<deadline:
  answer=check()
  if answer:return answer
 raise RuntimeError('Waiting for '+what)
def record(*args):
 with (root/'processes.txt').open('a') as out:print(*args,file=out)
def remote(*args,required=True):
 answer=sp.run([str(binpath/'solid-remote'),str(child.pid),*args],capture_output=True,text=True)
 if required and answer.returncode:raise RuntimeError((args,answer.stderr,answer.stdout))
 return answer.stdout.strip()
def press(name):
 assert name in ('Apply Row','Sketch Row','Sketch Ring','Apply Ring','Sketch Fillet','Offset','Sketch 1','Sketch 2','Edit Sketch','Save','Dimension','Pick','Delete','Rectangle','Centre Rectangle','Slot','Circle','Line','Sketch Top','Finish Sketch','Undo','Horizontal','Vertical','Fix','Equal','Point','Path','Arc') or re.match(r'^(Length |Diameter |Distance |Radius )',name),name
 if name=='Save':assert current.name in remote('ui','find','role=window')
 reply=remote('ui','act',f'q=role=button name="{name}"','press','wait=1')
 assert reply.startswith('handled:'),(name,reply)
def keypress(k):remote('key','c='+k,'wait=1')
def click(x,y,shift=False):
 for event in ('move','click'):remote('mouse','k='+event,'x='+str(round(x)),'y='+str(round(y)),'shift='+str(int(shift)),'wait=1')
def fields(ui):return re.findall(r'#([a-f0-9]+) text_field ="([^"]*)"',ui)
def typefield(ui,index,value):
 node,old=fields(ui)[index]
 reply=remote('ui','type','node='+node,'t='+str(value),'from=0','to='+str(len(old)))
 assert reply.startswith('handled:'),reply
 keypress('ReturnKey')
def status():
 return remote('ui','find','path=status','state=visible').split('"')[1]
def save(label):
 press('Save')
 waitfor('saved title '+current.name,lambda: current.name+' - Solid' in remote('ui','find','role=window') and current.exists() and "Saving" not in status() and '*' not in remote('ui','find','role=window'))
 copied=current.parent/(label+'.solid')
 shutil.copyfile(current,copied)
 return json.loads(copied.read_text())['items'][-1]['sketch']
def snapshot(label):
 ui=remote('ui')
 (current.parent/(label+'.txt')).write_text(ui)
 return ui
def frame(label):
 remote('grab','out='+str(current.parent/(label+'.png')))
@contextlib.contextmanager
def window(name,doc,edit=True):
 global child,current
 folder=parts/name
 folder.mkdir(exist_ok=True,parents=True)
 current=folder/'working.solid'
 if doc is not None:
  current.write_text(json.dumps(doc))
  shutil.copyfile(current,folder/'input.solid')
 else:assert not current.exists()
 output=folder/'app.log'
 with output.open('w') as out:child=sp.Popen([str(binpath/'solid'),'--remote',str(current)],stdout=out,stderr=sp.STDOUT)
 record('started',child.pid,name)
 try:
  def ready():
   if child.poll()!=None: raise RuntimeError(output.read_text()[-800:])
   return '[makepad-remote] pid='+str(child.pid) in output.read_text()
  waitfor('announcement',ready)
  waitfor('window',lambda:' window "' in remote('ui','find','role=window',required=False))
  if edit:
   row=doc['items'][-1]['name']
   def loaded():
    view=remote('ui')
    if re.search(r'failed|cannot open|could not|[Ii]nvalid|not a valid|[Cc]ould not|[Cc]an.t open',view):
     snapshot('failed')
     raise RuntimeError(view[-800:])
    return 'button "'+row+'"' in view and current.name in view and 'building' not in view.lower()
   waitfor('loaded '+row,loaded)
   press(row)
   press('Edit Sketch')
   waitfor('resolved sketch editor',lambda: (lambda u: 'Finish Sketch' in u and 'updating...' not in u and 'checking exact' not in u)(remote('ui')))
   snapshot('editor')
  yield
 finally:
  if child.poll() is None:
   reply=remote('quit',required=False)
   record('quit',child.pid,reply)
   waitfor('exit after quit',lambda:child.poll()!=None)
  check=sp.run(['/usr/bin/pgrep','-x','solid'],text=True,capture_output=True)
  assert check.returncode in [0,1] and str(child.pid) not in check.stdout.splitlines()
  record('gone',child.pid,child.returncode,'pgrep',check.returncode)
if __name__=='__main__':
 doc=readpart('now-w-after-60')
 for point in doc['items'][0]['sketch']['points']:
  if point['id'] in [2,3]:point['at'][0]=40.
 with window('first',doc):
  print(remote('ui','find','role=canvas'))
  print(status())
  frame('first')
