from block import *
def mirror(w,seed,n):
    row(w,seed);w.press('Mirror');print('MIRROR',w.status(),w.buttons()[-20:]);w.press('Right plane');print('APPLY',w.status());expect_row(w,n);return v(w,n)
def bosses():
    t='lever-01';p=open_stage(t)
    with opened(p,t) as w:
        primitive(w,'Box','Box 1',(80,6,24),(0,3,0))
        primitive(w,'Cylinder','Cylinder 1',(8,8),(-25,10,0))
        combine(w,'Union','Box 1','Cylinder 1','Union 1');mirror(w,'Union 1','Mirror 1');saved(w)
def eyes():
    t='lever-02';p=open_stage(t,'lever-01')
    with opened(p,t) as w:
        v(w,'Mirror 1');drill(w,'Top',(-25,0),(80,14,24),(0,0),'Hole 1',4);mirror(w,'Hole 1','Mirror 2');saved(w);w.press('Top');w.press('Fit');snapframe(w,t)
def finish():
    t='lever';p=open_stage(t,'lever-02')
    with opened(p,t) as w:
        v(w,'Mirror 2');w.key('Escape');w.press('Top');w.press('Fit')
        point(w,0,-12,(80,14,24));print('FACE',w.status());w.press('Fillet');print('CREATED?',w.status());expect_row(w,'Fillet 1');v(w,'Fillet 1')
        w.press('Edges');w.until('edit exact edges',lambda:'Click an edge to add' in (w.status() or ''));point(w,0,12,(80,14,24));print('ADD',w.status());w.press('Finish');w.settled();v(w,'Fillet 1')
        print('SAVED EDGES',next(j['fillet'] for j in saved(w)['items'] if 'fillet' in j));w.press('Iso');w.press('Fit');snapframe(w,'lever-iso')
if __name__=='__main__':
    for a in sys.argv[1:]:globals()[a]()

