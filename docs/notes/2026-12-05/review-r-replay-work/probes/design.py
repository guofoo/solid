from draft import *
from math import sqrt,hypot,tan,radians,sin,atan,pi
def blank(tag):
    p=WORK/(tag+'.solid');p.write_text(json.dumps(dict(format='solid-document',version=41,units='mm',next_id=1,items=[])));return p
def open_stage(tag,prev=None):
    if prev is None:return blank(tag)
    p=WORK/(tag+'.solid');shutil.copy(WORK/(prev+'.solid'),p);return p
def row(w,n):
    r=w.pressp(n);print('ROW',r,w.status(),flush=True)
def expect_row(w,n):
    def arrived():
        t=w.ui();bs=re.findall(r'button "([^"]*)"',t)
        if any(b==n or b.startswith(n+' (') for b in bs):return True
        st=re.search(r'static_text "([^"]*)" 11,789',t)
        if st and any(k in st[1].lower() for k in ('could not','cannot','did not','removes no material','too large','select an','pick a','needs a','does not','no material','misses','pick the','choose a','select a','not a','is still being','wait for','is not','choose which')):raise AssertionError((n,st[1],bs[-12:]))
    w.until('row '+n,arrived)
def v(w,n=None):
    if n:row(w,n)
    v=w.exact();print('V',n or 'selected',v,w.texts('volume','cut)'),flush=True);return float(v)
def enter(w,idx,val):
    val=str(val); typ(w,idx,val);w.key('ReturnKey');print('ENTER',idx,val,w.status(),flush=True)
def pfields(w):
    print('FIELDS',[x[1] for x in fields(w.ui())],flush=True)
def rr(w,name,shift=False):
    m=re.search(r'button "'+re.escape(name)+r'(?: \([^"]*\))?" focusable(?:,focused)? (\d+),(\d+) (\d+)x(\d+)',w.ui())
    if not m:raise KeyError(name)
    x,y,ww,hh=map(int,m.groups());w.click(x+ww//2,y+hh//2,shift)
def primitive(w,kind,name,size,pos):
    w.press(kind);expect_row(w,name);pfields(w)
    for i,val in enumerate((*size,*pos),1):
        old=fields(w.ui())[i][1]
        if float(old)!=val:enter(w,i,val)
    return v(w,name)
def combine(w,mode,stock,tool,new):
    row(w,stock);rr(w,tool,True);print('PAIR',w.status());w.press(mode);print('COMBINE',w.status());expect_row(w,new);return v(w,new)
def point(w,u,vv,sz=None,center=(0,0)):
    x,y,ww,hh=w.canvas();a=radians(16);scale=hh/200 if not sz else hh*sin(min(atan(tan(a)*ww/hh),a))/(1.08*tan(a)*hypot(*sz))
    w.click(round(x+ww/2+(u-center[0])*scale),round(y+hh/2-(vv-center[1])*scale))
def saved(w):
    d=w.save();print('SAVED',w.path,[(j['id'],j['name']) for j in d['items']],flush=True);return d
def snapframe(w,n):w.rc('grab',f'out={WORK}/{n}.png')
def line(w,pts,sz=None,center=(0,0)):
    w.press('Line')
    for p in pts+[pts[0]]:point(w,*p,sz,center)
    print('LINE',w.status(),w.texts('outline','area'))
def toolaxis(w,cmd,sk,axis,feature):
    row(w,sk);w.press(cmd);print('AXIS?',w.status())
    if 'menu_item' in w.ui():w.menu(axis+' axis')
    expect_row(w,feature);return v(w,feature)
def collect(w,n):
    d=saved(w);j=next(k for k in d['items'] if k['name']==n);print('GEOMETRY',n,j.get('hole') or j.get('pattern') or [(p['id'],p['at']) for p in j.get('sketch',{}).get('points',[])],flush=True);return j
def hs(w):
    return [(m[1],m[2]) for m in re.finditer(r'static_text "([^"]*)" (1[01]\d\d,\d+)',w.ui())]

