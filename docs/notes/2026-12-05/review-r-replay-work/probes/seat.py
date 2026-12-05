from design import *
from skew import show
from math import acos, sqrt
def prep(kind,last,inner=False):
    # Blind six from the top of 60x10x30; shaft diameter 3, seat diameter 8 and 2 deep.
    b=box(1,'Stock',60,10,30,(0,0,0))
    h=hole(2,1,(0,5,0),3,6)
    if kind=='Counterbore':h['hole'].update(kind=kind,bore_diameter=8.,bore_depth=2.)
    else:h['hole'].update(kind=kind,sink_diameter=8.,angle=90.)
    pat=item(3,'Linear Pattern 1',pattern=dict(source=2,type='linear',axis='x',spacing=last/2,count=3,whole_body=False));return [b,h,pat]
def run(kind,last):
    tag=f'seat-{kind}-{last:g}';p=fixture(tag,prep(kind,last))
    with opened(p,tag) as w:
        print('SEAT',tag,show(w,'Linear Pattern 1'),w.buttons()[-15:],w.texts('seat','copies','volume','nothing'));w.press('Top');w.press('Fit');snapframe(w,tag);w.save()
def real():
    t='seat-command';p=fixture(t,prep('Counterbore',28)[:2])
    with opened(p,t) as w:
        v(w,'Hole 1');w.key('Escape');w.press('Linear Pattern');row(w,'Hole 1');typ(w,0,'14');w.press('Apply');expect_row(w,'Linear Pattern 1')
        print('UI SEAT',show(w,'Linear Pattern 1'),w.texts('copies','seat','volume'),fields(w.ui())[:4]);w.press('Top');w.press('Fit');snapframe(w,t);saved(w)
if __name__=='__main__':
    for kind in ('Counterbore','Countersink'):
        for last in (25,26.5,28,29.5,30.5,33,35):wrap(run,kind,last)
    wrap(real)

