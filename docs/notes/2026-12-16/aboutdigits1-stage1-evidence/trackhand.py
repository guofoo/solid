from math import *
def simp(f,lo,hi,n):
 h=(hi-lo)/n
 return h/3*(f(lo)+f(hi)+sum((4 if i%2 else 2)*f(lo+i*h) for i in range(1,n)))
for cone in [False,True]:
 r=10 if cone else 15;a=.25 if cone else 0
 def sag(z,y):
  k=2*(r*hypot(1,a)-a*y)
  return 2*z*z/(k+sqrt(k*k-4*(1-a*a)*z*z))
 def strip(t):
  h=4*cos(t);return h*h*simp(lambda u:sag(4*sin(t),h*u),-1,1,128)
 vol=40*pi*(325/3 if cone else 225)
 take=48*pi-simp(strip,-pi/2,pi/2,256)
 print('cone' if cone else 'cylinder',vol,take,vol-take,vol-2*take,vol-4*take)
print('channel',(60*3+2*37*3+18-4.5*pi)*200-48*(84+9*pi))
for t in (.0002,.002):print('pad',t,48000+64*t-24*pi)
def covered(x,r,xs):
 return 2*sqrt(max(0,r*r-min((x-u)**2 for u in xs)))
for t in (0,1):
 xs=[20+t,7+t,6-t,13,26]
 for omit in [True,False]:
  if omit:xs=[x for x in xs if x>5]
  def layer(r):
   return 2*sum(simp(lambda x:covered(x,r,xs),5+j,6+j,2048) for j in range(25))
  print('chained',xs,63200-layer(2)*(5-t)-t*layer(3))
