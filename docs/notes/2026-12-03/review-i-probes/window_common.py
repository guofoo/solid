import contextlib,json,os,re,subprocess,time
from pathlib import Path
o=Path(os.environ['O']);root=Path.cwd();gate=int((root/'tools/gate/hang-seconds').read_text())
class Window:
    def rc(self,*args):
        r=subprocess.run([root/'target/release/solid-remote',str(self.p.pid),*args],env=self.env,text=True,capture_output=True,timeout=gate)
        if r.returncode:raise RuntimeError(args,r.stdout,r.stderr)
        return r.stdout
    def until(self,description,fn):
        end=time.monotonic()+gate
        while time.monotonic()<end:
            if self.p.poll() is not None:raise RuntimeError('exited',self.p.returncode)
            result=fn()
            if result:return result
        raise AssertionError(description)
    def expect(self,s):
        return self.until(s,lambda:s in self.rc('ui'))
    def press(self,s):
        r=self.rc('ui','act',f'q=role=button name="{s}"','press','wait=1');assert 'handled:' in r,(s,r)
    def save(self):
        self.press('Save');self.expect('Saved '+str(self.path));return self.path.read_bytes()
    def xy(self,u,v):
        node=self.rc('ui','find','role=canvas')
        x,y,w,h=map(int,re.search(r'(\d+),(\d+) (\d+)x(\d+)',node).groups());scale=min(w,h)/200
        return [round(x+w/2+u*scale),round(y+h/2-v*scale)]
    def mouse(self,k,uv):
        x,y=self.xy(*uv);self.rc('mouse','k='+k,f'x={x}',f'y={y}','wait=1')
    def point(self,u,v):
        self.mouse('move',(u,v));self.mouse('click',(u,v))
    def frame(self,label):self.rc('grab','out='+str(o/(label+'.png')))
@contextlib.contextmanager
def opened(path,tag):
    w=Window();w.path=path
    w.env={**os.environ,'TMPDIR':str(o/'tmp'),'MAKEPAD_HIDE_WINDOWS':'1','MAKEPAD_WINDOW':'1600x1000@1','SOLID_DATA_DIR':str(o/'data'/tag),'SOLID_LOCK_DIR':str(o/'locks'/tag)}
    with (o/(tag+'-app.log')).open('w') as log:
        w.p=subprocess.Popen([root/'target/release/solid','--remote',path],env=w.env,stdout=log,stderr=log)
        try:
            def ready():
                try:return '3D view' in w.rc('ui')
                except RuntimeError:return False
            w.until('hidden window ready',ready);yield w
        finally:
            if w.p.poll() is None:w.rc('quit')
            print(tag,w.p.pid,'exited',w.p.wait(timeout=gate),flush=True)
