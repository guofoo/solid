from math import *
for degrees in [1e-6,1e-5,0.001]:
 t=radians(degrees); shift=tan(t)/6
 base=[0,1/12,5/12,7/12,11/12]
 top=[0]+[x+shift for x in base[1:]]
 def point(f,w,angle):
  p=w*(6*f-tan(angle))
  if p<w/2:x,y=w,p
  elif p<2.5*w:x,y=1.5*w-p,w/2
  elif p<3.5*w:x,y=-w,3*w-p
  elif p<5.5*w:x,y=p-4.5*w,-w/2
  else:x,y=w,p-6*w
  return complex(x,y)*complex(cos(angle),sin(angle))
 for mode,points in [('both',sorted(set(base+top))),('merged',base if shift<1e-7 else sorted(set(base+top)))]:
  def area(u):
   p=[point(x,16,0)*(1-u)+point(x,30,t)*u for x in points]
   return sum((a.conjugate()*b).imag for a,b in zip(p,p[1:]+p[:1]))/2
  print(degrees,mode,area(0),area(.5),area(1),80/6*(area(0)+4*area(.5)+area(1)), 'corner matched',80/3*(512+960*cos(t)+1800))
