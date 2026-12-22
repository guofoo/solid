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
def read(path):
    vertices=[];triangles=[]
    for row in open(path):
        k,*v=row.split()
        if k=='v':vertices.append(tuple(map(float,v)))
        else:triangles.append(prepare(*(vertices[int(i)] for i in v)))
    return vertices,triangles
for name in sys.argv[1:]:
    print("BEGIN",name,flush=True)
    vs,tris=read(name);h=max(v[2] for v in vs)
    ang=cmath.exp(1j*math.radians(44))
    worst=(0,None)
    for i in range(1,40):
        t=i/40
        for j in range(1,40):
            p=complex(-15+j*.75,-15)*(1-t+t*ang)
            xyz=(p.real,p.imag,h*t)
            worst=max(worst,(nearest(xyz,tris),xyz))
    print(name,len(tris),len(set(v[2] for v in vs))-1,'lower bound',worst,flush=True)
