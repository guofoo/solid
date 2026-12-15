import subprocess as sp, time, re, os, shutil, json
from pathlib import Path
from contextlib import contextmanager
root=Path(os.environ["ROOT"])
trial=Path.cwd()
report=Path(os.environ["REVIEW"])
parts=report/'parts'
eng=Path(os.environ['ENGINEER'])/'parts'
bins={'tag':root/'.worktrees/keep/main-bin-v0.34.4','main':report/'main/target/release','trial':trial/'target/release'}
hang=int((trial/'tools/gate/hang-seconds').read_text())
def until(func,what):
    deadline=time.monotonic()+hang
    while time.monotonic()<deadline:
        result=func()
        if result: return result
    raise AssertionError('waiting for '+what)
class Driver:
    def __init__(self,folder,exe,proc):
        self.folder,self.exe,self.proc=folder,exe,proc
    def rc(self,*args):
        p=sp.run([self.exe/'solid-remote',str(self.proc.pid),*args],text=True,capture_output=True,timeout=hang)
        result=p.stdout+p.stderr
        with (self.folder/'trace.txt').open('a') as out:
            print(args, result if args[0]!='ui' or len(args)>1 else summary(result),file=out)
        if p.returncode and args[0]!='quit': raise ValueError(result)
        return result
    def ui(self): return self.rc('ui')
    def wait(self,needle):
        match=(lambda t:needle in t) if isinstance(needle,str) else needle
        return until(lambda: (t if match(t:=self.ui()) else None),str(needle))
    def snap(self,name,grab=False):
        t=self.ui()
        (self.folder/(name+'.txt')).write_text(t)
        if grab: print(self.rc('grab','out='+str(self.folder/(name+'.png'))))
        print(name,summary(t),flush=True)
        return t
    def press(self,name):
        assert name not in ['Open','Import STEP','Save As','Export STL','Export STEP','New']
        result=self.rc('ui','act',f'q=role=button name="{name}"','press','wait=1')
        assert 'handled:' in result,result
    def key(self,c): return self.rc('key','c='+c,'wait=1')
    def click(self,x,y):
        assert y>120
        for kind in ('move','click'): self.rc('mouse','k='+kind,'x='+str(x),'y='+str(y),'wait=1')
def summary(t):
    return ' | '.join(v for v in re.findall(r'static_text "([^"]*)"',t) if re.search('pick|mm3|runs on|Creat|Selected|Sav|Fillet|Chamfer|uilding|approximate|fail|Rolled|ing exact',v,re.I))
@contextmanager
def window(name,part,version='trial'):
    path=report/'windows'/name
    path.mkdir()
    for sub in ['data','locks']: (path/sub).mkdir()
    doc=path/'case.solid'
    shutil.copyfile(part,doc)
    exe=bins[version]
    with (path/'app.log').open('w') as out:
        proc=sp.Popen([exe/'solid','--remote',doc],env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(path/'data'),SOLID_LOCK_DIR=str(path/'locks')),stdout=out,stderr=sp.STDOUT)
        w=Driver(path,exe,proc)
        try:
            until(lambda:proc.poll()!=None or f'[makepad-remote] pid={proc.pid} ' in (path/'app.log').read_text(),'remote ready')
            assert proc.poll()==None,(path/'app.log').read_text()
            w.wait('3D view')
            yield w
        finally:
            if proc.poll() is None:
                print('quit',proc.pid,w.rc('quit'))
            proc.wait(timeout=hang)
            check=sp.run(['/usr/bin/pgrep','-x','solid'],capture_output=True,text=True)
            assert check.returncode in (0,1) and str(proc.pid) not in check.stdout.split()
            with (report/'closed.txt').open('a') as audit: print(name,proc.pid,proc.returncode,'absent from pgrep',file=audit)
if __name__=='__main__':
    lug=json.loads((eng/'s11-f2.orig.solid').read_text())
    assert lug['items'].pop()['name']=='Fillet 2'
    lug['next_id']=5
    (parts/'lug.solid').write_text(json.dumps(lug))
    with window('tag-first',parts/'lug.solid','tag') as w:
        (report/'remote-help.txt').write_text(w.rc('help'))
        w.press('Front')
        w.press('Fit')
        w.press('Fillet')
        w.snap('front',True)
def drawn(w,item):
    return w.wait(lambda t:item in t and not re.search('checking exact|building|updating|solving|\\(checking\\)',t,re.I))
def aim(w,item='Fillet 1'):
    drawn(w,item)
    w.press('Front')
    w.press('Fit')
def lug_tool(w,tool,select=False):
    aim(w)
    if not select: w.press(tool)
    w.click(830,456)
    before=w.snap('pick',True)
    assert '1 edge, 8 mm' in before
    if select: w.press(tool)
    else: w.key('ReturnKey')
    w.wait('Created '+tool)
    w.snap('receipt')
    drawn(w,'mm3')
    w.snap('answer',True)
def field(w,i,value,enter=True):
    node=w.rc('ui','find','role=text_field',f'nth={i}')
    m=re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?',node)
    assert m,node
    assert 'handled:' in w.rc('ui','type',f'node={m[1]}','t='+value,'from=0','to='+str(len(m[2] or '')))
    if enter: w.key('ReturnKey')
def suppress(w): assert 'handled:' in w.rc('ui','act','q=role=check_box name="Suppressed"','toggle','wait=1')
def widths(w):
    for width in [1320,1000,760]:
        w.rc('resize',f'w={width}','h=820')
        w.snap(str(width),True)
def branch(w,tool='Fillet',interrupt=None):
    aim(w,'Union 1')
    w.press(tool)
    w.click(520,450)
    before=w.snap('pick')
    assert '1 edge, 30 mm' in before
    w.key('ReturnKey')
    w.wait('Created '+tool)
    w.snap('receipt')
    if interrupt:
        if interrupt=='rename': field(w,0,'Round over')
        else: w.press(interrupt)
        w.snap('intervening')
    drawn(w,'Union 1')
    w.snap('answer',True)
