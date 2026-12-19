from math import *
from pathlib import Path
import os
w=Path(os.environ['W'])
def quad(f,a,b,n=20000):return sum(f(a+(i+.5)*(b-a)/n) for i in range(n))*(b-a)/n
for r,s,k in [(10,2,1),(3,1.5,1),(5,2,2)]:
 def F(r):return pi*r*r-k*(2*r*r*asin(.5/r)+sqrt(r*r-.25))+(k-1)
 v=14*pi*r*r+6*F(r);print('slot',r,v,v-quad(lambda z:F(r)-F(r-z),0,s)/k)
for peak in [.003,.005,.01,.03]:
 def f(x):return sqrt(1+(peak*sum((-1)**i*comb(4,i)*max(0,x-i)**2 for i in range(5))/.4)**2)-1
 gap=.2*quad(f,0,4)
 print('across',peak,gap,19960+20*gap)
for l in (w/'tr-docs.log').read_text().splitlines():
 if not l.startswith(('grid','cyl')):continue
 name,exact,raw,est,err,step,value,*reason=l.split()
 if exact not in ['true','false']:print(name,'fail');continue
 h,s=map(int,name[4:].split('_')) if name.startswith('grid') else (int(name[3:]),2)
 r=sqrt(400-h*h);t=s/20
 v=40*(400*(pi/2+asin(h/20))+h*r-(s*(h*(1-cos(t))+r*sin(t))+400*(t-sin(t)))/2)
 if abs(float(est)-v)>float(err) or name.startswith('cyl'):
  print(name,exact,'want',v,'got',float(est),'+-',err,'shown',value,'step',step)
 if not name.startswith('cyl'):continue
 pts=[(x,z) for x,y,z in [map(float,p.split()) for p in (w/'tr'/(name+'.pts')).read_text().splitlines()] if z>0]
 print('top',sorted(set(pts),reverse=True)[:5])
print('return stock',200*quad(lambda t:50+40*(t-1/32)**2,0,1))
import json,re
for name in ['ac0.05','ac0.0049']:
 st=json.loads((w/(name+'.solid')).read_text())['items'][0]['imported_step']
 p=[float(v)-10 for v in re.findall(r"CARTESIAN_POINT\('',\(([^,]+),",st)[:18:2]]
 u=[0.]*4+[.1,.3,.5,.7,.9]+[100.]*4
 print(name,p)
 def N(i,d,x):
  if not d:return int(u[i]<=x<u[i+1])
  return ((x-u[i])*N(i,d-1,x)/(u[i+d]-u[i]) if u[i+d]>u[i] else 0)+((u[i+d+1]-x)*N(i+1,d-1,x)/(u[i+d+1]-u[i+1]) if u[i+d+1]>u[i+1] else 0)
 def dr(x):return 3*sum((p[i]-p[i-1])*N(i,2,x)/(u[i+3]-u[i]) for i in [3,4,5])
 gap=quad(lambda x:hypot(1,dr(x))-1,0,.9)
 print('arc',gap+2,'V1',19960+20*gap,'V0',20000+20*sum(p[i]*(u[i+4]-u[i])/4 for i in (3,4)),'x(0.5)',10+sum(p[i]*N(i,3,.5) for i in [3,4]))
for h,s in [(10,8),(-5,8),(10,2),(0,2),(-10,2)]:
 name='cyl'+str(h) if s==2 else f'grid{h}_{s}'
 pts=[(x,z) for x,y,z in [map(float,p.split()) for p in (w/'tr'/(name+'.pts')).read_text().splitlines()] if z>0 and y>=19.999 and abs(hypot(x,z)-20)<.022]
 x,z=max(pts);print('arc',name,x,z,20*(asin(h/20)-atan2(x,z)), 'chord',hypot(x-h,z-sqrt(400-h*h)))
for r in [1,2,3,4]:
 for s in range(1,min(r,3)+1):
  print('fil',r,s,8000-20*r*r*(1-pi/4)-s*s*(20-r)-pi/4*(r*s*s-s**3/3))
print('plate',200000-576*20*pi-200)
