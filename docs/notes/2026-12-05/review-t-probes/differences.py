from pathlib import Path
from collections import Counter
from math import dist
import sys
base=Path(__file__).resolve().parents[1]
def compare(listing,a,b):
    names=(base/listing/'files').read_text().splitlines()
    counters=Counter()
    for i,name in enumerate(names):
        key=f'{i:03}'
        pa,pb=base/a/(key+'.txt'),base/b/(key+'.txt')
        if not pa.exists() or not pb.exists(): counters['pending']+=1;continue
        def read(f):
            rows={}
            for row in f.read_text().splitlines():
                fields=row.split()
                n={'P':3,'R':3,'V':2,'STATE':2,'VERROR':2}.get(fields[0],1)
                rows[tuple(fields[:n])]=fields[n:]
            return rows
        aa,bb=read(pa),read(pb);findings=[];movements=[];radii=[]
        for k in sorted(aa.keys()|bb.keys()):
            x,y=aa.get(k),bb.get(k)
            counters[k[0]]+=1
            if x==y: continue
            if k[0] in ['P','R'] and x and y:
                delta=dist([float(t) for t in x],[float(t) for t in y])
                if delta<=1.e-9:continue
                (movements if k[0]=='P' else radii).append((delta,k))
            elif k[0]=='V' and x and y and x[1:]==y[1:] and abs(float(x[0])-float(y[0]))<=1e-9:continue
            else:findings.append(f'{" ".join(k)} {x} -> {y}')
        for title,changes in [('points',movements),('radii',radii)]:
            if changes:
                delta,k=max(changes);findings.append(f'{len(changes)} {title} differ, max {delta:.12g} mm @ {" ".join(k)}');counters['changed_'+title]+=len(changes)
        sa,sb=pa.with_suffix('.solid'),pb.with_suffix('.solid')
        if sa.exists() and sb.exists():
            counters['saved']+=1
            if sa.read_bytes()!=sb.read_bytes():findings.append('no-edit saved bytes differ');counters['bytes_diff']+=1
        elif sa.exists()!=sb.exists():findings.append('save only on one build')
        if findings:
            counters['different']+=1;print(name+' | '+' | '.join(findings))
        else:counters['same']+=1
    print('TOTAL',len(names),dict(counters))
if __name__=='__main__':compare(*sys.argv[1:])
