from math import *
from functools import lru_cache
@lru_cache(None)
def gl(n):
 # Gauss-Legendre nodes and weights on (0,1)
 rows=[]
 for i in range(n):
  u=cos(pi*(i+.75)/(n+.5))
  for j in range(30):
   a,b=1,u
   for k in range(2,n+1):a,b=b,((2*k-1)*u*b-(k-1)*a)/k
   d=n*(a-u*b)/(1-u*u);v=u-b/d
   if abs(u-v)<1e-15:break
   u=v
  rows.append(((1+u)/2,1/((1-u*u)*d*d)))
 return rows
def rect(r,s,shape,f,rounding,n):
 # Removed band over x in [0,f] between the two radial walls.
 d={'in':s/4,'out':-s/4}.get(shape,0)
 h=s if not d else .75*s
 L=r-d-h/2;H=L+h
 v=mx=my=mz=0.;area=h*f
 for u,w in gl(n):
  if rounding:
   t=u*pi/2;x=f*(1-cos(t));g=f*(1-sin(t));ds=f*pi/2*w;dx=ds*sin(t)
  else:x=u*f;g=f-x;dx=w*f;ds=dx*sqrt(2)
  a=sqrt(L*L-x*x);b=sqrt(H*H-x*x)
  W=b-a
  q=W*g*dx
  v+=q;mx+=q*x;my+=q*(r-(a+b)/2);mz+=q*(s-g)/2
  area+=g*(L/a+H/b)*dx+W*(dx-ds)
 return v,area,mx,my,mz
def rim(r,s,f,rounding,n):
 # Parametrize the outside torus at azimuth u and profile angle p.
 # Integrate x-directed flux for volume and moments on the replaced
 # panel and on the new finish. The x=0 cap contributes only area.
 a=s/2;h=a-f
 v=mx=my=0.;area=pi*a*a
 dp=tau/(2*n)
 for j in range(2*n):
  p=dp*(j+.5);c=cos(p);z=sin(p)
  rho=r+a*c
  if rounding:
   rc=r+h*c
   u=asin(f/rc)
   u1=h*z*tan(u)/rc
   Y=-rc*cos(u);Z=h*z
   Y1=h*z/cos(u);Z1=h*c
   cy=-c*cos(u);cz=z
   cy1=z*cos(u)+c*sin(u)*u1
   az=(cy*c-cz*cy1)/(cy*cy+cz*cz)
   q=hypot(cy,cz);cy/=q;cz/=q
   end=acos(-c*sin(u))
  else:
   # Equal setbacks on the plane and on the wall, joined by rulings.
   u=f/rho;u1=u*a*z/rho
   Y=-r-h*c;Z=h*z;Y1=h*z;Z1=h*c
   dx=rho*sin(u);dy=-rho*cos(u)-Y;dz=a*z-Z
   dx1=-a*z*sin(u)+rho*cos(u)*u1
   dy1=a*z*cos(u)+rho*sin(u)*u1-Y1;dz1=a*c-Z1
  area+=Y*Z1*dp
  for t,w in gl(n):
   b=t*u
   x=rho*sin(b);y=r-rho*cos(b)
   dS=a*rho*u*w*dp
   dv=x*c*sin(b)*dS
   area+=dS;v+=dv;mx+=dv*x/2;my+=dv*y
   if rounding:
    # Sphere centre at (f,R+Y,Z). Rotate the outward normal
    # from -X to the torus normal in its normal plane.
    b=t*end;sb=sin(b);cb=cos(b)
    x=f*(1-cb);y=r+Y+f*sb*cy
    dS=f*end*(hypot(Y1,Z1)-f*sb*az)*w*dp
    dv=-x*cb*dS
   else:
    x=t*dx;y=r+Y+t*dy
    Xp=t*dx1;Yp=Y1+t*dy1;Zp=Z1+t*dz1
    nx=dy*Zp-dz*Yp;ny=dz*Xp-dx*Zp;nz=dx*Yp-dy*Xp
    dS=hypot(nx,ny,nz)*w*dp
    dv=x*nx*w*dp
   v-=dv;mx-=dv*x/2;my-=dv*y;area-=dS
 return v,area,mx,my,0.
@lru_cache(None)
def removed(r,s,p,f,op,n):
 if p in ('round','tube'):return rim(r,s,f,op=='fillet',n)
 return rect(r,s,p,f,op=='fillet',n)
def truth(row,n):
 r=float(row['r']);s=r*float(row['size']);f=float(row['f'])
 dv,da,x,y,z=removed(r,s,row['shape'],f,row['type'],n)
 V,A,X,Y,Z=[float(row[k])for k in ['volume','area','x','y','z']]
 return V-dv,A-da,(V*X-x)/(V-dv),(V*Y-y)/(V-dv),(V*Z-z)/(V-dv)
