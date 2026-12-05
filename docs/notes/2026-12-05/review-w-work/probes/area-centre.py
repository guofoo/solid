from matrix import *
from oracles import G,nodes
from math import *
import ast
N=nodes(64)
def sphere(r,d):
 R=12.
 def integ(fun):
  return G(lambda rad:G(lambda phi:fun(d+rad*cos(phi),rad*sin(phi))*rad,0,2*pi,N),0,r,N)
 def length(x,y):return 2*sqrt(R**2-x*x-y*y)
 subarea=integ(lambda x,y:4*R/length(x,y))
 walls=G(lambda phi:r*length(d+r*cos(phi),r*sin(phi)),0,2*pi,N)
 v=4*pi*R**3/3-integ(length)
 centre=-integ(lambda x,y:x*length(x,y))/v
 return 4*pi*R*R-subarea+walls,centre,subarea
def partial(x):
 r=5;d=x-20;w=sqrt(max(0,(r-d)*(d+r)));angle=acos(max(-1,min(1,d/r)))
 A=r*r*angle-d*w
 v=24000-20*A
 return 5200-2*A+20*(2*r*angle-2*w),-20*(x*A-2*w**3/3)/v
def seam(n):
 R=12;a=3;d={'inner':11,'outer':12,'seam':12.5}[n];r=1
 def lenrho(rho):return 2*sqrt(a*a-(rho-R)**2)
 gone=G(lambda s:2*a/(lenrho(d+sin(s))/2)*2*(2*asin(sqrt(max(0,(1-(sin(s))**2)/(4*(d+sin(s))*d)))))*(d+sin(s))*cos(s),-pi/2,pi/2,N)
 wall=G(lambda phi:lenrho(hypot(d+cos(phi),sin(phi))),0,2*pi,N)
 return 4*pi*pi*R*a-gone+wall
lines=[]
for n,i,x,k,w,b,v,m,r,why,f,d in data():
 if d is None:continue
 old=float(d[7]);new=float(d[8]);err=float(d[9]);co0=ast.literal_eval(d[10]);co=ast.literal_eval(d[11]);ce=float(d[12])
 A=t[n].get('area');C=None
 if n.startswith('ball-trim-'):
  shift=10 if n.endswith('pole') else 6;A,c,patch=sphere(1.5,shift)
  if n.endswith('oblique'):C=(2,c)
  else:C=(1 if n.endswith(('transverse','pole')) else 0,c)
 if n.startswith('sphere-plane-'):
  import decimal
  D=decimal.Decimal;decimal.getcontext().prec=55
  h=D(12)+D.from_float(json.loads((o/'parts'/(n+'.solid')).read_text())['items'][2]['position']['xyz'.index(n[13])])-D(25)
  A=float(D('3.1415926535897932384626433832795028841971693993751')*h*(D(48)-h))
 if n.startswith('torus-side-'):A=seam(n.split('-')[-1])
 if n in ('breakout','tangent','wall-near-inside','wall-near-outside','grazing'):
  cx={'breakout':19,'tangent':15,'wall-near-inside':15.00001,'wall-near-outside':24.99999,'grazing':24.99}[n]
  A,c=partial(cx);C=(0,c)
 if n.startswith('shallow-'):
  dr=float(n.split('shallow-')[1]);aa=20;bb=20+dr;h=40
  A=pi*((aa+bb)*hypot(h,dr)+aa*aa+bb*bb)
  C=(1,h*dr*(aa+bb)/(4*(aa*aa+aa*bb+bb*bb)))
 if n in ['placed-zero','placed-million']:
  A=5200-2*pi*9+2*pi*3*20;C=(0,(int(n=='placed-million')*1e6)-5*180*pi/(24000-180*pi))
 if n=='hundred-metres':A=2*100000*100000+4*4*100000-2*pi*.25+4*pi;C=(0,0)
 if n=='tiny':A=.0006;C=(0,0)
 if n=='ph-spline':A=1600
 if n=='step-near':A=2*(900+60*(20-.00001));C=(1,-.000005)
 if n=='parted':A=4*(18*20+20*30+18*30);C=(0,0)
 if A is not None:lines.append((n,'area',old,new,err,A,abs(new-A)<=err))
 if C is not None:
  j,truth=C;lines.append((n,'xyz'[j],co0[j],co[j],ce,truth,abs(co[j]-truth)<=ce))
with (o/'area-centre.tsv').open('w') as out:
 for l in lines:print(*l,sep='\t',file=out)
if __name__=='__main__':
 for l in lines:
  if not l[-1]:print(*l)
