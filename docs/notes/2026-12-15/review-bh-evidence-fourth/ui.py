import sys,os,shutil,subprocess,re,json,time,traceback,hashlib
from pathlib import Path
r=Path(__file__).resolve().parent
b=Path.cwd()/'target'/'release'
hang=int((Path.cwd()/'tools/gate/hang-seconds').read_text())
def date(): return subprocess.check_output(['date'],text=True).strip()
def wait(read,accept,what):
    deadline=time.monotonic()+hang
    while True:
        v=read()
        if accept(v):return v
        if time.monotonic()>=deadline:raise AssertionError('waiting for '+what)
def settled(u):
    return '3D view' in u and all(x not in u for x in ('(checking)','checking exact geometry','still being built','Building Fillet','Building Chamfer','Checking its edges','Checking 1 of'))
def rows(u):return re.findall(r'button "([^"]+)" focusable',u)
def status(u):return [t for t,x,y in re.findall(r'static_text "([^"]*)" (\d+),(\d+)',u) if int(x)==11 and int(y)>=810 and not t.startswith('Drag:')]
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def gone(pid):
    res=subprocess.run(['pgrep','-x','solid'],text=True,capture_output=True)
    assert res.returncode in [0,1]
    return str(pid) not in res.stdout.split()
class W:
    def __init__(self,path,folder):
        self.run=folder
        self.path=path
        for sub in ('data','locks'):(folder/sub).mkdir(parents=True,exist_ok=True)
        env=dict(os.environ, MAKEPAD_HIDE_WINDOWS='1',MAKEPAD_WINDOW='1320x900@1',SOLID_DATA_DIR=str(folder/'data'),SOLID_LOCK_DIR=str(folder/'locks'))
        self.sink=folder/'app.log'
        assert path.is_file() and r in path.resolve().parents
        with self.sink.open('w') as f:
            self.p=subprocess.Popen([b/'solid','--remote',path],env=env,stdout=f,stderr=f)
        print(date(),folder.name,self.p.pid,path,flush=True)
    def ready(self):
        def started():
            assert self.p.poll() is None,self.sink.read_text()[-1000:]
            return self.sink.read_text(errors='replace')
        wait(started,lambda u:'[makepad-remote] pid='+str(self.p.pid)+' ' in u,'own remote pid')
        self.settle()
    def quit(self):
        if self.p.poll() is None:self.rc('quit')
        code=self.p.wait(timeout=hang)
        print('quit',self.p.pid,'exit',code,'pgrep gone',gone(self.p.pid),flush=True)
        assert code==0 and gone(self.p.pid)
    def rc(self,*args):
        return subprocess.run([b/'solid-remote',str(self.p.pid),*args],text=True,capture_output=True,timeout=hang).stdout
    def nodes(self,node=None):
        ans=self.rc('ui','json=1',*(['node='+node] if node else []))
        j=json.loads(ans)
        nodes=[n for tree in j.get('trees',[]) for n in tree['nodes']]
        if not nodes and node:print('NODE EMPTY',ans[:280])
        return nodes
    def ui(self):
        self.full=self.nodes()
        return '\n'.join('#{} {} {} {} {},{} {}x{}'.format(n['id'],n['role'],('='+json.dumps(n['value'],ensure_ascii=False)) if n['role']=='text_field' else json.dumps(n['name'] or n['text'],ensure_ascii=False),n['states'],*map(round,n['bounds'])).replace('"  ','" ') for n in self.full)
    def readfield(self,node):
        n=next(n for n in self.nodes(node) if n['id']==node)
        assert n['role']=='text_field'
        with (self.run/'fields.jsonl').open('a') as out:out.write(json.dumps(n)+'\n')
        return n['value']
    def write(self,old,new,at=None):
        target=next((n for n in self.nodes() if n['role']=='text_field' and n['value']==old and (at is None or at in n['path'])),None)
        assert target,(old,at)
        key=target['id']
        original=self.readfield(key)
        assert original==old
        self.rc('ui','type','node='+key,'t='+new,'from=0','to='+str(len(original)))
        check=self.readfield(key)
        assert check==new,(key,new,check)
        return key
    def change(self,old,new,at=None):
        self.write(old,new,at)
        self.key('ReturnKey')
    def settle(self):return wait(self.ui,settled,'current body and settled tree')
    def snap(self,label,pic=False):
        u=self.settle()
        (self.run/(label+'.txt')).write_text(u)
        if pic:self.rc('grab','out='+str(self.run/(label+'.png')))
        print(label,'rows',[n for n in rows(u) if '(' in n], 'bar',status(u),'panel',[t for t,x,y in re.findall(r'static_text "([^"]*)" (\d+),(\d+)',u) if int(x)>=1070 and ('volume ' in t or 'edge' in t.lower() or 'degree' in t or 'Selected' in t)][:8],flush=True)
        return u
    def press(self,name):
        assert name not in ['Open','Import STEP','Save As','Export STL','Export STEP']
        assert 'button "'+name+'"' in self.ui(),name
        out=self.rc('ui','act','q=role=button name="'+name+'"','press','wait=1')
        assert 'handled:' in out,(name,out)
    def row(self,n):
        u=self.settle()
        self.press(next((x for x in rows(u) if x.split(' (')[0]==n),n))
    def key(self,k):self.rc('key','c='+k,'wait=1')
    def click(self,x,y):
        for action in ['move','click']: self.rc('mouse','k='+action,'x='+str(x),'y='+str(y),'wait=1')
