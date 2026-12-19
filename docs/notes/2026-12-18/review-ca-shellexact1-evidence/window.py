import os,sys,subprocess as sp,time,shutil,re
from pathlib import Path
root=Path(os.environ['REVIEW'])
label=sys.argv[1]
tree=root/'base' if label.startswith('main') else Path(os.environ['BRANCH'])
work=root/label
work.mkdir()
for sub in ['data','locks']:(work/sub).mkdir()
src=root/'parts/double.solid'
part=work/'double.solid'
shutil.copyfile(src,part)
before=part.read_bytes()
deadline=time.monotonic()+int((tree/'tools/gate/hang-seconds').read_text())
def check(what):
 if time.monotonic()>=deadline:raise RuntimeError('waiting for '+what)
exe=tree/'target/release/solid'
with (work/'app.log').open('w') as out:
 proc=sp.Popen([exe,'--remote',part],cwd=tree,stdout=out,stderr=sp.STDOUT,env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(work/'data'),SOLID_LOCK_DIR=str(work/'locks')))
def call(*args):
 return sp.run([str(exe)+'-remote',str(proc.pid),*args],capture_output=True,text=True).stdout
print(label,proc.pid,flush=True)
try:
 while f'pid={proc.pid}' not in (work/'app.log').read_text(errors='replace'):
  if proc.poll()!=None:raise RuntimeError('early exit')
  check('remote ready')
 picked=False
 while True:
  ui=call('ui')
  (work/'tree.txt').write_text(ui)
  if 'checking exact geometry' not in ui and 'volume 40096.' in ui and 'about 40096.' not in ui:break
  if not picked and 'button "Shell 1"' in ui and 'volume ' not in ui:
   print(call('ui','act','q=role=button name="Shell 1"','press','wait=1'),flush=True)
   picked=True
  check('Shell 1 final volume')
 print(call('ui','find','role=static_text','json=1'),file=(work/'text.json').open('w'))
 print([line for line in ui.splitlines() if any(word in line for word in ['mm3','mm2','Shell 1','centre','Properties'])])
 print(call('grab','out='+str(work/'frame.png')))
 print('identical before quit',before==part.read_bytes())
finally:
 if proc.poll()==None:
  print('quit',call('quit'),flush=True)
  print('exit',proc.wait())
 print('pgrep match',str(proc.pid) in sp.run(['/usr/bin/pgrep','-x','solid'],text=True,capture_output=True).stdout.splitlines(),'identical after quit',before==part.read_bytes())
