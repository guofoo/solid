# Reviewer U's hand figures, worked without the engineer's formulas.
from math import pi, asin, sqrt, cos, sin, atan2
def hull_area(d, r1, r2):
    a = asin((r1 - r2) / d); L = sqrt(d*d - (r1-r2)**2)
    return L*(r1+r2) + r1*r1*(pi/2 + a) + r2*r2*(pi/2 - a)
def stock(d, r1, t):
    return hull_area(d, r1, 10.)*t + pi*r1*r1*(16-t) + pi*100*(12-t) - pi*64*16 - pi*25*12 - t*(24*6 + 9*pi)
# Fillet fill: a concave R quarter-round around the boss of radius b (centre 0), on the web top,
# where the web top exists: polar quadrature with a direct point-in-web test.
def in_web(x, z, d, r1, r2=10.):
    if x*x+z*z <= r1*r1 or (x-d)**2+z*z <= r2*r2: return True
    a = asin((r1-r2)/d)
    # tangent points: direction (sin a, +-cos a) from each centre
    P = [(r1*sin(a), r1*cos(a)), (d+r2*sin(a), r2*cos(a)), (d+r2*sin(a), -r2*cos(a)), (r1*sin(a), -r1*cos(a))]
    sgn = None
    for k in range(4):
        (x1, z1), (x2, z2) = P[k], P[(k+1) % 4]
        c = (x2-x1)*(z-z1) - (z2-z1)*(x-x1)
        if sgn is None: sgn = c > 0
        elif (c > 0) != sgn and abs(c) > 1e-15: return False
    return True
def fill(d, b, R, nr=400, nphi=20000):
    tot = 0.
    for i in range(nr):
        u = (i+0.5)*R/nr; r = b+u
        h = R - sqrt(R*R - (R-u)**2)   # height of fill at distance u from the wall
        # angular extent inside the web: integrate phi numerically
        cnt = 0
        for j in range(nphi):
            ph = (j+0.5)*2*pi/nphi
            if in_web(r*cos(ph), r*sin(ph), d, b): cnt += 1
        tot += h * r * (cnt*2*pi/nphi) * (R/nr)
    return tot
s1 = stock(80, 15, 10); s2 = stock(100, 18, 8)
print('stock 80/15/10', s1); print('stock 100/18/8', s2)
f = fill(80, 15, 3); print('fill 80/15 R3', f, 'total', s1+f)

def extent(r, d, b):
    # the web top at radius r is |phi| < m; find m by bisection on the point-in-web test
    lo, hi = 0., pi
    assert in_web(r, 0, d, b)
    for _ in range(80):
        m = (lo+hi)/2
        if in_web(r*cos(m), r*sin(m), d, b): lo = m
        else: hi = m
    return 2*lo
def fill2(d, b, R, n=200000):
    # substitute u = R(1-cos s)... keep simple: midpoint in s where u = R*(1-cos(s)), s in [0, pi/2]
    tot = 0.; ds = (pi/2)/n
    for i in range(n):
        s_ = (i+0.5)*ds; u = R*(1-cos(s_)); du = R*sin(s_)*ds
        h = R - sqrt(max(R*R-(R-u)**2, 0.))
        tot += h*(b+u)*extent(b+u, d, b)*du
    return tot
f2 = fill2(80, 15, 3, 20000); print('fill2 80/15 R3', f2, 'total', s1+f2)
f3 = fill2(100, 18, 3, 20000); print('fill2 100/18 R3', f3, 'total', s2+f3)
