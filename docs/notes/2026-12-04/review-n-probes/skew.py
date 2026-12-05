"""Two orthogonal bores, offset axes; integrate the common rectangle at each horizontal slice."""
from design import *
from math import sin,cos,pi,sqrt
import itertools
def overlap(r,s,d,n):
    low=max(-r,d-s);hi=min(r,d+s)
    if low>=hi:return 0.
    mid=(hi+low)/2;h=(hi-low)/2
    def f(i):
        a=(i/n-.5)*pi;y=mid+h*sin(a)
        return 4*sqrt(max(0,r*r-y*y))*sqrt(max(0,s*s-(y-d)**2))*h*cos(a)
    return (f(0)+f(n)+sum((4 if i%2 else 2)*f(i) for i in range(1,n)))*pi/(3*n)
def vals(r,s,d,k):
    x,y,z=[i*k for i in (80.,60.,70.)];r*=k;s*=k;d*=k
    o=overlap(r,s,d,1024);o2=overlap(r,s,d,2048)
    assert abs(o-o2)<max(1e-6,abs(o)*1e-9)
    return (x,y,z),r,s,d,x*y*z-pi*(r*r*x+s*s*z)+o2
def show(w,row):
    w.pressp(row)
    def done():
        t=w.ui()
        if any(x in t for x in ('checking exact geometry','(checking)','rechecking','updating...')):return None
        m=re.search(r'(?P<approx>about )?[^"\n]*?, (?:volume |about )(?P<v>[0-9.]+) mm3',t)
        if m:return (m['v'],('about ' in m[0]),w.status())
        if any(row+' (failed)'==b for b in w.buttons()):return ('failed',True,w.status())
        return None
    return w.until('final exact, approximate or failed volume of '+row,done)
def run(r,s,d,k):
    (x,y,z),r,s,d,want=vals(r,s,d,k)
    tag=f'skew-{r:g}-{s:g}-{d:g}-{k:g}';p=fixture(tag,[
        box(1,'Block',x,y,z,(0,0,0)),
        hole(2,1,(x/2,0.,0.),2*r,None,(1.,0.,0.)),
        hole(3,2,(0.,d,z/2),2*s,None,(0.,0.,1.))])
    with opened(p,tag) as w:
        txt,approx,st=show(w,'Hole 2');off=abs(float(txt)-want) if txt!='failed' else -1.
        print('SKEW',tag,'true',f'{want:.10f}','panel',txt,'off',f'{off:.9f}','approx',approx,'status',st,flush=True)
        if txt!='failed' and not approx and off>1.001*(10**(-len(txt.split('.')[1])) if '.' in txt else 1):
            w.rc('grab',f'out={WORK}/{tag}.png');print('BAD',tag,flush=True)
if __name__=='__main__':
    for k in (.4,1.,3.,10.):
        for r,s in ((5.,5.),(8.,3.),(6.,5.5)):
            for frac in (.025,.37,.8,.97,1.005):
                wrap(run,r,s,(r+s)*frac,k)

