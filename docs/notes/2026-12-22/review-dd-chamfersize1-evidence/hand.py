from math import *
from functools import lru_cache
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def scale(a,s):return tuple(x*s for x in a)
def plus(a,b):return tuple(x+y for x,y in zip(a,b))
def unit(a):return scale(a,1/sqrt(dot(a,a)))
def cross(a,b):
 x,y,z=a;u,v,w=b
 return y*w-z*v,z*u-x*w,x*v-y*u
def sim(f,x,n):return x/(3*n)*sum((1 if i in [0,n] else 2+2*(i%2))*f(x*i/n) for i in range(n+1))
# x=X+a*y, z=Z+b*y. Fillet R2 about X. Width W+g*y and depth L+2*b*y.
spec={'Loft':(.175,.0875,40,8,16,.35),'Lean':(.25,0,40,8,16,0),'Draft':(.15,.15,26,14,20,.30),'Sweep':(-.35,0,10,32,20,-.70),'Short':(.65,0,2.6,3,20,1.30),'Obtuse':(tan(radians(80)),0,6,32,16,2*tan(radians(80))),'Acute':(-sqrt(3),0,6,32,32,-2*sqrt(3))}
@lru_cache(None)
def hand(name,s,n=120,m=32):
 a,b,h,L,W,g=spec[name]
 end=atan2(1,b);zc=2*(b-hypot(1,b)); y=lambda f:2-2*cos(f)
 v=sim(lambda t:(W+g*t)*(L+2*b*t),h,4)-sim(lambda f:(W+g*y(f))*(b*y(f)-zc-2*sin(f))*2*sin(f),end,n)
 wall=unit((1,-a,0))
 def flat(t,nf):
  e=unit(t);u=unit(cross(e,wall));w=unit(cross(nf,e))
  if dot(u,nf)>0:u=scale(u,-1)
  if dot(w,wall)>0:w=scale(w,-1)
  return s*s*.5*sqrt(1-dot(u,w)**2),scale(plus(u,w),s/3)
 A,c=flat((a,1,b),(0,-b,1));side=A*(h-y(end)-c[1])*sqrt(1+a*a+b*b)
 A,c=flat((0,0,1),(0,-1,0));bottom=A*(L+zc+b*c[1])
 def arc(f):
  sn,cs=sin(f),cos(f); t=(a*sn,sn,cs); q=dot(t,t); e=unit(t); r=(a*cs,cs,-sn)
  k=scale(plus(r,scale(e,-dot(e,r))),.5/q)
  u=unit(cross(e,wall)); w=cross(u,e)
  # axially inward distance x gives angular shift asin(x*a*sin(f)/2) on the cylinder
  def point(x):
   j=x*t[0]/2;z=2*(1-sqrt(max(0,1-j*j)))
   return (-x,2*j*sn+z*cs,2*j*cs-z*sn)
  lo,hi=0,min(s,2/max(1e-10,abs(t[0])))
  for _ in range(42):
   x=(lo+hi)/2;p=point(x)
   if dot(p,p)<s*s:lo=x
   else:hi=x
  last=scale(u,s);total=0
  for i in range(m,-1,-1):
   p=point(x*i/m)
   total+=dot(e,cross(last,p))*(1-dot(k,plus(last,p))/3)
   last=p
  return abs(total)*sqrt(q)
 return v,side+bottom+sim(arc,end,n)
if __name__=='__main__':
 for name in spec:
  for s in [1,1.95,1.97,1.99]:
   v,r=hand(name,s);print(name,s,v,r,v-r)
