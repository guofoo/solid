from decimal import *
from math import cos,pi as starter
from pathlib import Path
import json
getcontext().prec=76;D=Decimal
def atan(x):
 s=0;t=x
 for j in range(110):s+=t/(2*j+1);t*=-x*x
 return s
pi=16*atan(D(1)/5)-4*atan(D(1)/239)
def gauss(n,f):
 out=0
 for j in range(1,n+1):
  x=D.from_float(cos(starter*(j-.25)/(n+.5)))
  for it in range(20):
   p0,p=1,x
   for k in range(2,n+1):p0,p=p,((2*k-1)*x*p-(k-1)*p0)/k
   slope=n*(p0-x*p)/(1-x*x);change=p/slope;x-=change
   if abs(change)<D('1e-72'):break
  out+=f((1+x)/2)/((1-x*x)*slope**2)
 return out
r=Path(__file__).resolve().parents[1]
for row in json.loads((r/'cusp.json').read_text()):
 name,_,_,rho=row;rr=D('2.7');factor=2 if 'mirror' in name else 4
 for n in [32,64]:
  both=gauss(n,lambda t:16*rr**2*(1-t*t)**2/(1+t*t)**3*(100-(2*rr*t/(1+t*t))**2).sqrt())
  volume=factor*(4000*pi-both)
  print(name,n,'V',volume,'mass-nominal',volume*D(str(rho))/1000,'mass-binary-density',volume*D.from_float(rho)/1000)
