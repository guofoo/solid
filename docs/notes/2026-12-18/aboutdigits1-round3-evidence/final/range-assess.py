from decimal import Decimal as D,getcontext
from pathlib import Path
import os,collections,sys
getcontext().prec=45
pi=D('3.141592653589793238462643383279502884197169399')
def hand(kind,n,t):
 x=z=D(0)
 if kind in ['Turn','LocalCone']:
  def frustum(y,r,s):
   h=24-y
   v=pi*h*(r*r+r*s+s*s)/3
   my=y*v+pi*h*h*(r*r+2*r*s+3*s*s)/12
   side=pi*(r+s)*(h*h+(r-s)**2).sqrt()
   return v,my,side
  a=D(10);b=D(10 if kind=='Turn' else 6)
  m=(a-b)/24;off=t*(1+m*m).sqrt()
  u=a-off-t*m;w=b-off
  outer,m1,l=frustum(0,a,b);inner,m2,q=frustum(t,u,w)
  v=outer-inner;y=(m1-m2)/v
  area=l+q+pi*(a*a+b*b+u*u-w*w)
 elif kind=='LocalSoft':
  def profile(d):
   r=max(D(0),2-d)
   removed=(1-pi/4)*r*r
   s=(20-2*d)*(12-2*d)-removed
   perimeter=64-8*d-(2-pi/2)*r
   corner=r**3/6
   return s,perimeter,8*removed+corner,-4*removed-corner
  s,p,xx,zz=profile(D(0));a,q,x1,z1=profile(t)
  h=24-t;inner=h*a;v=24*s-inner
  area=24*p+h*q+2*s
  x=(24*xx-h*x1)/v;z=(24*zz-h*z1)/v;y=12-t*inner/(2*v)
 elif kind=='Copies':
  s=(20-2*t)*(12-2*t)
  def copy(i):
   h=24-t*(1 if i<n else 2)
   inner=h*s
   v=5760-inner
   area=2016+2*s+(64-8*t)*h-(2*s if i<n else 0)
   return v,area,v*32*i,v*12-(inner*t/2 if i<n else 0)
  v,area,mx,my=map(sum,zip(*(copy(i) for i in range(3))))
  x=mx/v;y=my/v
 else:
  inner=(20-(1 if n==3 else 2)*t)*(24-(t if n==1 else 0))*(12-2*t)
  v=5760-inner
  area={1:3552-256*t+8*t*t,2:3072-64*t-8*t*t,3:2496+56*t-4*t*t}[n]
  if n==3:x=-inner*t/2/v
  y=12-(inner*t/2/v if n==1 else 0)
 return [v,area,x,y,z]
p=Path(os.environ['PROBE'])
counts=collections.Counter(); classes=collections.Counter(); errors=[]
with (p/'range.tsv').open('w') as out:
 for line in (p.parent/'range.out').read_text().splitlines():
  name,mesh,route,*values=line.split('\t')
  if mesh not in ('true','false'): continue
  shape,n,k,r=name.split('-',3);k=D(k);r=D(r);t=r/k;n=int(n)
  truth=[a*k**e for a,e in zip(hand(shape,n,t),[3,2,1,1,1])]
  if route=='ERR':entry='R'
  else:
   fail=''.join(tag for tag,x,step,y in zip('VAXYZ',truth,values[1::3],values[2::3]) if y!='-' and abs(D(y)-x)>D(step))
   entry=fail or 'ok'
  if entry!='ok':errors.append((name,mesh,route,entry))
  print(name,mesh,route,entry,*truth,*values,sep='\t',file=out)
  counts[mesh,route,entry]+=1;classes[shape,entry]+=1
print(counts);print(classes);print(*errors[:24],sep='\n')
