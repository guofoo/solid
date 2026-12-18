import os,json,time,subprocess as sp,shutil,sys,re
from pathlib import Path
p=Path(os.environ["SECOND"])
H=int(Path('tools/gate/hang-seconds').read_text())
def go(tag,action=None):
 base,mode,key=tag.split(':')
 name=key.split('@')[0]
 folder=p/'ui'/tag.replace(':','_');folder.mkdir(parents=True,exist_ok=False)
 part=folder/'part.solid';shutil.copyfile(p/'parts'/(name+'.solid'),part)
 row=os.getenv("ROW") or json.load(open(part))['items'][-1]['name']
 env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(folder/'data'),SOLID_LOCK_DIR=str(folder/'locks'),MAKEPAD_WINDOW=os.getenv('TEST_SIZE','1440x1050@1'),SOLID_ENGINE_TRACE='1')
 if mode=='m':env['SOLID_ENGINE']='mesh'
 else:env.pop('SOLID_ENGINE',None)
 path=folder/'app.log'
 binary=str(p/'base/target/release/solid') if base=='b' else './target/release/solid'
 w=sp.Popen([binary,'--remote',str(part)],env=env,stdout=path.open('w'),stderr=sp.STDOUT)
 pid=str(w.pid)
 def rc(*args):
  r=sp.run(['./target/release/solid-remote',pid,*args],capture_output=True,text=True,timeout=H)
  return r.stdout
 def wait(fn,what):
  end=time.monotonic()+H
  while time.monotonic()<end:
   if w.poll()!=None:raise RuntimeError('app ended')
   r=fn()
   if r:return r
  raise RuntimeError('waiting for '+what)
 def nodes():
  raw=rc('ui','json=1')
  if not raw.startswith('{'):return []
  trees=json.loads(raw)['trees']
  if not trees:return []
  (folder/'last.json').write_text(raw)
  return trees[0]['nodes']
 def click(n):
  x,y,a,b=n['bounds'];return rc('click','x='+str(x+a/2),'y='+str(y+b/2),'wait=1')
 def button(label):
  return next((n for n in nodes() if n['role']=='button' and n.get('name','').split(' (')[0]==label),None)
 def fields():
  return {n['path'].split('.')[-1]:n.get('text','') for n in nodes()}
 def reading():
  return {k:v for k,v in fields().items() if k in ['status','measure','mass_note','body_mass','build_state','edges_said']}
 def ready():
  a=reading()
  if "building" in a.get("build_state","").lower() or "checking exact" in str(a).lower() or 'building' in a.get('measure','').lower():return
  if 'mm3' in a.get('measure','') or 'volume unavailable' in a.get('measure','') or a.get('build_state') and 'approximate' not in a['build_state'].lower() and 'checking' not in a['build_state'].lower():return a
 try:
  wait(lambda:'[makepad-remote] pid='+pid in path.read_text(),'pid '+pid)
  if name in ['Failch','Failfil','Failcut','Both','Hidden','Nested','DoubleBad','Long','BothBad']:
   wait(lambda:any('failed' in n.get('name','').lower() or 'failed' in n.get('text','').lower() for n in nodes()),'failure installed '+tag)
  node=wait(lambda:button(row),row)
  (folder/'first.json').write_text((folder/'last.json').read_text())
  click(node)
  a=reading() if name=='Hidden' else wait(ready,'final properties '+tag)
  if name=='BShell' and base=='h' and mode=='m':
   a=wait(lambda:reading() if 'do not close' in str(reading()) and '10906.667' in str(reading()) else None,'closure and stock')
   if key.endswith('@1'):rc('grab','out='+str(folder/'frame.png'))
  print(tag,json.dumps(a),flush=True)
  if action:action(locals())
 finally:
  ans=rc('quit');code=w.wait(timeout=H)
  r=sp.run(['/usr/bin/pgrep','-x','solid'],capture_output=True,text=True)
  gone=r.returncode in (0,1) and pid not in r.stdout.split()
  print(tag,pid,repr(ans),code,gone,file=(p/'quits').open('a'))
  assert gone and code==0
if __name__=='__main__':
 for t in sys.argv[1:]:go(t)
