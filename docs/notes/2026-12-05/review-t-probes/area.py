from math import asin,pi,sqrt,sin,cos
# Parallel external tangents and two sectors, then independently integrate vertical strips.
def area(R,r,d):
    k=(R-r)/d; q=sqrt(1-k*k); a=asin(k)
    by_sector=(R+r)*d*q+pi*(R*R+r*r)/2+(R*R-r*r)*a
    def primitive(u,r): return (u*sqrt(max(0,r*r-u*u))+r*r*asin(u/r))/2
    x0=R*k;x1=d+r*k
    h0=sqrt(R*R-x0*x0);h1=sqrt(r*r-(x1-d)**2)
    by_strip=2*(primitive(x0,R)-primitive(-R,R)+(x1-x0)*(h0+h1)/2+primitive(r,r)-primitive(x1-d,r))
    assert abs(by_sector-by_strip)<1e-10
    return by_sector,by_strip,10*by_strip
for sizes in [(15,10,80),(15,10,100),(18,10,100)]: print(sizes,area(*sizes))
