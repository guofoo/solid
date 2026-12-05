from pathlib import Path
from math import *
from oracles import nodes,G
from parts import eint,chord
o=Path(__file__).resolve().parents[1]
def stages(L,a,xlo,step,N):
 b=6;r=2.5;values={};values[2]=L*40*30;values[3]=values[2]-L*pi*a*a
 if a==b:overlap=16*b**3/3
 else:
  m=(b/a)**2;w=1;K=[1];E=[1]
  for j in range(1,400):
   w*=((2*j-1)/(2*j))**2*m; K.append(w);E.append(-w/(2*j-1))
  overlap=(8*a/3)*(pi/2)*((a*a+b*b)*fsum(E)-(a*a-b*b)*fsum(K))
 assert abs(overlap-chord(a,b))<3e-10,(overlap,chord(a,b))
 values[4]=values[3]-40*pi*b*b+overlap;values[7]=values[4]-720
 def drill(xc):
  # Integrate the circular footprint, splitting at the pocket walls
  # and the points where the existing bore rises above the drill's blind bottom.
  cuts=[-pi/2,pi/2]
  for edge in [xlo,xlo+20,-sqrt(11),sqrt(11)]:
   if abs(edge-xc)<r:cuts.append(asin((edge-xc)/r))
  cuts.sort()
  def strip(t):
   x=xc+r*sin(t)
   prior_top=3 if xlo<x<xlo+20 else 0
   prior_bottom=max(0,sqrt(max(0,36-x*x))-5)
   return 2*(r*cos(t))**2*(10-prior_top-prior_bottom)
  return sum(G(strip,lo,hi,N) for lo,hi in zip(cuts,cuts[1:]))
 values[8]=values[7]-drill(26);values[9]=values[7]-sum(drill(26+step*i) for i in range(4))
 one=pi*(3.3**2*23.5+5.5**2*6.5)
 for id,n in [(10,1),(12,2),(11,3),(13,4)]:values[id]=values[9]-n*one
 values[14]=values[13]-4*2**2/2*30
 return values
for n,L,r,x,dx in [('block-built',60,6,-26,-14),('block-changed',70,7,-16,-12)]:
 v=stages(L,r,x,dx,nodes(64));w=stages(L,r,x,dx,nodes(32));assert max(abs(v[k]-w[k]) for k in v)<1e-10
 for i in v:print(n,i,format(v[i],'.12f'))
