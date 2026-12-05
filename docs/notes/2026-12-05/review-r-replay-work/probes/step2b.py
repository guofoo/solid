"""Review R replay, step 2, more: an opening under a round copy's ring; an offset axis on a ball; the seam."""
import sys
from step2 import *
CROSS=item(2,'Cross',shape=dict(type='cylinder',radius=0.5,height=50.),position=[0,2.5,0],rotation=[90.,0.,0.])
case('s2b-crosshole-under-ring',[CYL(),CROSS,item(3,'Shaft cut',combine=dict(mode='cut',inputs=[1,2])),seed(4,3,(15,0,0),(1,0,0)),circ(5,4,(0,0,0),360,4)],0,'2 of 4 (90 and 270 over the cross hole)')
case('s2b-ball-offset-axis',[BALL(),seed(2,1,(15,0,0),(1,0,0)),circ(3,2,(0,0,1e-3),360,4)],BALLV-4*BONE,'ruling: left out')
case('s2b-lin-along-at-45',[CYL(),seed(2,1,(15/2**.5,0,15/2**.5),(2**-.5,0,2**-.5)),lin(3,2,10,2,axis='y')],SHAFT-2*ONE,'2 of 2')
case('s2b-circ8',[CYL(),seed(2,1,(15,0,0),(1,0,0)),circ(3,2,(0,0,0),360,8)],SHAFT-8*ONE,'8 of 8 if the rings do not meet')
if __name__=='__main__':
    for t in (sys.argv[1:] or [k for k in cases if k.startswith('s2b-')]): wrap(run,t)
