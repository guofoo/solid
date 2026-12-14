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
        assert (path.is_file() or path.name=="new.solid") and r in path.resolve().parents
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
    def ui(self):return self.rc('ui')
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
    def change(self,old,new):
        m=re.search(r'#([0-9a-f]+) text_field ="'+re.escape(old)+'"',self.ui())
        assert m,old
        out=self.rc('ui','type','node='+m[1],'t='+new,'from=0','to='+str(len(old)))
        assert 'handled:' in out,out
        self.key('ReturnKey')
    def volume(self,label):
        self.press(next((t for t in rows(self.ui()) if re.fullmatch('Part [0-9]+',t)),'Stock'))
        u=wait(self.ui,lambda t:settled(t) and re.search(r'volume [0-9.]+ mm3',t),'exact volume of Part 1')
        print(label,'V',re.search(r'volume ([0-9.]+) mm3',u)[1],flush=True)
        (self.run/(label+'-volume.txt')).write_text(u)
    def save(self,label):
        assert self.path.is_file()
        self.press('Save')
        wait(self.ui,lambda t:'Saved '+str(self.path) in t,'Save receipt at assigned path')
        shutil.copyfile(self.path,self.run/(label+'.solid'))
        print(label,'sha256',digest(self.path),'bits',[(i['name'],[p.get('ends',[]) for p in i['pick_names'] if p and len(p['faces'])==2]) for i in json.loads(self.path.read_text())['items'] if i.get('pick_names') and i['name'] in ['Fillet 1','Chamfer 1','Sketch 4']],flush=True)
    def edits(self,mode,feature):
        u=self.snap('open')
        self.volume('open')
        if 'resave' in mode:
            self.save('resaved')
            return
        self.row(feature)
        self.snap('select',True)
        if 'probe' in mode:return
        if 'delete' in mode:
            self.press('Delete')
            u=self.snap('question',True)
            if 'button "Cancel"' in u:self.press('Cancel')
            else:self.press('Undo')
            self.snap('back')
        if 'suppress' in mode:
            self.row('Cut 1');self.snap('cut');self.rc('ui','act','q=role=check_box name="Suppressed"','toggle','wait=1');self.snap('off');self.volume('off')
            self.row('Cut 1');self.rc('ui','act','q=role=check_box name="Suppressed"','toggle','wait=1');self.snap('on');self.volume('on');return
        if 'fail' in mode:
            self.row(feature);self.change('2','30')
            self.snap('radius');self.volume('failed')
        if 'sketch' in mode:
            self.row('Sketch 4');self.press('Edit Sketch')
            wait(self.ui,lambda u:'button "Finish Sketch"' in u,'edit of Sketch 4')
            self.snap('edit')
            x,y=(560,592) if 'bracket' in mode else (890,464)
            self.click(x,y);self.snap('clicked')
            if 'release' in mode:self.press('Release Reference')
            else:
                self.press('Replace Reference')
                self.click(x,y)
                self.snap('replaced')
            self.press('Finish Sketch')
        else:
            self.row(next(n for n in ['Sketch 1','Box 1','Stock','Cylinder 1'] if n in rows(self.ui())));self.snap('another')
            self.row(feature);self.press('Edges')
            self.snap('edges',True)
            if 'escape' in mode:
                self.key('Escape');self.snap('cancel');self.save('after-escape');return
            self.key('ReturnKey')
        self.snap('finish');self.volume('finish');self.save('after')
        for name in ['Undo','Redo']:
            self.press(name);self.snap(name);self.volume(name);self.save(name)
        if 'release' in mode:self.row('Sketch 4');self.snap('freed')
def review(tag,source,mode,feature):
    folder=r/'windows'/tag
    folder.mkdir(parents=True,exist_ok=False)
    path=folder/'part.solid'
    shutil.copyfile(source,path)
    for k in range(2 if 'reopen' in mode else 1):
        before=digest(path)
        w=W(path,folder/('again' if k else 'first'))
        try:
            w.ready()
            if 'help' in mode: (w.run/'help.txt').write_text(w.rc('help'))
            w.edits('resave' if k else mode,feature)
            print('before/after bytes equal',before==digest(path),flush=True)
        finally:
            w.quit()
if __name__=='__main__':
    review(sys.argv[1],Path(sys.argv[2]),sys.argv[3],sys.argv[4] if len(sys.argv)>4 else 'Fillet 1')
