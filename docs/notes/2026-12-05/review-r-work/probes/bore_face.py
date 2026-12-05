from visits_window import *
def setup():
    q=base();q[1]['hole'].update(diameter=12.,depth=5.)
    p=fixture('floor-find',q)
    with opened(p,'floor-find') as w:
        w.press('Top');row(w,'Hole 1');w.exact();w.press('Fit');w.key('Escape');w.press('Linear Pattern')
        x,y,ww,hh=w.canvas();print('CANVAS',w.canvas(),w.centre());snapframe(w,'floor-find')
        for dx in range(-175,150,10):
            xx=x+ww//2+dx;yy=y+hh//2
            w.rc('mouse','k=move',f'x={xx}',f'y={yy}','wait=1')
            print('HOVER',dx,w.status(),w.texts('Hole 1')[-2:])
            if 'Hole 1' in (w.status() or ''):w.click(xx,yy);print('CLICK',w.status());return q,xx,yy
        w.key('Escape')
        for dx in range(-175,150,5):
            xx=x+ww//2+dx;yy=y+hh//2
            w.key('Escape');w.press('Linear Pattern');w.click(xx,yy);st=w.status()
            print('CLICK2',dx,st); 
            if 'Picked:' in st and 'Hole 1' in st:return q,xx,yy
        raise AssertionError('No feature pick on the diameter')
if __name__=='__main__':
    q,xx,yy=setup()
    for cmd in ('Linear Pattern','Circular Pattern','Mirror'):
        for ex in ('escape','other','row','empty','undo'):wrap(bore,q,xx,yy,cmd,ex)

