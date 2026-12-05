from oracles import G,nodes
from parts import eint,chord
from math import *
n=nodes(80)
def calc(R,ri,length,pitch):
 vals=[]
 v=pi*((R*R-ri**2)*8+(18**2-ri**2)*(length-8));vals.append(v)
 v+=G(lambda t:2*pi*(20-2*sin(t))*2*(1-cos(t))*2*cos(t),0,pi/2,n);vals.append(v)
 v-=3*pi*max(0,13.5**2-ri**2);vals.append(v)
 v-=8*pi*3.3**2;vals.append(v);v-=5*8*pi*3.3**2;vals.append(v)
 notch=G(lambda x:max(0,min(40,sqrt(R*R-x*x))-29),-5,5,n)
 r=3.3;dis=29-pitch;h=sqrt(r*r-dis*dis);over=r*r*acos(dis/r)-dis*h
 v-=8*(notch-over);vals.append(v)
 common=(eint(18,1.5)[2]-eint(ri,1.5)[2])/2
 check=(chord(18,1.5)-chord(ri,1.5))/2
 v-=common;vals.append(v);v-=2*pi*(ri+1/3);vals.append(v)
 return vals,common,check
for args in [(35,12,38,27),(40,14,48,31)]:print(args,calc(*args))
