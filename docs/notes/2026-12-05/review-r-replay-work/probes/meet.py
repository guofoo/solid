from four import *
from pathlib import Path
import sys,traceback,shutil
def hole(i,src,at=(-10,20,0),dia=6,depth=None,normal=(0,1,0)):
    return item(i,f'Hole {i-1}', hole=dict(source=src,diameter=dia,depth=depth,at=dict(point=at,normal=normal)), suppressed=False)
def pattern(i=3):
    return item(i,'Linear Pattern 1', pattern=dict(source=i-1,whole_body=False,type='linear',axis='x',spacing=12.,count=4),suppressed=False)
def base(): return [box(1,'Plate'),hole(2,1)]
def fixture(tag,items):
    path=WORK/(tag+'.solid'); write_doc(path,items,version=41); return path
def centre(w,dx=0,dy=0):
    x,y=w.centre();w.click(x+dx,y+dy)
def empty(w):
    x,y,ww,hh=w.canvas();w.click(x+15,y+hh-15)
def names(w): return [i['name'] for i in w.save()['items']]
def receipt(w,t):
    print('FOUR',t,four(w,t),flush=True);w.press('Delete');print('DELETE',w.status(),[b for b in w.buttons() if b.startswith('Delete ')],flush=True)
    if 'Cancel' in w.buttons() and any(b.startswith('Delete ') for b in w.buttons()): w.press('Cancel')
    print('SAVED',t,names(w),flush=True)
def cmdhole(rolled):
    t='hole-rolled' if rolled else 'hole-normal';p=fixture(t,base())
    with opened(p,t) as w:
        w.press('Top');w.press('Hole 1');w.exact()
        if rolled:w.press('Roll Back')
        else:w.key('Escape')
        w.press('Hole');print('TOOL',t,w.status())
        centre(w,48,20);print('FACE',w.status(),flush=True)
        def completed():
            return next((b for b in w.buttons() if b.startswith('Hole 2')),None) or ('refused' if 'cannot' in (w.status() or '').lower() else None)
        print('BUILT',w.until('Hole 2 built or refused',completed),w.status(),flush=True);w.pressp('Plate');print('ROW',w.status())
        receipt(w,t)
def refused():
    t='hole-refused';p=fixture(t,[item(1,'Ball',shape=dict(type='sphere',radius=15))])
    with opened(p,t) as w:
        w.press('Top');w.press('Ball');w.exact();w.key('Escape');w.press('Hole');centre(w,15,10)
        print('REFUSED',w.status(),flush=True);w.key('Escape');receipt(w,t)
def patterncase(tool,src,ex):
    t='-'.join((tool.replace(' ',''),src,ex));p=fixture(t,base())
    with opened(p,t) as w:
        w.press('Top');w.pressp('Hole 1');w.exact();w.key('Escape');w.press(tool);print('OPEN',t,w.status())
        if src=='row':w.pressp('Hole 1')
        else:centre(w,55,10)
        print('SEED',t,w.status())
        if ex=='escape':w.key('Escape')
        if ex=='command':w.press('Plane')
        if ex=='row':w.pressp('Plate')
        if ex=='empty':empty(w)
        if ex=='undo':w.press('Undo')
        receipt(w,t)
def partial(edges):
    t='partial-edges' if edges else 'partial-delete'
    items=base()+[pattern()]
    if edges:items.append(item(4,'Fillet 1',fillet=dict(source=3,radius=1.,edges=[[20.,20.,0.]])))
    p=fixture(t,items)
    with opened(p,t) as w:
        w.settled();print('ROWS',w.buttons()[-35:]);print('PARTIAL',w.pressp('Linear Pattern 1'),w.exact(),w.texts('cut','copies'))
        if edges:
            w.pressp('Fillet 1');print('FILLET',w.exact());w.press('Edges');w.until('edges resolved',lambda:'Click an edge' in (w.status() or '') or 'did not build' in (w.status() or ''));print('EDGES',w.status(),w.texts('lost','edges'));w.press('Finish');print('FINISHED',w.status(),names(w))
        else:receipt(w,t)
def wrap(f,*args):
    try:f(*args)
    except Exception:traceback.print_exc()
if __name__=='__main__':
    for group in sys.argv[1:]:
        if group=='holes':
            for r in (False,True):wrap(cmdhole,r)
            wrap(refused)
        if group=='patterns':
            for tool in ('Linear Pattern','Circular Pattern','Mirror'):
                for src in ('row','view'):
                    for ex in ('escape','command','row','empty','undo'):wrap(patterncase,tool,src,ex)
        if group=='partial':
            for e in (False,True):wrap(partial,e)

