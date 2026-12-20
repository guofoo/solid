from math import *
import hand
sq=sqrt(2);q=2-sq
def bevelparam(a):
 return (1/sin(a/2)-1)/cos(a/2)
def truth(k,t,c,n,leg=False):
 # extrusion section removed at convex corner
 h=40.;d=h-(2-n)*t
 a=pi/2;rounding=k.endswith('R');kind=k.rstrip('R')
 if kind=='wedge':a=atan(1.5)
 if kind=='cone':a+=atan(1/6)
 if kind in ('wedge','cone') and not rounding and not leg:c/=tan(a/2)
 if kind in ('edge','wedge','oct','concave','T','L'):
  def sect(u):
   x=80-2*u;y=60-2*u
   if kind in ('T','L'):
    w=max(c-2*u,0)
    return (40-2*u)*y+40*w,2*(40-2*u+y)+(80 if w else 0)
   if kind=='concave':return x*y-40*30+(1-pi/4)*(c+u)**2,2*(x+y)-(2-pi/2)*(c+u)
   if kind=='wedge':
    g=1-u*(40+hypot(40,60))/2400
    A,L=2400*g*g,(80+2*hypot(40,60))*g
   else:A,L=x*y,2*(x+y)
   if rounding:
    r=max(c-u,0);loss=1/tan(a/2)-(pi-a)/2
    return A-loss*r*r,L-2*loss*r
   count=4 if kind=='oct' else 1
   b=max(0,c-u*bevelparam(a))
   return A-count*b*b*sin(a)/2,L-count*2*b*(1-sin(a/2))
  A,L=sect(0);B,M=sect(t)
  return A*h-B*d,L*h+M*d+2*A+(2-2*n)*B
 if kind=='draft':
  def sect(u):
   b=c/40;g=hypot(1,b);l=40-u*(2-n);x=80-2*u*g;y=60-2*u*g
   return l*(x*y-(x+y)*b*l+4*b*b*l*l/3),2*g*l*(x+y-2*b*l),x*y,(x-2*b*l)*(y-2*b*l)
  A,L,x,y=sect(0);B,M,X,Y=sect(t)
  return A-B,L+M+x-X+y+(3-2*n)*Y
 if kind=='top':
  if n==2:
   if rounding:
    if c<=t:return None
    v,a=truth(k,t,c,1);x=80-2*t;l=60-c
    return v-x*t*l,a-2*(x-t)*l
   # z+ open: subtract front aperture and integrate changed width over height
   def topsec(u):
    x,z,h=80-2*u,40-u,60-u
    b=max(c-q*u,0);B=c+(1-q)*u
    V=A=0.
    for lo,hi in [(0,b),(b,B),(B,h)]:
     for m in [-1,1]:
      depth=(lo+hi)/2+m*(hi-lo)/(2*sqrt(3));w=x-2*max(0,b-depth);d=z-max(0,b-depth)-max(0,B-depth)
      V+=w*d*(hi-lo)/2
      A+=((2*d+w)*(sq if depth<b else 1)+w*(sq if depth<B else -1))*(hi-lo)/2
    return V,A+(x-2*b)*(z-b-B),x*z
   V,A,X=topsec(0);v,a,x=topsec(t)
   return V-v,A+2*80*(60-c)+a+X-x
  def sect(u):
   x,y,z=80-2*u,40-2*u,60-u
   b=max(0,c-u*(1 if rounding else q))
   # top cross sections with inset f at each side
   if rounding:
    I=b*b*(1-pi/4);J=b**3*(5/3-pi/2);S=pi*b/2;F=b*b*(pi/2-1)
   else:I=b*b/2;J=b**3/3;S=b*sq;F=sq*I
   return x*y*z-2*(x+y)*I+4*J,2*(x+y)*(z-b+S)-8*F+(x-2*b)*(y-2*b),x*y
  A,L,x=sect(0);B,M,X=sect(t)
  return A-B,L+M+x-X
 if kind in ['cyl','cone','rev','boss']:
  if rounding and n==2:
   if c<=t:return None
   v,a=truth(k,t,c,1);r=30-c
   return v-pi*r*r*t,a+2*pi*r*(t-r)
  def sect(u):
   top=30-u*(2-n);bottom=-30 if kind!='boss' else -10-u
   b=1/6 if kind=='cone' else 0
   g=hypot(1,b);r=30 if not b else 20
   r0=r+(30-bottom)*b-u*g;r1=r+(30-top)*b-u*g
   if rounding:
    z=max(c-u,0);p=r1-z;seg=z
    v=pi*(z*p*p+pi*p*z*z/2+2*z**3/3);s=2*pi*z*(pi*p/2+z)
   else:
    z=max(0,c-u*bevelparam(a)) if n==1 else c+u*(1/sin(a/2)-g) # corrected below
    if n==2:z=c+u*(1/cos(a/2)-g)
    p=r1-z;seg=z/g
    if kind=="rev" and p<8+u:
     top-=8+u-p;seg-=8+u-p;z-=8+u-p;p=8+u
    v=pi*seg*(p*p+(r1+seg*b)**2+p*(r1+seg*b))/3;s=pi*(r1+seg*b+p)*2*z*sin(a/2)
   r2=r1+seg*b;l=top-seg-bottom
   v+=pi*l*(r0*r0+r0*r2+r2*r2)/3;s+=pi*(r0+r2)*l*g
   base=pi*r0*r0;cap=pi*p*p
   if kind=='rev':
    hole=8+u;v-=pi*hole*hole*(top-bottom);s+=2*pi*hole*(top-bottom);base-=pi*hole**2;cap-=pi*hole**2
   if kind=='boss':
    if u:
     v+=pi*((30**2+2*u*u/3)*u-30*pi*u*u/2-(30-u)**2*u)
     s+=2*pi*u*(30*pi/2-u)-2*pi*(30-u)*u-pi*(30**2-(30-u)**2)
    side=120-2*u;v+=side**2*(20-u);s+=side**2-base+4*side*(20-u);base=side**2
   return v,s,base,cap
  A,L,x,y=sect(0);B,M,X,Y=sect(t)
  return A-B,L+M+x-X+y+(3-2*n)*Y
