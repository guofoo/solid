from math import *
def lens(R,r,d):
 if d>=R+r:return 0.
 if d<=abs(R-r):return pi*min(R,r)**2
 x=(d*d+R*R-r*r)/(2*d)
 def cap(r,x):
  h=sqrt(max(0,(r-x)*(r+x)))
  return r*r*atan2(h,x)-x*h
 return cap(R,x)+cap(r,d-x)
