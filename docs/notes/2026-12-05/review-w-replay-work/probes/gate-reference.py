from math import *
from pathlib import Path
def simpson(f,a,b,n):return (b-a)/(3*n)*(f(a)+f(b)+sum((4 if j%2 else 2)*f(a+(b-a)*j/n) for j in range(1,n)))
def flange(n):
 # Add two 20x20 tabs per horizontal slice. Both x=45 edges lie entirely inside the disk.
 def layer(r):
  overlap=10*sqrt(r*r-100)+r*r*asin(10/r)-900
  return pi*(r*r-8*25)+800-2*overlap
 return 8*layer(50)+simpson(layer,48,50,n)
def pb2(n):
 base=70*(120*12+60*33+pi*30**2/2-pi*20**2)
 fillets_ribs=2*((1-pi/4)*9*(70-8)+20**2/2*8)
 slots=2*12*(110+pi*5.5**2)
 drill=4*9*simpson(lambda t:cos(t)**2*(sqrt(900-9*sin(t)**2)-sqrt(400-9*sin(t)**2)),0,pi/2,n)
 chamfers=2*pi*(20+1/3)
 return base+fillets_ribs-slots-drill-chamfers
for n in [128,1024,8192]:print(n,'flange',flange(n),'pb2',pb2(n))
