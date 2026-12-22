from pathlib import Path
import json,os,math,csv,collections
def read(which):
 result={}
 for row in csv.reader(open(which+'.log'),delimiter='\t'):
    if row and row[0]=='STATUS':result[row[2]]=row
 return result
def ring(sketch):
    raw=[complex(*a['at']) for a in sketch['points']]
    c0=(complex(min(x.real for x in raw),min(x.imag for x in raw))+complex(max(x.real for x in raw),max(x.imag for x in raw)))/2
    p=sorted([a-c0 for a in raw],key=lambda a:math.atan2(a.imag,a.real))
    orig=p
    p=[q for i,q in enumerate(orig) if abs(((q-orig[i-1]).conjugate()*(orig[(i+1)%len(orig)]-q)).imag)>1e-7]
    a,b=p[-1],p[0]
    c=next((i for i,v in enumerate(p) if v.imag>=0),0)
    a,b=p[c-1],p[c]
    seam=a-(b-a)*a.imag/(b-a).imag
    p=p[c:]+p[:c]
    lengths=[abs(seam-p[0])]
    for i in range(1,len(p)):lengths.append(lengths[-1]+abs(p[i]-p[i-1]))
    scale=lengths[-1]+abs(p[-1]-seam)
    return [a+c0 for a in p],[x/scale for x in lengths]
def at(ring,f):
    p,ts=ring
    for i,t in enumerate(ts):
        u=ts[i-1] if i else ts[-1]-1
        if f>ts[-1]:f-=1
        if u-1e-10<=f<=t+1e-10:return p[i-1]+(p[i]-p[i-1])*(f-u)/(t-u)
    raise ValueError((p,ts,f))
def corner(path):
    items=json.load(open(path))['items']
    loft=next(i['loft'] for i in items if 'loft' in i)
    lookup={i['id']:i for i in items}
    drawings=[lookup[i] for i in loft['sections']]
    x,y,z=next(items[-1][k]['edges'][0] for k in ('fillet','chamfer') if k in items[-1])
    best=(1e10,'none',0j,0j)
    for j,(s,t) in enumerate(zip(drawings,drawings[1:])):
        h0,h1=s['position'][2],t['position'][2]
        if not h0<z<h1:continue
        u=(z-h0)/(h1-h0)
        r0,r1=ring(s['sketch']),ring(t['sketch'])
        a,b=r0[0],r1[0]
        n=len(a)
        def score(k):
            corr=sum(q.conjugate()*b[(i+k)%n] for i,q in enumerate(a))
            return round(corr.real,7),corr.imag
        k=max(range(n),key=score)
        for end,r in enumerate([r0,r1]):
            for i,f in enumerate(r[1]):
                l=(i-k*end)%n
                dist=abs(complex(x,y)-((1-u)*at(r0,f)+u*at(r1,f)))
                if dist<best[0]:best=(dist,f'{j+end}.{i}',a[l],b[(l+k)%n])
        return best,h0,h1
    raise ValueError(path)
M=read('main');H=read('head')
out=csv.writer(open('boundary.tsv','w'),delimiter='\t')
out.writerow('name distance old_corner main head reason body_unchanged bytes_equal centroid_to_line'.split())
cnt=collections.Counter()
paths=list(Path(os.environ['AUTHOR'],'gen').glob('*.solid'))+list(Path('../read2/docs').glob('sixty-*.solid.unchecked'))
for path in sorted(paths):
 name=path.name.split('.solid')[0]
 a,b=M[name],H[name]
 (d,key,p,q),h0,h1=corner(path)
 x,y,z=map(float,b[7:10])
 new=abs(complex(x,y)-p-(q-p)*(z-h0)/(h1-h0))
 cornered=d<1e-4
 cnt[name.split('-')[0],not a[4],not b[4],cornered]+=1
 out.writerow([name,d,key if cornered else '-',not a[4],not b[4],b[5],b[6],a[3]==b[3]=='true',new])
print(*sorted(cnt.items()),sep='\n')
