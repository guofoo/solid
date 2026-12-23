import csv,os,collections as co,re
from decimal import Decimal as D,getcontext
from pathlib import Path
getcontext().prec=45
P=Path(os.environ['P'])
def read(n):
    with (P/('m-'+n+'.tsv')).open() as f:return list(csv.reader(f,delimiter='\t'))
def dump(n,rows):
    with (P/('m-'+n+'.tsv')).open('w') as f:csv.writer(f,delimiter='\t',lineterminator='\n').writerows(rows)
# Pair the two pre-existing tables by their generating loops.
def truth(group,name,num):
    if name.endswith('flat_stocks_by_wall_bevel_and_openings'):
        i=num-1+(30 if group=='model' else 0)
        kind=['L','T'][i//336-11]
        assert (i%336)//112==1 and (i%112)//28==2
        c=2*[.2,.4,.5,.55,.58,.59,.6,.7,.8,1.,1.2,1.5,2.,3.][i%28//2]
        assert c<=4.
        return ['no cavity','no cavity',f'{kind} scale .1 t2 c{c} open{i%2+1}']
    if 'at_the_edge' in name:
        g=D(name.split('_scale_')[1])
        step=12 if '_exact_' in name and g<D(1e4) else 24
        i=num-1-14*72
        n=i//(3*step)+1
        t=D(['0.05','0.5','5'][i//step%3])
    elif 'flat_shells_at_every_scale' in name:
        i=num-1-14*360
        n=i//360+1
        g=D([1,10,100,1000,1e4,1e5,1e6,5e6,1e7,5e7][i//9%10])
        t=D(['0.05','0.057','0.5','5'][i//90%4])
    else:raise ValueError((group,name,num))
    assert n in (1,2)
    k=2-D(2).sqrt()
    def section(u):
        x,y,b=80*g-2*u,60*g-2*u,10*g-k*u
        return x*y-b*b/2,2*(x+y)-k*b
    b,p=section(0)
    q,r=section(t)
    z=40*g
    h=z-(2-n)*t
    return [b*z-q*h,p*z+r*h+2*b+(2-2*n)*q,f'edge g{g} t{t} open{n}']
d=read('paired-delta')
result=[d[0]+['recipe']]
for row in d[1:]:
    assert row[4]==row[16] and row[6:16]==row[18:28],row
    result.append(row[:28]+truth(row[1],row[2],int(row[3])))
dump('paired-delta',result)
print('internal reason changes',co.Counter(x[0] for x in d[1:]))
f=[['stock','wall','shelled','exact','planeV','planeA','engineV','engineA','triangleV','triangleA','seamVertices']]
for line in (P/'flush.err').read_text().splitlines():
    if line.startswith('CHECK\t'):f.append(line.split('\t')[1:])
dump('flush',f)
rows=read('matrix')
summ=[['trial','method','outcome','covered','raw_within_0.001_both','rows']]
for tag in ['base','A','B','C']:
    count=co.Counter()
    for r in rows[1:]:
        if r[0]!=tag:continue
        label=r[8]
        if label=='tri':label='erosion' if r[7].startswith('L') else r[7]
        raw='-' if r[9]=='-' else str(max(abs(float(r[9])-float(r[4])),abs(float(r[10])-float(r[5])))<=.001)
        count[label,r[-1],r[6],raw]+=1
    print(tag,count)
    for k,v in sorted(count.items()):summ.append([tag,*k,v])
dump('outcomes',summ)
rdata=rows[1:]
assert len(rdata)==4*1128 and len({(r[0],r[1],r[2]) for r in rdata})==len(rdata)
assert all(r[1]=='draft-2_four_3' for r in rdata if r[-1]=='missing')
for tag in ['base','A','B','C']:
    sub=[r for r in rdata if r[0]==tag]
    print(tag,'islands',co.Counter(r[-1] for r in sub if 'island' in r[1]),'preview',co.Counter(r[7] for r in sub))
    print(tag,co.Counter((r[1][:2],r[-1]) for r in sub if r[1].startswith('f')))
    print('risky',co.Counter((r[7],r[-1]) for r in sub if r[7].startswith('L') and r[8]=='tri'))
    print('final',co.Counter(r[8] for r in sub))
    for r in sub:
        if r[-1]=='withheld':
            assert abs(float(r[9])-float(r[4]))<=float(r[15]) and abs(float(r[10])-float(r[5]))<=float(r[16])
            assert r[11]==r[12]=='na'
lost=read('lost')
print('lost B vs A',co.Counter(r[2] for r in lost if r[0:2]==['A','B']))
print('exact misses',co.Counter(r[1] for r in rdata if r[8]=='exact' and r[-1]=='outside'))
print('raw loss',co.Counter((r[8-1],abs(float(r[10])-float(r[5]))<=.001 and abs(float(r[11])-float(r[6]))<=.001) for r in lost if r[:2]==['A','B']))
pair=read('paired')
print('all pairs',len(pair)-1)
assert len(pair)==33538
assert all(len(r)==len(pair[0]) and 'missing' not in r for r in pair[1:])
print('tracked',co.Counter((r[3].split()[0],r[5]) for r in pair[1:] if r[0]=='track'))
dump('shells',[pair[0]]+[r for r in pair if r[0]=='track'])
dump('exact',[rows[0]]+[r for r in rdata if r[8]=='exact' and r[-1]=='outside'])
dump('rescued',[read('changes')[0]]+[r for r in read('changes')[1:] if r[:2]==['base','A'] and r[8]!='cutter' and r[28]=='cutter'])
