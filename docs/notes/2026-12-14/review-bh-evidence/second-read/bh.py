import ui
from ui import *
import contextlib,copy
checking='Checking support edges: the sketch can be changed when they are checked'
def doc(part):return json.loads((Path(os.environ['E'])/(part+'.solid.unchecked')).read_text())
def say(*args):print(*args,flush=True)
def act(w,n,required=True):
    assert n not in ['Open','Save As','Export STL','Export STEP','Import STEP','New'] and (n!='Save' or w.path.is_file())
    out=w.rc('ui','act','q=role=button name="'+n+'"','press','wait=0')
    if required: assert 'handled:' in out,(n,out,rows(w.ui()))
    return out
def mouse(w,x,y,k='click',delay=1):return w.rc('mouse','k='+k,'x='+str(x),'y='+str(y),'wait='+str(delay))
def pick(w,n):
    u=w.ui()
    act(w,next((x for x in rows(u) if x.split(' (')[0]==n),n))
def edit(w,n='Sketch 3'):
    pick(w,n)
    act(w,'Edit Sketch')
def state(u):
    return 'checking' if 'Checking support edges' in u else 'ready' if 'Pick a support edge or face' in u else '?'
def info(u):
    return [state(u),status(u),re.findall('text_field ="([^"]*)"',u),[v for v in re.findall(r'(?:button|static_text) "([^"]+)"',u) if re.search(r'Length [12] =|Point [0-9]+ at|Line [0-9]+,|volume |area |Distance [0-9]|Diameter [0-9]|updating|gone|failed',v)]]
def snap(w,label,pic=False,u=None):
    if u==None:u=w.ui()
    (w.run/(label+'.txt')).write_text(u)
    say(label,*info(u))
    if pic:w.rc('grab','out='+str(w.run/(label+'.png')))
    return u
def save(w,name):
    act(w,'Save')
    u=snap(w,name,u=wait(w.ui,lambda t:'Saving ...' not in t,'save receipt'))
    assert 'Saved' in u,status(u)
    shutil.copyfile(w.path,w.run/(name+'.solid'))
    return json.loads(w.path.read_bytes())['items'][5]['sketch']
def opened(w):
    return wait(w.ui,lambda t:'Pick a support edge or face' in t or 'Finish Sketch' not in t or 'gone' in t,'checked editor or failure')
@contextlib.contextmanager
def window(name,part='marked',tag=False,source=None,binary=None):
    ui.b=Path(binary or (os.environ['B'] if tag else b))
    folder=r/'windows'/name
    folder.mkdir(parents=True)
    path=folder/'part.solid'
    if source is not None:
        if isinstance(source,dict):path.write_text(json.dumps(source))
        else:shutil.copyfile(source,path)
    else:shutil.copyfile(Path(os.environ['E'])/(part+'.solid.unchecked'),path)
    shutil.copyfile(path,folder/'input.solid')
    w=W(path,folder)
    try:
        def started():
            assert w.p.poll() is None,w.sink.read_text()[-1000:]
            return w.sink.read_text(errors='replace')
        wait(started,lambda t:'[makepad-remote] pid='+str(w.p.pid)+' ' in t,'own pid')
        wait(w.ui,lambda t:'Extrude 3' in rows(t) or 'Sketch 3' in t or '3D view' in t,'tree')
        yield w
    finally:w.quit()
def width(part,x):
    d=doc(part)
    for p in d['items'][0]['sketch']['points']:p['at'][0]=x*.5*(1 if p['at'][0]>0 else -1)
    return d
if __name__=='__main__':
    with window('probe',source=width('marked',45)) as w:
        w.settle()
        pick(w,'Sketch 1')
        snap(w,'first',True)
        act(w,'Edit Sketch')
        snap(w,'inside',True)
        (w.run/'help.txt').write_text(w.rc('help'))
    with window('probe2') as w:
        edit(w)
        mouse(w,619,528)
        snap(w,'early',True)
        save(w,'saved')
        snap(w,'late',True,opened(w))
