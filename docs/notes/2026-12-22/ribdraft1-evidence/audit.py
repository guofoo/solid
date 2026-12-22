import csv,os,collections
from decimal import Decimal as D
from planes import Q,s
os.chdir(os.environ['P'])
def rows(name):
    return list(csv.DictReader(open(name+'.tsv'),delimiter='\t'))
def identity(r):return r['id'],r['route']
base=rows('replay')
stages=rows('stages')
side=rows('side')
allrows=stages+side+rows('controls')+rows('sign')
assert len(allrows)==len(set(map(identity,allrows)))==417
assert len(rows('planes'))==102
print('routes',collections.Counter(r['route'] for r in allrows),'states',collections.Counter(r['state'] for r in allrows))
assert len(base)==24 and all(r['same_raw']==r['same_written']=='True' and r['stepV']==r['stepA']=='0.001' for r in base)
assert all(len({(s['rawV'],s['rawA']) for s in base if s['id']==r['id']})==1 for r in base)
assert all(abs(D(r['hand_minus_planes'+c]))<D('1e-9') for r in stages for c in 'VA')
assert all(r['assessment']=='both in step' for r in rows('controls'))
for name,rr in [('stock',stages[:6]),('pre:stock',[r for r in side if r['id'].endswith(':stock')]),('pre1',[r for r in side if r['id'].endswith(':1:pre')])]:
    assert all(r['assessment']=='both in step' for r in rr)
    print(name,len(rr),'max raw error',*(max(abs(D(r['raw_minus_planes'+c])) for r in rr) for c in 'VA'))
assert all('open at its first' in r['reason'] for r in side if r['id'].endswith('2:pre'))
post=base+[r for r in side if r['id'].endswith('post')]
built=[r for r in post if r['state']=='tri']
assert len(post)==120 and len(built)==114
assert all(r['id'].startswith('side:-0.03:xz:2:') for r in post if r['state']=='refused')
for c in 'VA':
    assert all(abs(D(r['written_minus_planes'+c]))>D(r['step'+c]) for r in built)
    assert all(abs(D(r['raw_minus_sweep'+c]))<D(r['step'+c])/30 for r in built)
    print(c,'smallest absolute written error', min(abs(D(r['written_minus_planes'+c])) for r in built))
faces=rows('witness')
assert len(faces)==456 and set(map(identity,faces))==set(map(identity,built))
assert all(x==4 for x in collections.Counter(map(identity,faces)).values())
for a,b in [('extent_low','predicted_low'),('highest_z','predicted_high_z'),('extent_high','mitre_extent')]:
    print(a,'max endpoint difference',max(abs(D(r[a])-D(r[b])) for r in faces))
print('tracked',len(rows('tracked')),'both',sum(r['rib_items']!='[]' and r['shell_items']!='[]' for r in rows('tracked')))
# Additional checks on the opposite draft at the open bottom.
extents=collections.defaultdict(lambda:[0,0])
with open('facets.tsv') as f:
    next(f)
    for line in f:
        i,r,*p=line.split('\t')
        if not (i.startswith('side:-') and i.endswith('post')): continue
        for j in range(0,9,3):
            x,y,z=map(float,p[j:j+3])
            if z==0:
                for a,v in enumerate([abs(x),abs(y)]):
                    if v<39.99999-10*a:
                        extents[i,r][a]=max(extents[i,r][a],v)
with open('bottom.tsv','w') as f:
    print('id','route','axis','observed_inner_corner_at_z0','sweep','mitre',sep='\t',file=f)
    for (i,r),xy in extents.items():
        for a,v in enumerate(xy):
            t=Q(i.split(':')[3])
            print(i,r,'xy'[a],v,(40-10*a-t).show(),(40-10*a-t*s).show(),sep='\t',file=f)
print('reverse mouth measurements',len(extents)*2)
print('all assertions passed')
