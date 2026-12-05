from parts import *
from ph_sweep import geom
from oracles import G,nodes
R=4/sqrt(2);weight=sqrt(.5)
def section(u,s):
 # CCW right face of a horizontal section at z=20s, with parameter derivative.
 u1=1-u; b=[u1*u1,2*u*u1*weight,u*u];d=[-2*u1,2*(1-2*u)*weight,2*u];D=sum(b);de=sum(d)
 p=[(R,-R),(2*R,0),(R,R)];q=[(6,-6),(6,0),(6,6)]
 v=[[(1-s)*p[i][j]+s*q[i][j] for i in range(3)] for j in range(2)]
 f=[sum(x*y for x,y in zip(a,b))/D for a in v]
 der=[(sum(x*y for x,y in zip(a,d))-k*de)/D for k,a in zip(f,v)]
 return f,der
def area(s,n):
 def f(u):
  (x,y),(dx,dy)=section(u,s);return x*dy-y*dx
 return 2*G(f,0,1,n)
def length(x,y):
 lo=0;hi=1
 for _ in range(52):
  u=(lo+hi)/2
  (cx,cy),_=section(u,0);(_,sy),_=section(u,1);s=(x-cx)/(6-cx)
  if cy+s*(sy-cy)>y:hi=u
  else:lo=u
 return 20*(1-s)
def ph_exit(y):
 lo=0;hi=1
 for _ in range(53):
  t=(lo+hi)/2;x,b,_=geom(t,-4,0)
  if b>y:hi=t
  else:lo=t
 return x
def main():
 T=json.loads((out/'truth.json').read_text())
 for k in [16,32,48]:
  n=nodes(k);v=20*(16*pi+4*area(.5,n)+144)/6
  cut=G(lambda rho:rho*G(lambda a:length(5+rho*cos(a),rho*sin(a)),0,2*pi,n),0,.6,n)
  phcut=G(lambda a:2*cos(a)**2*ph_exit(sin(a)),-pi/2,pi/2,n)
  print(k,v,cut,v-cut,phcut,3200-phcut,flush=True)
 for source,name,p,d,normal,V,formula in [('nurbs-loft','nurbs-loft-hole',(5,0,20),1.2,(0,0,1),v-cut,'prismoid integration less Ø1.2 drill; for each drill ray solve the rational ruled side parameter'),('ph-spline','ph-spline-end-hole',(0,0,0),2,(-1,0,0),3200-phcut,'PH sweep with a flat-entry axial Hole, leaving through its inner spline offset')]:
  doc=json.loads((parts/(source+'.solid')).read_text());items=doc['items'];i=items[-1]['id']
  save(name,items+[hole(i+1,i,d,p,normal)],V,formula,version=doc['version'])
 T['nurbs-loft']=dict(vol=v,formula='exact rational circle-square section: prismoid 20(A0+4Am+A1)/6',area=None);T.update(rows);(out/'truth.json').write_text(json.dumps(T,indent=2))
if __name__=='__main__':main()
