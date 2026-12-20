from pathlib import Path
import csv
out=csv.writer(open('openings.tsv','w'),delimiter='\t')
out.writerow('file topArea xMinInside xMaxInside zSmallestPositive'.split())
for p in sorted(Path().glob('head-proof-*.tri')):
 print('BEGIN',p,flush=True)
 vs=[];area=0
 for r in open(p):
    k,*v=r.split()
    if k=='v':vs.append(tuple(map(float,v)))
    else:
        a,b,c=[vs[int(i)] for i in v]
        if a[2]==b[2]==c[2]==25:
            area+=((b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]))/2
 q=[a for a,b,c in vs if c==25 and abs(abs(b)-9)<.00001]
 out.writerow([str(p),area,min(q,default=None),max(q,default=None),min(c for a,b,c in vs if c>.0001)])
