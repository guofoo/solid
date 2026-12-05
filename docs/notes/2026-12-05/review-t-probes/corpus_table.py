from pathlib import Path
from collections import Counter
from math import dist
import ast
out=Path(__file__).resolve().parents[1]
names=(out/'inputs/files').read_text().splitlines()
trees=['main','branch']
setkeys={}
for tree in trees:
    groups=out/(tree+'-bodies')/'groups'
    setkeys[tree]={tuple(k) for g in groups.read_text().splitlines() for k in ast.literal_eval(g)}
assert setkeys['main']==setkeys['branch']
counts=Counter()
def values(tree,i,id):
    p=out/(tree+'-bodies')/f'{i:03}-{id}.txt'
    q=out/(tree+'-results')/f'{i:03}.txt'
    value=p.read_text() if p.exists() else ''
    if not value and q.exists():
        for line in q.read_text().splitlines():
            fields=line.split(' ',2)
            if fields[:2] in (['V',str(id)],['VERROR',str(id)]):value=fields[0]+' '+fields[2];break
    if value.startswith('VERROR'):
        f=out/(tree+'-recovered')/p.name
        return (value,f.read_text() if f.exists() else '?')
    return (value or '?',value or '?')
def withintol(a,b):
    if a==b:return True
    aa,bb=a.split(),b.split()
    return len(aa)>1 and len(bb)>1 and aa[0]==bb[0]=='V' and aa[2:]==bb[2:] and abs(float(aa[1])-float(bb[1]))<=1e-9
def geom(tree,i):
    stem=out/(tree+'-geometry')/f'{i:03}'
    rows={}
    for ln in stem.with_suffix('.txt').read_text().splitlines():
        a=ln.split();n={'P':3,'R':3,'STATE':2}.get(a[0],1)
        rows[tuple(a[:n])]=a[n:]
    return rows,stem.with_suffix('.solid').read_bytes()
report=['file\tsketches\tpoints\tdof/redundancy\tchanged points\tmax point delta mm\tsave\tvisible roots and final displayed volumes (mm³), main | trim2\tstatus']
detail=['file\tid\tmain first build\ttrim2 first build\tmain displayed\ttrim2 displayed']
for i,name in enumerate(names):
    a,x=geom('main',i);b,y=geom('branch',i)
    assert a.keys()==b.keys()
    moved=[dist(list(map(float,a[k])),list(map(float,b[k]))) for k in a if k[0]=='P']
    states=[(k,a[k],b[k]) for k in a if k[0]=='STATE']
    meta=all(v==w for _,v,w in states)
    r=any(abs(float(a[k][0])-float(b[k][0]))>1e-9 for k in a if k[0]=='R')
    bodies=[];pending=False
    differs=x!=y or r or not meta or any(v>1e-9 for v in moved) or a[('NOTES',)]!=b[('NOTES',)]
    for j,id in sorted(setkeys['main']):
        if i!=j:continue
        av,am=values('main',i,id);bv,bm=values('branch',i,id)
        detail.append('\t'.join([name,str(id),av,bv,am,bm]))
        bodies.append(f'{id}: {am} | {bm}')
        if '?' in [av,bv,am,bm]:counts['pending roots']+=1;pending=True
        else:
            counts['compared roots']+=1
            counts['recovered roots']+=int(av.startswith('VERROR') or bv.startswith('VERROR'))
            counts['visible meshes']+=int(am.startswith('V ') and bm.startswith('V '))
            counts['no body both']+=int(am.startswith('NO_BODY') and bm.startswith('NO_BODY'))
            if not withintol(av,bv) or not withintol(am,bm):counts['different roots']+=1;differs=True
    result='DIFF' if differs else ('PENDING' if pending else 'same')
    counts[result]+=1
    if result=='DIFF':print(name, result)
    report.append('\t'.join(map(str,[name,len(states),len(moved),'same' if meta else 'DIFF',sum(v>1e-9 for v in moved),f'{max(moved,default=0):.13g}','same' if x==y else 'DIFF','; '.join(bodies) or 'none',result])))
(out/'corpus-comparison.tsv').write_text('\n'.join(report)+'\n')
(out/'body-comparison.tsv').write_text('\n'.join(detail)+'\n')
print(dict(counts))

