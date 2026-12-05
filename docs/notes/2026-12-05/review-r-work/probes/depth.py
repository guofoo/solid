from side import multipoint
from design import *
from skew import show
def prep(kind,low):
    sk,stock,_,_=multipoint(3,10); pts=[-10,0,10] if kind=='points' else [-10]
    sk['sketch'].update(next_ids=[len(pts)+1,1,1],points=[dict(id=i+1,at=[v,0.]) for i,v in enumerate(pts)])
    tool=box(3,'Pocket tool',10,2*low,20,(10,20,0))
    cut=item(4,'Pocket',combine=dict(mode='cut',inputs=[2,3]))
    drill=hole(5,4,(-10,20,0),4,6);drill['name']='Drill'
    if kind!='face':drill['hole'].pop('at');drill['hole'].update(sketch=1,**{'from':'front'})
    pat=item(6,'Linear Pattern 1',pattern=dict(source=5,type='linear',axis='x',spacing=10.,count=3,whole_body=False))
    return [sk,stock,tool,cut,drill]+([] if kind=='points' else [pat])
def test(kind,low):
    tag=f'depth-{kind}-{low}';data=prep(kind,low);p=fixture(tag,data)
    with opened(p,tag) as w:
        n=data[-1]['name'];print('DEPTH',tag,show(w,n),w.texts('copies','point ','failed','nothing'))
        print('EXPECT',24000-10*20*low-4*pi*(12+(6 if kind=='points' else max(0,6-low))))
        saved(w)
def viaui():
    t='depth-command';p=fixture(t,prep('pattern',2)[:-1])
    with opened(p,t) as w:
        print('SEED',show(w,'Drill'));w.key('Escape');w.press('Linear Pattern');row(w,'Drill');typ(w,0,'10');w.press('Apply');expect_row(w,'Linear Pattern 1')
        print('COMMAND',show(w,'Linear Pattern 1'),w.texts('copies','volume'));saved(w)
if __name__=='__main__':
    for low in (1.,2.,4.,7.):
        for kind in ('face','points','pattern'):wrap(test,kind,low)
    wrap(viaui)

