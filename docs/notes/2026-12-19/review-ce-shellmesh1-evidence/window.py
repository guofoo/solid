import os,subprocess as sp,sys,re,time,shutil,math
from pathlib import Path
D=Path(__file__).parent
app=Path.cwd()/'target/release/solid'
remote=app.with_name('solid-remote')
hang=int(Path('tools/gate/hang-seconds').read_text())
for base,name,hand in [('box-3-shell','Shell 1',24000-38*18*28),('box-3-hole','Hole 1',24000-38*18*28-4*math.pi)]:
 file=D/(base+'.solid')
 shutil.copyfile(D/'saved'/file.name,file)
 env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',MAKEPAD_WINDOW='1320x820@1',SOLID_DATA_DIR=str(D/'data'),SOLID_LOCK_DIR=str(D/'locks'),SOLID_ENGINE_TRACE='1')
 with (D/(base+'.log')).open('w') as log:
  p=sp.Popen([app,'--remote',file],env=env,stdout=log,stderr=log)
  def rc(*args):
   return sp.run([remote,str(p.pid),*args],text=True,capture_output=True,timeout=hang).stdout
  def watch(reason,fn):
   end=time.monotonic()+hang
   while p.poll() is None and time.monotonic()<end:
    v=fn()
    if v:return v
   raise RuntimeError(reason)
  try:
   print(p.pid,base,hand,flush=True)
   watch('remote ready',lambda: f'pid={p.pid}' in (D/(base+'.log')).read_text())
   watch('row '+name,lambda:f'button "{name}"' in rc('ui'))
   print(rc('ui','act',f'q=role=button name="{name}"','press','wait=1'))
   def answer():
    tree=rc('ui')
    if 'checking exact geometry' in tree:return None
    if re.search(r'volume [\d.]+ mm3',tree):return tree
   ui=watch('final volume of '+name,answer)
   (D/(base+'.ui')).write_text(ui)
   print(rc('ui','find','path=status','state=visible'))
   print(rc('grab','out='+str(D/(base+'.png'))))
   print([s for s in ui.splitlines() if 'mm3' in s])
   assert abs(float(re.search(r'volume ([\d.]+) mm3',ui)[1])-hand)<0.00051
  finally:
   if p.poll() is None:print('quit',p.pid,rc('quit'),p.wait(timeout=hang))
   check=sp.run(['pgrep','-x','solid'],capture_output=True,text=True)
   print('gone',str(p.pid) not in check.stdout.split())
   assert str(p.pid) not in check.stdout.split()
