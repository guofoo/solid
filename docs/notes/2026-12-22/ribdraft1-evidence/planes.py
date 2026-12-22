"""Independent plane construction. No input files. Distances in mm."""
from fractions import Fraction as F
from math import isqrt
from itertools import product

# Exact field Q(sqrt(10009)). Only the final rendering uses an interval.
D = 10009
class Q:
    def __init__(self,a,b=0):
        self.a,self.b = F(a),F(b)
    def __add__(self,v):
        v=q(v)
        return Q(self.a+v.a,self.b+v.b)
    __radd__=__add__
    def __neg__(self):
        return Q(-self.a,-self.b)
    def __sub__(self,v):
        return self+-v
    def __rsub__(self,v):
        return v+-self
    def __mul__(self,v):
        v=q(v)
        return Q(self.a*v.a+D*self.b*v.b,self.a*v.b+self.b*v.a)
    __rmul__=__mul__
    def __truediv__(self,v):
        v=q(v)
        p=self*Q(v.a,-v.b)
        n=v.a*v.a-D*v.b*v.b
        return Q(p.a/n,p.b/n)
    def show(self,digits=9):
        scale=10**digits
        r=10**50
        low=isqrt(D*r*r)
        a,b=[round(scale*(self.a+self.b*F(x,r))) for x in (low,low+1)]
        assert a==b
        return ('-' if a<0 else '')+str(abs(a)//scale)+'.'+str(abs(a)%scale).zfill(digits)
def q(v):
    return v if isinstance(v,Q) else Q(v)
s=Q(0,F(1,100))
K=F(3,100)
def rectangle(x,y):
    return 4*x*y

def band(x0,y0,z0,x1,y1,z1,dx,dy):
    """Side faces of two concentric rectangles. dx,dy are slant factors.
    Each side contributes its projected trapezoid area times the plane
    intercept to 3V (signed pyramids to the origin). No caps here."""
    h=z1-z0
    px=(y0+y1)*h
    py=(x0+x1)*h
    ax=x0-z0*(x1-x0)/h
    ay=y0-z0*(y1-y0)/h
    return 2*(px*ax+py*ay),2*(px*dx+py*dy)
def closed(k,t,rib,top_open=False,yz=False):
    # stock planes +/-x+kz=40-s*t and +/-y+kz=30-s*t
    x,y=40-s*t,30-s*t
    z=Q(40)-(0 if top_open and not rib else t)
    u,v=x-k*z,y-k*z
    v3,a=band(x,y,Q(0),u,v,z,s,s)
    base=rectangle(x,y)
    lid=rectangle(u,v)
    a+=base
    if rib:
        m,n=10-t,6-t
        if yz: m,n=n,m
        roof=Q(52)-(0 if top_open else t)
        foot=rectangle(m,n)
        dv,da=band(m,n,z,m,n,roof,Q(1),Q(1))
        v3+=dv+foot*roof+(lid-foot)*z
        a+=da+foot+(lid-foot)
        lid=foot
    else:
        v3+=lid*z
        a+=lid
    return v3/3,a,base,lid
def body(k,t,n,yz=False,order='post'):
    pre=order.startswith('pre')
    ov,oa,_,_=closed(k,Q(0),order!='pre:stock',False,yz)
    iv,ia,mouth,lid=closed(k,t,not pre,n==2,yz)
    # Openings remove coplanar patches on both boundaries.
    return ov-iv,oa+ia-2*(mouth+(lid if n==2 else 0))
def cases():
    yield 'stock:draft',closed(K,Q(0),False)[:2]
    yield 'rib:draft',closed(K,Q(0),True)[:2]
    for sign,plane,w,n in product((1,-1),('xz','yz'),('0.05','0.5','1','2','5'),(1,2)):
        k,t=sign*K,Q(w)
        key=f"side:{'-' if sign<0 else ''}0.03:{plane}:{w}:{n}:"
        for order in ('post','pre:stock','pre'):
            if order=='pre' and n==2: continue # no support
            name=key+order
            if sign==1 and plane=='xz' and w!='0.05' and order=='post':
                name=f'wrap:rib:draft:{w}:{n}'
            yield name,body(k,t,n,plane=='yz',order)
if __name__=='__main__':
    print('id','V','A','V_rational','V_sqrt10009','A_rational','A_sqrt10009',sep='\t')
    for name,(v,a) in cases():
        print(name,v.show(),a.show(),v.a,v.b,a.a,a.b,sep='\t')
