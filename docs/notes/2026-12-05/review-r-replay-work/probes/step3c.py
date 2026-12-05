"""Review R replay, step 3, below the constant: what main builds where the branch leaves a copy out."""
import sys
from step3 import *
for r in (1,5,50):
    for d in (1e-4,5e-5):
        base=[box(1,'Plate',300,T,300,(0,0,0)),H(2,1,(0,T/2,0),2.*r,None)]
        case(f's3c-r{r}-d{d:g}-lin',base+[lin(3,2,d,2)],PLATE-T*union2(r,d),'2 of 2 if both are built')
if __name__=='__main__':
    for t in (sys.argv[1:] or [k for k in cases if k.startswith('s3c-')]): wrap(run,t)
