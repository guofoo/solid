# Rectangle frustum 16x8 (y=0) to 30x15 (y=40): a(y)=8+7y/40 (half x), b(y)=4+3.5y/40 (half z).
import math
a = lambda y: 8 + 7 * y / 40
b = lambda y: 4 + 3.5 * y / 40
V = 40 / 3 * (128 + math.sqrt(128 * 450) + 450)
print('frustum', V)
# corner region in the (y,z) plane at an edge with interior angle alpha, as a polygon (fine arc for a round)
def region(corner, u1, u2, kind, t, N=20000):
    ang = math.acos(u1[0] * u2[0] + u1[1] * u2[1])
    d = t / math.tan(ang / 2) if kind != 'chamfer-equal' else t
    p1 = (corner[0] + u1[0] * d, corner[1] + u1[1] * d); p2 = (corner[0] + u2[0] * d, corner[1] + u2[1] * d)
    if kind == 'fillet':
        bis = (u1[0] + u2[0], u1[1] + u2[1]); bl = math.hypot(*bis); bis = (bis[0] / bl, bis[1] / bl)
        h = t / math.sin(ang / 2); o = (corner[0] + bis[0] * h, corner[1] + bis[1] * h)
        a1 = math.atan2(p1[1] - o[1], p1[0] - o[0]); a2 = math.atan2(p2[1] - o[1], p2[0] - o[0])
        da = (a2 - a1 + math.pi) % (2 * math.pi) - math.pi
        arc = [(o[0] + t * math.cos(a1 + da * k / N), o[1] + t * math.sin(a1 + da * k / N)) for k in range(N + 1)]
    else:
        arc = [p1, p2]
    return [corner] + arc
def area_centroid(poly):
    A = 0; Cy = 0
    for i in range(len(poly)):
        (y0, z0), (y1, z1) = poly[i], poly[(i + 1) % len(poly)]
        c = y0 * z1 - y1 * z0; A += c; Cy += (y0 + y1) * c
    A /= 2; return abs(A), Cy / (6 * A)
L = math.hypot(40, 3.5)
up = (40 / L, 3.5 / L)
# bottom front edge: corner (y=0,z=4): along the bottom cap inward (0,-1) in (y,z) -> (0,-1); along front face up: up
for kind in ('fillet', 'chamfer', 'chamfer-equal'):
    t = 2 if kind == 'fillet' else 1
    A, cy = area_centroid(region((0, 4), (0, -1), up, kind, t))
    print('bottom front edge', kind, t, 'removed', 2 * a(cy) * A, 'volume', V - 2 * a(cy) * A)
# top front edge: corner (y=40, z=7.5): along the top cap inward (0,-1); along the front face down: -up
for kind in ('fillet', 'chamfer', 'chamfer-equal'):
    t = 2 if kind == 'fillet' else 1
    A, cy = area_centroid(region((40, 7.5), (0, -1), (-up[0], -up[1]), kind, t))
    print('top front edge', kind, t, 'removed', 2 * a(cy) * A, 'volume', V - 2 * a(cy) * A)
# holes through all, by chords: line p + s n inside the frustum, summed over the hole's disc
def chord(p, n):
    lo, hi = -1e9, 1e9
    # half-spaces: y>=0, y<=40, x <= a(y), -x <= a(y), z <= b(y), -z <= b(y): each g.p <= h
    cons = [((0, -1, 0), 0), ((0, 1, 0), 40), ((1, -7 / 40, 0), 8), ((-1, -7 / 40, 0), 8), ((0, -3.5 / 40, 1), 4), ((0, -3.5 / 40, -1), 4)]
    for g, h in cons:
        gp = sum(g[i] * p[i] for i in range(3)); gn = sum(g[i] * n[i] for i in range(3))
        if abs(gn) < 1e-15:
            if gp > h: return 0
            continue
        s = (h - gp) / gn
        if gn > 0: hi = min(hi, s)
        else: lo = max(lo, s)
    return max(0, hi - lo)
def hole(point, normal, r=2.5, step=0.01):
    n = normal; nl = math.sqrt(sum(x * x for x in n)); n = [x / nl for x in n]
    e1 = [1, 0, 0] if abs(n[0]) < 0.9 else [0, 1, 0]
    d = sum(e1[i] * n[i] for i in range(3)); e1 = [e1[i] - d * n[i] for i in range(3)]; l = math.sqrt(sum(x * x for x in e1)); e1 = [x / l for x in e1]
    e2 = [n[1] * e1[2] - n[2] * e1[1], n[2] * e1[0] - n[0] * e1[2], n[0] * e1[1] - n[1] * e1[0]]
    tot = 0; k = int(r / step)
    for i in range(-k, k + 1):
        for j in range(-k, k + 1):
            u, v = (i + 0.5) * step, (j + 0.5) * step
            if u * u + v * v > r * r: continue
            p = [point[q] + u * e1[q] + v * e2[q] for q in range(3)]
            tot += chord(p, n) * step * step
    return tot
h1 = hole((3, 40, 3), (0, 1, 0)); print('top-cap hole d5 at (3,3) removed', h1, 'volume', V - h1)
h2 = hole((2.0, 19.576533676949705, 5.712946696733103), (0.0, -0.08716695028090989, 0.996193717496113)); print('side hole removed', h2, 'volume', V - h2)
