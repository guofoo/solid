from math import *
from pathlib import Path
import json
o=Path(__file__).resolve().parents[1]
T=json.loads((o/'truth.json').read_text())
def nodes(n):
 w=[]
 for i in range(1,n//2+1):
  x=cos(pi*(i-.25)/(n+.5))
  for _ in range(9):
   p,q=1.,x
   for j in range(2,n+1):p,q=q,((2*j-1)*x*q-(j-1)*p)/j
   dp=n*(x*q-p)/(x*x-1);x-=q/dp
  weight=2/((1-x*x)*dp*dp);w.extend([(-x,weight),(x,weight)])
 return w
def G(f,a,b,n):
 h=(b-a)/2;mid=(a+b)/2
 return h*fsum(weight*f(mid+h*x) for x,weight in n)
def sphere_cut(R,r,d,n):
 def strip(u):
  w=r*cos(u);A=R*R-(d+r*sin(u))**2
  # exact integral across the width of this strip
  return 2*w*w*(sqrt(A-w*w)+A*asin(w/sqrt(A))/w)
 # independent disc polar integral, sensitive to different coordinates
 def ring(rho):
  return 2*rho*G(lambda phi:sqrt(R*R-d*d-rho*rho-2*d*rho*cos(phi)),0,2*pi,n)
 return G(strip,-pi/2,pi/2,n),G(ring,0,r,n)
def tor_cut(R,a,r,d,n):
 def strip(u):
  w=r*cos(u);dx=d+r*sin(u)
  return 2*w*w*G(lambda s:sqrt(a*a-(hypot(dx,s*w)-R)**2),-1,1,n)
 def radial(u):
  rho=d+r*sin(u)
  # angle of the drill-covered arc, computed without subtracting nearly equal cosines
  ang=2*asin(sqrt(max(0,(r*r-(rho-d)**2)/(4*rho*d))))
  return (2*ang*rho)*2*sqrt(a*a-(rho-R)**2)*r*cos(u)
 return G(strip,-pi/2,pi/2,n),G(radial,-pi/2,pi/2,n)
def unequal(R,r,d,n):
 lo,hi=max(-R,d-r),min(R,d+r)
 def chord(u):
  z=(lo+hi)/2+(hi-lo)/2*sin(u)
  return 4*sqrt(max(0,R*R-z*z)*max(0,r*r-(z-d)**2))*(hi-lo)/2*cos(u)
 return G(chord,-pi/2,pi/2,n)
def moment_frustum(a,delta,h):
 b=a+delta
 return h*delta*(a+b)/(4*(a*a+a*b+b*b))
if __name__=='__main__':
 for size in (32,64,96):
  n=nodes(size)
  for name,d in [('axial',6),('oblique',6),('transverse',6),('pole',10)]:
   u,v=sphere_cut(12,1.5,d,n);t=4*pi*12**3/3-u; print('sphere',name,size,t,u-v)
   T['ball-trim-'+name]['vol']=t
  for name,d in [('inner',11),('outer',12),('seam',12.5)]:
   u,v=tor_cut(12,3,1,d,n);t=2*pi*pi*12*9-u; print('torus',name,size,t,u-v)
   T['torus-side-'+name]['vol']=t
  d=.00001
  v=48000-pi*(16*40+9*30)+unequal(4,3,d,n)
  print('unequal',size,v)
 for name,src in [('import-export-ball','replay-ball'),('import-export-cross','replay-cross'),('import-export-frustum','replay-cone')]:
  T[name]=dict(T[src])
 T['import-hand-bracket']=dict(vol=98654-4*pi*3.3**2*10-(99+pi*4.5**2)*8+9*(1-pi/4)*68,formula='designer bracket: 98654 minus four Ø6.6 bores and slot, plus concave fillet',area=None)
 (o/'truth.json').write_text(json.dumps(T,indent=2))
