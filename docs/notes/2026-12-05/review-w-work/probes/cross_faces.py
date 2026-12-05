from oracles import G,nodes
from math import *
for d in [1e-5,.001,0]:
 n=nodes(96);a=4;b=3
 # Area removed from the X bore and Y bore by their common volume.
 ax=2*pi*a*40-4*a*b*b*G(lambda u:cos(u)**2/sqrt(a*a-(d+b*sin(u))**2),-pi/2,pi/2,n)
 ay=2*pi*b*30-4*b*G(lambda u:sqrt(a*a-(d+b*sin(u))**2),-pi/2,pi/2,n)
 A=8000-2*pi*(a*a+b*b)+ax+ay
 print(d,'X area',ax,'X flux',-a*ax/3,'Y face areas',ay/2,'total',A)
