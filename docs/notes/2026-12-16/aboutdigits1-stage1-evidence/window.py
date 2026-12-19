import sys,os,re,time,json,subprocess as sp,shutil
from pathlib import Path
p=Path(__file__).parent
H=int(Path('tools/gate/hang-seconds').read_text())
def until(read,ok,what):
 end=time.monotonic()+H
 while time.monotonic()<end:
  ans=read()
  if ok(ans):return ans
 raise RuntimeError('waiting for '+what)
def read(tag):
 mesh=tag.startswith('mesh-');name=tag.removeprefix('mesh-')
 folder=p/'windows'/tag;folder.mkdir(exist_ok=True,parents=True)
 part=folder/'part.solid';shutil.copyfile(p/'parts'/(name+'.solid'),part)
 doc=json.load(open(part));row=next(i['name'] for i in reversed(doc['items']) if not 'sketch' in i)
 env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',MAKEPAD_WINDOW='1320x920@1',SOLID_DATA_DIR=str(folder/'data'),SOLID_LOCK_DIR=str(folder/'locks'),SOLID_ENGINE_TRACE='1')
 if mesh:env['SOLID_ENGINE']='mesh'
 path=folder/'app.log'
 w=sp.Popen(['./target/release/solid','--remote',str(part)],env=env,stdout=path.open('w'),stderr=sp.STDOUT)
 pid=str(w.pid)
 def rc(*args):
  r=sp.run(['./target/release/solid-remote',pid,*args],capture_output=True,text=True,timeout=H)
  return r.stdout
 def nodes():
  raw=rc('ui','json=1')
  if not raw.startswith('{'):return []
  tree=json.loads(raw)['trees']
  if not tree:return []
  (folder/'last.json').write_text(raw)
  return tree[0]['nodes']
 def dump(ns):
  for n in ns:
   if n['role'] not in ('button','text_field') or row in n.get('name',''):print(n['role'],n['path'].split('.')[-1],n.get('name'),n.get('text'),n['bounds'])
 try:
  until(path.read_text,lambda s:'[makepad-remote] pid='+pid in s,'remote pid '+pid)
  ns=until(nodes,lambda ns:any(row in n.get('name','') or row in n.get('text','') for n in ns),'row '+row)
  (folder/'first.json').write_text((folder/'last.json').read_text())
  n=next(n for n in ns if n['role']=='button' and n['name']==row)
  x,y,a,b=n['bounds'];rc('click','x='+str(x+a/2),'y='+str(y+b/2),'wait=1')
  def ready(ns):
   return any('mm3' in n.get('text','') or 'volume unavailable' in n.get('text','') for n in ns) and all('checking exact' not in n.get('text','') for n in ns)
  ns=until(nodes,ready,'final mass properties '+tag)
  if tag=='mesh-Bshell':rc('grab','out='+str(folder/'frame.png'))
  result={n['path'].split('.')[-1]:n['text'] for n in ns if n['path'].split('.')[-1] in ['measure','body_mass','mass_note','build_state','param0_label','status','edges_said']}
  print(tag,json.dumps(result,ensure_ascii=False),flush=True)
 finally:
  ans=rc('quit');code=w.wait(timeout=H)
  r=sp.run(['/usr/bin/pgrep','-x','solid'],capture_output=True,text=True)
  gone=r.returncode in (0,1) and pid not in r.stdout.split()
  print(tag,pid,repr(ans),code,gone,file=(p/'quits').open('a'))
  assert gone and code==0
for case in sys.argv[1:] or sorted([x.stem for x in (p/'parts').glob('*.solid')]+['mesh-'+x.stem for x in (p/'parts').glob('B*.solid')]):
 try:read(case)
 except Exception as ex: print(case,'ERROR',repr(ex),flush=True)
