from parts import *
from oracles import G,nodes
from pathlib import Path
T=json.loads((out/'truth.json').read_text())
def area_integral(radius,z0,z1):
 def primitive(z):return z*sqrt(max(0,radius**2-z**2))+radius**2*asin(max(-1,min(1,z/radius)))
 return primitive(z1)-primitive(z0)
for offset in [0,2.2]:
 def sliced(N):
  def integr(t):
   y=2*sin(t);w=2*cos(t);return area_integral(6-y/3,offset-w,offset+w)*w
  return G(integr,-pi/2,pi/2,N)
 def polar(N):return G(lambda rho:G(lambda t:2*sqrt((6-rho*cos(t)/3)**2-(offset+rho*sin(t))**2)*rho,0,2*pi,N),0,2,N)
 v=sliced(nodes(48));w=polar(nodes(64));assert abs(v-w)<1e-10
 vol=pi*18*(81+27+9)/3-v
 save('cone-cross-'+str(offset),[cone(1,9,3,18),cyl(2,2,40,pos=(0,0,offset),rot=(0,0,90)),comb(3,1,2)],vol,'Frustum πh(R²+Rr+r²)/3 minus chord integral across the transverse Ø4 tool')
 print('transverse hole',offset,'drilled volume',v,w,'left',vol)
# Independently specify the meridian of a pointed conical stock; its two straight edges meet the axis.
s=json.loads((parts/'quarter-thin.solid').read_text())['items'][0]
s['sketch'].update(next_ids=[4,4,1],points=[dict(id=i+1,at=p) for i,p in enumerate([[0,-9],[9,-9],[0,9]])],curves=[dict(id=i+1,number=i+1,type='line',a=i+1,b=1+(i+1)%3) for i in range(3)],outlines=[dict(id=1,curves=[1,2,3])])
save('cone-apex-bore',[s,item(2,revolve=dict(sketch=1,angle=360)),cyl(3,2,40),comb(4,2,3)],pi*14*(81+18+4)/3-pi*4*14,'Revolved pointed cone, coaxial Ø4 bore, integrate annular sections over 14 mm')
# Tool along X, ordinate radius 2 plus x/15; reversing its taper gives the same volume by stock symmetry.
# At a given x, z spans the cylinder chord and y spans the disk of the conical tool.
aa=1+1/225;bb=4/15;cc=4-81
x1=(-bb-sqrt(bb*bb-4*aa*cc))/(2*aa);x2=(-bb+sqrt(bb*bb-4*aa*cc))/(2*aa)
def cone_cut(N,nested=False):
 def at(x):
  r=2+x/15;z=min(sqrt(max(0,81-x*x)),r)
  if nested:return G(lambda a:2*r*r*cos(a)**2,-asin(z/r),asin(z/r),N)
  return area_integral(r,-z,z)
 def piece(a,b):
  mid=(a+b)/2;h=(b-a)/2
  return G(lambda u:at(mid+h*sin(u))*h*cos(u),-pi/2,pi/2,N)
 return sum(piece(lo,hi) for lo,hi in [(-9,x1),(x1,x2),(x2,9)])
q=cone_cut(nodes(64));w=cone_cut(nodes(48),True);assert abs(q-w)<1e-10
v=pi*81*20-q
save('conical-tool-cross',[cyl(1,9,20),cone(2,3,1,30,rot=(0,0,90)),comb(3,1,2)],v,'Crosswise conical tool, integrate the circular section clipped to the R9 stock chord at each x')
print('conical tool across cylinder',q,w,'left',v)
T.update(rows);(out/'truth.json').write_text(json.dumps(T,indent=2))
