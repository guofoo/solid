from pathlib import Path
import os,sys,subprocess,time,json,re,shutil,resource
out=Path(__file__).resolve().parents[1]
root=Path.cwd()
hang=int((root/'tools/gate/hang-seconds').read_text())
app=(root/'target/release/solid' if sys.argv[1]=='head' else root.parent/'gate/target/release/solid').resolve()
remote=app.with_name('solid-remote')
win=out/'windows'/(sys.argv[1]+os.environ.get('W_SERIES','')); win.mkdir(parents=True,exist_ok=True)
def run(src,feature=None):
 dest=win/src.name
 shutil.copy2(src,dest)
 logfile=win/(src.stem+'.log')
 env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(out/'data'),SOLID_LOCK_DIR=str(out/'locks'))
 if os.getenv('W_TRACE'):env['SOLID_ENGINE_TRACE']='1'
 name=feature or json.loads(dest.read_text())['items'][-1]['name']
 with logfile.open('w') as log:
  p=subprocess.Popen([app,'--remote',dest],env=env,stdout=log,stderr=log)
  def rc(*args):
   return subprocess.run([remote,str(p.pid),*args],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=hang)
  def wait(what,act,accept):
   deadline=time.monotonic()+hang;v=''
   while time.monotonic()<deadline:
    if p.poll() is not None:raise RuntimeError('exited '+str(p.returncode)+' during '+what+' '+logfile.read_text()[-400:])
    v=act()
    if accept(v):return v
   raise RuntimeError('waiting for '+what+' '+str(v)[-500:])
  try:
   wait('remote PID',logfile.read_text,lambda s:f'[makepad-remote] pid={p.pid}' in s)
   wait('tree button '+name,lambda:rc('ui').stdout,lambda s:any(z==name or z.startswith(name+' (') for z in re.findall(r'button "([^"]+)"',s)))
   labels=re.findall(r'button "([^"]+)"',rc('ui').stdout)
   name=next(z for z in labels if z==name or z.startswith(name+' ('))
   act=rc('ui','act','q=role=button name="'+name+'"','press','wait=1')
   if 'handled:' not in act.stdout:raise RuntimeError(act.stdout)
   saw=[]
   def tree():
    s=rc('ui').stdout
    line=' | '.join(x.strip() for x in s.splitlines() if 'mm, volume' in x or 'mm, about' in x or 'centre (' in x or 'checking exact' in x)
    if line and line!=saw[-1:][0] if saw else bool(line):saw.append(line)
    (win/(src.stem+'.ui')).write_text(s)
    return s
   finished=wait(name+' final body measurements',tree,lambda s: (os.getenv('W_FAILED') and 'button "'+name.split(' (')[0]+' (failed)"' in s and 'static_text "checking exact geometry:' not in s and ('none of' in s.lower() or 'makes nothing' in s.lower() or 'axis no longer meets' in s.lower())) or ('mm, volume ' in s and 'volume about' not in s and 'checking exact geometry' not in s) or ('approximate:' in s.lower() and 'checking exact geometry' not in s and 'mm, about ' in s))
   if os.getenv('W_SAVE'):
    import hashlib
    before=subprocess.run([out/'canon',dest],capture_output=True,check=True).stdout
    saved=rc('ui','act','q=role=button name="Save"','press','wait=1')
    assert 'handled:' in saved.stdout,saved.stdout
    status=wait('saved to the existing named copy',lambda:rc('ui').stdout,lambda s:any('saved ' in ln.lower() or 'saved.' in ln.lower() for ln in s.splitlines() if 'static_text' in ln))
    after=subprocess.run([out/'canon',dest],capture_output=True,check=True).stdout
    print('SAVE',dest.name,'canonical-byte-equivalent',before==after,hashlib.sha256(before).hexdigest(),hashlib.sha256(after).hexdigest(),flush=True)
   if os.getenv('W_GRAB'):
    capture=rc('grab','out='+str(win/(src.stem+'.png')));print('grab',capture.stdout.strip(),flush=True)
   print(src.stem,name,repr(saw),flush=True)
   print('CPU at final',src.stem,subprocess.check_output(['ps','-p',str(p.pid),'-o','time='],text=True).strip(),flush=True)
  finally:
   if p.poll() is None:
    result=rc('quit')
    p.wait(timeout=hang)
   ids=subprocess.run(['pgrep','-x','solid'],capture_output=True,text=True).stdout.splitlines()
   assert str(p.pid) not in ids
   print('quit/pgrep',p.pid,p.returncode,flush=True)
for arg in sys.argv[2:]:
 file,_,feat=arg.partition('#')
 run(Path(file),feat)
