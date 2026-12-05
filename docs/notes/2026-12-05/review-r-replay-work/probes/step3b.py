"""Review R replay, step 3, a step further: the same two bores off the origin, spaced along Z."""
import sys
from step3 import *
O=(1000.5,0.,-700.25)
for r in (5,50):
    for d in (1.6e-4,3e-4,5e-4):
        base=[box(1,'Plate',300,T,300,O),H(2,1,(O[0]+3.3,T/2,O[2]-7.7),2.*r,None)]
        case(f's3b-r{r}-d{d:g}-linz',base+[lin(3,2,d,2,axis='z')],PLATE-T*union2(r,d),'2 of 2')
        th=degrees(2*asin(d/(2*37.)))
        case(f's3b-r{r}-d{d:g}-circ',base+[circ(3,2,(O[0]+3.3-37.,0.,O[2]-7.7),th,2)],PLATE-T*union2(r,d),'2 of 2')
if __name__=='__main__':
    for t in (sys.argv[1:] or [k for k in cases if k.startswith('s3b-')]): wrap(run,t)
