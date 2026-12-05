"""Review R replay, step 3: two bores just above BORE_SEPARATION_MM, Linear and Circular, against the closed form."""
import sys
from part4 import *
from math import asin, sqrt, pi, degrees
def union2(r,d): return pi*r*r+2*r*r*asin(d/(2*r))+(d/2)*sqrt(4*r*r-d*d)
T=100.; PLATE=300*T*300
for r in (1,5,25,50):
    for d in (1.6e-4,3e-4,5e-4,1e-3,2e-3):
        base=[box(1,'Plate',300,T,300,(0,0,0)),H(2,1,(0,T/2,0),2.*r,None)]
        case(f's3-r{r}-d{d:g}-lin',base+[lin(3,2,d,2)],PLATE-T*union2(r,d),'2 of 2')
        th=degrees(2*asin(d/200.))
        case(f's3-r{r}-d{d:g}-circ',base+[circ(3,2,(-100.,0.,0.),th,2)],PLATE-T*union2(r,d),'2 of 2')
if __name__=='__main__':
    print('one bore volumes', {r: PLATE-T*pi*r*r for r in (1,5,25,50)})
    for t in (sys.argv[1:] or [k for k in cases if k.startswith('s3-')]): wrap(run,t)
