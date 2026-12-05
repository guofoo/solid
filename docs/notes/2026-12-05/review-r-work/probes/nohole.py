"""Review R part 5: parts with no Hole, through the changed mesh Boolean (stock frame), on main and the branch."""
import sys
from part4 import *
def stock(x,rise): return [box(1,'Floor',80,20,30,(x,10,0)),box(2,'Pad',8,rise,8,(x+10,20+rise/2,-6)),item(3,'Stepped stock',combine=dict(mode='union',inputs=[1,2]))]
def cutp(x): return [box(1,'Plate',80,20,30,(x,10,0)),box(2,'Slot tool',8,4,40,(x+10,20,0)),item(3,'Slotted',combine=dict(mode='cut',inputs=[1,2]))]
for x in (0.,201000.,1000000.):
    case(f'nohole-pad-{int(x)}',stock(x,.0002),48000+64*.0002,'-')
    case(f'nohole-slot-{int(x)}',cutp(x),48000-8*2*30,'-')
if __name__=='__main__':
    for t in [k for k in cases if k.startswith('nohole')]: wrap(run,t)
