# Separate inspection only. Locate the faces predicted by the sweep at the rib foot.
import csv,os,collections
from math import sqrt
from planes import K,s,Q
os.chdir(os.environ['P'])
seen=collections.defaultdict(list)
for row in list(csv.reader(open('facets.tsv'),delimiter='\t'))[1:]:
    name,r=row[:2]
    if not (name.startswith('wrap:rib:draft') or name.endswith(':post')):continue
    t=Q(name.split(':')[3])
    ax=(6,10) if ':yz:' in name else (10,6)
    p=[tuple(float(v) for v in row[j:j+3]) for j in (2,5,8)]
    for i in range(2):
        for sign in [-1,1]:
            # Only include triangles spanning heights on the predicted leaning strip.
            if max(v[2] for v in p)-min(v[2] for v in p)<1e-5:continue
            intercept=float((ax[i]-s*t).show(12))
            if all(abs(sign*v[i]-intercept-.03*(40-v[2]))<4e-6 for v in p):
                seen[(name,r,'xy'[i],sign)].extend((v[2],sign*v[i]) for v in p)
print('id','route','axis','sign','triangles','lowest_z','extent_low','highest_z','extent_high','mitre_extent','predicted_low','predicted_high_z',sep='\t')
for key,vertices in seen.items():
    name,r,axis,sign=key
    t=Q(name.split(':')[3])
    size=6 if (axis=='x')==(':yz:' in name) else 10
    z0,x0=min(vertices)
    z1,x1=max(vertices)
    print(*key,len(vertices)//3,z0,x0,z1,x1,(size-t).show(),(size-s*t+K*t).show(),(40-(s-1)*t/K).show(),sep='\t')
