import cmath,math
alpha=cmath.exp(1j*math.radians(44))-1
def closest(x,y,z,h):
    p=complex(x,y)
    def side(t):
        u=1+alpha*t
        q=p/u
        a,b=sorted((abs(q.real),abs(q.imag)))
        return (max(a-radius,0)**2+(b-radius)**2)*abs(u)**2+(z-t*h)**2
    def cap(t):
        u=1+alpha*t
        q=p/u
        return (max(abs(q.real)-radius,0)**2+max(abs(q.imag)-radius,0)**2)*abs(u)**2+(z-t*h)**2
    best=min(cap(0),cap(1),side(z/h))
    v=[side(k/100) for k in range(101)]
    for k in range(1,100):
        if v[k]<=min(v[k-1],v[k+1]):
            lo,hi=(k-1)/100,(k+1)/100
            for _ in range(48):
                l=(lo*2+hi)/3;r=(lo+2*hi)/3
                if side(l)<side(r):hi=r
                else:lo=l
            best=min(best,side((lo+hi)*.5))
    return math.sqrt(best)
for name,h,radius in [('steep0.1',.1,15),('steep1',1,15),('steep25',25,15),('X-low',.05,15),('X-large',5000,1500)]:
    print("BEGIN",name,flush=True)
    vs=[];ps=set()
    for line in open('head-'+name+'.tri'):
        k,*xyz=line.split()
        if k=='v':vs.append(tuple(map(float,xyz)))
        else:
            tri=[vs[int(i)] for i in xyz]
            for a,b in zip(tri,tri[1:]+tri[:1]):
                if abs(a[2]-b[2])>.0001 and (radius==15 or (min(a[1],b[1])<-950 and abs(a[0])<300 and 1000<a[2]<1500)):ps.add(tuple((x+y)/2 for x,y in zip(a,b)))
    print(name,h,len(ps),max((closest(*p,h),p) for p in ps),flush=True)
