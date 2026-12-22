import os,ast,math,csv
from pathlib import Path
from decimal import Decimal as R,getcontext
getcontext().prec=60
D=Path(os.environ['D'])
def mix(a,b,t):return [(1-t)*p+t*q for p,q in zip(a,b)]
def pair(row,t):
 while len(row)>2:row=[mix(a,b,t) for a,b in zip(row,row[1:])]
 return mix(*row,t),minus(row[1],row[0])
def minus(a,b):return [x-y for x,y in zip(a,b)]
def cross(a,b):return [a[i-2]*b[i-1]-a[i-1]*b[i-2] for i in range(3)]
def norm(x):return sum(y*y for y in x).sqrt()
def calc(A,u,v):
 q,dv=pair([pair(list(line),u)[0] for line in zip(*A)],v)
 p,du=pair([pair(line,v)[0] for line in A],u)
 loc=[a/p[3] for a in p[:3]]
 def tangent(t):return minus(t[:3],[l*t[-1] for l in loc])
 return loc,cross(tangent(du),tangent(dv))
def read(path):
 for line in path.read_text().splitlines():
  t=line.split(' ... ')[-1]
  if t.startswith('BEGIN '):x,y,c=map(R,t.split()[1:])
  if t.startswith('GENERATOR'):
   _,idx,deg,knots,dom,h=t.split('\t')
   gen=[[R(v) for v in p] for p in ast.literal_eval(h)]
   assert all(g[3]==1 for g in gen) and len(gen)==int(deg)+1
   assert ast.literal_eval(knots)==[v for v in ast.literal_eval(dom) for _ in gen]
  if not t.startswith('PROOF'):continue
  _,ii,ref,axis,org,bnd,ends,degree,pts=t.split('\t')
  a,b,z,r,s=map(R,ast.literal_eval(ref));assert ast.literal_eval(axis)==[0.,0.,1.]
  o=list(map(R,ast.literal_eval(org)))
  assert idx==ii
  A,B=[list(map(R,t)) for t in ast.literal_eval(ends)]
  height=B[2]-A[2]
  ga,gb=[norm(minus(t[:2],o[:2])) for t in [A,B]]
  slope=(gb-ga)/height
  m=ast.literal_eval(degree)[1]+1
  h=[[R(v) for v in p] for p in ast.literal_eval(pts)]
  assert len(h)==9*m
  target=32-c-int(ii)*2*R(2).sqrt()
  maxs=[R(0)]*4
  for k in range(4):
   patch=[h[j*m:(j+1)*m] for j in range(2*k,2*k+3)]
   for i in range(17):
    for j in range(17):
     p,n=calc(patch,R(i)/16,R(j)/16)
     def error(o,slope):
      dx,dy=minus(p[:2],o[:2]);rad=norm([dx,dy])
      tangent=[dx,dy,-rad*slope]
      return rad,norm(cross(n,tangent))/(norm(n)*norm(tangent))
     radius,ang=error([a,b],s)
     g,dgdt=pair(gen,R(j)/16)
     gx,gy,gz=minus(g[:3],o)
     t=R(i)/16
     l=(1-t)**2;mid=R(2).sqrt()*t*(1-t);r0=t*t
     co,si=(l+mid)/(l+mid+r0),(r0+mid)/(l+mid+r0)
     for _ in range(k):co,si=-si,co
     ex,ey=gx*co-gy*si,gx*si+gy*co
     dg=norm(minus(minus(p,o),[ex,ey,gz]))
     refnormal=[ex,ey,-(gx*dgdt[0]+gy*dgdt[1])/dgdt[2]]
     ag=norm(cross(n,refnormal))/(norm(n)*norm(refnormal))
     dw=abs(norm(minus(p[:2],[x,y]))+p[2]-target)/R(2).sqrt()
     maxs=[max(l,h) for l,h in zip(maxs,[dg,ag,dw,ang])]
  if bnd!='None':
   dist,angle,extra=ast.literal_eval(bnd[5:-1])
   assert maxs[3]<=R(angle),(x,y,c,ii,maxs,angle)
   yield [x,y,c,ii,*map(float,maxs),dist,angle,extra,1e-10+extra,angle<=1e-10+extra]
  else:yield [x,y,c,ii,*map(float,maxs),'unproved']
with open(D/'nets.tsv','w') as f:
 w=csv.writer(f,delimiter='\t',lineterminator='\n')
 w.writerow('x y chamfer inner dToTurnedGenerator sinToTurnedGenerator dToHandWall sinToSupport distBound angleBound spacingAngle faceLimit under'.split())
 w.writerows(read(D/'refinedPosts.log'))
