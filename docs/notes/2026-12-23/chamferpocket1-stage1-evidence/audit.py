import sys,os,csv,collections,itertools,math
from hand import hand
folder=sys.argv[1]
def sub(a,b):return (a[0]-b[0],a[1]-b[1],a[2]-b[2])
def dot(a,b):return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
def cross(a,b):return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def normal(t):
    a,b,c=t
    n=cross(sub(b,a),sub(c,a))
    return tuple(x/math.sqrt(dot(n,n)) for x in n)
def inside(p,t,n):
    return all(dot(cross(sub(b,a),sub(p,a)),n)>=-1e-11*math.dist(a,b) for a,b in zip(t,t[1:]+t[:1]))
def crossing(t,u,n):
    d=[dot(sub(p,u[0]),n) for p in t]
    if min(d)>1e-10 or max(d)<-1e-10:return False
    for j,p in enumerate(t):
        q=t[j-1]
        if abs(d[j])<=1e-10 and min(math.dist(p,r) for r in u)>1e-8 and inside(p,u,n):return True
        if min(d[j],d[j-1])< -1e-10 and max(d[j],d[j-1])>1e-10:
            f=d[j]/(d[j]-d[j-1])
            r=tuple(a+f*(b-a) for a,b in zip(p,q))
            if inside(r,u,n):return True
    return False
def audit(key):
    degenerate=0;data=[];edges=collections.defaultdict(list);verts=collections.defaultdict(set)
    for line in open(folder+'/'+key+'.facets'):
        a,*xs=line.split();a=int(a)
        t=[tuple(map(float,xs[i:i+3])) for i in [0,3,6]]
        points=[tuple(round(x,8) for x in p) for p in t]
        for p,q in zip(points,points[1:]+points[:1]):
            edges[tuple(sorted([p,q]))].append(1 if p<q else -1); verts[p].add(a)
        if cross(sub(t[1],t[0]),sub(t[2],t[0]))==(0.,0.,0.):degenerate+=1;continue
        data.append(([min(c) for c in zip(*t)],[max(c) for c in zip(*t)],a,t,normal(t)))
    bad=sum(len(e)!=2 or sum(e)!=0 for e in edges.values())
    pairs=set();data.sort()
    for i,(l,h,a,t,n) in enumerate(data):
        for j in range(i+1,len(data)):
            m,b,c,u,k=data[j]
            if m[0]>h[0]+1e-10:break
            if a==c or (a,c) in pairs or m[1]>h[1]+1e-10 or m[2]>h[2]+1e-10 or b[1]<l[1]-1e-10 or b[2]<l[2]-1e-10:continue
            if crossing(t,u,k) or crossing(u,t,n):pairs.add((a,c))
    if degenerate:print(key,"degenerate",degenerate);pairs.add((-1,-1))
    return [len(verts),sum(len(f)>=3 for f in verts.values()),bad,sorted(set(tuple(sorted(p)) for p in pairs))]
for table in ['pocket','class','below']:
    with open(folder+'/'+table+'.tsv') as f,open(folder+'/'+table+'-audit.tsv','w') as out:
        rows=csv.DictReader(f,delimiter='\t')
        w=csv.writer(out,delimiter='\t',lineterminator='\n')
        w.writerow(['key','route','result','facetV','cornerV','badEdges','crossFaces','outsideStep','outsideDoubt','handV','handA','handX','handY','handZ','F','E','writeV','writeA','writeX','writeY','writeZ','reason'])
        tally=collections.Counter()
        for r in rows:
            key=r['key'];route=r['route'];case=r['case']
            truth=hand(case,r['round']=='true',float(r['s']))
            marks='VAXYZ'; nums=[r['write'+a] for a in marks]
            if route=='refused':ver='said';checks=['-']*4;off=raw='-'
            else:
                checks=audit(key)
                off=''.join(a for a,x,y in zip(marks,nums,truth) if x!='—' and abs(float(x)-y)>float(r['step'+a])+1e-8)
                raw=''.join(a for a,y in zip(marks,truth) if abs(float(r[a])-y)>float(r['d'+a])+1e-10)
                # Exact tangency at interior line or point leaves a nonmanifold pinch, even if facets miss it.
                touch=float(r['g'])==0 and route=='exact'
                ver='wrong' if off or checks[2] or checks[3] or touch else 'said' if route=='about' else 'right'
            w.writerow([key,route,ver,*checks,off,raw,*truth,r['F'],r['E'],*nums,r['reason']])
            tally[ver,route]+=1
        print(table,tally)
