#!/usr/bin/python3
# Review CU: an independent reference for the flat Pair / Trio bodies under "Size along
# each face" where the bevel is the plane of the straight corner edge (+X/+Z walls),
# carried on until it leaves the filleted body; and, as a second hypothesis, nothing else.
# Method: horizontal slices. Each slice is a convex polygon (rectangle clipped by the
# fillet's chord line z <= zf(y) and by the bevel's line), minus a through-hole disc
# (equal-area 720-gon) clipped by the same polygon. Edges carry the face they lie on, so
# the lateral area per dy is sum(edge length * slant factor of that face). The fillet zone
# is integrated in its arc angle phi (y = 2 - 2 cos phi). Composite Simpson over segments,
# n and 2n compared for the error.
import sys
from math import *

a, b = 7 / 40, 3.5 / 40
u, w = hypot(1, a), hypot(1, b)
R = 2.0
yc = R
zc = 4 + b * yc - R * w
phimax = acos(b / w)        # cos(phimax) = b/w at the tangent line on the +Z wall
ytan = yc - R * cos(phimax)

def sub(p, q): return [p[i] - q[i] for i in range(3)]
def add(p, q): return [p[i] + q[i] for i in range(3)]
def mul(p, s): return [x * s for x in p]
def dot(p, q): return sum(p[i] * q[i] for i in range(3))
def cross(p, q): return [p[1]*q[2]-p[2]*q[1], p[2]*q[0]-p[0]*q[2], p[0]*q[1]-p[1]*q[0]]
def unit(p): l = sqrt(dot(p, p)); return mul(p, 1 / l)

# the corner edge and the bevel plane, d = 1 along each face, perpendicular to the edge
C0 = [8., 0., 4.]
e = unit([7., 40., 3.5])
n1 = unit([1., -a, 0.])     # +X wall
n2 = unit([0., -b, 1.])     # +Z wall
t1 = unit(cross(n1, e))
if t1[2] > 0: t1 = mul(t1, -1)   # into +X wall, away from the corner (towards -z)
t2 = unit(cross(n2, e))
if t2[0] > 0: t2 = mul(t2, -1)   # into +Z wall, towards -x
Q1, Q2 = add(C0, t1), add(C0, t2)
m = unit(cross(sub(Q2, Q1), e))
if dot(m, sub([0., 20., 0.], Q1)) < 0: m = mul(m, -1)   # m points into the material
mh = hypot(m[0], m[2])
dihedral = pi - acos(dot(n1, n2))

def bevel_line(y):
    # material: m.(p - Q1) >= 0  ->  m0 x + m2 z >= k(y)
    k = m[0] * Q1[0] + m[1] * (Q1[1] - y) + m[2] * Q1[2]
    return (m[0], m[2], k)

def clip(poly, lab, A, B, K, L):
    # keep A x + B z >= K; poly: list of (x, z); lab[i]: face of the edge from i to i+1
    out, ol = [], []
    n = len(poly)
    for i in range(n):
        S, E = poly[i], poly[(i + 1) % n]
        fs = A * S[0] + B * S[1] - K
        fe = A * E[0] + B * E[1] - K
        if fs >= 0:
            out.append(S); ol.append(lab[i])
            if fe < 0:
                t = fs / (fs - fe)
                out.append((S[0] + t * (E[0] - S[0]), S[1] + t * (E[1] - S[1]))); ol.append(L)
        elif fe >= 0:
            t = fs / (fs - fe)
            out.append((S[0] + t * (E[0] - S[0]), S[1] + t * (E[1] - S[1]))); ol.append(lab[i])
    return out, ol

def props(poly):
    A = Mx = Mz = 0.
    n = len(poly)
    for i in range(n):
        x0, z0 = poly[i]; x1, z1 = poly[(i + 1) % n]
        c = x0 * z1 - x1 * z0
        A += c; Mx += (x0 + x1) * c; Mz += (z0 + z1) * c
    A /= 2
    return A, Mx / 6, Mz / 6     # area, first moments (signed, ccw positive)

def lengths(poly, lab):
    L = {}
    n = len(poly)
    for i in range(n):
        x0, z0 = poly[i]; x1, z1 = poly[(i + 1) % n]
        L[lab[i]] = L.get(lab[i], 0.) + hypot(x1 - x0, z1 - z0)
    return L

ND = 720
SC = sqrt(2 * pi / (ND * sin(2 * pi / ND)))

