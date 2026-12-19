from pathlib import Path
import re,subprocess as sp,os,sys,time,shutil,contextlib
E=Path(os.environ['REVIEW'])
T=int(Path('tools/gate/hang-seconds').read_text())
@contextlib.contextmanager
def launch(source,label,tag=False):
    home=E/label
    home.mkdir(exist_ok=False)
    for n in ['data','locks']:(home/n).mkdir()
    env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(home/'data'),SOLID_LOCK_DIR=str(home/'locks'),SOLID_ENGINE_TRACE='1')
    bin=(E/'control' if tag else Path.cwd())/'target/release'
    path=home/'part.solid'
    shutil.copyfile(source,path)
    trace=home/'app.txt'
    with trace.open('w') as out:
        proc=sp.Popen([bin/'solid','--remote',path],stdout=out,stderr=sp.STDOUT,env=env)
        def rc(*args,check=True):
            if args==("ui",):args=("ui","json=1")
            r=sp.run([bin/'solid-remote',str(proc.pid),*args],capture_output=True,text=True,check=check)
            return r.stdout
        def until(what,ok):
            end=time.monotonic()+T
            while time.monotonic()<end:
                if proc.poll()!=None:raise RuntimeError('app exited '+str(proc.returncode))
                u=rc('ui',check=False) if '[makepad-remote] pid=' in trace.read_text() else ''
                if 'Could not open ' in u and what not in ['invalid grid','3D view']:raise ValueError(u)
                if ok(u):return u
            raise RuntimeError('waiting for '+what+' '+u[-1000:])
        try:
            u=until('3D view',lambda u:'3D view' in u)
            assert f'[makepad-remote] pid={proc.pid}' in trace.read_text()
            yield rc,home,path
        finally:
            if proc.poll()==None:
                rc('quit')
                proc.wait(timeout=T)
            gone=sp.run(['pgrep','-x','solid'],text=True,capture_output=True)
            assert gone.returncode in [0,1] and str(proc.pid) not in gone.stdout.splitlines()
            print(label,proc.pid,'quit',proc.returncode,'pgrep absent')
            with (E/'ends.txt').open('a') as f:print(label,proc.pid,'quit',proc.returncode,'pgrep absent',file=f)
            assert proc.returncode==0
