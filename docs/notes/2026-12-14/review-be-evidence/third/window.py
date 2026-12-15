from pathlib import Path
import re,subprocess as sp,os,sys,time,shutil,contextlib
E=Path(os.environ['E'])
T=int(Path('tools/gate/hang-seconds').read_text())
@contextlib.contextmanager
def launch(source,label,tag=False):
    home=E/label
    home.mkdir(exist_ok=False)
    for n in ['data','locks']:(home/n).mkdir()
    env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(home/'data'),SOLID_LOCK_DIR=str(home/'locks'),SOLID_ENGINE_TRACE='1')
    bin=Path(os.environ['M'])/'.worktrees/keep'/('main-bin-97d76b93' if tag=='main' else 'main-bin-v0.34.4') if tag else Path('target/release')
    path=home/'part.solid'
    shutil.copyfile(source,path)
    trace=home/'app.txt'
    with trace.open('w') as out:
        proc=sp.Popen([bin/'solid','--remote',path],stdout=out,stderr=sp.STDOUT,env=env)
        def rc(*args,check=True):
            r=sp.run([bin/'solid-remote',str(proc.pid),*args],capture_output=True,text=True,check=check)
            return r.stdout
        def until(what,ok):
            end=time.monotonic()+T
            while time.monotonic()<end:
                if proc.poll()!=None:raise RuntimeError('app exited '+str(proc.returncode))
                u=rc('ui',check=False) if '[makepad-remote] pid=' in trace.read_text() else ''
                if ok(u):return u
            raise RuntimeError('waiting for '+what+' '+u[-1000:])
        def press(b):
            assert b in ('Fillet','Chamfer','Measure','Select','Fit','Top','Bottom','Right','Left','Front','Loft 1','Linear Pattern 1','Mirror 1','Hole','Hole 1','Shell 1','Fillet 1','Chamfer 1','Save','Undo','Redo','Extrude 1','Sketch 1','Sketch 2','Sketch 3','Edit Sketch','Finish Sketch')
            assert 'handled:' in rc('ui','act',f'q=role=button name="{b}"','press','wait=1'),b
        def settled(b):
            until(b,lambda u:f'button "{b}"' in u)
            press(b)
            u=until('final volume for '+b,lambda u:'mm3' in u and 'mm2, centre (' in u and 'checking exact geometry' not in u and 'updating...' not in u.lower())
            (home/'selected.txt').write_text(u)
            print(label,b,summary(u))
            return u
        try:
            until('3D view',lambda u:'3D view' in u)
            assert f'pid={proc.pid}' in trace.read_text()
            yield rc,press,until,settled,home,path
        finally:
            if proc.poll()==None:
                rc('quit')
                proc.wait(timeout=T)
            gone=sp.run(['pgrep','-x','solid'],text=True,capture_output=True)
            assert gone.returncode in [0,1] and str(proc.pid) not in gone.stdout.splitlines()
            print(label,proc.pid,'quit',proc.returncode,'pgrep absent')
            assert proc.returncode==0
def summary(u):
    return ' '.join(s.strip() for s in u.splitlines() if 'static_text' in s and re.search('mm[23]|Line |Loft |uses its|exact |Saved|about|triangle|checking|edge |face ',s))
def measure(source,label,view):
    with launch(source,label) as (rc,press,until,settled,home,path):
        settled('Loft 1')
        press('Select');press(view);press('Fit')
        c=rc('ui','find','role=canvas')
        x,y,w,h=map(int,re.search(r'(\d+),(\d+) (\d+)x(\d+)',c).groups())
        for stage in ['select','first','pair']:
          if stage=='first':press('Measure')
          if stage=='pair':press(dict(Right='Left',Left='Right',Top='Bottom',Bottom='Top')[view])
          for action in ('move','click'):
            rc('mouse','k='+action,'x='+str(x+w//2),'y='+str(y+h//2),'wait=1')
          u=rc('ui')
          (home/(stage+'.txt')).write_text(u)
          print(stage,[a for a in u.splitlines() if '#1d9 ' in a or 'along Line' in a])
        (home/'pick.txt').write_text(u)
        print(label,view,summary(u))
        rc('grab','out='+str(home/'frame.png'))
def save(source,label,b,tag):
    with launch(source,label,tag) as (rc,press,until,settled,home,path):
        settled(b)
        st=path.stat().st_ino
        press('Save')
        u=until('save confirmation',lambda u: 'Saved' in u or path.stat().st_ino!=st)
        print(label,'written',path.stat().st_ino!=st,summary(u))
        (home/'saved.txt').write_text(u)
    return path
if __name__=='__main__':
 for spec in sys.argv[1:]:
    name,view,suffix=spec.split('-')
    if view=='save':
        b={'cap':'Hole 1','legacy':'Fillet 1','fillet':'Fillet 1','chamfer':'Chamfer 1'}[name]
        a=E/(name+'.solid')
        if name in ['cap','legacy']:a=save(a,name+'-tag'+suffix,b,True)
        z=save(a,name+'-trial'+suffix,b,False)
        print('same bytes?',a.read_bytes()==z.read_bytes())
    else:measure(E/(name+'.solid'),spec,view)
