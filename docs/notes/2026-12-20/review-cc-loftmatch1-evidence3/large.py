import math,cmath,sys
def diff(a,b):
    return (a[0]-b[0],a[1]-b[1],a[2]-b[2])
def cross(a,b):
    return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def dot(a,b):
    return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
def prepare(a,b,c):
    n=cross(diff(b,a),diff(c,a))
    edges=[(x,d,cross(n,d),dot(d,d)) for x,y in [(a,b),(b,c),(c,a)] for d in [diff(y,x)]]
    return (n,dot(n,n),edges,tuple((min(u),max(u)) for u in zip(a,b,c)))
def nearest(p,tris):
    best=1e10
    for n,l,edges,bounds in tris:
        if any((u-lo)**2>best if u<lo else (u-hi)**2>best if u>hi else False for u,(lo,hi) in zip(p,bounds)):continue
        inside=True
        for x,d,v,den in edges:
            r=diff(p,x)
            if dot(r,v)<0:
                inside=False
                t=min(1,max(0,dot(r,d)/den)) if den else 0
                best=min(best,dot(r,r)-2*t*dot(r,d)+den*t*t)
        if inside and l:best=min(best,dot(r,n)**2/l)
    return math.sqrt(max(0,best))
from walls import raw
from tables import data,rec,tab
out=tab('large','case build hand exact volume doubt written step refusal nearest true_point triangles')
for b in ['main','head']:
 d=data(b,'large')
 for w,h,z,a in [(1700,1700,1700,44),(1800,1800,1800,44),(3000,3000,3000,44),(30000,30000,30000,44),(1300,130,700,76),(1200,120,600,75)]:
    n=f'large-{w}'
    print('BEGIN',n,b,flush=True)
    v,f=raw(b+'-'+n+'.raw')
    hand=w*h*z*(2+math.cos(math.radians(a)))/3
    worst=(0,None)
    tris=[prepare(*(v[i] for i in t)) for t in f]
    for si in (-1,1):
        for u in (31.75/64,32.25/64):
            for t in (31.75/64,32.25/64):
                p=complex((u-.5)*w,si*h*.5)*(1-t+t*cmath.exp(1j*math.radians(a)))
                vec=(p.real,p.imag,z*t)
                worst=max(worst,(nearest(vec,tris),vec))
    print(n,*worst,flush=True)
    out.writerow([n,b,hand,*rec(d[n,'worker']),*worst,len(f)])
