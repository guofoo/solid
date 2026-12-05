"""Review R replay, step 2: where the seat ruling might build a seat that is not whole or leave out one that is."""
import sys
from part4 import *
from math import sqrt, pi
CB=dict(kind='Counterbore',bore_diameter=8.,bore_depth=2.)
def seed(i,src,at,normal):
    h=H(i,src,at,4.,6.,**CB); h['hole']['at']['normal']=list(normal); return h
CYL=lambda: item(1,'Shaft',shape=dict(type='cylinder',radius=15.,height=40.))
ONE=144.0334; SHAFT=pi*225*40
def keyarea(z0,z1,depth_x):
    n=20000;h=(z1-z0)/n; return sum(max(0.,sqrt(225-z*z)-depth_x) for z in (z0+(k+.5)*h for k in range(n)))*h
# flat controls: plate 60 x 10 x 30, top y=5, edge x=30
PLATE=lambda: box(1,'Plate',60,10,30,(0,0,0))
F1=48*pi
for tag,s,n in (('flat-tangent',26.,2),('flat-over-0.01',26.01,1),('flat-over-1e-6',26.000001,1)):
    case('s2-'+tag,[PLATE(),seed(2,1,(0,5,0),(0,1,0)),lin(3,2,s,2)],18000-n*F1,f'{n} of 2')
for tag,s,n in (('round-tangent',16.,2),('round-over-0.01',16.01,1),('round-over-1e-6',16.000001,1)):
    case('s2-'+tag,[CYL(),seed(2,1,(15,0,0),(1,0,0)),lin(3,2,s,2,axis='y')],SHAFT-n*ONE,f'{n} of 2')
for e in (1e-3,1e-6,1e-9):
    case(f's2-circ-offset-{e:g}',[CYL(),seed(2,1,(15,0,0),(1,0,0)),circ(3,2,(e,0,0),360,4)],SHAFT-4*ONE,'4 of 4 if built; ruling: left out off its own axis')
case('s2-lin-across',[CYL(),seed(2,1,(15,0,0),(1,0,0)),lin(3,2,5,2,axis='z')],SHAFT-ONE,'1 of 2')
case('s2-lin-into',[CYL(),seed(2,1,(15,0,0),(1,0,0)),lin(3,2,-1,2,axis='x')],SHAFT-ONE,'1 of 2')
case('s2-lin-above',[CYL(),seed(2,1,(15,0,0),(1,0,0)),lin(3,2,1,2,axis='x')],SHAFT-ONE,'1 of 2')
KEY=keyarea(-1,1,14)*40; KEYO=keyarea(1,3,14)*40; FLAT=keyarea(-sqrt(225-14.5**2),sqrt(225-14.5**2),14.5)*40
def cut_shaft(tool):
    return [CYL(),tool,item(3,'Shaft cut',combine=dict(mode='cut',inputs=[1,2]))]
case('s2-keyway-under-axis',cut_shaft(box(2,'Key',2,50,2,(-15,0,0)))+[seed(4,3,(15,0,0),(1,0,0)),circ(5,4,(0,0,0),360,4)],SHAFT-KEY-3*ONE,'3 of 4')
case('s2-keyway-beside-axis',cut_shaft(box(2,'Key',2,50,2,(-15,0,2)))+[seed(4,3,(15,0,0),(1,0,0)),circ(5,4,(0,0,0),360,4)],SHAFT-KEYO-3*ONE,'3 of 4')
case('s2-flat-under-copy',cut_shaft(box(2,'Flat',2,50,40,(-15.5,0,0)))+[seed(4,3,(15,0,0),(1,0,0)),circ(5,4,(0,0,0),360,4)],SHAFT-FLAT-3*ONE,'3 of 4')
STEP=[item(1,'Big',shape=dict(type='cylinder',radius=15.,height=20.),position=[0,-10,0]),item(2,'Small',shape=dict(type='cylinder',radius=12.,height=20.),position=[0,10,0]),item(3,'Stepped',combine=dict(mode='union',inputs=[1,2]))]
STEPV=pi*225*20+pi*144*20
case('s2-step-copy-on-small',STEP+[seed(4,3,(15,-10,0),(1,0,0)),lin(5,4,15,2,axis='y')],STEPV-ONE,'1 of 2')
case('s2-step-copy-over-step',STEP+[seed(4,3,(15,-10,0),(1,0,0)),lin(5,4,9,2,axis='y')],STEPV-ONE,'1 of 2')
CONE=lambda: item(1,'Cone',shape=dict(type='cone',radius=15.,top_radius=5.,height=40.))
CONEV=pi*40/3*(225+75+25); KONE=140.8468
cn=(4/sqrt(17),1/sqrt(17),0)
case('s2-cone-circ4',[CONE(),seed(2,1,(10,0,0),cn),circ(3,2,(0,0,0),360,4)],CONEV-4*KONE,'4 of 4')
case('s2-cone-lin-axis',[CONE(),seed(2,1,(10,0,0),cn),lin(3,2,10,2,axis='y')],CONEV-KONE,'1 of 2')
BALL=lambda: item(1,'Ball',shape=dict(type='sphere',radius=15.))
BALLV=4/3*pi*3375; BONE=137.2291
case('s2-ball-circ4-y',[BALL(),seed(2,1,(15,0,0),(1,0,0)),circ(3,2,(0,0,0),360,4)],BALLV-4*BONE,'4 of 4')
case('s2-ball-circ4-z',[BALL(),seed(2,1,(15,0,0),(1,0,0)),circ(3,2,(0,0,0),360,4,axis='z')],BALLV-4*BONE,'4 of 4')
case('s2-ball-circ3-z-off',[BALL(),seed(2,1,(15,0,0),(1,0,0)),circ(3,2,(0,0,0),90,2,axis='z')],BALLV-2*BONE,'2 of 2')
case('s2-ball-lin',[BALL(),seed(2,1,(15,0,0),(1,0,0)),lin(3,2,5,2,axis='y')],BALLV-BONE,'1 of 2')
case('s2-ball-mirror',[BALL(),seed(2,1,(15,0,0),(1,0,0)),mir(3,2,0,'yz')],BALLV-2*BONE,'2 of 2')
case('s2-mir-through-axis',[CYL(),seed(2,1,(15,0,0),(1,0,0)),mir(3,2,0,'yz')],SHAFT-2*ONE,'2 of 2')
case('s2-mir-holds-drill',[CYL(),seed(2,1,(15,0,0),(1,0,0)),mir(3,2,0,'xy')],SHAFT-ONE,'1 of 2 (coincides)')
case('s2-mir-square',[CYL(),seed(2,1,(15,5,0),(1,0,0)),mir(3,2,0,'xz')],SHAFT-2*ONE,'2 of 2')
case('s2-mir-off-axis',[CYL(),seed(2,1,(15,0,0),(1,0,0)),mir(3,2,1,'yz')],SHAFT-ONE,'1 of 2')
if __name__=='__main__':
    for t in (sys.argv[1:] or [k for k in cases if k.startswith('s2-')]): wrap(run,t)
