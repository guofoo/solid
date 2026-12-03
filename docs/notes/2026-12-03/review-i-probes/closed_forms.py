"""Two perpendicular circular sections. Evaluate the incomplete quartic-root primitive as Lauricella FD.
For y from low=c-r to low+u, expand sqrt(1-u*t/(2r))*sqrt(1-u*t/(R-low))*sqrt(1+u*t/(R+low)).
Integrate each Taylor coefficient times t^(1/2). This is FD(3/2;-1/2,-1/2,-1/2;5/2;...)/1.5.
Split at the footprint centre and reflect the upper half to keep ratios below one."""
from math import *
from pathlib import Path
import os,re
o=Path(os.environ['O'])
def edge(R,r,c,u):
    if u<=1e-15:return 0.
    lo=c-r
    ratios=[u/(2*r),u/(R-lo),-u/(R+lo)] if R else [u/(2*r)]
    assert max(map(abs,ratios))<1
    # P(t) = product of (1-ratio*t); f(t)=sqrt(P(t)) and 2P f'=P'f
    P=[1.]
    for v in ratios:P=[b-v*a for a,b in zip([0.]+P,P+[0.])]
    a=[1.]
    for n in range(1,260):
        a.append(sum((3*j-2*n)*P[j]*a[n-j] for j in range(1,min(n,len(P)-1)+1))/(2*n))
    scale=2*u*sqrt(2*r*u)*(sqrt((R-lo)*(R+lo)) if R else 1.)
    return scale*fsum(v/(n+1.5) for n,v in enumerate(a))
def disk(R,r,c):return edge(R,r,c,r)+edge(R,r,-c,r)
def partial(R,r,c,end):
    if end<=c-r:return 0.
    if end<=c:return edge(R,r,c,end-(c-r))
    return disk(R,r,c)-edge(R,r,-c,max(0.,c+r-end))
for d,got in re.findall(r'slot ([-.0-9]+):.*Ok\(\(true, ([.0-9]+)',(o/'geometry.log').read_text()):
    delta=float(d);c=1.65+delta;r=.65
    nominal=20*(pi*(12.5**2-9)-(10-sqrt(8)-9*asin(1/3)))
    removed=disk(12.5,r,c)-disk(3,r,c)+partial(3,r,c,1.)-5*partial(None,r,c,1.)
    want=nominal-removed
    print('slot',d, 'closed form',want,'Solid',got,'error',float(got)-want)
    assert abs(float(got)-want)<.000001
a=.5
def S(R):return a*sqrt(R*R-a*a)+R*R*asin(a/R)
def F(R):return (2*a*R*sqrt(R*R-a*a)+R**3*asin(a/R)-a**3*log(R+sqrt(R*R-a*a)))/3
for k in [0.,.2]:
    end=5.+10*k;stock=pi*10*(144-(25+5*end+end**2)/3)
    removed=2*S(12)-((F(5+6*k)-F(5+4*k))/k if k else 2*S(5))
    print('slope',k,'closed form',stock-removed)
rv=3.;outer=12.5;flat=2.5;r=.65;c=1.5
zf=sqrt(rv*rv-flat*flat)
stock=20*(pi*(outer**2-rv**2)+rv**2*acos(flat/rv)-flat*zf)
plain=disk(outer,r,c)-disk(rv,r,c)
extra=partial(rv,r,c,zf)-partial(rv,r,c,-zf)-flat*(partial(None,r,c,zf)-partial(None,r,c,-zf))
dvol=[stock,stock-plain-extra,stock-plain]
print('D stock, near flat, near round',dvol)
