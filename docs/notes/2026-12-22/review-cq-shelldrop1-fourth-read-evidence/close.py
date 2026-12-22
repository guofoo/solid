from analyse import *
from decimal import Decimal as F
getcontext().prec=60
def dot(a,b):return sum(m*n for m,n in zip(a,b))
def sub(a,b):return [m-n for m,n in zip(a,b)]
def mul(a,b):return [m*b for m in a]
def cross(a,b):return [a[i-2]*b[i-1]-a[i-1]*b[i-2] for i in range(3)]
def norm(x):return dot(x,x).sqrt()
def unit(x):return mul(x,1/norm(x))
def basis(n,x):
 a=[F(1)]
 for i in range(n):a=[j*(1-x)+k*x for j,k in zip(a+[F(0)],[F(0)]+a)]
 return a
def both(n,x):
 l=basis(n-1,x)
 return basis(n,x),mul(sub([F(0)]+l,l+[F(0)]),n)
def net(row):
 i,n,m,r,s,ku,kv,dom,pts=row
 n,m,r,s=map(int,[n,m,r,s])
 ku,kv,dom=map(ast.literal_eval,[ku,kv,dom])
 assert n==9 and r==2 and ku==[0]*3+[.25]*2+[.5]*2+[.75]*2+[1]*3 and m==s+1 and kv==[dom[2]]*m+[dom[3]]*m and dom[:2]==[0,1]
 P=[[F.from_float(c) for c in p] for p in ast.literal_eval(pts)]
 def calc(u,v):
  u=u%1
  if u<0:u+=1
  span=int(u*4)
  U,Du=both(2,u*4-span)
  V,Dv=both(s,v)
  def reducep(a,b):
   w=[j*k for j in a for k in b]
   return [dot(z,w) for z in zip(*P[span*2*m:(span*2+3)*m])]
  a=reducep(U,V);p=mul(a[:3],1/a[-1])
  def t(x):return mul(sub(x[:3],mul(p,x[-1])),1/a[-1])
  du=mul(t(reducep(Du,V)),4);dv=t(reducep(U,Dv))
  return p,du,dv,unit(cross(du,dv))
 return calc
def check(k,parent,cavity):
 x,y=map(F,k.split('_')[-2:]);angles=[]; maxhand=F(0);maxdist=F(0)
 for i in range(1,64):
  for j in [1,2,8,14,15]:
   u=F(i)/64;v=F(j)/16 if j not in (1,15) else (F("0.000001") if j==1 else F("0.999999"))
   p,_,_,n=cavity(u,v)
   w=sub(p,[x,y,F(0)]);rad=norm(w[:2])
   h=unit([w[0],w[1],rad]);maxhand=max(maxhand,norm(cross(h,n)))
   a=u;b=(p[2]+F(2).sqrt()-F('18.5'))/F('1.5')
   for _ in range(4):
    q,t,s,l=parent(a,b);d=sub(p,q)
    a+=dot(t,d)/dot(t,t);b+=dot(s,d)/dot(s,s)
   q,t,s,l=parent(a,b);d=sub(p,q)
   ang=norm(cross(l,n));maxdist=max(maxdist,abs(norm(d)-2))
   angles.append((ang,i,j,a,b,norm(cross(l,d)),norm(d)-2,p,n,l))
 worst=max(angles)
 print(k,'actual',float(worst[0]),'hand',float(maxhand),'D',float(maxdist),'where',worst[1:3],'footres',float(worst[5]),'count',sum(x[0]>F('1e-10') for x in angles))
 return [k,maxdist,maxhand,*worst]
sets={};result=[]
for l in (D/'nets.log').read_text().splitlines():
 t=l.split(' ... ')[-1]
 if t.startswith('BEGIN '):k=t.split()[1];sets[k]=[]
 if t.startswith('NET\t'):sets[k].append(net(t.split('\t')[1:]))
for k,t in sets.items():
 if len(t)==2:result.append(check(k,*t))
save('close','key maxWall maxToHand maxToParent i j parentU parentV residual wallError point nCand nParent',result)
