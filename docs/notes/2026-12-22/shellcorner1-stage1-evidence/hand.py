from math import pi,sqrt,asin
def disk(r,x):
 x=min(r,max(-r,x))
 return (x*sqrt(max(0,r*r-x*x))+r*r*asin(x/r))/2
def integral(f,a,b,eps=1e-10):
 def step(x,y,l,m,r,e,d):
  h=(y-x)/4
  u,v=f(x+h),f(y-h)
  a=h*(l+4*u+2*m+4*v+r)/3
  error=a-2*h*(l+4*m+r)/3
  if d==0 or abs(error)<15*e:return a+error/15
  c=(x+y)/2
  return step(x,c,l,u,m,e/2,d-1)+step(c,y,m,v,r,e/2,d-1)
 return step(a,b,f(a),f((a+b)/2),f(b),eps,26)
def hand(key):
 code,wall,n=key.split('-')
 t,n=float(wall),int(n)
 h=10-(2-n)*t
 name,a=code
 if name=='C':
  def half(r):
   return disk(r,r)+disk(r,9)
  stock=40*half(15)
  m=stock-4*h*half(15-t)
  u=.6*t
  return stock,m,m-4*h*(12*u-disk(t,u)-disk(15-t,u-9)-disk(15-t,9))
 A,P,c={'L':(1200,160,1),'T':(1600,200,2),'U':(2000,240,2),'S':(2400,240,2),'X':(2000,240,4),'P':(400,80,0),'N':(820,176,4)}[name]
 def area(q):
  B=A-P*q+4*q*q if name!='N' else 2*(20-2*q)**2+(10+2*q)*max(0,2-2*q)
  if a=='R': B-=(1-pi/4)*(6-q)**2
  if a=='E': B+=2*q*(10-q)+pi/2*(10-q)**2
  return B
 stock=10*area(0)
 sharp=roll=area(t)
 d=min(t,1) if name=='N' else t
 roll+=c*(t*d-disk(t,d))
 if a in 'FHJ':
  stock-=10*pi
  x,y=(7,7) if name=='N' and t==2 else (10,10)
  if a!='F': x,y=19-t*(.6 if a=='H' else 1.6),9 if name=='N' else 20
  r=1+t
  def cover(rolling):
   def section(u,zone):
    g=sqrt(max(0,r*r-(u-x)**2))
    lo,hi=t,20-t if name=='N' else 40-t
    if zone:
     z=sqrt(max(0,t*t-(20-u)**2)) if rolling and zone==1 else t
     if name=='N': lo,hi=9+z,11-z
     else: lo=20+z
    return max(0,min(y+g,hi)-max(y-g,lo))
   cuts=sorted({t,20-t,20,30,max(t,x-r),x,x+r,20-sqrt(max(0,t*t-1))})
   return sum(integral(lambda u:section(u,zone),l,h) for l,h in zip(cuts,cuts[1:]) if l>=t for zone in [0 if h<=20-t else 1 if h<=20 else 2])
  sharp-=cover(False)
  roll-=cover(True)
 if a=='B':
  R=5.05
  stock+=pi*R**2*8
  h=10-t*(1+(n<2))
  v=pi*(R-t)**2*(8+t*(n>0))
  return stock,stock-h*sharp-v,stock-h*roll-v-pi*((R**2+2*t*t/3)*t-R*pi*t*t/2-(R-t)**2*t)
 return stock,stock-sharp*h,stock-roll*h
if __name__=='__main__':
 for k in ['N_-2-1','NF-2-1','C_-2-1','LB-2-1','LF-2-1','LH-2-1','LJ-2-1','PB-2-1']:
  print(k,hand(k))
