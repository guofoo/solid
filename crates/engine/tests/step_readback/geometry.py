"""Evaluate STEP geometry independently of the CAD kernel. All distances are millimetres."""
import math
from bisect import bisect_right
from functools import lru_cache

def add(a,b): return tuple(x+y for x,y in zip(a,b))
def sub(a,b): return tuple(x-y for x,y in zip(a,b))
def mul(a,t): return tuple(x*t for x in a)
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def cross(a,b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def norm(a): return math.sqrt(dot(a,a))
def unit(a): return mul(a,1/norm(a))
def clamp(x,a,b): return min(b,max(a,x))
TAU=2*math.pi

class Basis:
    def __init__(self,degree,mult,knots,n):
        self.k=[t for m,t in zip(mult,knots) for _ in range(m)]
        assert len(self.k)==n+degree+1 and list(sorted(set(knots)))==knots
        self.p=degree
        self.n=n
        self.breaks=[k for k in knots if self.k[degree]<=k<=self.k[n]]
        self.lo,self.hi=self.breaks[0],self.breaks[-1]
    @lru_cache(2048)
    def weights(self,t):
        k,p=self.k,self.p
        span=clamp(bisect_right(k,t)-1,p,self.n-1)
        start=span-p
        last={span:1.}
        for order in range(1,p+1):
            w={}
            for j in range(span-order,span+1):
                a=last.get(j,0)/(k[j+order]-k[j]) if k[j+order]>k[j] else 0
                b=last.get(j+1,0)/(k[j+order+1]-k[j+1]) if k[j+order+1]>k[j+1] else 0
                w[j]=(t-k[j])*a+(k[j+order+1]-t)*b
                if order==p:
                    if j==start: deriv=[]
                    deriv.append(p*(a-b))
            last=w
        return [(j,last[j],d) for j,d in zip(range(start,span+1),deriv)]

def project(q,d):
    point=mul(q[:3],1/q[3])
    return point,mul(sub(d[:3],mul(point,d[3])),1/q[3])

class Spline:
    def __init__(self,db,e,surface):
        name='B_SPLINE_SURFACE' if surface else 'B_SPLINE_CURVE'
        if name in e:
            base=e[name]
            tail=e[name+'_WITH_KNOTS']
            weights=e['RATIONAL_'+name][0]
        else:
            fields=e[name+'_WITH_KNOTS'][1:]
            n=7 if surface else 5
            base,tail,weights=fields[:n],fields[n:],None
        def h(i,w):
            assert w>0
            return (*mul(db.point(i),w),w)
        if surface:
            pu,pv,net=base[:3]
            self.cp=[[h(ref,weights[i][j] if weights else 1.) for j,ref in enumerate(row)] for i,row in enumerate(net)]
            self.u=Basis(pu,tail[0],tail[2],len(net))
            self.v=Basis(pv,tail[1],tail[3],len(net[0]))
        else:
            p,refs=base[:2]
            self.cp=[h(ref,weights[j] if weights else 1.) for j,ref in enumerate(refs)]
            self.u=Basis(p,tail[0],tail[1],len(refs))
    def curve(self,t):
        q,d=[0.]*4,[0.]*4
        for j,w,h in self.u.weights(t):
            for i,x in enumerate(self.cp[j]):
                q[i]+=w*x; d[i]+=h*x
        return project(q,d)
    def surface(self,u,v):
        q,a,b=[0.]*4,[0.]*4,[0.]*4
        for i,w,d in self.u.weights(u):
            for j,z,h in self.v.weights(v):
                for k,x in enumerate(self.cp[i][j]):
                    q[k]+=w*z*x; a[k]+=d*z*x; b[k]+=w*h*x
        p,du=project(q,a)
        return p,du,project(q,b)[1]

def frame(db,i):
    _,origin,z,x=db.get(i,'AXIS2_PLACEMENT_3D')
    z=unit(db.direction(z)); x=unit(db.direction(x))
    y=unit(cross(z,x)); x=cross(y,z)
    return db.point(origin),x,y,z

def spline_t(s,p):
    basis=s.u
    seeds=[a+(b-a)*i/4 for a,b in zip(basis.breaks,basis.breaks[1:]) for i in range(4)]+[basis.hi]
    t=min(seeds,key=lambda x:norm(sub(s.curve(x)[0],p)))
    for _ in range(24):
        at,d=s.curve(t)
        q=clamp(t-dot(sub(at,p),d)/max(1e-100,dot(d,d)),basis.lo,basis.hi)
        if q==t: break
        t=q
    return t

class Edge:
    def __init__(self,db,id):
        _,self.a,self.b,g,sense=db.get(id,'EDGE_CURVE')
        a,b=db.vertex(self.a),db.vertex(self.b)
        e=db.entities[g]
        positive=sense=='.T.'
        self.spans=[0.,1.]
        if 'LINE' in e:
            _,o,vector=e['LINE']; _,d,m=db.get(vector,'VECTOR')
            o,d=db.point(o),mul(unit(db.direction(d)),m)
            assert norm(cross(sub(a,o),unit(d)))<=db.tol and norm(cross(sub(b,o),unit(d)))<=db.tol
            assert (dot(sub(b,a),d)>0)==positive
            self.eval=lambda t:(add(a,mul(sub(b,a),t)),sub(b,a))
        elif 'CIRCLE' in e or 'ELLIPSE' in e:
            _,ax,rx,*rest=e.get('ELLIPSE',e.get('CIRCLE'))
            ry=rest[0] if rest else rx
            o,x,y,z=frame(db,ax)
            def angle(p): return math.atan2(dot(sub(p,o),y)/ry,dot(sub(p,o),x)/rx)
            t0=angle(a); delta=(angle(b)-t0)%TAU if positive else -((t0-angle(b))%TAU)
            if self.a==self.b: delta=TAU if positive else -TAU
            def val(t):
                q=t0+delta*t; c,s=math.cos(q),math.sin(q)
                return add(o,add(mul(x,rx*c),mul(y,ry*s))),mul(add(mul(x,-rx*s),mul(y,ry*c)),delta)
            self.eval=val
            self.spans=[i/4 for i in range(5)]
        else:
            spl=Spline(db,e,False)
            if self.a==self.b:
                t0,t1=spl.u.lo,spl.u.hi
                if not positive: t0,t1=t1,t0
            else: t0,t1=spline_t(spl,a),spline_t(spl,b)
            assert (t1>t0)==positive, (id,'spline edge direction',t0,t1)
            def val(t):
                q,d=spl.curve(t0+(t1-t0)*t)
                return q,mul(d,t1-t0)
            self.eval=val
            self.spans=sorted({0.,1.,*((k-t0)/(t1-t0) for k in spl.u.breaks if min(t0,t1)<k<max(t0,t1))})
        for t,p in [(0,a),(1,b)]:
            assert norm(sub(self.eval(t)[0],p))<=db.tol, (id,'vertex off curve',t,p,self.eval(t)[0])

def uv_speed(du,dv,dq):
    # Project onto the tangent plane; cross products avoid subtracting two large square terms.
    n=cross(du,dv); mag=dot(n,n)
    return dot(cross(dq,dv),n)/mag, dot(cross(du,dq),n)/mag

class Surface:
    def __init__(self,db,id):
        self.id=id
        e=db.entities[id]
        self.kind=next((k for k in ('PLANE','CYLINDRICAL_SURFACE','CONICAL_SURFACE','SPHERICAL_SURFACE','TOROIDAL_SURFACE') if k in e),'spline')
        if self.kind=='spline':
            s=self.spline=Spline(db,e,True)
            self.at=s.surface
            self.base=s.v.lo
            self.periodic_v=all(norm(sub(self.at(u,s.v.lo)[0],self.at(u,s.v.hi)[0]))<db.tol for u in self.grid(s.u))
            self.seeds=[]
            for u in self.grid(s.u):
                for v in self.grid(s.v): self.seeds.append((s.surface(u,v)[0],u,v))
        else:
            _,ax,*self.args=e[self.kind]
            self.o,self.x,self.y,self.z=frame(db,ax)
            self.base=0.
            self.at=self.analytic
    @staticmethod
    def grid(b):
        return sorted(set(b.breaks+[a+(z-a)*i/4 for a,z in zip(b.breaks,b.breaks[1:]) for i in (1,2,3)]))
    def analytic(self,u,v):
        if self.kind=='PLANE': return add(self.o,add(mul(self.x,u),mul(self.y,v))),self.x,self.y
        h=add(mul(self.x,math.cos(u)),mul(self.y,math.sin(u)))
        d=cross(self.z,h)
        r=self.args[0]
        if self.kind=='SPHERICAL_SURFACE':
            rho,z=r*math.cos(v),r*math.sin(v)
            dr,dz=-z,rho
        elif self.kind=='TOROIDAL_SURFACE':
            tube=self.args[1]
            rho,z=r+tube*math.cos(v),tube*math.sin(v)
            dr,dz=-z,tube*math.cos(v)
        else:
            dr=math.tan(self.args[1]) if self.kind=='CONICAL_SURFACE' else 0.
            rho,z,dz=r+v*dr,v,1.
        return add(self.o,add(mul(h,rho),mul(self.z,z))),mul(d,rho),add(mul(h,dr),mul(self.z,dz))
    def inverse(self,p):
        if self.kind!='spline':
            d=sub(p,self.o)
            x,y,z=dot(d,self.x),dot(d,self.y),dot(d,self.z)
            if self.kind=='PLANE': return x,y
            u,r=math.atan2(y,x),math.hypot(x,y)
            if self.kind=='SPHERICAL_SURFACE': return u,math.atan2(z,r)
            if self.kind=='TOROIDAL_SURFACE': return u,math.atan2(z,r-self.args[0])
            return u,z
        s=self.spline
        # A periodic seam has two parameter values for the same point. Try
        # the other side if Newton projects onto the end of the wrong span.
        candidates=sorted(self.seeds,key=lambda item:dot(sub(item[0],p),sub(item[0],p)))
        best=(float('inf'),0.,0.)
        for _,u,v in candidates:
            for _ in range(24):
                q,du,dv=self.at(u,v)
                residual=sub(p,q)
                error=norm(residual)
                if error<best[0]: best=(error,u,v)
                if error<1e-10: return u,v
                try: a,b=uv_speed(du,dv,residual)
                except ZeroDivisionError: break
                un=clamp(u+a,s.u.lo,s.u.hi); vn=clamp(v+b,s.v.lo,s.v.hi)
                if (un,vn)==(u,v): break
                u,v=un,vn
        return best[1:]
