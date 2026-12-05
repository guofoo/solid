"""Review R second replay: one step to the side of each new left-out sentence."""
import sys
from step2 import *
from math import cos, sin, radians
c45,s45=cos(radians(45)),sin(radians(45))
case('s2e-off-and-deeper',[CYL(),seed(2,1,(15,0,0),(1,0,0)),circ(3,2,(1,0,0),360,4)],SHAFT-ONE,'90/270: 1 off and 0.9666 in; 180: 2 in')
case('s2e-cone-circ-off',[CONE(),seed(2,1,(10,0,0),cn),circ(3,2,(1e-3,0,0),360,4)],CONEV-KONE,'90/270: 0.001 off; 180: 0.00194 in, radius 9.999882')
case('s2e-seed45-lin-y',[CYL(),seed(2,1,(15*c45,0,15*s45),(c45,0,s45)),lin(3,2,10,2,axis='y')],SHAFT-2*ONE,'2 of 2')
case('s2e-seed45-circ4',[CYL(),seed(2,1,(15*c45,0,15*s45),(c45,0,s45)),circ(3,2,(0,0,0),360,4)],SHAFT-4*ONE,'4 of 4')
case('s2e-seed45-lin-x',[CYL(),seed(2,1,(15*c45,0,15*s45),(c45,0,s45)),lin(3,2,1,2,axis='x')],SHAFT-ONE,'1 of 2: 0.707107 off')
t=radians(1); c1,s1=cos(t),sin(t)
TX=lambda: item(1,'Shaft',shape=dict(type='cylinder',radius=15.,height=40.),rotation=[1.,0.,0.])
TZ=lambda: item(1,'Shaft',shape=dict(type='cylinder',radius=15.,height=40.),rotation=[0.,0.,1.])
case('s2e-tiltx-mir-yz',[TX(),seed(2,1,(15,0,0),(1,0,0)),mir(3,2,0,'yz')],SHAFT-2*ONE,'2 of 2 (the plane holds the tilted axis)')
case('s2e-tiltx-mir-xz',[TX(),seed(2,1,(15,5*c1,5*s1),(1,0,0)),mir(3,2,0,'xz')],SHAFT-ONE,'1 of 2: 0.174497 off (5 sin 2deg), 0.001015 out')
case('s2e-tiltz-mir-yz',[TZ(),seed(2,1,(15*c1,15*s1,0),(c1,s1,0)),mir(3,2,0,'yz')],SHAFT-ONE,'1 of 2: on a line through the axis, 2 deg from square, 0.009141 in')
if __name__=='__main__':
    for t in (sys.argv[1:] or [k for k in cases if k.startswith('s2e-')]): wrap(run,t)
