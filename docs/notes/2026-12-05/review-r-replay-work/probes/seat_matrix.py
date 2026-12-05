from design import *
from skew import show
def setup(place,kind,depth,repeat):
    stocks=[box(1,'Stock',60,12,40,(0,0,0)),box(2,'Tunnel tool',68,2,20,(0,-1,0)),item(3,'Tunnel',combine=dict(mode='cut',inputs=[1,2]))];last=3;V=26400.
    target={'outside':28.,'slot':25.,'whole':24.}[place]
    if place=='slot':
        stocks+=[box(4,'Slot tool',2,4,40,(28,6,0)),item(5,'Slot',combine=dict(mode='cut',inputs=[3,4]))];last=5;V-=2*2*40
    h=hole(last+1,last,(0,6,0),3.,5. if depth=='blind' else None);h['name']='Seed'
    if depth=='next':h['hole']['end']='next'
    if kind=='bore':h['hole'].update(kind='Counterbore',bore_diameter=8.,bore_depth=2.)
    else:h['hole'].update(kind='Countersink',sink_diameter=8.,angle=90.)
    if repeat=='Linear':spec=dict(pattern=dict(source=h['id'],type='linear',axis='x',spacing=target/2,count=3,whole_body=False));stations=3
    elif repeat=='Circular':spec=dict(pattern=dict(source=h['id'],type='circular',axis='y',center=[target/2,0,0],angle=360.,count=2,whole_body=False));stations=2
    else:spec=dict(mirror=dict(source=h['id'],plane='yz',keep=True,offset=target/2,whole_body=False));stations=2
    L={'blind':5.,'through':10.,'next':6.}[depth];diff=(16-2.25)*2 if kind=='bore' else (16+6+2.25)*2.5/3-2.25*2.5
    full=pi*(2.25*L+diff);want=V-full*(stations-(place!='whole'));seed=V-full
    return stocks+[h,item(last+2,'Copies',**spec)],seed,want
def run(place,kind,depth,repeat):
    g,seed,want=setup(place,kind,depth,repeat);tag=f'seatmatrix-{place}-{kind}-{depth}-{repeat}'
    p=fixture(tag,g)
    with opened(p,tag) as w:
        val,about,status=show(w,'Copies');rows=w.buttons();rowlabel=next(b for b in rows if b.startswith('Copies'))
        print('MATRIX',tag,val,'near',about,'row',rowlabel,'expected',round(want,6),'seed',round(seed,6),'status',status,w.texts('seat','nothing')[:2])
        if val=='failed' or '(failed)' in rowlabel:
            print('PASSED BODY',tag,show(w,'Seed'))
        saved(w)
if __name__=='__main__':
    for geom in ('whole','outside','slot'):
        for kind in ('bore','sink'):
            for depth in ('blind','through','next'):
                for rep in ('Linear','Circular','Mirror'):wrap(run,geom,kind,depth,rep)

