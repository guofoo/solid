import math,cmath
from walls import raw
for w,h,z,a in [(1300,130,700,76),(1200,120,600,75)]:
    print('BEGIN',w,flush=True)
    v,f=raw(f'head-large-{w}.raw')
    ex=cmath.exp(1j*math.radians(a))-1
    def ruled(u,t,y):
        q=complex((u-.5)*w,y)*(1+ex*t)
        return q.real,q.imag,z*t
    for y in (-h/2,h/2):
        q=ruled(.5,.5,y);p=ruled(32.5/64,32.5/64,y)
        ids=[min(range(len(v)),key=lambda i:math.dist(x,v[i])) for x in [q,p]]
        if max(math.dist(x,v[i]) for x,i in zip((q,p),ids))>1e-7 or not any(set(ids)<=set(t) for t in f):continue
        x0,y0,z0=[(x+y)/2 for x,y in zip(q,p)]
        def distance(t):
            scale=1+t*ex
            q=complex(x0,y0)/scale
            dx=abs(q.real)-w/2;dy=abs(q.imag)-h/2
            d=math.hypot(max(0,dx),max(0,dy)) if max(dx,dy)>0 else min(-dx,-dy)
            return math.hypot(abs(scale)*d,z*t-z0)
        # Outside this interval z alone exceeds .04 mm. Between samples the distance
        # changes by at most the speed of the fastest corner times half a step.
        N=20000
        result=min(distance((z0+0.04*i/N)/z) for i in range(-N,N+1))
        print(w,ids,x0,y0,z0,result-0.02/N*math.hypot(z,abs(ex)*math.hypot(w,h)/2)/z,result)
