from math import sqrt,pi,acos,atan,cos,sin,hypot
from pathlib import Path
import os,csv
D=Path(os.environ['D'])
def calc(kind,k,t,g,w,l,h):
 j=k if kind in ('wedge','loft','draft') else 0.
 m=.175 if kind=='loft' else k if kind=='draft' else 0.
 s,b,c=hypot(1,k),hypot(1,j),hypot(1,m)
 x=70 if kind=='chamfer' else 80-40*k
 if kind in ('strip','minimum'):w=x+80
 if kind=='step':l=140
 if kind in ('half','minimum'):l=70
 top=kind in ('both','top')
 bottom=kind not in ('top','none')
 def layer(u):
  z0,z1=(0 if bottom else u),40-u
  def width(z):return 160-(s+b)*u-(k+j)*z
  def depth(z):return 140-2*c*u-2*m*z
  D0,D1=depth(z0),depth(z1)
  W0,W1=width(z0),width(z1)
  H=z1-z0
  V=H*(W0*D0+4*width(z0+H/2)*depth(z0+H/2)+W1*D1)/6
  A=W0*D0+W1*D1+H*((D0+D1)*(s+b)/2+(W0+W1)*c)
  if kind=='chamfer':
   # x+z <= 110-sqrt(2)u
   W0=160-2*u; cut=10-(2-s)*u
   V=(W0*H-cut*cut/2)*D0
   A=2*(W0*H-cut*cut/2)+(2*(W0+H)+(s-2)*cut)*D0
  mouth=W0*D0 if bottom else 0.
  Z=h+(u if top else 0)
  L=l-2*u
  if kind=='bare':return V,A,mouth
  if kind=='cylinder':
   # rolling foot clipped by slope, angular midpoint quadrature
   r=l/2; R=r-u
   area=lambda r,phi:r*r*(pi-phi+sin(phi)*cos(phi))
   def phi(th):
    return acos(min(1.,(r-u*s+k*u*cos(th))/(r-u*sin(th)))) if th<atan(1/k) else 0.
   A+=pi*R*R-area(r,phi(0))+2*pi*R*(h-u)
   V+=pi*R*R*(h-u)
   if u:
    for a0,a1 in [(0,atan(1/k)),(atan(1/k),pi/2)]:
     n=20000; dt=(a1-a0)/n
     for i in range(n):
      th=a0+(i+.5)*dt; p=phi(th); radius=r-u*sin(th)
      V+=area(radius,p)*u*sin(th)*dt
      A+=2*radius*u*dt*((pi-p)+s*sin(p)*sin(th))
   return V,A,mouth
  if kind=='pocket':
   W=w+2*u;L=l+2*u; d=(s+1-k)*u; rise=d/k
   S=W*h-d*rise/2
   return V-S*L,A+2*S+L*(2*h+d-(1+s)*rise),mouth
  slope=.1 if kind=='two' else 0.
  ss=hypot(1,slope)
  W=w-(1+ss-slope)*u
  cap=W-Z*slope
  if top:mouth+=cap*L
  base=W
  if g<0:
   rise=2*u; base=W+g+(1+k-s)*u
   under=W-base+k*rise
   S=W*Z-(W-base+k*rise/2)*rise
  elif g==0 and k>0:
   rise=u*(1-(s-ss)/(k-slope))
   base=W+(k-slope)*rise; under=0.
   S=(W+cap)*Z/2+(base-W)*rise/2
  else:
   rise=under=0.; S=W*Z
  return V+S*L,A+2*S+L*(cap-base+under+Z+ss*(Z-rise)+s*rise),mouth
 V,A,_=layer(0)
 v,a,mouth=layer(t)
 # both expected ends (deck and upper) on either side
 dy=l/2-t
 y=[-dy,dy] if kind not in ('half','minimum') else [t,70-t]
 p=.1 if kind=='two' else 0.
 z=40-t*(s-hypot(1,p))/(k-p) if k>0 else 40-t
 seam=[]
 if kind=='pocket':
  for Y in [-l/2-t,l/2+t]:
   seam.extend([(x+(k-s)*t,Y,40-t),(x+t,Y,40-(s+1)*t/k)])
 if kind=='cylinder':
  dy=sqrt((s-k)*t*(l-(s-k)*t))
  seam=[(x+(k-s)*t,Y,40-t) for Y in [-dy,dy]]+[(x-t/s,0,40-t*k/s)]
 if kind not in ('bare','cylinder','pocket'):
  for Y in y:
   if kind!='step' and not (kind in ('half','minimum') and Y>t):seam.append((x-g-t if g>0 else x+(k-s)*t,Y,40-t))
   if g<=0 and k>0:
    seam.append((x-s*t-k*((z if not g else 40+t)-40),Y,z if not g else 40+t))
    if g<0:seam.append((x-g-t,Y,40+t))
 sign=-1 if kind=='mirrorX' else 1
 return V-v,A+a-2*mouth,' '.join(f'{sign*xx:.9f},{yy:.9f},{zz:.9f}' for xx,yy,zz in seam)
cases={}
for line in (D/'cases.tsv').read_text().splitlines():
 name,kind,*values=line.split()
 cases[name]=calc(kind,*map(float,values))
if __name__=='__main__':
 for n in list(cases)[:9]:print(n,*cases[n])
