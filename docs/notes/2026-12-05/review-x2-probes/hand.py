# Review X: the bushing by hand, twice. Profile (u along the axis, v radius): flange u 0..8, v 12..35;
# tube u 8..38, v 12..18; a fillet r 2 in the inside corner (8,18); a groove cut u 25..28, v 12..13.5;
# six holes d 6.6 through the 8 mm flange at radius 27.
from math import pi, sqrt
# 1. Washers, closed forms.
flange = pi*(35**2-12**2)*8; tube = pi*(18**2-12**2)*30; groove = pi*(13.5**2-12**2)*3
A = 4-pi; cbar = (4*1 - pi*(2-8/(3*pi)))/A           # the fillet's spandrel, its centroid from the corner
fillet = 2*pi*(18+cbar)*A
holes = 6*pi*3.3**2*8
v1 = flange+tube-groove+fillet-holes
# 2. Pappus by numbers: integrate 2*pi*v over the profile on a fine grid (midpoint rule), holes by
# their own grid over the hole's disc times the flange thickness.
N = 4000
def inside(u, v):
    solid = (0 <= u <= 8 and 12 <= v <= 35) or (8 <= u <= 38 and 12 <= v <= 18)
    fil = 8 <= u <= 10 and 18 <= v <= 20 and (u-10)**2+(v-20)**2 >= 4
    grv = 25 <= u <= 28 and 12 <= v <= 13.5
    return (solid or fil) and not grv
def ring(u0, u1, v0, v1, n):
    du, dv = (u1-u0)/n, (v1-v0)/n; s = 0.
    for i in range(n):
        u = u0+(i+.5)*du
        for j in range(n):
            v = v0+(j+.5)*dv
            if inside(u, v): s += 2*pi*v*du*dv
    return s
# split the profile into boxes so the grid is fine where it matters
v2 = ring(0, 8, 12, 35, 1200) + ring(8, 38, 12, 18, 1200) + ring(8, 10, 18, 20, 1200)
r = 3.3; n = 1500; h = 2*r/n; disc = sum(h*h for i in range(n) for j in range(n) if ((i+.5)*h-r)**2+((j+.5)*h-r)**2 <= r*r)
v2 -= 6*disc*8
print('washers %.4f' % v1); print('Pappus/grid %.4f (disc %.5f vs %.5f)' % (v2, disc, pi*r*r)); print('app 42229.916')
