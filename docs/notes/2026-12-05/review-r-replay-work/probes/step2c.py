"""Review R replay, step 2: the round seat far from the origin."""
import sys
from step2 import *
for X in (201000.,1000000.):
    c=item(1,'Shaft',shape=dict(type='cylinder',radius=15.,height=40.),position=[X,0.,0.])
    case(f's2c-far-{int(X)}-circ4',[c,seed(2,1,(X+15,0,0),(1,0,0)),circ(3,2,(X,0,0),360,4)],SHAFT-4*ONE,'4 of 4')
    case(f's2c-far-{int(X)}-liny',[c,seed(2,1,(X+15,0,0),(1,0,0)),lin(3,2,10,2,axis='y')],SHAFT-2*ONE,'2 of 2')
if __name__=='__main__':
    for t in (sys.argv[1:] or [k for k in cases if k.startswith('s2c-')]): wrap(run,t)
