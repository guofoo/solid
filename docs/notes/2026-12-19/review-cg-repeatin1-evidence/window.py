import json,os,re,sys,time,subprocess as sp,shutil,math
from pathlib import Path
from contextlib import contextmanager
D=Path.cwd()
rev=sys.argv[1]
B=D/rev/'target/release'
H=int((D/rev/'tools/gate/hang-seconds').read_text())
def until(f,label):
 end=time.monotonic()+H
 while time.monotonic()<end:
  v=f()
  if v:return v
 raise TimeoutError(label)
@contextmanager
def window(tag,path):
 global pid,folder
 folder=D/('window-'+rev+'-'+tag);folder.mkdir(exist_ok=True)
 for k in ('data','locks'):(folder/k).mkdir(exist_ok=True)
 env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',MAKEPAD_WINDOW='1320x900@1',SOLID_DATA_DIR=str(folder/'data'),SOLID_LOCK_DIR=str(folder/'locks'))
 with (folder/'app.txt').open('w') as out:
  a=sp.Popen([B/'solid','--remote',path],stdout=out,stderr=sp.STDOUT,env=env,cwd=D/rev)
  pid=str(a.pid);print('START',tag,pid,path,flush=True)
  try:
   def ready():
    assert a.poll() is None
    return re.search(r'\[makepad-remote\] pid='+pid+r'\b',(folder/'app.txt').read_text())
   until(ready,'remote ready')
   wait('3D view')
   yield
  finally:
   if a.poll() is None:print('QUIT',pid,rc('quit'),flush=True)
   code=a.wait(timeout=H);p=sp.run(['/usr/bin/pgrep','-x','solid'],capture_output=True,text=True)
   assert p.returncode in (0,1) and pid not in p.stdout.split()
   print('GONE',pid,code,flush=True)
def rc(*args):
 p=sp.Popen([B/'solid-remote',pid,*args],stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
 out=p.communicate(timeout=H)[0]
 if p.returncode and args!=('ui',):raise ValueError(args,out)
 return out
def wait(s):
 return until(lambda:s in rc('ui'),s)
def press(s):
 wait('button "'+s+'"')
 t=rc('ui','act','q=role=button name="'+s+'"','press','wait=1')
 assert 'handled:' in t,(s,t)
def snap(tag):
 tree=rc('ui');(folder/(tag+'.txt')).write_text(tree)
 j=rc('ui','json=1');(folder/(tag+'.json')).write_text(j)
 print(tag,*[l.strip() for l in tree.splitlines() if re.search('volume |failed|gone|Saved |edge picked|Deleted |Created |copies of |Undo |Redo ',l)],sep='\n',flush=True)
 return tree
def settled():
 def ok():
  t=rc('ui')
  return re.search(r'mm, volume ([0-9.]+) mm3',t) if not re.search('building|checking exact geometry',t,re.I) else None
 return float(until(ok,'final volume').group(1))
def volume(v,tag):
 until(lambda:abs(settled()-v)<.003,'volume '+str(v));snap(tag)
def save(path):
 press('Save');wait('Saved ');snap('saved');assert path.stat().st_size
def fillet():
 path=D/(rev+'-fillet.solid.unchecked')
 shutil.copyfile('seed.solid.unchecked',path)
 fail=rev=='b963972b'
 with window('insert',path):
  press('Part 1');volume(101000,'initial');press('Front');press('Fit')
  print(rc('click','x=581','y=559','wait=1'));wait('Extrude 2 edge (Line 2 / end)')
  press('Fillet');volume(100991.416,'fillet');press('Union 1');press('Linear Pattern')
  wait('button "Linear Pattern 1"');volume(103000,'repeat')
  if fail:wait('Fillet 1 (failed)');snap('failure')
  else:press('Fillet 1');volume(102991.416,'after')
  rc('grab','out='+str(folder/'after.png'))
  press('Undo');wait('button "Fillet 1"');press('Fillet 1');volume(100991.416,'undo')
  press('Redo');wait('button "Linear Pattern 1"')
  if fail:wait('Fillet 1 (failed)');snap('redo')
  else:press('Fillet 1');volume(102991.416,'redo')
  save(path)
 with window('reopen',path):
  wait('button "Linear Pattern 1"')
  if fail:wait('Fillet 1 (failed)');snap('old')
  else:press('Fillet 1');volume(102991.416,'open')
  press('Linear Pattern 1');press('Delete')
  tree=snap('delete')
  if 'button "Delete Linear Pattern 1 only"' in tree:press('Delete Linear Pattern 1 only')
  wait('button "Fillet 1"');press('Fillet 1');volume(100991.416,'removed')
  assert 'button "Linear Pattern 1"' not in rc('ui')
  press('Undo');wait('button "Linear Pattern 1"')
def old():
 path=D/'old.solid.unchecked';shutil.copyfile('b963972b-fillet.solid.unchecked',path)
 before=path.read_bytes()
 with window('old',path):
  wait('Fillet 1 (failed)');press('Fillet 1 (failed)');snap('broken');save(path)
 print('OLD BYTES',path.read_bytes()==before)
if __name__=='__main__':globals()[sys.argv[2]]()
