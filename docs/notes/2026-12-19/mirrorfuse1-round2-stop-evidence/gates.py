"""N-579 preflight on the two N-554 sweeps. No inference of new m3 messages."""
import csv,collections,sys
from pathlib import Path
folder=Path(__file__).resolve().parent
root=folder.parent
def table(n):
    with (root/('stage2_'+n+'.tsv')).open() as f:
        yield from csv.DictReader(f,delimiter='\t')
def logged(which):
    rows={}
    for l in (root/'r6'/(which+'.log')).open():
        if l.startswith('CELL\t'):
            p=l.rstrip('\n').split('\t')
            k=tuple(p[1:4])
            assert len(p)==20 and k not in rows
            rows[k]=p
    assert len(rows)==34760
    return rows
base=logged('head')
capture=logged('click')
totals=collections.Counter()
changed=collections.Counter()
others=collections.Counter()
classes=collections.Counter()
failed=[]
cases=set()
for a,b in zip(table('footprint'),table('click')):
    assert a['file']==b['file'] and a['before']==b['before']
    classes[a['source']]+=1
    if a['source']!='class':
        assert b['bytes_changed']=='False' and b['result']=='unchanged'
        continue
    k=(a['case'],a['row'],a['state'])
    before=a['before']
    x,y=base[k],capture[k]
    assert (a['geometry'],a['model_reason'])==(x[15],x[19])
    assert (b['geometry'],b['reason'])==(y[15],y[19])
    if before not in ('right','true'):
        others[before,b['combined']]+=1
        continue
    totals[before]+=1
    # Report every difference at the precision of the original tables.
    if x[15]!=y[15]: changed['body']+=1
    if x[19]!=y[19]: changed['words']+=1
    if (x[15],x[19])==(y[15],y[19]): continue
    assert b['joined']=='True' and b['number']=='1' and b['intended']=='True'
    assert y[16]=='true' and x[16]=='false' and b['combined']==b['result']
    assert before==b['result']=='true'
    cases.add((k[0],k[1],x[4]))
    failed.append([*k,x[4],a['file'],a['standing'],a['click'],b['contributors'],before,b['result'],x[15],y[15],x[19],y[19]])
assert classes=={'class':34760,'tracked':1345,'demo fixture':3}
with (folder/'gate1_changes.tsv').open('w') as out:
    w=csv.writer(out,delimiter='\t',lineterminator='\n')
    w.writerow('case row state action file standing click contributors before after body_before body_after sentence_before sentence_after'.split())
    w.writerows(failed)
print('Input inventory',classes)
print('Gate 1',totals,changed,'states',len(failed),'distinct edits',len(cases))
for i in [1,2,3,5]:print(i,collections.Counter(r[i] for r in failed))
print('Gate 2: no implementation run')
print('Gate 3: target only',others)
sys.exit(1 if failed else 0)
