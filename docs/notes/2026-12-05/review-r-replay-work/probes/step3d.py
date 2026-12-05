"""Review R replay, step 3: a repeater of a repeater whose copy lands 1e-4 from a drill of the row it repeats."""
import sys
from step3 import *
base=[box(1,'Plate',300,T,300,(0,0,0)),H(2,1,(0,T/2,0),4.,None),lin(3,2,10,2)]
case('s3d-nested-close',base+[lin(4,3,10.0001,2)],PLATE-T*(3*4*pi+(union2(2,1e-4)-4*pi)),'3 or 4 bores: one copy 1e-4 from another')
case('s3d-two-holes-close',[box(1,'Plate',300,T,300,(0,0,0)),H(2,1,(0,T/2,0),4.,None),H(3,2,(1e-4,T/2,0),4.,None)],PLATE-T*union2(2,1e-4),'two Holes, not a row')
if __name__=='__main__':
    for t in (sys.argv[1:] or [k for k in cases if k.startswith('s3d-')]): wrap(run,t)
