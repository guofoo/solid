from design import *
from skew import show
from math import sqrt,asin,pi
def part(r,h,delta):
    return [box(1,'Plate',6*r,h,6*r,(0,0,0)),hole(2,1,(0,h/2,0),2*r,None),item(3,'Linear Pattern 1',pattern=dict(source=2,type='linear',axis='x',spacing=delta,count=2,whole_body=False))]
def run(r,h,d):
    tag=f'tolerance-{r:g}-{h:g}-{d:.8f}';p=fixture(tag,part(r,h,d))
    # A shifted circle adds two half-sectors and two right triangles, stable for a tiny offset.
    sliver=h*(2*r*r*asin(d/(2*r))+d*sqrt(r*r-d*d/4))
    with opened(p,tag) as w:
        t=show(w,'Linear Pattern 1');print('SLIVER',tag,t,'cut lost if omitted',sliver,'true',36*r*r*h-pi*r*r*h-sliver,w.texts('nothing','already cut','spacing'))
        saved(w)
if __name__=='__main__':
    for r,h in ((2.,10.),(5.,200.),(50.,1000.)):
        for d in (.0000009,.000001,.0000011,.00001,.001):
            wrap(run,r,h,d)

