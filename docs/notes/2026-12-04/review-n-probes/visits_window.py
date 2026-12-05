from design import *
from skew import show
def undo(cmd):
    tag='history-'+cmd.replace(' ','');p=open_stage(tag,'turn-Revolve-escape')
    with opened(p,tag) as w:
        w.press('Sphere');expect_row(w,'Sphere 1');w.key('Escape');w.press(cmd);row(w,'Sketch 1')
        print('AXES',cmd,re.findall('menu_item "([^"]+)"',w.ui()));w.press('Undo');print('UNDO',w.status(),four(w,tag+'-undo'))
        w.press('Delete');print('DEL',w.status());saved(w)
def recent(tool,dirty):
    t='busy-recent-'+tool.replace(' ','')+('-dirty' if dirty else '')
    b=fixture(t+'-next',[box(1,'Well',w=10.,h=11.,d=12.),box(2,'Do not remove',at=(60.,10.,0.))])
    a=WORK/(t+'.solid');shutil.copy(ROOT/'docs/notes/2026-12-03/review-l-probes/win/sheave-pattern.solid',a)
    with opened(b,t+'-teach') as w:pass
    with opened(a,t) as w:
        if dirty:w.press('Sphere');expect_row(w,'Sphere 1');w.key('Escape')
        w.press(tool);row(w,'Hole 3');print('BUSY',tool,dirty,w.status(),w.texts('checking','building','Picked:'))
        w.press('Recent');ui=w.ui();m=re.search(r'#([0-9a-f]+) (?:button|menu_item) "[^"]*'+re.escape(b.name)+'[^"]*"',ui);assert m
        w.rc('ui','act',f'node={m[1]}','press','wait=1')
        if dirty:
            print('DIRTY',w.buttons()[-18:],w.texts('save','discard','changes'))
            if not b.name in w.title() and 'Save Changes' in w.buttons():w.press('Save Changes')
            elif not b.name in w.title() and 'Save' in w.buttons() and ('Discard' in w.buttons() or "Don't Save" in w.buttons()):w.press('Save')
        w.until('recent target title',lambda:b.name in w.title());w.path=b
        print('OPENED',w.title(),four(w,t+'-next'));w.press('Delete');print('DELETE',w.status());saved(w)
        print('SOURCE',dirty,[i['name'] for i in json.loads(a.read_text())['items']][-4:])
def face():
    # A blind, wide hole gives the view a pickable floor. Picking that floor selects Hole 1 rather than the stock surface.
    q=base();q[1]['hole'].update(diameter=12.,depth=5.)
    p=fixture('bore-view-setup',q)
    with opened(p,'bore-view-setup') as w:
        w.press('Top');w.press('Fit');row(w,'Hole 1');w.exact();w.key('Escape');w.press('Linear Pattern')
        x,y,ww,hh=w.canvas()
        for xx in range(int(x+ww*.19),int(x+ww*.7),5):
            yy=y+hh//2;w.rc('mouse','k=move',f'x={xx}',f'y={yy}','wait=1')
            st=w.status() or ''
            if 'Hole 1' in st and not any(s.lower() in st.lower() for s in ('rim','edge')):
                w.click(xx,yy);st=w.status();print('FOUND',xx,yy,st)
                if 'Hole 1' in st:return q,xx,yy
        raise AssertionError('No floor in view')
def bore(q,xx,yy,cmd,ex):
    t='floor-'+cmd.replace(' ','')+'-'+ex;p=fixture(t,q)
    with opened(p,t) as w:
        w.press('Top');w.press('Fit');row(w,'Hole 1');w.exact();w.key('Escape');w.press(cmd);w.click(xx,yy);print('VIEWSEED',t,w.status());assert 'Hole 1' in w.status()
        if ex=='escape':w.key('Escape')
        elif ex=='other':w.press('Plane')
        elif ex=='row':row(w,'Plate')
        elif ex=='empty':empty(w)
        else:w.press('Undo')
        print('EXIT',four(w,t));w.press('Delete');print('AFTER',w.status());saved(w)
if __name__=='__main__':
    for c in ('Revolve','Revolve Cut'):wrap(undo,c)
    for c in ('Linear Pattern','Circular Pattern','Mirror'):
        wrap(recent,c,False)
    try:
        q,xx,yy=face()
        for cmd in ('Linear Pattern','Circular Pattern','Mirror'):
            for ex in ('escape','other','row','empty','undo'):wrap(bore,q,xx,yy,cmd,ex)
    except Exception:traceback.print_exc()

