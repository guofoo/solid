from math import *
from pathlib import Path
import json
p=Path(__file__).parent
a,b=7/40,3.5/40
def fr(r,R,h):return h*pi/3*(r*r+r*R+R*R)
F=40/3*(128+240+450);R=fr(8,15,40)
def section(y):
 x=8+a*y-2*hypot(1,a);z=4+b*y-2*hypot(1,b)
 return 4*x*z
def loss(shape,op,d=None,N=50000):
 slope=a if shape=='R' else b; top=op=='chamfer';q=1 if top else -1
 ang=pi/2-q*atan(slope);r=1 if top else 2
 D=r/tan(ang/2) if d is None else d
 # coordinates (outward radius from edge, height towards other cap)
 P=(-D,0);Q=(-q*D*sin(atan(slope)),D*cos(atan(slope)))
 poly=[P,Q]
 if not top:
  poly=[(-D+r*sin(i*(pi-ang)/N),r-r*cos(i*(pi-ang)/N)) for i in range(N+1)]
 av=0
 for (x,y),(u,v) in zip(poly,poly[1:]):
  weight=2*pi*((15 if top else 8)+(x+u)/3) if shape=='R' else (30 if top else 16)-q*2*a*(y+v)/3
  av+=(y*u-x*v)*weight/2
 return av
def chamfer(label,slope,t,top):
 ang=pi/2+(-1 if top else 1)*atan(slope)
 for d in [t,t/tan(ang/2)]:
  s=-1 if top else 1
  y=40 if top else 0;z=7.5 if top else 4
  if label=='round':z=15
  V=(R if label=='round' else F)-(loss('R' if label=='round' else 'F','chamfer',d) if top else .5*d*d*sin(ang)*(16+2*a*d*cos(atan(slope))/3))
  print(label,degrees(ang),d,(y,z-d),(y+s*d/hypot(1,slope),z+s*d*slope/hypot(1,slope)),V,'plane shift',(d-t)*cos(ang/2))
if __name__=='__main__':
 print('shell',section(2),section(21),section(40),F-38/6*(section(2)+4*section(21)+section(40)),8*(F-38/6*(section(2)+4*section(21)+section(40))))
 print('round',8+2*a-2*hypot(1,a),15-2*hypot(1,a),R-fr(8+2*a-2*hypot(1,a),15-2*hypot(1,a),38))
 for sh,V in [('F',F),('R',R)]:
  print(sh,'stock',V,'fillet loss',loss(sh,'fillet'),'chamfer loss',loss(sh,'chamfer'))
  for k in (1,2):
   for op,x in [('fillet',V-loss(sh,'fillet')),('chamfer',V-loss(sh,'chamfer')),('hole',V-250*pi),('cut',V-640),('pattern',V*3),('mirror',V*2),('pair',V-loss(sh,'fillet')-loss(sh,'chamfer')),('trio',V-loss(sh,'fillet')-loss(sh,'chamfer')-250*pi)]:
    if sh=='F' and op in ['pair','trio']:continue
    print(sh+str(k)+op,x*k**3)
 chamfer('flatTop',b,1,True);chamfer('flatBottom',b,1,False);chamfer('round',a,1,True)
 c=a*b/hypot(1,a)/hypot(1,b);ang=acos(-c)
 for d in [1,1/tan(ang/2)]:print('side',degrees(ang),d,F-40*hypot(1,a,b)*sin(ang)*d*d/2,(d-1)*cos(ang/2))
 print('tolerance',.05+40*(1-cos(radians(2.5))))
 print('right',16*8*40-.5*16)
 print('signed change',5738.9898749091435-5012.09469170343,100*(5738.9898749091435/5012.09469170343-1))
 print('wall volumes',F-5167.676791757528)