def slice_at(y, zf, hole, bevel=True):
    X, Z = 8 + a * y, 4 + b * y
    poly = [(-X, -Z), (X, -Z), (X, Z), (-X, Z)]          # ccw in (x, z)
    lab = ['-Z', '+X', '+Z', '-X']
    if zf is not None and zf < Z:
        poly, lab = clip(poly, lab, 0., -1., -zf, 'fillet')
    if bevel:
        A, B, K = bevel_line(y)
        poly, lab = clip(poly, lab, A, B, K, 'bevel')
    cuts = [(0., -1., -min(zf if zf is not None else Z, Z), 'fz'), (1., 0., -X, 'x0'), (-1., 0., -X, 'x1'), (0., 1., -Z, 'z0')]
    area, mx, mz = props(poly)
    L = lengths(poly, lab)
    if hole is not None:
        cx, cz = hole
        r = 2.5 * SC
        hp = [(cx + r * cos(2 * pi * i / ND), cz + r * sin(2 * pi * i / ND)) for i in range(ND)]
        hl = ['hole'] * ND
        for (A_, B_, K_, _), L_ in zip(cuts, ['+Z' if zf is None or zf >= Z else 'fillet', '-X', '+X', '-Z']):
            hp, hl = clip(hp, hl, A_, B_, K_, L_)
        if bevel:
            A, B, K = bevel_line(y)
            hp, hl = clip(hp, hl, A, B, K, 'bevel')
        if len(hp) >= 3:
            ha, hx, hz = props(hp)
            area -= ha; mx -= hx; mz -= hz
            for k_, v in lengths(hp, hl).items():
                if k_ == 'hole':
                    L['hole'] = L.get('hole', 0.) + v
                else:
                    L[k_] = L.get(k_, 0.) - v
    return area, mx, mz, L, poly, lab

slant = {'+X': u, '-X': u, '+Z': w, '-Z': w, 'hole': 1., 'bevel': 1 / mh}

def integrate(hole, n, bevel=True, fillet=True):
    V = Mx = My = Mz = S = 0.
    # fillet zone in phi
    segs = [('phi', 0., phimax), ('y', ytan, 40.)]
    # extra break points: where the bevel line leaves the fillet chord, and other kinks
    out = []
    for kind, lo, hi in segs:
        pts = [lo, hi]
        # refine with sub-segments to keep kinks near nodes
        sub_n = 8
        for j in range(1, sub_n):
            pts.append(lo + (hi - lo) * j / sub_n)
        pts.sort()
        for s0, s1 in zip(pts, pts[1:]):
            h = (s1 - s0) / n
            for i in range(n + 1):
                t = s0 + i * h
                wt = (1 if i in (0, n) else (4 if i % 2 else 2)) * h / 3
                if kind == 'phi':
                    y = yc - R * cos(t); zf = (zc + R * sin(t)) if fillet else None; dy = R * sin(t); ds = R
                else:
                    y = t; zf = None; dy = 1.; ds = None
                area, mx, mz, L, poly, lab = slice_at(y, zf, hole, bevel)
                V += wt * area * dy
                Mx += wt * mx * dy
                My += wt * y * area * dy
                Mz += wt * mz * dy
                lat = 0.
                for k_, v in L.items():
                    if k_ == 'fillet':
                        lat += v * ds          # cylinder along x: element = length * R dphi
                    else:
                        lat += v * slant[k_] * dy
                S += wt * lat
    # caps
    for y, zf in [(0., zc if fillet else None), (40., None)]:
        area, _, _, _, _, _ = slice_at(y, zf, hole, bevel)
        S += area
    return V, S, (Mx / V, My / V, Mz / V)

if __name__ == '__main__':
    print(f"dihedral of the corner edge {degrees(dihedral):.6f} deg; bevel normal {m}")
    for name, hole, bevel, fillet in [('FilletOnly', None, False, True), ('SideOnly', None, True, False),
                              ('Pair', None, True, True), ('Trio00', (0., 0.), True, True), ('FilletHole33', (3., 3.), False, True)]:
        res = []
        for n in (int(sys.argv[1]), 2 * int(sys.argv[1])):
            V, S, c = integrate(hole, n, bevel, fillet)
            res.append((V, S, c))
            print(f"{name} n={n}: V={V:.9f} A={S:.9f} C=({c[0]:.9f},{c[1]:.9f},{c[2]:.9f})", flush=True)
        (V1, S1, c1), (V2, S2, c2) = res
        print(f"{name} change n->2n: dV={V2-V1:.3e} dA={S2-S1:.3e} dC=({c2[0]-c1[0]:.2e},{c2[1]-c1[1]:.2e},{c2[2]-c1[2]:.2e})")
