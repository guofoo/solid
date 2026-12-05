from parts import *
from ph_sweep import geom
from oracles import nodes,G
T=json.loads((out/'truth.json').read_text())
items=json.loads((parts/'ph-spline.solid').read_text())['items'];ver=json.loads((parts/'ph-spline.solid').read_text())['version']
T['ph-spline']=dict(vol=3200,area=1600,formula='normal 8×10 profile, cubic PH guide length ∫30(1+t²)dt=40')
def dot2(a,b):return a[0]*b[0]+a[1]*b[1]
t=.5;origin=geom(t,0,0);u=(.6,.8);n=(-.8,.6)
def ordinate(s,q):
 lo,hi=0,1
 for j in range(63):
  mid=(hi+lo)/2;p=geom(mid,q,0);a=(p[0]-origin[0],p[1]-origin[1])
  if dot2(a,u)>s:hi=mid
  else:lo=mid
 return dot2(a,n)
for k in [24,48,96]:
 cut=G(lambda theta:2*cos(theta)**2*(ordinate(sin(theta),4)-ordinate(sin(theta),-4)),-pi/2,pi/2,nodes(k));print(k,'cut',cut,'remainder',3200-cut)
truth=3200-cut
stock=items[-1]['id'];base=geom(t,4,0)
save('ph-spline-hole',items+[hole(stock+1,stock,2,base,(*n,0))],truth,'8×10 normal PH sweep minus cylindrical chord integral between rational offset curves',version=ver)
save('ph-spline-cut',items+[cyl(stock+1,1,30,pos=origin,rot=(0,0,degrees(atan2(.8,.6)))),comb(stock+2,stock,stock+1)],truth,'same PH sweep, same drill by Boolean',version=ver)
T.update(rows);(out/'truth.json').write_text(json.dumps(T,indent=2))
