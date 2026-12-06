# a small driver: python3 -I w.py imported by other probes
import json, os, re, subprocess, time
S='/private/tmp/claude-501/s/283008210176/scratchpad/reviewAE'
HANG=900
class W:
    def __init__(self, bindir, path, log):
        self.bindir=bindir; self.path=path
        env=dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', SOLID_DATA_DIR=S+'/data', SOLID_LOCK_DIR=S+'/lock')
        self.sink=open(log,'w')
        self.proc=subprocess.Popen([bindir+'/solid','--remote',path],env=env,stdout=self.sink,stderr=self.sink)
        self.pid=self.proc.pid
        self.wait(lambda: '3D view' in self.ui(), 'window')
        print(f'# binary {bindir}/solid pid {self.pid} file {path}', flush=True)
    def rc(self,*a):
        r=subprocess.run([self.bindir+'/solid-remote',str(self.pid),*a],text=True,capture_output=True,timeout=HANG)
        return r.stdout
    def ui(self): return self.rc('ui')
    def wait(self,cond,what):
        t=time.monotonic()
        while not cond():
            if time.monotonic()-t>HANG:
                self.rc('quit'); self.proc.wait(timeout=900)
                raise AssertionError('timeout (app quit by solid-remote): '+what)
    def status(self):
        m=re.search(r'static_text "(.*)" 11,7\d\d ', self.ui()); return m[1] if m else ''
    def busy(self):
        u=self.ui(); return bool(re.search(r'checking|being built|[Bb]uilding|Importing STEP|Opening', u))
    def settle(self, quiet=40):
        seen=[]; last=None; same=0; t=time.monotonic()
        while same<quiet:
            s=self.status(); b=self.busy()
            if s!=last: seen.append(s); last=s; same=0
            elif not b: same+=1
            if time.monotonic()-t>HANG: seen.append('TIMEOUT'); break
        return seen
    def press(self,name,role='button'):
        self.wait(lambda: f'{role} "{name}"' in self.ui(), name)
        out=self.rc('ui','act',f'q=role={role} name="{name}"','press','wait=1'); assert 'handled' in out, (name,out)
    def key(self,c,**k): self.rc('key',f'c={c}',*[f'{a}={b}' for a,b in k.items()],'wait=1')
    def point(self,u,v,**mods):
        node=self.rc('ui','find','role=canvas')
        x,y,w,h=map(int,re.search(r'(\d+),(\d+) (\d+)x(\d+)',node).groups())
        sc=min(w,h)/200; at=(f'x={round(x+w/2+u*sc)}',f'y={round(y+h/2-v*sc)}')
        for k in ('move','click'): self.rc('mouse',f'k={k}',*at,*[f'{a}={b}' for a,b in mods.items()],'wait=1')
    def field(self,index,text,enter=False):
        node=self.rc('ui','find','role=text_field',f'nth={index}')
        m=re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?',node); assert m,node
        self.rc('ui','type',f'node={m[1]}',f't={text}','from=0',f'to={len(m[2] or "")}')
        if enter: self.key('ReturnKey')
    def rows(self): return re.findall(r'^    #[0-9a-f]+ button "([^"]*)"', self.ui(), re.M)
    def volume(self):
        self.press('Part 1'); self.settle(20)
        m=re.search(r'volume (?:about )?([0-9.]+) mm3',self.ui()); return m[1] if m else None
    def title(self):
        m=re.search(r'static_text "(.*) - Solid \[remote\]"', self.ui()); return m[1] if m else ''
    def save(self, copy=None):
        t=self.title().removesuffix(' *'); assert t.endswith('.solid') and t!='Untitled' and os.path.basename(self.path)==t, 'refusing to Save: title '+t
        m=os.stat(self.path).st_mtime_ns if os.path.exists(self.path) else 0
        self.press('Save'); self.wait(lambda: os.path.exists(self.path) and os.stat(self.path).st_mtime_ns!=m and 'Saved' in self.status(), 'save')
        if copy: open(copy,'wb').write(open(self.path,'rb').read())
    def quit(self):
        self.rc('quit'); self.proc.wait(timeout=HANG); self.sink.close()
