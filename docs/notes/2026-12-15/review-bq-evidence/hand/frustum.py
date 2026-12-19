# Volumes of the 16->30 over 40 frustum with a round or a bevel on a rim, by Pappus on a polygon.
import math
def volume(poly):  # poly in (rho, y), closed, revolve about rho=0
    A = 0; M = 0
    n = len(poly)
    for i in range(n):
        x0, y0 = poly[i]; x1, y1 = poly[(i + 1) % n]
        c = x0 * y1 - x1 * y0
        A += c; M += (x0 + x1) * c
    A /= 2; cx = M / (6 * A)
    return 2 * math.pi * cx * A
def corner_profile(rim, kind, t, N=20000):
    # rim: 'small' (rho=8,y=0) or 'large' (rho=15,y=40); polygon CCW: (0,0),(8,0),(15,40),(0,40)
    P = [(0, 0), (8, 0), (15, 40), (0, 40)]
    i = 1 if rim == 'small' else 2
    a, c, b = P[i - 1], P[i], P[i + 1]
    def unit(p, q):
        d = (q[0] - p[0], q[1] - p[1]); l = math.hypot(*d); return (d[0] / l, d[1] / l)
    u1 = unit(c, a); u2 = unit(c, b)  # along the two edges away from the corner
    ang = math.acos(u1[0] * u2[0] + u1[1] * u2[1])
    if kind == 'fillet':
        d = t / math.tan(ang / 2)  # tangent distance from corner
    else:
        d = t  # chamfer of equal distance t along both faces
    p1 = (c[0] + u1[0] * d, c[1] + u1[1] * d); p2 = (c[0] + u2[0] * d, c[1] + u2[1] * d)
    if kind == 'fillet':
        bis = (u1[0] + u2[0], u1[1] + u2[1]); bl = math.hypot(*bis); bis = (bis[0] / bl, bis[1] / bl)
        h = t / math.sin(ang / 2)
        o = (c[0] + bis[0] * h, c[1] + bis[1] * h)
        a1 = math.atan2(p1[1] - o[1], p1[0] - o[0]); a2 = math.atan2(p2[1] - o[1], p2[0] - o[0])
        da = (a2 - a1 + math.pi) % (2 * math.pi) - math.pi
        arc = [(o[0] + t * math.cos(a1 + da * k / N), o[1] + t * math.sin(a1 + da * k / N)) for k in range(N + 1)]
    else:
        arc = [p1, p2]
    return P[:i] + arc + P[i + 1:]
print('frustum', volume([(0, 0), (8, 0), (15, 40), (0, 40)]), 'formula', math.pi * 40 / 3 * (64 + 120 + 225))
for rim in ('small', 'large'):
    print(rim, 'fillet 2', round(volume(corner_profile(rim, 'fillet', 2)), 6), 'chamfer 1', round(volume(corner_profile(rim, 'chamfer', 1)), 6))
# hole 5 through all at (4,3): wholly inside (distance 5 + 2.5 < 8)
print('hole', math.pi * 40 / 3 * 409 - math.pi * 2.5**2 * 40)
print('pattern 3', 3 * math.pi * 40 / 3 * 409, 'mirror (two touching at small cap)', 2 * math.pi * 40 / 3 * 409)
