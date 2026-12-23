import math
def section(t,k):
 a=7/40;b=3.5/40
 u=math.hypot(1,a);w=math.hypot(1,b)
 def vol(s):
  A=lambda y:4*(8+a*y-s*u)*(4+b*y-s*w)
  return (40-s)*(A(s)+4*A((s+40)/2)+A(40))/6
 return (30-2*t*u)*k,(15-2*t*w)*k,(vol(0)-vol(t))*k**3
for k in [1,2]:
 for t in [1.1,1.6]:
  print(k,t,*section(t,k))
