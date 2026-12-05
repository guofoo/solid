"""Review R second replay: F2, the names of turned copies left out."""
import sys
from replay6 import *
from math import radians
P=lambda: box(1,'Plate',300,100,300,(0,0,0))
ONEB=9e6-100*pi*25
for tag,ang,r in (('f2-0.001deg-r5',0.001,5.),('f2-0.0004deg-r5',0.0004,5.),('f2-0.0005deg-r5',0.0005,5.)):
    case(tag,[P(),H(2,1,(0,50,0),10.,None),circ(3,2,(-r,0.,0.),ang,2)],ONEB,f'1 of 2; chord {2*r*sin(radians(ang)/2):.9f}')
case('f2-720-3',[P(),H(2,1,(0,50,0),10.,None),circ(3,2,(-5.,0.,0.),720.,3)],ONEB,'copies at 360 and 720 coincide with the seed')
case('f2-full-1e-4',[P(),H(2,1,(0,50,0),10.,None),circ(3,2,(-100.,0.,0.),360.,2)],ONEB-100*pi*25,'2 of 2 (180 apart)')
if __name__=='__main__':
    for t in (sys.argv[1:] or [k for k in cases if k.startswith('f2-')]): wrap(run,t)
