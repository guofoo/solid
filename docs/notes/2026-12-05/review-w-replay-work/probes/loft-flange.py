from pathlib import Path
from math import *
import json
r=Path(__file__).resolve().parents[1];old=r.parent
src=(old/'probes/oracles.py').read_text();exec(src[src.index('def nodes'):src.index('if __name__')])
src=(old/'probes/nurbs_oracles.py').read_text();exec(src[src.index('R=4'):src.index('def ph_exit')])
rows={}
for k in [20,32]:
 n=nodes(k)
 def quad(f,a,b):return G(f,a,b,n)
 def norm(u,s):
  (_, _),(xu,yu)=section(u,s);(xb,yb),_=section(u,0);(xt,yt),_=section(u,1);nx,ny,nz=20*yu,-20*xu,xu*(yt-yb)-yu*(xt-xb)
  return hypot(hypot(nx,ny),nz),nz
 side=quad(lambda u:quad(lambda s:norm(u,s)[0],0,1),0,1)
 def cutoff(x,y):
  lo=0;hi=1
  for _ in range(45):
   u=(lo+hi)/2;(cx,cy),_=section(u,0);(_,sy),_=section(u,1);s=(x-cx)/(6-cx)
   if cy+s*(sy-cy)>y:hi=u
   else:lo=u
  N,nz=norm(u,s);return 20*s,N/abs(nz)
 def disk(f):return quad(lambda rr:rr*quad(lambda a:f(5+rr*cos(a),rr*sin(a)),0,2*pi),0,.6)
 Arem=disk(lambda x,y:cutoff(x,y)[1]);Vrem=disk(lambda x,y:20-cutoff(x,y)[0])
 Mz=disk(lambda x,y:(400-cutoff(x,y)[0]**2)/2)
 Mx=disk(lambda x,y:x*(20-cutoff(x,y)[0]))
 wall=.6*quad(lambda t:20-cutoff(5+.6*cos(t),.6*sin(t))[0],0,2*pi)
 V=20*quad(lambda s:area(s,n),0,1);Z=400*quad(lambda s:s*area(s,n),0,1)
 for hole in [False,True]:
  v=V-int(hole)*Vrem;faces=[side-(Arem if hole else 0),side,side,side,16*pi,144-(pi*.6**2 if hole else 0)]+([wall] if hole else [])
  row=dict(v=v,area=sum(faces),x=-int(hole)*Mx/v,y=0,z=(Z-int(hole)*Mz)/v,**{'face'+str(i):a for i,a in enumerate(faces)})
  rows['W/nurbs-loft'+('-hole' if hole else '')]=row
 print(k,row,flush=True)
def layer(R):return pi*(R*R-200)+800-2*(10*sqrt(R*R-100)+R*R*asin(10/R)-900)
def rim(R):return R*(pi-2*asin(10/R))
def ear(R):return (65-sqrt(R*R-100))
sidec=quad(lambda rad:sqrt(2)*rim(rad),48,50)
earside=8*ear(50)+quad(ear,48,50)
f=[layer(50)]+[100*pi]*8+[layer(48)]+[8*rim(50)]*2+[sidec]*2+[earside,200,earside,earside,200,earside]
vol=8*layer(50)+quad(layer,48,50)
# Axis is positive Y, base is a centred XZ sketch at Y=0.
rows['G/samples/flange.solid']=dict(v=vol,area=sum(f),**{'face'+str(i):x for i,x in enumerate(f)})
for far in ['',', a million out']:
 rows["E/(facets' table) a ball r500"+far]=dict(face0=4*pi*500**2)
(r/'loft-flange.json').write_text(json.dumps(rows,indent=2))
