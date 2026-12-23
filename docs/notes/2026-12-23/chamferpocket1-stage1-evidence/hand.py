from math import *
from functools import lru_cache
R=sqrt(2)
def quad(f,a,b,n=128):
    return (b-a)/(3*n)*fsum((1 if i in (0,n) else 2 if i%2==0 else 4)*f(a+(b-a)*i/n) for i in range(n+1))
@lru_cache(None)
def hand(case,round,s):
    # x, y, z first moments of the kept material
    cut=s*s*(1-pi/4 if round else 0.5)
    m=s**3*(5/6-pi/4 if round else 1/6)
    V=4800-30*cut
    M=[15*V,19200-30*m,48000-30*m]
    A=2000-2*cut+30*s*((pi/2 if round else R)-2)
    def add(v,x,y,z):
        nonlocal V
        V+=v
        for i,t in enumerate([x,y,z]):M[i]+=v*t
    def h(y):return s-sqrt(max(0,2*s*y-y*y)) if round else s-y
    def ds(y):return s/(s-h(y)) if round else R
    if case in ('Simple','Tapped'):
        add(-19*pi,15,2,10.5)
        A+=38*pi
        # y=2-cos(t), x-chord 2sin(t)
        b=acos(min(1,2-h(1)))
        def integrand(t,i):
            y=2-cos(t); z=h(y); w=2*sin(t)**2
            return [w*(z-1),w*(z-1)*y,w*(z*z-1)/2,w*(1+ds(y))+2*(z-1)][i]
        v,my,mz,loss=[quad(lambda t:integrand(t,i),0,b,512) for i in range(4)]
        V+=v;M[0]+=15*v;M[1]+=my;M[2]+=mz;A-=loss
    elif case in ('axial','Countersink','Counterbore'):
        # signed distance u from cylinder axis toward (+y,+z); v along (y,-z).
        # segment on removed side of finish, plus its first moment and both arcs
        delta=(2*R-(R-1)*s if round else (4-s)/R)
        def section(r):
            if r<=delta+1e-14:return (0,0,0,0)
            d=(s-2)*R
            a=(s*s-d*d-r*r)/(2*d) if round else delta
            t=acos(min(1,a/r));v=r*sin(t);phi=asin(v/s) if round else 0
            area=r*r*(t-sin(t)*cos(t))-(s*s*(phi-sin(phi)*cos(phi)) if round else 0)
            um=-2*v**3/3+(2*v**3/3-d*s*s*(phi-sin(phi)*cos(phi)) if round else 0)
            return area,2*area+um/R,2*r*t,2*s*phi if round else 2*v
        a,m1,arc,face=section(R)
        if case=='Countersink':
            L=R-0.5
            add(-pi*(8-L)*0.25,(8+L)/2,2,2)
            vol=pi*(R**3-0.125)/3
            add(-vol,R-pi*(R**4-0.0625)/4/vol,2,2)
            A+=pi*(8-L)+pi*(R+0.5)*L*R+pi*(0.25-R**2)
            end=sqrt(max(0,R-delta))
            def f(t,i):
                x=R-delta-t*t
                aa,mm,w,q=section(delta+t*t)
                return 2*t*[aa,x*aa,mm,w*R+q][i]
            v,mx,my,loss=[quad(lambda t:f(t,i),0,end,512) for i in range(4)]
            V+=v; M[0]+=mx; M[1]+=my; M[2]+=my; A+=a-loss
        else:
            L=30 if case=='axial' else 2
            add(-pi*R*R*L,L/2,2,2)
            A+=2*pi*R*L
            if L==30:A+=2*(a-pi*R*R)
            else:
                add(-1.5*pi,5,2,2)
                A+=6*pi
            V+=L*a;M[0]+=L*L*a/2;M[1]+=L*m1;M[2]+=L*m1;A-=L*(arc+face)
    else:
        L,x= (18,9) if case=='slot' else (28,15) if case=='shell' else (6,15)
        if case=='shell':add(-3024,15,4,10);A+=1560
        else:
            add(-76*L,x,3,10.5); A+=38*L+(0 if case=='slot' else 152)
            if case=='rib':add(-4,15,3,0.75);A+=10
        for w,z,n in ([(4,1,-2),(2,0.5,4)] if case=='rib' else [(L,1,0 if case=='slot' else 2)]):
            # exposed cross section at a step is the difference of the adjoining voids
            b=max(1,h(z)); v=quad(lambda y:h(y)-z,1,b)
            V+=w*v; M[0]+=x*w*v;M[1]+=w*quad(lambda y:y*(h(y)-z),1,b);M[2]+=w*quad(lambda y:(h(y)**2-z*z)/2,1,b)
            A-=w*(b-1+max(0,h(1)-z)+quad(ds,1,b))+n*v
    return [V,A]+[x/V for x in M]
